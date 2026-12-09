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
/// - `Error` - Actionable compiler error showing the 7-domain enum equivalent.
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
            "property key `{key_name}: ...` is removed in `style!` — pass domain enum rule `{typed_hint}` directly without keys"
        ),
        None => format!(
            "property key `{key_name}: ...` is forbidden in `style!` — pass 7-domain `StyleApply` enum rules (`Flex`, `Layout`, `Size`, `Space`, `Paint`, `Text`, `Interact`) directly without keys"
        ),
    };
    Error::new(rejected_key.span(), message)
}

/// Looks up a resolved `euv` domain enum name for `raw_domain` (mapping `Size` to `StyleSize`).
///
/// # Arguments
///
/// - `&str` - Source domain enum identifier written inside `style!`.
///
/// # Returns
///
/// - `Option<&'static str>` - Resolved `::euv::<Domain>` identifier if recognized.
fn resolve_domain_enum_name(raw_domain: &str) -> Option<&'static str> {
    STYLE_DOMAIN_ENUMS
        .iter()
        .find_map(|(alias, resolved): &(&str, &str)| {
            if *alias == raw_domain {
                Some(*resolved)
            } else {
                None
            }
        })
}

/// Looks up a legacy bare enum replacement hint for `type_name`.
///
/// # Arguments
///
/// - `&str` - Legacy bare enum type name.
///
/// # Returns
///
/// - `Option<&'static str>` - Replacement `Domain::Variant` prefix if `type_name` is a legacy bare enum.
fn lookup_legacy_bare_enum(type_name: &str) -> Option<&'static str> {
    LEGACY_BARE_ENUM_HINTS
        .iter()
        .find_map(|(legacy_ty, replacement): &(&str, &str)| {
            if *legacy_ty == type_name {
                Some(*replacement)
            } else {
                None
            }
        })
}

/// Looks up a legacy wrapper or bare value-struct replacement hint for `type_name`.
///
/// # Arguments
///
/// - `&str` - Legacy wrapper or struct type name.
///
/// # Returns
///
/// - `Option<&'static str>` - Replacement `Domain::Variant(...)` hint if `type_name` is legacy.
fn lookup_legacy_wrapper(type_name: &str) -> Option<&'static str> {
    LEGACY_WRAPPER_HINTS
        .iter()
        .find_map(|(legacy_ty, replacement): &(&str, &str)| {
            if *legacy_ty == type_name {
                Some(*replacement)
            } else {
                None
            }
        })
}

/// Builds an absolute `::euv::<type_name>::<variant_name>` `Path` anchored at `span`.
///
/// # Arguments
///
/// - `&str` - Type identifier exported at `::euv`.
/// - `&str` - Enum variant identifier.
/// - `Span` - Source span preserved for diagnostics and IDE tooling.
///
/// # Returns
///
/// - `Path` - Fully qualified `::euv::<type_name>::<variant_name>` path.
fn make_euv_enum_path(type_name: &str, variant_name: &str, span: Span) -> Path {
    let mut segments: Punctuated<PathSegment, Token![::]> = Punctuated::new();
    segments.push(PathSegment::from(Ident::new(EUV_CRATE_IDENT, span)));
    segments.push(PathSegment::from(Ident::new(type_name, span)));
    segments.push(PathSegment::from(Ident::new(variant_name, span)));
    Path {
        leading_colon: Some(Token![::](span)),
        segments,
    }
}

/// Auto-qualifies a bare enum variant shorthand argument (e.g., `Column` -> `::euv::FlexDirection::Column`) when valid for `(resolved_domain, variant_name)`.
///
/// # Arguments
///
/// - `&str` - Resolved domain enum name (`Flex`, `Layout`, `StyleSize`, `Space`, `Paint`, `Text`, `Interact`).
/// - `&str` - Domain enum variant name (`Direction`, `Overflow`, `Weight`, etc.).
/// - `Expr` - Argument expression inside `Domain::Variant(arg)`.
///
/// # Returns
///
/// - `Expr` - Auto-qualified enum variant path or the original expression unchanged.
fn auto_qualify_domain_arg(resolved_domain: &str, variant_name: &str, arg: Expr) -> Expr {
    let Expr::Path(ref expr_path) = arg else {
        return arg;
    };
    if !expr_path.attrs.is_empty()
        || expr_path.qself.is_some()
        || expr_path.path.leading_colon.is_some()
        || expr_path.path.segments.len() != 1
    {
        return arg;
    }
    let Some(first_seg) = expr_path.path.segments.first() else {
        return arg;
    };
    if !matches!(first_seg.arguments, PathArguments::None) {
        return arg;
    }
    let bare_name: String = first_seg.ident.to_string();
    let target_enum: Option<&str> = DOMAIN_ENUM_ARG_SHORTHANDS.iter().find_map(
        |(dom, var, enum_ty, variants): &(&str, &str, &str, &[&str])| {
            if *dom == resolved_domain
                && *var == variant_name
                && variants.contains(&bare_name.as_str())
            {
                Some(*enum_ty)
            } else {
                None
            }
        },
    );
    let Some(enum_ty) = target_enum else {
        return arg;
    };
    let arg_span: Span = first_seg.ident.span();
    Expr::Path(ExprPath {
        attrs: Vec::new(),
        qself: None,
        path: make_euv_enum_path(enum_ty, bare_name.as_str(), arg_span),
    })
}

/// Extracts `(type_name, member_name)` from the trailing two segments of a `Path` when present.
///
/// # Arguments
///
/// - `&Path` - Source path expression.
///
/// # Returns
///
/// - `Option<(String, String)>` - Trailing `(Type, Member)` identifier strings, if at least two segments exist.
fn trailing_type_and_member(path: &Path) -> Option<(String, String)> {
    let count: usize = path.segments.len();
    if count < 2 {
        return None;
    }
    let type_seg: &PathSegment = &path.segments[count - 2];
    let member_seg: &PathSegment = &path.segments[count - 1];
    Some((type_seg.ident.to_string(), member_seg.ident.to_string()))
}

/// Validates and rewrites a `style!` expression, rejecting legacy bare enums/wrappers and resolving `Size::...` and bare variant shorthands.
///
/// # Arguments
///
/// - `Expr` - Parsed rule expression inside `style!`.
///
/// # Returns
///
/// - `Result<Expr>` - Validated and rewritten expression ready for `StyleApply` expansion.
fn rewrite_and_validate_style_expr(expr: Expr) -> Result<Expr> {
    match expr {
        Expr::Path(expr_path) => {
            if let Some((type_name, member_name)) = trailing_type_and_member(&expr_path.path) {
                if let Some(replacement) = lookup_legacy_bare_enum(&type_name) {
                    return Err(Error::new(
                        expr_path.span(),
                        format!(
                            "legacy bare enum `{type_name}::{member_name}` is removed in `style!` — use `{replacement}({member_name})` instead"
                        ),
                    ));
                }
                if resolve_domain_enum_name(&type_name).is_some() {
                    return Err(Error::new(
                        expr_path.span(),
                        format!(
                            "style domain rule `{type_name}::{member_name}` requires a value argument — write `{type_name}::{member_name}(...)`"
                        ),
                    ));
                }
            }
            Ok(Expr::Path(expr_path))
        }
        Expr::Call(mut expr_call) => {
            let call_span: Span = expr_call.span();
            let func_path_opt: Option<Path> = match *expr_call.func {
                Expr::Path(ref fp) if fp.qself.is_none() => Some(fp.path.clone()),
                _ => None,
            };
            let Some(func_path) = func_path_opt else {
                return Ok(Expr::Call(expr_call));
            };
            if func_path.segments.len() == 1 && func_path.leading_colon.is_none() {
                let single_name: String = func_path.segments[0].ident.to_string();
                if let Some(replacement) = lookup_legacy_wrapper(&single_name) {
                    return Err(Error::new(
                        call_span,
                        format!(
                            "bare `{single_name}(...)` is removed in `style!` — use `{replacement}` instead"
                        ),
                    ));
                }
                return Ok(Expr::Call(expr_call));
            }
            let Some((type_name, member_name)) = trailing_type_and_member(&func_path) else {
                return Ok(Expr::Call(expr_call));
            };
            if let Some(resolved_domain) = resolve_domain_enum_name(&type_name) {
                if expr_call.args.is_empty() {
                    return Err(Error::new(
                        call_span,
                        format!(
                            "style domain rule `{type_name}::{member_name}()` requires a non-empty parameter"
                        ),
                    ));
                }
                if expr_call.args.len() == 1
                    && let Some(arg) = expr_call.args.pop()
                {
                    let qualified_arg: Expr =
                        auto_qualify_domain_arg(resolved_domain, &member_name, arg);
                    expr_call.args.push(qualified_arg);
                }
                let seg_count: usize = func_path.segments.len();
                let is_euv_prefixed: bool = seg_count == 2
                    || (seg_count == 3 && func_path.segments[0].ident == EUV_CRATE_IDENT);
                if is_euv_prefixed {
                    let variant_span: Span = func_path.segments[seg_count - 1].ident.span();
                    expr_call.func = Box::new(Expr::Path(ExprPath {
                        attrs: Vec::new(),
                        qself: None,
                        path: make_euv_enum_path(resolved_domain, &member_name, variant_span),
                    }));
                }
                return Ok(Expr::Call(expr_call));
            }
            if let Some(replacement) = lookup_legacy_wrapper(&type_name) {
                return Err(Error::new(
                    call_span,
                    format!(
                        "legacy `{type_name}::{member_name}(...)` is removed in `style!` — use `{replacement}` instead"
                    ),
                ));
            }
            if let Some(replacement) = lookup_legacy_bare_enum(&type_name) {
                return Err(Error::new(
                    call_span,
                    format!(
                        "legacy `{type_name}::{member_name}(...)` is removed in `style!` — use `{replacement}(...)` instead"
                    ),
                ));
            }
            Ok(Expr::Call(expr_call))
        }
        Expr::If(mut expr_if) => {
            rewrite_block_tail(&mut expr_if.then_branch.stmts)?;
            if let Some((else_tok, else_expr)) = expr_if.else_branch.take() {
                let rewritten_else: Expr = rewrite_and_validate_style_expr(*else_expr)?;
                expr_if.else_branch = Some((else_tok, Box::new(rewritten_else)));
            }
            Ok(Expr::If(expr_if))
        }
        Expr::Block(mut expr_block) => {
            rewrite_block_tail(&mut expr_block.block.stmts)?;
            Ok(Expr::Block(expr_block))
        }
        Expr::Match(mut expr_match) => {
            for arm in &mut expr_match.arms {
                let placeholder: Expr = Expr::Path(ExprPath {
                    attrs: Vec::new(),
                    qself: None,
                    path: make_euv_enum_path(EUV_CRATE_IDENT, EUV_CRATE_IDENT, arm.span()),
                });
                let owned_body: Expr = replace(&mut *arm.body, placeholder);
                *arm.body = rewrite_and_validate_style_expr(owned_body)?;
            }
            Ok(Expr::Match(expr_match))
        }
        other => Ok(other),
    }
}

/// Rewrites the trailing expression statement in a block (`if`/`block` branch) inside `style!`.
///
/// # Arguments
///
/// - `&mut Vec<Stmt>` - Statements belonging to the branch block.
///
/// # Returns
///
/// - `Result<()>` - `Ok(())` when the trailing expression (if any) validates cleanly.
fn rewrite_block_tail(stmts: &mut Vec<Stmt>) -> Result<()> {
    let Some(last_stmt) = stmts.pop() else {
        return Ok(());
    };
    let rewritten: Stmt = match last_stmt {
        Stmt::Expr(tail_expr, None) => {
            let updated: Expr = rewrite_and_validate_style_expr(tail_expr)?;
            Stmt::Expr(updated, None)
        }
        other => other,
    };
    stmts.push(rewritten);
    Ok(())
}

/// Parses zero or more newline-separated typed `Expr` entries inside `style!`, rejecting legacy syntax, semicolons, and same-line rules.
///
/// # Arguments
///
/// - `ParseStream<'_>` - Token stream inside a `style!` block or named style function.
///
/// # Returns
///
/// - `Result<Vec<Expr>>` - Parsed and rewritten 7-domain style expressions.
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
        let validated_expr: Expr = rewrite_and_validate_style_expr(parsed_expr)?;
        previous_end_line = Some(end_line);
        style_exprs.push(validated_expr);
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
