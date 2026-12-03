use super::*;

/// Attempts to parse a named style function header without consuming tokens on failure.
///
/// # Arguments
///
/// - `ParseStream<'_>` - Token input stream to inspect.
///
/// # Returns
///
/// - `Result<bool>` - `Ok(true)` when the stream starts with a named style function header.
fn parse_named_style_header_probe(input: ParseStream<'_>) -> Result<bool> {
    let forked_stream: ParseBuffer<'_> = input.fork();
    let _: Visibility = forked_stream.parse()?;
    let _: Option<Token![const]> = forked_stream.parse()?;
    let has_fn_keyword: bool = forked_stream.peek(Token![fn]);
    if has_fn_keyword {
        let _: Token![fn] = forked_stream.parse()?;
    }
    let _: Ident = forked_stream.parse()?;
    if forked_stream.peek(Paren) {
        let param_buffer: ParseBuffer<'_>;
        parenthesized!(param_buffer in forked_stream);
        if !param_buffer.is_empty() {
            let arg_probe: ParseBuffer<'_> = param_buffer.fork();
            let looks_like_fn_params: bool =
                arg_probe.parse_terminated(FnArg::parse, Token![,]).is_ok();
            if !looks_like_fn_params {
                return Ok(false);
            }
        }
    }
    if forked_stream.peek(Token![->]) {
        let _: Token![->] = forked_stream.parse()?;
        let _: Type = forked_stream.parse()?;
    }
    Ok(forked_stream.peek(Brace))
}

/// Speculatively checks whether `input` begins with a named `vis [fn] ident [(params)] { ... }` definition.
///
/// # Arguments
///
/// - `ParseStream<'_>` - Token input stream to inspect without consuming.
///
/// # Returns
///
/// - `bool` - `true` when `input` starts with a named style function definition.
pub(crate) fn is_named_style_def(input: ParseStream<'_>) -> bool {
    parse_named_style_header_probe(input).unwrap_or(false)
}

/// Builds a compile-time diagnostic rejecting removed `key: value` syntax inside `style!`.
///
/// # Arguments
///
/// - `&Ident` - Rejected property key identifier.
///
/// # Returns
///
/// - `Error` - Actionable compiler error showing the keyless typed equivalent.
pub(crate) fn keyless_style_error(rejected_key: &Ident) -> Error {
    let key_name: String = rejected_key.to_string();
    let replacement_hint: Option<&str> =
        LEGACY_STYLE_KEY_HINTS
            .iter()
            .find_map(|(legacy_key, typed_hint): &(&str, &str)| {
                if *legacy_key == key_name.as_str() {
                    Some(*typed_hint)
                } else {
                    None
                }
            });
    let message: String = match replacement_hint {
        Some(typed_hint) => format!(
            "property key `{key_name}: ...` is removed in `style!` — pass typed struct or enum `{typed_hint}` directly without keys"
        ),
        None => format!(
            "property key `{key_name}: ...` is forbidden in `style!` — pass typed `StyleApply` structs or enums directly without keys"
        ),
    };
    Error::new(rejected_key.span(), message)
}

/// Parses zero or more newline-separated typed `Expr` entries inside `style!`, rejecting `key: value`, semicolons, and same-line rules.
///
/// # Arguments
///
/// - `ParseStream<'_>` - Token stream inside a `style!` block or named style function.
///
/// # Returns
///
/// - `Result<Vec<Expr>>` - Parsed typed style expressions.
pub(crate) fn parse_style_stmts(body_stream: ParseStream<'_>) -> Result<Vec<Expr>> {
    let mut style_exprs: Vec<Expr> = Vec::new();
    let mut previous_end_line: Option<usize> = None;
    while !body_stream.is_empty() {
        if body_stream.peek(Token![;]) {
            let semicolon: Token![;] = body_stream.parse()?;
            return Err(Error::new(semicolon.span(), ERR_STYLE_UNEXPECTED_SEMI));
        }
        if body_stream.peek(Ident) && body_stream.peek2(Token![:]) && !body_stream.peek2(Token![::])
        {
            let rejected_key: Ident = body_stream.parse()?;
            return Err(keyless_style_error(&rejected_key));
        }
        let parsed_expr: Expr = body_stream.parse()?;
        let expr_span: Span = parsed_expr.span();
        let start_line: usize = expr_span.start().line;
        let end_line: usize = expr_span.end().line;
        if let Some(prev_line) = previous_end_line
            && start_line <= prev_line
        {
            return Err(Error::new(expr_span, ERR_STYLE_NEWLINE_REQUIRED));
        }
        if body_stream.peek(Token![;]) {
            let semicolon: Token![;] = body_stream.parse()?;
            return Err(Error::new(semicolon.span(), ERR_STYLE_UNEXPECTED_SEMI));
        }
        previous_end_line = Some(end_line);
        style_exprs.push(parsed_expr);
    }
    Ok(style_exprs)
}

/// Expands a slice of typed `StyleApply` expressions into a zero-copy, minimal-token `::euv::Style` expression.
///
/// # Arguments
///
/// - `&[Expr]` - Ordered typed style expressions.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Minimal zero-allocation `Style` expression.
pub(crate) fn expand_style_exprs(style_exprs: &[Expr]) -> proc_macro2::TokenStream {
    let Some((first_expr, remaining_exprs)) = style_exprs.split_first() else {
        return quote! { ::euv::Style::default() };
    };
    let first_span: Span = first_expr.span();
    let base_init: proc_macro2::TokenStream = quote_spanned! {first_span=>
        ::euv::StyleApply::into_base_style(#first_expr)
    };
    if remaining_exprs.is_empty() {
        return base_init;
    }
    let in_place_mutations: Vec<proc_macro2::TokenStream> = remaining_exprs
        .iter()
        .map(|style_expr: &Expr| {
            let expr_span: Span = style_expr.span();
            quote_spanned! {expr_span=>
                ::euv::StyleApply::apply_in_place(#style_expr, &mut __euv_style);
            }
        })
        .collect();
    quote! {{
        let mut __euv_style: ::euv::Style = #base_init;
        #(#in_place_mutations)*
        __euv_style
    }}
}

/// Expands `StyleBlockInput` into either named `Style` constructor functions or an inline `Style` expression.
///
/// # Arguments
///
/// - `StyleBlockInput` - Parsed style definitions or inline statements.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Generated Rust tokens.
pub(crate) fn expand_style(input: StyleBlockInput) -> proc_macro2::TokenStream {
    match input {
        StyleBlockInput::Inline(style_exprs) => expand_style_exprs(&style_exprs),
        StyleBlockInput::Defs(style_defs) => {
            let style_functions: Vec<proc_macro2::TokenStream> = style_defs
                .iter()
                .map(|style_def: &StyleDef| {
                    let visibility: &Visibility = &style_def.vis;
                    let function_name: &Ident = &style_def.name;
                    let parameters: &[FnArg] = style_def.params.as_slice();
                    let function_body: proc_macro2::TokenStream =
                        expand_style_exprs(&style_def.stmts);
                    quote_spanned! {function_name.span()=>
                        #[must_use]
                        #[cfg_attr(not(target_arch = "wasm32"), inline)]
                        #visibility fn #function_name(#(#parameters),*) -> ::euv::Style {
                            #function_body
                        }
                    }
                })
                .collect();
            quote! { #(#style_functions)* }
        }
    }
}

/// Expands `DesignTokenBlockInput` from `var! { ... }` into span-preserving typed `const` items.
///
/// # Arguments
///
/// - `DesignTokenBlockInput` - Parsed constant variable entries.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Generated constant declarations.
pub(crate) fn expand_var(input: DesignTokenBlockInput) -> proc_macro2::TokenStream {
    let const_items: Vec<proc_macro2::TokenStream> = input
        .entries
        .iter()
        .map(|entry: &DesignTokenEntry| {
            let visibility: &Visibility = &entry.vis;
            let const_name: &Ident = &entry.name;
            let const_type: &Type = &entry.ty;
            let const_value: &Expr = &entry.value;
            quote_spanned! {const_name.span()=>
                #visibility const #const_name: #const_type = #const_value;
            }
        })
        .collect();
    quote! { #(#const_items)* }
}
