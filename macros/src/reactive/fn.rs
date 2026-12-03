use super::*;

/// Attempts to inline a direct `Expr::Closure` callback for `watch!` or `computed!` into one outer `move ||` closure.
///
/// # Arguments
///
/// - `&[Expr]` - Tracked signal expressions.
/// - `&Expr` - Candidate callback expression.
/// - `Option<&Type>` - Optional explicit return type (`Some` for `computed!`, `None` for `watch!`).
/// - `bool` - `true` when discarding the body's value (`watch!`), `false` when returning it (`computed!`).
///
/// # Returns
///
/// - `Option<proc_macro2::TokenStream>` - Single-closure expansion when `callback` can be safely inlined.
fn try_inline_direct_closure(
    signals: &[Expr],
    callback: &Expr,
    explicit_return_type: Option<&Type>,
    discard_result: bool,
) -> Option<proc_macro2::TokenStream> {
    let Expr::Closure(closure) = callback else {
        return None;
    };
    if !closure.attrs.is_empty()
        || closure.lifetimes.is_some()
        || closure.asyncness.is_some()
        || closure.inputs.len() != signals.len()
    {
        return None;
    }
    if discard_result {
        let is_unit_return: bool = match &closure.output {
            ReturnType::Default => true,
            ReturnType::Type(_, return_type) => matches!(
                return_type.as_ref(),
                Type::Tuple(tuple_type) if tuple_type.elems.is_empty()
            ),
        };
        if !is_unit_return {
            return None;
        }
    }
    let signal_reads: Vec<proc_macro2::TokenStream> = signals
        .iter()
        .map(|signal_expr: &Expr| quote_spanned! {signal_expr.span()=> (#signal_expr).get() })
        .collect();
    let input_bindings: proc_macro2::TokenStream = if signals.len() == 1 {
        let first_pattern: &Pat = &closure.inputs[0];
        let first_read: &proc_macro2::TokenStream = &signal_reads[0];
        quote! { let #first_pattern = #first_read; }
    } else {
        let patterns: Vec<&Pat> = closure.inputs.iter().collect();
        quote! { let (#(#patterns),*) = (#(#signal_reads),*); }
    };
    let closure_body: &Expr = closure.body.as_ref();
    let body_tokens: proc_macro2::TokenStream = match closure_body {
        Expr::Block(expr_block) if expr_block.attrs.is_empty() && expr_block.label.is_none() => {
            let statements: &[Stmt] = &expr_block.block.stmts;
            if discard_result {
                if let Some(Stmt::Expr(last_expr, None)) = statements.last() {
                    let prefix_statements: &[Stmt] = &statements[..statements.len() - 1];
                    quote! {
                        #(#prefix_statements)*
                        #last_expr;
                    }
                } else {
                    quote! { #(#statements)* }
                }
            } else {
                quote! { #(#statements)* }
            }
        }
        other_expr if discard_result => quote! { #other_expr; },
        other_expr => quote! { #other_expr },
    };
    let callback_span: Span = callback.span();
    match explicit_return_type {
        Some(return_type) => Some(quote_spanned! {callback_span=>
            move || -> #return_type {
                #input_bindings
                #body_tokens
            }
        }),
        None => match &closure.output {
            ReturnType::Default => Some(quote_spanned! {callback_span=>
                move || {
                    #input_bindings
                    #body_tokens
                }
            }),
            ReturnType::Type(_, return_type) => Some(quote_spanned! {callback_span=>
                move || -> #return_type {
                    #input_bindings
                    #body_tokens
                }
            }),
        },
    }
}

/// Returns whether `expr` is a qualified function path (`module::handler`) that can be invoked directly without a `mut` local binding.
///
/// # Arguments
///
/// - `&Expr` - Candidate callback expression.
///
/// # Returns
///
/// - `bool` - `true` when `expr` is a multi-segment path without attributes.
fn is_qualified_fn_path(expr: &Expr) -> bool {
    let Expr::Path(expr_path) = expr else {
        return false;
    };
    expr_path.attrs.is_empty() && expr_path.path.segments.len() >= 2
}

/// Expands `WatchInput` into a span-preserving `::euv::Effect::new` call.
///
/// # Arguments
///
/// - `WatchInput` - Parsed `watch!` input.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Generated effect construction expression.
pub(crate) fn expand_watch(input: WatchInput) -> proc_macro2::TokenStream {
    let callback: Expr = input.callback;
    let callback_span: Span = callback.span();
    if let Some(global_type) = input.global_type {
        return quote_spanned! {callback_span=>
            ::euv::GlobalState::watch::<#global_type, _>(#callback)
        };
    }
    if input.signals.is_empty() {
        return quote_spanned! {callback_span=>
            ::euv::Effect::new(#callback)
        };
    }
    if let Some(inlined_closure) = try_inline_direct_closure(&input.signals, &callback, None, true)
    {
        return quote_spanned! {callback_span=>
            ::euv::Effect::new(#inlined_closure)
        };
    }
    let signal_reads: Vec<proc_macro2::TokenStream> = input
        .signals
        .iter()
        .map(|signal_expr: &Expr| quote_spanned! {signal_expr.span()=> (#signal_expr).get() })
        .collect();
    if is_qualified_fn_path(&callback) {
        return quote_spanned! {callback_span=>
            ::euv::Effect::new(move || {
                (#callback)(#(#signal_reads),*);
            })
        };
    }
    quote_spanned! {callback_span=> {
        let mut __euv_callback = #callback;
        ::euv::Effect::new(move || {
            __euv_callback(#(#signal_reads),*);
        })
    }}
}

/// Expands `ComputedInput` into a span-preserving `::euv::Memo::new` call.
///
/// # Arguments
///
/// - `ComputedInput` - Parsed `computed!` input.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Generated memo construction expression.
pub(crate) fn expand_computed(input: ComputedInput) -> proc_macro2::TokenStream {
    let callback: Expr = input.callback;
    let callback_span: Span = callback.span();
    if input.signals.is_empty() {
        return match input.return_type {
            Some(return_type) => quote_spanned! {callback_span=>
                ::euv::Memo::<#return_type>::new(#callback)
            },
            None => quote_spanned! {callback_span=>
                ::euv::Memo::new(#callback)
            },
        };
    }
    if let Some(inlined_closure) =
        try_inline_direct_closure(&input.signals, &callback, input.return_type.as_ref(), false)
    {
        return match input.return_type {
            Some(return_type) => quote_spanned! {callback_span=>
                ::euv::Memo::<#return_type>::new(#inlined_closure)
            },
            None => quote_spanned! {callback_span=>
                ::euv::Memo::new(#inlined_closure)
            },
        };
    }
    let signal_reads: Vec<proc_macro2::TokenStream> = input
        .signals
        .iter()
        .map(|signal_expr: &Expr| quote_spanned! {signal_expr.span()=> (#signal_expr).get() })
        .collect();
    if is_qualified_fn_path(&callback) {
        return match input.return_type {
            Some(return_type) => quote_spanned! {callback_span=>
                ::euv::Memo::<#return_type>::new(move || -> #return_type {
                    (#callback)(#(#signal_reads),*)
                })
            },
            None => quote_spanned! {callback_span=>
                ::euv::Memo::new(move || (#callback)(#(#signal_reads),*))
            },
        };
    }
    match input.return_type {
        Some(return_type) => quote_spanned! {callback_span=> {
            let mut __euv_callback = #callback;
            ::euv::Memo::<#return_type>::new(move || -> #return_type {
                __euv_callback(#(#signal_reads),*)
            })
        }},
        None => quote_spanned! {callback_span=> {
            let mut __euv_callback = #callback;
            ::euv::Memo::new(move || __euv_callback(#(#signal_reads),*))
        }},
    }
}
