use super::*;

/// Parses a sequence of sibling `ViewNode` items separated by newlines, rejecting semicolons.
///
/// # Arguments
///
/// - `ParseStream<'_>` - Token stream inside a block or root invocation.
///
/// # Returns
///
/// - `Result<Vec<ViewNode>>` - Ordered sibling nodes.
pub(crate) fn parse_node_list(input: ParseStream<'_>) -> Result<Vec<ViewNode>> {
    let mut parsed_nodes: Vec<ViewNode> = Vec::new();
    while !input.is_empty() {
        if input.peek(Token![;]) {
            let semicolon: Token![;] = input.parse()?;
            return Err(Error::new(semicolon.span(), ERR_VIEW_UNEXPECTED_SEMI));
        }
        let parsed_node: ViewNode = input.parse()?;
        if input.peek(Token![;]) {
            let semicolon: Token![;] = input.parse()?;
            return Err(Error::new(semicolon.span(), ERR_VIEW_UNEXPECTED_SEMI));
        }
        parsed_nodes.push(parsed_node);
    }
    Ok(parsed_nodes)
}

/// Returns `true` when `method_name` is an inline `Style` builder method forbidden on `style:` inside `view!`.
///
/// # Arguments
///
/// - `&str` - Method identifier name.
///
/// # Returns
///
/// - `bool` - `true` when `method_name` mutates or constructs inline `Style` properties.
fn is_inline_style_builder_method(method_name: &str) -> bool {
    const FORBIDDEN_STYLE_BUILDER_METHODS: &[&str] = &[
        "row",
        "column",
        "grid",
        "direction",
        "display",
        "position",
        "wrap",
        "justify",
        "align",
        "flex_grow",
        "flex_shrink",
        "width",
        "height",
        "min_width",
        "min_height",
        "max_width",
        "max_height",
        "aspect_ratio",
        "gap",
        "padding",
        "margin",
        "overflow",
        "z_index",
        "inset",
        "background",
        "gradient",
        "border",
        "radius",
        "shadow",
        "focus_ring",
        "opacity",
        "cursor",
        "pointer_events",
        "color",
        "font_size",
        "font_weight",
        "font_family",
        "italic",
        "text_align",
        "text_overflow",
        "text_select",
        "selectable",
        "selection_color",
        "stop_scroll_propagation",
        "stop_event_propagation",
        "apply",
        "mutate_layout",
        "mutate_paint",
        "mutate_text",
    ];
    FORBIDDEN_STYLE_BUILDER_METHODS.contains(&method_name) || method_name.ends_with("_in_place")
}

/// Returns `true` when `expr` is an inline style block, `style! { ... }` macro, or `Style::...` builder chain forbidden inside `view!`.
///
/// # Arguments
///
/// - `&Expr` - Candidate `style:` property expression inside `view!`.
///
/// # Returns
///
/// - `bool` - `true` when the expression defines style rules inline instead of referencing a style function or binding.
pub(crate) fn is_forbidden_inline_style_expr(expr: &Expr) -> bool {
    match expr {
        Expr::Block(_) => true,
        Expr::Macro(macro_expr) => macro_expr
            .mac
            .path
            .segments
            .last()
            .is_some_and(|segment: &PathSegment| segment.ident == "style"),
        Expr::Paren(paren_expr) => is_forbidden_inline_style_expr(&paren_expr.expr),
        Expr::Group(group_expr) => is_forbidden_inline_style_expr(&group_expr.expr),
        Expr::Call(call_expr) => {
            if let Expr::Path(expr_path) = call_expr.func.as_ref() {
                let path_segments: Vec<String> = expr_path
                    .path
                    .segments
                    .iter()
                    .map(|segment: &PathSegment| segment.ident.to_string())
                    .collect();
                if path_segments.len() >= 2 && path_segments[path_segments.len() - 2] == "Style" {
                    return true;
                }
                if path_segments.len() == 1
                    && path_segments[0] == "Some"
                    && call_expr.args.len() == 1
                {
                    return is_forbidden_inline_style_expr(&call_expr.args[0]);
                }
            }
            false
        }
        Expr::MethodCall(method_call) => {
            if is_forbidden_inline_style_expr(&method_call.receiver) {
                return true;
            }
            let method_name: String = method_call.method.to_string();
            is_inline_style_builder_method(&method_name)
        }
        Expr::If(expr_if) => {
            let then_forbidden: bool =
                expr_if
                    .then_branch
                    .stmts
                    .iter()
                    .any(|statement: &Stmt| match statement {
                        Stmt::Expr(inner_expr, _) => is_forbidden_inline_style_expr(inner_expr),
                        _ => true,
                    });
            let else_forbidden: bool = expr_if.else_branch.as_ref().is_some_and(
                |(_, else_expr): &(Token![else], Box<Expr>)| match else_expr.as_ref() {
                    Expr::Block(else_block) => {
                        else_block
                            .block
                            .stmts
                            .iter()
                            .any(|statement: &Stmt| match statement {
                                Stmt::Expr(inner_expr, _) => {
                                    is_forbidden_inline_style_expr(inner_expr)
                                }
                                _ => true,
                            })
                    }
                    other_else => is_forbidden_inline_style_expr(other_else),
                },
            );
            then_forbidden || else_forbidden
        }
        _ => false,
    }
}

/// Returns whether a parsed tag `path` and optional `args` represents a primitive `view!` element.
///
/// # Arguments
///
/// - `&Path` - Parsed tag path.
/// - `bool` - Whether parenthesized call arguments were present.
///
/// # Returns
///
/// - `bool` - `true` when `path` is a built-in primitive element tag without call parens.
pub(crate) fn is_primitive_tag(path: &Path, has_args: bool) -> bool {
    if has_args {
        return false;
    }
    let Some(tag_ident) = path.get_ident() else {
        return false;
    };
    let tag_name: String = tag_ident.to_string();
    matches!(
        tag_name.as_str(),
        TAG_VIEW
            | TAG_ROW
            | TAG_COLUMN
            | TAG_GRID
            | TAG_SCROLL
            | TAG_PORTAL
            | TAG_FRAGMENT
            | TAG_TEXT
            | TAG_INPUT
            | TAG_IMAGE
            | TAG_CANVAS
            | TAG_SLOT
            | TAG_PAGE_SLOT
    )
}

/// Returns whether a parsed element should be treated as a component builder invocation.
///
/// # Arguments
///
/// - `&Path` - Parsed element path.
/// - `bool` - Whether parenthesized call arguments were present.
///
/// # Returns
///
/// - `bool` - `true` when `path` is not a built-in primitive tag.
pub(crate) fn is_component_element(path: &Path, has_args: bool) -> bool {
    !is_primitive_tag(path, has_args)
}

/// Detaches a next-line `..spread` child mistakenly parsed as an infix `Range` on a newline-separated property expression.
///
/// # Arguments
///
/// - `Expr` - Parsed property value expression.
///
/// # Returns
///
/// - `(Expr, Option<ViewNode>)` - Clean property value expression and optional detached `ViewNode::Spread`.
pub(crate) fn split_trailing_line_spread(expr: Expr) -> (Expr, Option<ViewNode>) {
    match expr {
        Expr::Range(range_expr) => {
            let should_split: bool = match (&range_expr.start, &range_expr.limits, &range_expr.end)
            {
                (Some(start_expr), RangeLimits::HalfOpen(dots_token), Some(_)) => {
                    start_expr.span().end().line < dots_token.span().start().line
                }
                _ => false,
            };
            if should_split {
                let ExprRange {
                    start: Some(start_expr),
                    limits: RangeLimits::HalfOpen(dots_token),
                    end: Some(end_expr),
                    ..
                } = range_expr
                else {
                    return (Expr::Range(range_expr), None);
                };
                return (
                    *start_expr,
                    Some(ViewNode::Spread(dots_token.span(), end_expr)),
                );
            }
            (Expr::Range(range_expr), None)
        }
        Expr::Closure(mut closure_expr) => {
            let (body_expr, trailing_spread): (Expr, Option<ViewNode>) =
                split_trailing_line_spread(*closure_expr.body);
            closure_expr.body = Box::new(body_expr);
            (Expr::Closure(closure_expr), trailing_spread)
        }
        other_expr => (other_expr, None),
    }
}

/// Peeks whether the next tokens inside a component block are a lowercase fluent method call (`flag()` or `method(args...)`).
///
/// # Arguments
///
/// - `ParseStream<'_>` - Current component body token stream.
///
/// # Returns
///
/// - `bool` - `true` when the next item is a lowercase `ident(args...)` not followed by `{`.
pub(crate) fn is_lowercase_flag_call(input: ParseStream<'_>) -> bool {
    parse_lowercase_flag_peek(&input.fork()).unwrap_or(false)
}

/// Helper parsing a forked stream to test for a lowercase fluent builder call (`flag()` or `method(args...)`).
///
/// # Arguments
///
/// - `ParseStream<'_>` - Forked token stream.
///
/// # Returns
///
/// - `Result<bool>` - `Ok(true)` when next tokens are `lowercase_ident(...)` not followed by `{`.
fn parse_lowercase_flag_peek(forked_stream: ParseStream<'_>) -> Result<bool> {
    let method_ident: Ident = forked_stream.parse()?;
    let method_name: String = method_ident.to_string();
    let starts_lowercase: bool = method_name
        .chars()
        .next()
        .is_some_and(|first_char: char| first_char.is_ascii_lowercase());
    if !starts_lowercase || !forked_stream.peek(Paren) {
        return Ok(false);
    }
    let _argument_buffer: ParseBuffer<'_>;
    parenthesized!(_argument_buffer in forked_stream);
    Ok(!forked_stream.peek(Brace))
}

/// Expands a parsed `ViewMacroInput` into minimal monomorphic scene runtime calls with zero per-node closures.
///
/// # Arguments
///
/// - `ViewMacroInput` - Parsed `view!` macro AST.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Generated Rust expression evaluating to `::euv::NodeId`.
pub(crate) fn expand_view(input: ViewMacroInput) -> proc_macro2::TokenStream {
    if input.roots.is_empty() {
        return quote! { ::euv::NodeInitPatch::mount_fragment() };
    }
    if input.roots.len() == 1 && is_single_node_expr(&input.roots[0]) {
        return expand_single_node(&input.roots[0]);
    }
    if input.roots.iter().all(is_single_node_expr) {
        let child_exprs: Vec<proc_macro2::TokenStream> =
            input.roots.iter().map(expand_single_node).collect();
        return quote! {
            ::euv::NodeInitPatch::finish_node_children(::euv::NodeInitPatch::mount_fragment(), &[#(#child_exprs),*])
        };
    }
    let root_ident: Ident = Ident::new(IDENT_ROOT, Span::call_site());
    let attach_stmts: proc_macro2::TokenStream = expand_children_into(&root_ident, &input.roots);
    quote! {{
        let #root_ident: ::euv::NodeId = ::euv::NodeInitPatch::mount_fragment();
        #attach_stmts
        #root_ident
    }}
}

/// Returns whether `node` always evaluates directly to a single `NodeId` expression.
///
/// # Arguments
///
/// - `&ViewNode` - Node AST to inspect.
///
/// # Returns
///
/// - `bool` - `true` for elements, static text, and braced expressions.
fn is_single_node_expr(node: &ViewNode) -> bool {
    matches!(
        node,
        ViewNode::Element(_) | ViewNode::StaticText(_) | ViewNode::Expr(_)
    )
}

/// Returns a helpful native migration error if `tag_ident` is a legacy Web/HTML element name or removed `col` alias.
///
/// # Arguments
///
/// - `&Ident` - Element tag identifier.
///
/// # Returns
///
/// - `Option<proc_macro2::TokenStream>` - Compile error tokens if `tag_ident` is rejected, else `None`.
fn legacy_or_removed_tag_error(tag_ident: &Ident) -> Option<proc_macro2::TokenStream> {
    let tag_name: String = tag_ident.to_string();
    if tag_name == TAG_COL_REMOVED {
        return Some(Error::new(tag_ident.span(), ERR_TAG_COL_REMOVED).to_compile_error());
    }
    let replacement: &str = if HTML_CONTAINER_TAGS.contains(&tag_name.as_str()) {
        HTML_REPLACE_CONTAINER
    } else if HTML_TEXT_TAGS.contains(&tag_name.as_str()) {
        HTML_REPLACE_TEXT
    } else if HTML_BUTTON_TAGS.contains(&tag_name.as_str()) {
        HTML_REPLACE_BUTTON
    } else if HTML_IMAGE_TAGS.contains(&tag_name.as_str()) {
        HTML_REPLACE_IMAGE
    } else {
        return None;
    };
    let message: String = format!(
        "HTML tag `{tag_name}` is not part of native euv `view!` — use {replacement} instead"
    );
    Some(Error::new(tag_ident.span(), message).to_compile_error())
}

/// Expands a single-node `ViewNode` into a minimal span-preserving `::euv::NodeId` expression.
///
/// # Arguments
///
/// - `&ViewNode` - Node AST to expand.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded node expression.
fn expand_single_node(node: &ViewNode) -> proc_macro2::TokenStream {
    match node {
        ViewNode::StaticText(literal_str) => {
            quote_spanned! {literal_str.span()=>
                ::euv::NodeInitPatch::mount_plain_text_str(#literal_str)
            }
        }
        ViewNode::Expr(expr) => match expr.as_ref() {
            Expr::Closure(_) => {
                quote_spanned! {expr.span()=>
                    ::euv::ReactiveBinding::mount_reactive_text(::euv::Style::default(), #expr)
                }
            }
            other_expr => {
                quote_spanned! {other_expr.span()=>
                    ::euv::Component::mount(#other_expr)
                }
            }
        },
        ViewNode::Element(element) => expand_element(element),
        ViewNode::Spread(spread_span, _) => {
            Error::new(*spread_span, ERR_SPREAD_IN_EXPR_CONTEXT).to_compile_error()
        }
        ViewNode::If(_) | ViewNode::For(_) | ViewNode::Match(_) => {
            let frag_ident: Ident = Ident::new(IDENT_FRAG, Span::call_site());
            let attach_stmts: proc_macro2::TokenStream = expand_node_into(&frag_ident, node);
            quote! {{
                let #frag_ident: ::euv::NodeId = ::euv::NodeInitPatch::mount_fragment();
                #attach_stmts
                #frag_ident
            }}
        }
    }
}

/// Returns whether `children` contains any dynamic loop or spread node that benefits from batched `Vec` attachment.
///
/// # Arguments
///
/// - `&[ViewNode]` - Sibling child nodes to inspect.
///
/// # Returns
///
/// - `bool` - `true` when any direct child is `ViewNode::For` or `ViewNode::Spread`.
fn has_batched_dynamic_child(children: &[ViewNode]) -> bool {
    children
        .iter()
        .any(|child: &ViewNode| matches!(child, ViewNode::For(_) | ViewNode::Spread(_, _)))
}

/// Expands a slice of sibling `ViewNode` items into compact monomorphic `append_view_children` / `append_view_child` calls.
///
/// # Arguments
///
/// - `&Ident` - Parent `NodeId` variable identifier.
/// - `&[ViewNode]` - Ordered sibling children.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Statements appending all siblings to `parent`.
fn expand_children_into(parent: &Ident, children: &[ViewNode]) -> proc_macro2::TokenStream {
    if children.is_empty() {
        return quote! {};
    }
    if children.len() == 1
        && let ViewNode::Spread(spread_span, spread_expr) = &children[0]
    {
        return quote_spanned! {*spread_span=>
            ::euv::NodeInitPatch::mount_spread_into(#parent, #spread_expr);
        };
    }
    if has_batched_dynamic_child(children) {
        let batch_ident: Ident = Ident::new(IDENT_BATCH, Span::call_site());
        let static_count: usize = children
            .iter()
            .filter(|child: &&ViewNode| is_single_node_expr(child))
            .count();
        let vec_init: proc_macro2::TokenStream = if static_count > 0 {
            quote! { ::std::vec::Vec::with_capacity(#static_count) }
        } else {
            quote! { ::std::vec::Vec::new() }
        };
        let push_stmts: proc_macro2::TokenStream = expand_children_into_vec(&batch_ident, children);
        return quote! {{
            let mut #batch_ident: ::std::vec::Vec<::euv::NodeId> = #vec_init;
            #push_stmts
            ::euv::NodeInitPatch::append_view_children(#parent, &#batch_ident);
        }};
    }
    let mut output_stmts: Vec<proc_macro2::TokenStream> = Vec::new();
    let mut pending_batch: Vec<proc_macro2::TokenStream> = Vec::new();
    for child in children.iter() {
        if is_single_node_expr(child) {
            pending_batch.push(expand_single_node(child));
        } else {
            flush_child_batch(parent, &mut pending_batch, &mut output_stmts);
            output_stmts.push(expand_node_into(parent, child));
        }
    }
    flush_child_batch(parent, &mut pending_batch, &mut output_stmts);
    quote! { #(#output_stmts)* }
}

/// Expands sibling `ViewNode` items into statements pushing mounted `NodeId` values into `batch_ident`.
///
/// # Arguments
///
/// - `&Ident` - Mutable `Vec<NodeId>` accumulator identifier.
/// - `&[ViewNode]` - Ordered sibling children.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Statements appending all mounted child IDs to `batch_ident`.
fn expand_children_into_vec(
    batch_ident: &Ident,
    children: &[ViewNode],
) -> proc_macro2::TokenStream {
    let push_stmts: Vec<proc_macro2::TokenStream> = children
        .iter()
        .map(|child: &ViewNode| match child {
            ViewNode::Spread(spread_span, spread_expr) => quote_spanned! {*spread_span=>
                ::euv::NodeInitPatch::extend_spread_into(&mut #batch_ident, #spread_expr);
            },
            ViewNode::If(if_node) => expand_if_into_vec(batch_ident, if_node),
            ViewNode::For(for_node) => {
                let loop_pattern: &Pat = &for_node.pat;
                let iter_expr: &Expr = &for_node.iter;
                let loop_body: proc_macro2::TokenStream =
                    expand_children_into_vec(batch_ident, &for_node.body);
                quote_spanned! {for_node.span=>
                    {
                        let __euv_iter = ::core::iter::IntoIterator::into_iter(#iter_expr);
                        #batch_ident.reserve(::core::iter::Iterator::size_hint(&__euv_iter).0);
                        for #loop_pattern in __euv_iter {
                            #loop_body
                        }
                    }
                }
            }
            ViewNode::Match(match_node) => {
                let scrutinee_expr: &Expr = &match_node.expr;
                let match_arms: Vec<proc_macro2::TokenStream> = match_node
                    .arms
                    .iter()
                    .map(|arm: &ViewMatchArm| {
                        let arm_pattern: &Pat = &arm.pat;
                        let arm_guard: proc_macro2::TokenStream = match &arm.guard {
                            Some(guard_expr) => quote! { if #guard_expr },
                            None => quote! {},
                        };
                        let arm_body: proc_macro2::TokenStream =
                            expand_children_into_vec(batch_ident, &arm.body);
                        quote! { #arm_pattern #arm_guard => { #arm_body } }
                    })
                    .collect();
                quote_spanned! {match_node.span=>
                    match #scrutinee_expr {
                        #(#match_arms)*
                    }
                }
            }
            other_node => {
                let single_expr: proc_macro2::TokenStream = expand_single_node(other_node);
                quote! {
                    #batch_ident.push(#single_expr);
                }
            }
        })
        .collect();
    quote! { #(#push_stmts)* }
}

/// Expands a `ViewIf` node recursively into statements pushing mounted child IDs into `batch_ident`.
///
/// # Arguments
///
/// - `&Ident` - Mutable `Vec<NodeId>` accumulator identifier.
/// - `&ViewIf` - Conditional AST node.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Conditional statements pushing mounted child IDs into `batch_ident`.
fn expand_if_into_vec(batch_ident: &Ident, if_node: &ViewIf) -> proc_macro2::TokenStream {
    let cond_tokens: proc_macro2::TokenStream = match &if_node.cond {
        ViewIfCond::Expr(cond_expr) => quote! { #cond_expr },
        ViewIfCond::Let(let_pat, let_expr) => quote! { let #let_pat = #let_expr },
    };
    let then_body: proc_macro2::TokenStream =
        expand_children_into_vec(batch_ident, &if_node.then_nodes);
    let else_tokens: proc_macro2::TokenStream = match &if_node.else_branch {
        Some(ViewElseBranch::ElseIf(nested_if)) => {
            let nested_tokens: proc_macro2::TokenStream =
                expand_if_into_vec(batch_ident, nested_if);
            quote! { else #nested_tokens }
        }
        Some(ViewElseBranch::ElseBlock(else_nodes)) => {
            let else_body: proc_macro2::TokenStream =
                expand_children_into_vec(batch_ident, else_nodes);
            quote! { else { #else_body } }
        }
        None => quote! {},
    };
    quote_spanned! {if_node.span=>
        if #cond_tokens {
            #then_body
        } #else_tokens
    }
}

/// Flushes accumulated contiguous single-node children into one monomorphic `append_view_child` or `append_view_children` call.
///
/// # Arguments
///
/// - `&Ident` - Parent `NodeId` identifier.
/// - `&mut Vec<proc_macro2::TokenStream>` - Accumulated child expressions to drain.
/// - `&mut Vec<proc_macro2::TokenStream>` - Output statement sink.
fn flush_child_batch(
    parent: &Ident,
    pending_batch: &mut Vec<proc_macro2::TokenStream>,
    output_stmts: &mut Vec<proc_macro2::TokenStream>,
) {
    if pending_batch.is_empty() {
        return;
    }
    if pending_batch.len() == 1 {
        let single_child: proc_macro2::TokenStream = pending_batch.remove(0);
        output_stmts.push(quote! {
            ::euv::NodeInitPatch::append_view_child(#parent, #single_child);
        });
    } else {
        let batch_items: Vec<proc_macro2::TokenStream> = take(pending_batch);
        output_stmts.push(quote! {
            ::euv::NodeInitPatch::append_view_children(#parent, &[#(#batch_items),*]);
        });
    }
}

/// Expands a single `ViewNode` (including control flow and spread) into statements appending into `parent`.
///
/// # Arguments
///
/// - `&Ident` - Parent `NodeId` identifier.
/// - `&ViewNode` - Child node AST.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Statements mounting and attaching `node` into `parent`.
fn expand_node_into(parent: &Ident, node: &ViewNode) -> proc_macro2::TokenStream {
    match node {
        ViewNode::Spread(spread_span, spread_expr) => quote_spanned! {*spread_span=>
            ::euv::NodeInitPatch::mount_spread_into(#parent, #spread_expr);
        },
        ViewNode::If(if_node) => expand_if_into(parent, if_node),
        ViewNode::For(for_node) => {
            let batch_ident: Ident = Ident::new(IDENT_BATCH, Span::call_site());
            let loop_pattern: &Pat = &for_node.pat;
            let iter_expr: &Expr = &for_node.iter;
            let loop_body: proc_macro2::TokenStream =
                expand_children_into_vec(&batch_ident, &for_node.body);
            quote_spanned! {for_node.span=>
                {
                    let __euv_iter = ::core::iter::IntoIterator::into_iter(#iter_expr);
                    let mut #batch_ident: ::std::vec::Vec<::euv::NodeId> =
                        ::std::vec::Vec::with_capacity(
                            ::core::iter::Iterator::size_hint(&__euv_iter).0,
                        );
                    for #loop_pattern in __euv_iter {
                        #loop_body
                    }
                    ::euv::NodeInitPatch::append_view_children(#parent, &#batch_ident);
                }
            }
        }
        ViewNode::Match(match_node) => {
            let scrutinee_expr: &Expr = &match_node.expr;
            let match_arms: Vec<proc_macro2::TokenStream> = match_node
                .arms
                .iter()
                .map(|arm: &ViewMatchArm| {
                    let arm_pattern: &Pat = &arm.pat;
                    let arm_guard: proc_macro2::TokenStream = match &arm.guard {
                        Some(guard_expr) => quote! { if #guard_expr },
                        None => quote! {},
                    };
                    let arm_body: proc_macro2::TokenStream =
                        expand_children_into(parent, &arm.body);
                    quote! { #arm_pattern #arm_guard => { #arm_body } }
                })
                .collect();
            quote_spanned! {match_node.span=>
                match #scrutinee_expr {
                    #(#match_arms)*
                }
            }
        }
        other_node => {
            let single_expr: proc_macro2::TokenStream = expand_single_node(other_node);
            quote! {
                ::euv::NodeInitPatch::append_view_child(#parent, #single_expr);
            }
        }
    }
}

/// Expands a `ViewIf` node recursively into `if` / `if let` / `else if` / `else` statements targeting `parent`.
///
/// # Arguments
///
/// - `&Ident` - Parent `NodeId` identifier.
/// - `&ViewIf` - Conditional AST node.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Conditional mounting statements.
fn expand_if_into(parent: &Ident, if_node: &ViewIf) -> proc_macro2::TokenStream {
    let cond_tokens: proc_macro2::TokenStream = match &if_node.cond {
        ViewIfCond::Expr(cond_expr) => quote! { #cond_expr },
        ViewIfCond::Let(let_pat, let_expr) => quote! { let #let_pat = #let_expr },
    };
    let then_body: proc_macro2::TokenStream = expand_children_into(parent, &if_node.then_nodes);
    let else_tokens: proc_macro2::TokenStream = match &if_node.else_branch {
        Some(ViewElseBranch::ElseIf(nested_if)) => {
            let nested_tokens: proc_macro2::TokenStream = expand_if_into(parent, nested_if);
            quote! { else #nested_tokens }
        }
        Some(ViewElseBranch::ElseBlock(else_nodes)) => {
            let else_body: proc_macro2::TokenStream = expand_children_into(parent, else_nodes);
            quote! { else { #else_body } }
        }
        None => quote! {},
    };
    quote_spanned! {if_node.span=>
        if #cond_tokens {
            #then_body
        } #else_tokens
    }
}

/// Expands a `ViewElement` either as a built-in primitive element or as a typed component builder invocation.
///
/// # Arguments
///
/// - `&ViewElement` - Element AST to expand.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded expression returning `::euv::NodeId`.
fn expand_element(element: &ViewElement) -> proc_macro2::TokenStream {
    if element.args.is_none()
        && let Some(tag_ident) = element.path.get_ident()
        && let Some(tag_err) = legacy_or_removed_tag_error(tag_ident)
    {
        return tag_err;
    }
    if is_component_element(&element.path, element.args.is_some()) {
        return expand_component_element(element);
    }
    expand_primitive_element(element)
}

/// Expands a typed component invocation `Comp { flag() prop: val children... }` with zero block/local overhead when children are static.
///
/// # Arguments
///
/// - `&ViewElement` - Component AST node.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded component mount expression returning `::euv::NodeId`.
fn expand_component_element(element: &ViewElement) -> proc_macro2::TokenStream {
    let comp_path: &Path = &element.path;
    let last_segment_name: String = comp_path
        .segments
        .last()
        .map(|segment: &PathSegment| segment.ident.to_string())
        .unwrap_or_default();
    let is_type_ctor: bool = last_segment_name
        .chars()
        .next()
        .is_some_and(|first_char: char| first_char.is_ascii_uppercase());
    let call_args: &[Expr] = element.args.as_deref().unwrap_or(&[]);
    let init_expr: proc_macro2::TokenStream = if is_type_ctor {
        quote! { <#comp_path as ::euv::ComponentProps>::init_props() }
    } else {
        quote! { #comp_path(#(#call_args),*) }
    };
    let mut seen_props: HashSet<String> = HashSet::new();
    let mut node_ref_expr: Option<&Expr> = None;
    let mut chain_calls: Vec<proc_macro2::TokenStream> =
        Vec::with_capacity(element.flags.len() + element.props.len() + element.children.len());
    for flag in element.flags.iter() {
        let flag_name: &Ident = &flag.name;
        let flag_args: &[Expr] = &flag.args;
        chain_calls.push(quote! { .#flag_name(#(#flag_args),*) });
    }
    for prop in element.props.iter() {
        let prop_name_str: String = prop.name.to_string();
        if prop_name_str == PROP_NODE_REF {
            if node_ref_expr.is_some() {
                let message: String = format!("{ERR_DUPLICATE_PROP_PREFIX} `{prop_name_str}`");
                return Error::new(prop.name.span(), message).to_compile_error();
            }
            node_ref_expr = Some(prop.value.as_ref());
            continue;
        }
        let repeatable_methods: [&str; 5] = [
            METHOD_CHILD,
            METHOD_SECTION,
            METHOD_FIELD,
            METHOD_ACTION,
            METHOD_CARD,
        ];
        let is_repeatable: bool = repeatable_methods.contains(&prop_name_str.as_str());
        if !is_repeatable && !seen_props.insert(prop_name_str.clone()) {
            let message: String = format!("{ERR_DUPLICATE_PROP_PREFIX} `{prop_name_str}`");
            return Error::new(prop.name.span(), message).to_compile_error();
        }
        let prop_name: &Ident = &prop.name;
        let prop_val: &Expr = prop.value.as_ref();
        chain_calls.push(quote! { .#prop_name(#prop_val) });
    }
    let child_method_name: &str = match last_segment_name.as_str() {
        COMP_EUV_PAGE => METHOD_SECTION,
        COMP_EUV_FORM => METHOD_FIELD,
        COMP_EUV_NAVBAR => METHOD_ACTION,
        COMP_EUV_STAT_GRID => METHOD_CARD,
        _ => METHOD_CHILD,
    };
    let child_method: Ident = Ident::new(child_method_name, Span::call_site());
    let all_children_static: bool = element.children.iter().all(is_single_node_expr);
    if all_children_static {
        for child in element.children.iter() {
            let child_expr: proc_macro2::TokenStream = expand_single_node(child);
            chain_calls.push(quote! { .#child_method(#child_expr) });
        }
        let built_comp: proc_macro2::TokenStream = quote! { #init_expr #(#chain_calls)* };
        return match node_ref_expr {
            Some(ref_target) => quote! {{
                let __euv_mounted: ::euv::NodeId = ::euv::Component::mount(#built_comp);
                ::euv::NodeRefTarget::bind_node_ref(&mut (#ref_target), __euv_mounted);
                __euv_mounted
            }},
            None => quote! { ::euv::Component::mount(#built_comp) },
        };
    }
    let comp_ident: Ident = Ident::new(IDENT_COMP, Span::call_site());
    let child_stmts: proc_macro2::TokenStream =
        expand_component_children_into(&comp_ident, &child_method, &element.children);
    match node_ref_expr {
        Some(ref_target) => quote! {{
            let mut #comp_ident = #init_expr #(#chain_calls)*;
            #child_stmts
            let __euv_mounted: ::euv::NodeId = ::euv::Component::mount(#comp_ident);
            ::euv::NodeRefTarget::bind_node_ref(&mut (#ref_target), __euv_mounted);
            __euv_mounted
        }},
        None => quote! {{
            let mut #comp_ident = #init_expr #(#chain_calls)*;
            #child_stmts
            ::euv::Component::mount(#comp_ident)
        }},
    }
}

/// Expands mixed static/control-flow/spread children into `.child(...)` / `.section(...)` mutations on `comp_ident`.
///
/// # Arguments
///
/// - `&Ident` - Mutable component builder local identifier.
/// - `&Ident` - Builder child method (`child`, `section`, `field`, or `action`).
/// - `&[ViewNode]` - Child AST nodes.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Statements chaining each produced child onto `comp_ident`.
fn expand_component_children_into(
    comp_ident: &Ident,
    method_ident: &Ident,
    children: &[ViewNode],
) -> proc_macro2::TokenStream {
    let attach_stmts: Vec<proc_macro2::TokenStream> = children
        .iter()
        .map(|child: &ViewNode| match child {
            ViewNode::Spread(spread_span, spread_expr) => quote_spanned! {*spread_span=>
                for __euv_spread_item in #spread_expr {
                    #comp_ident = #comp_ident.#method_ident(::euv::Component::mount(__euv_spread_item));
                }
            },
            ViewNode::If(if_node) => expand_component_if_into(comp_ident, method_ident, if_node),
            ViewNode::For(for_node) => {
                let loop_pattern: &Pat = &for_node.pat;
                let iter_expr: &Expr = &for_node.iter;
                let loop_body: proc_macro2::TokenStream =
                    expand_component_children_into(comp_ident, method_ident, &for_node.body);
                quote_spanned! {for_node.span=>
                    for #loop_pattern in #iter_expr {
                        #loop_body
                    }
                }
            }
            ViewNode::Match(match_node) => {
                let scrutinee_expr: &Expr = &match_node.expr;
                let match_arms: Vec<proc_macro2::TokenStream> = match_node
                    .arms
                    .iter()
                    .map(|arm: &ViewMatchArm| {
                        let arm_pattern: &Pat = &arm.pat;
                        let arm_guard: proc_macro2::TokenStream = match &arm.guard {
                            Some(guard_expr) => quote! { if #guard_expr },
                            None => quote! {},
                        };
                        let arm_body: proc_macro2::TokenStream =
                            expand_component_children_into(comp_ident, method_ident, &arm.body);
                        quote! { #arm_pattern #arm_guard => { #arm_body } }
                    })
                    .collect();
                quote_spanned! {match_node.span=>
                    match #scrutinee_expr {
                        #(#match_arms)*
                    }
                }
            }
            other_node => {
                let child_expr: proc_macro2::TokenStream = expand_single_node(other_node);
                quote! {
                    #comp_ident = #comp_ident.#method_ident(#child_expr);
                }
            }
        })
        .collect();
    quote! { #(#attach_stmts)* }
}

/// Expands a `ViewIf` node targeting a component builder method (`child`/`section`/`field`/`action`).
///
/// # Arguments
///
/// - `&Ident` - Mutable component builder identifier.
/// - `&Ident` - Builder child method identifier.
/// - `&ViewIf` - Conditional AST node.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Conditional builder update statements.
fn expand_component_if_into(
    comp_ident: &Ident,
    method_ident: &Ident,
    if_node: &ViewIf,
) -> proc_macro2::TokenStream {
    let cond_tokens: proc_macro2::TokenStream = match &if_node.cond {
        ViewIfCond::Expr(cond_expr) => quote! { #cond_expr },
        ViewIfCond::Let(let_pat, let_expr) => quote! { let #let_pat = #let_expr },
    };
    let then_body: proc_macro2::TokenStream =
        expand_component_children_into(comp_ident, method_ident, &if_node.then_nodes);
    let else_tokens: proc_macro2::TokenStream = match &if_node.else_branch {
        Some(ViewElseBranch::ElseIf(nested_if)) => {
            let nested_tokens: proc_macro2::TokenStream =
                expand_component_if_into(comp_ident, method_ident, nested_if);
            quote! { else #nested_tokens }
        }
        Some(ViewElseBranch::ElseBlock(else_nodes)) => {
            let else_body: proc_macro2::TokenStream =
                expand_component_children_into(comp_ident, method_ident, else_nodes);
            quote! { else { #else_body } }
        }
        None => quote! {},
    };
    quote_spanned! {if_node.span=>
        if #cond_tokens {
            #then_body
        } #else_tokens
    }
}

/// Expands a built-in primitive `ViewElement` into minimal flat monomorphic runtime calls with zero nested closures and zero local blocks when static.
///
/// # Arguments
///
/// - `&ViewElement` - Primitive element AST.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded expression returning `::euv::NodeId`.
fn expand_primitive_element(element: &ViewElement) -> proc_macro2::TokenStream {
    let Some(tag_ident) = element.path.get_ident() else {
        return quote! { ::euv::NodeInitPatch::mount_fragment() };
    };
    let tag_name: String = tag_ident.to_string();
    let tag_span: Span = tag_ident.span();
    let leaf_tags: [&str; 3] = [TAG_INPUT, TAG_IMAGE, TAG_CANVAS];
    let container_tags: [&str; 7] = [
        TAG_VIEW,
        TAG_ROW,
        TAG_COLUMN,
        TAG_GRID,
        TAG_SCROLL,
        TAG_PORTAL,
        TAG_FRAGMENT,
    ];
    if leaf_tags.contains(&tag_name.as_str()) && !element.children.is_empty() {
        return Error::new(tag_span, ERR_LEAF_CHILDREN_FORBIDDEN).to_compile_error();
    }
    let mut seen_props: HashSet<String> = HashSet::new();
    let mut style_val: Option<&Expr> = None;
    let mut bind_style: Option<&Expr> = None;
    let mut bind_children: Option<&Expr> = None;
    let mut node_ref: Option<&Expr> = None;
    let mut focusable: Option<&Expr> = None;
    let mut on_click: Option<&Expr> = None;
    let mut on_change: Option<&Expr> = None;
    let mut on_scroll: Option<&Expr> = None;
    let mut on_pointer_down: Option<&Expr> = None;
    let mut on_pointer_move: Option<&Expr> = None;
    let mut on_pointer_up: Option<&Expr> = None;
    let mut on_pointer_enter: Option<&Expr> = None;
    let mut on_pointer_leave: Option<&Expr> = None;
    let mut on_hover: Option<&Expr> = None;
    let mut on_key: Option<&Expr> = None;
    let mut on_focus: Option<&Expr> = None;
    let mut on_blur: Option<&Expr> = None;
    let mut a11y_full: Option<&Expr> = None;
    let mut a11y_role: Option<&Expr> = None;
    let mut a11y_label: Option<&Expr> = None;
    let mut a11y_hint: Option<&Expr> = None;
    let mut a11y_value: Option<&Expr> = None;
    let mut a11y_disabled: Option<&Expr> = None;
    let mut a11y_checked: Option<&Expr> = None;
    let mut a11y_live_region: Option<&Expr> = None;
    let mut a11y_hidden: Option<&Expr> = None;
    let mut a11y_heading_level: Option<&Expr> = None;
    let mut a11y_expanded: Option<&Expr> = None;
    let mut a11y_selected: Option<&Expr> = None;
    let mut a11y_modal: Option<&Expr> = None;
    let mut input_value: Option<&Expr> = None;
    let mut input_placeholder: Option<&Expr> = None;
    let mut input_password: Option<&Expr> = None;
    let mut input_multiline: Option<&Expr> = None;
    let mut input_disabled: Option<&Expr> = None;
    let mut input_caret: Option<&Expr> = None;
    let mut image_source: Option<&Expr> = None;
    let mut canvas_painter: Option<&Expr> = None;
    let mut canvas_caching: Option<&Expr> = None;
    let mut slot_id: Option<&Expr> = None;
    let mut slot_route: Option<&Expr> = None;
    let mut slot_hub: Option<&Expr> = None;
    let mut slot_fallback: Option<&Expr> = None;
    for prop in element.props.iter() {
        let prop_name: String = prop.name.to_string();
        let prop_span: Span = prop.name.span();
        if !seen_props.insert(prop_name.clone()) {
            let message: String = format!(
                "{ERR_DUPLICATE_PROP_PREFIX} `{prop_name}` in `view!` element `{tag_name}`"
            );
            return Error::new(prop_span, message).to_compile_error();
        }
        let legacy_style_hint: Option<&str> = LEGACY_STYLE_KEY_HINTS
            .iter()
            .find_map(|(legacy_key, typed_hint): &(&str, &str)| {
                if *legacy_key == prop_name.as_str() {
                    Some(*typed_hint)
                } else {
                    None
                }
            })
            .or_else(|| {
                LOOSE_STYLE_ALIAS_PROPS
                    .iter()
                    .find_map(|(alias_key, typed_hint): &(&str, &str)| {
                        if *alias_key == prop_name.as_str() {
                            Some(*typed_hint)
                        } else {
                            None
                        }
                    })
            });
        if let Some(typed_hint) = legacy_style_hint {
            let message: String = format!(
                "{ERR_LOOSE_STYLE_PROP_PREFIX} `{prop_name}` is not allowed directly on `view!` element `{tag_name}` — define `{typed_hint}` inside a keyless `style!` function and reference it via `style: my_style`"
            );
            return Error::new(prop_span, message).to_compile_error();
        }
        if tag_name == TAG_FRAGMENT && prop_name != PROP_NODE_REF && prop_name != PROP_BIND_CHILDREN
        {
            return Error::new(prop_span, ERR_FRAGMENT_PROP_FORBIDDEN).to_compile_error();
        }
        let prop_val: &Expr = prop.value.as_ref();
        match prop_name.as_str() {
            PROP_STYLE => style_val = Some(prop_val),
            PROP_BIND_STYLE => bind_style = Some(prop_val),
            PROP_BIND_CHILDREN => {
                if !container_tags.contains(&tag_name.as_str()) {
                    return Error::new(prop_span, ERR_BIND_CHILDREN_CONTAINER_ONLY)
                        .to_compile_error();
                }
                bind_children = Some(prop_val);
            }
            PROP_NODE_REF => node_ref = Some(prop_val),
            PROP_FOCUSABLE => focusable = Some(prop_val),
            PROP_ON_CLICK => on_click = Some(prop_val),
            PROP_ON_CHANGE => on_change = Some(prop_val),
            PROP_ON_SCROLL => on_scroll = Some(prop_val),
            PROP_ON_POINTER_DOWN => on_pointer_down = Some(prop_val),
            PROP_ON_POINTER_MOVE => on_pointer_move = Some(prop_val),
            PROP_ON_POINTER_UP => on_pointer_up = Some(prop_val),
            PROP_ON_POINTER_ENTER => on_pointer_enter = Some(prop_val),
            PROP_ON_POINTER_LEAVE => on_pointer_leave = Some(prop_val),
            PROP_ON_HOVER => on_hover = Some(prop_val),
            PROP_ON_KEY => on_key = Some(prop_val),
            PROP_ON_FOCUS => on_focus = Some(prop_val),
            PROP_ON_BLUR => on_blur = Some(prop_val),
            PROP_VALUE => {
                if tag_name != TAG_INPUT {
                    return Error::new(prop_span, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_value = Some(prop_val);
            }
            PROP_PLACEHOLDER => {
                if tag_name != TAG_INPUT {
                    return Error::new(prop_span, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_placeholder = Some(prop_val);
            }
            PROP_PASSWORD => {
                if tag_name != TAG_INPUT {
                    return Error::new(prop_span, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_password = Some(prop_val);
            }
            PROP_MULTILINE => {
                if tag_name != TAG_INPUT {
                    return Error::new(prop_span, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_multiline = Some(prop_val);
            }
            PROP_DISABLED => {
                if tag_name != TAG_INPUT {
                    return Error::new(prop_span, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_disabled = Some(prop_val);
            }
            PROP_CARET => {
                if tag_name != TAG_INPUT {
                    return Error::new(prop_span, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_caret = Some(prop_val);
            }
            PROP_SOURCE => {
                if tag_name != TAG_IMAGE {
                    return Error::new(prop_span, ERR_SOURCE_ONLY_ON_IMAGE).to_compile_error();
                }
                image_source = Some(prop_val);
            }
            PROP_PAINTER => {
                if tag_name != TAG_CANVAS {
                    return Error::new(prop_span, ERR_PAINTER_ONLY_ON_CANVAS).to_compile_error();
                }
                canvas_painter = Some(prop_val);
            }
            PROP_CACHING => {
                if tag_name != TAG_CANVAS {
                    return Error::new(prop_span, ERR_CACHING_ONLY_ON_CANVAS).to_compile_error();
                }
                canvas_caching = Some(prop_val);
            }
            PROP_A11Y => a11y_full = Some(prop_val),
            PROP_ROLE => a11y_role = Some(prop_val),
            PROP_A11Y_LABEL => a11y_label = Some(prop_val),
            PROP_A11Y_HINT => a11y_hint = Some(prop_val),
            PROP_A11Y_VALUE => a11y_value = Some(prop_val),
            PROP_A11Y_DISABLED => a11y_disabled = Some(prop_val),
            PROP_A11Y_CHECKED => a11y_checked = Some(prop_val),
            PROP_A11Y_LIVE_REGION => a11y_live_region = Some(prop_val),
            PROP_A11Y_HIDDEN => a11y_hidden = Some(prop_val),
            PROP_A11Y_HEADING_LEVEL => a11y_heading_level = Some(prop_val),
            PROP_A11Y_EXPANDED => a11y_expanded = Some(prop_val),
            PROP_A11Y_SELECTED => a11y_selected = Some(prop_val),
            PROP_A11Y_MODAL => a11y_modal = Some(prop_val),
            PROP_ID => {
                if tag_name != TAG_SLOT {
                    return Error::new(prop_span, ERR_ID_ONLY_ON_SLOT).to_compile_error();
                }
                slot_id = Some(prop_val);
            }
            PROP_ROUTE => {
                if tag_name != TAG_PAGE_SLOT {
                    return Error::new(prop_span, ERR_ROUTE_ONLY_ON_PAGE_SLOT).to_compile_error();
                }
                slot_route = Some(prop_val);
            }
            PROP_HUB => {
                if tag_name != TAG_SLOT && tag_name != TAG_PAGE_SLOT {
                    return Error::new(prop_span, ERR_HUB_ONLY_ON_DYNAMIC_SLOT).to_compile_error();
                }
                slot_hub = Some(prop_val);
            }
            PROP_FALLBACK => {
                if tag_name != TAG_SLOT && tag_name != TAG_PAGE_SLOT {
                    return Error::new(prop_span, ERR_HUB_ONLY_ON_DYNAMIC_SLOT).to_compile_error();
                }
                slot_fallback = Some(prop_val);
            }
            _ => {
                let scope_label: String = format!("view! element `{tag_name}`");
                return unknown_prop_error(&prop.name, &scope_label, KNOWN_VIEW_PROPS)
                    .to_compile_error();
            }
        }
    }
    if bind_children.is_some() && !element.children.is_empty() {
        return Error::new(tag_span, ERR_BIND_CHILDREN_CONFLICT).to_compile_error();
    }
    if (tag_name == TAG_SLOT || tag_name == TAG_PAGE_SLOT)
        && slot_fallback.is_some()
        && !element.children.is_empty()
    {
        return Error::new(tag_span, ERR_SLOT_FALLBACK_CONFLICT).to_compile_error();
    }
    let has_individual_a11y: bool = a11y_role.is_some()
        || a11y_label.is_some()
        || a11y_hint.is_some()
        || a11y_value.is_some()
        || a11y_disabled.is_some()
        || a11y_checked.is_some()
        || a11y_live_region.is_some()
        || a11y_hidden.is_some()
        || a11y_heading_level.is_some()
        || a11y_expanded.is_some()
        || a11y_selected.is_some()
        || a11y_modal.is_some();
    if a11y_full.is_some() && has_individual_a11y {
        return Error::new(tag_span, ERR_A11Y_CONFLICT).to_compile_error();
    }
    let style_tokens: proc_macro2::TokenStream = match style_val {
        Some(expr) => quote_spanned! {expr.span()=> #expr },
        None => quote! { ::euv::Style::default() },
    };
    let mut node_expr: proc_macro2::TokenStream = match tag_name.as_str() {
        TAG_VIEW => match style_val {
            Some(expr) => quote_spanned! {expr.span()=> ::euv::NodeInitPatch::mount_view(#expr) },
            None => quote! { ::euv::NodeInitPatch::mount_view_default() },
        },
        TAG_ROW => match style_val {
            Some(expr) => quote_spanned! {expr.span()=> ::euv::NodeInitPatch::mount_row(#expr) },
            None => quote! { ::euv::NodeInitPatch::mount_row_default() },
        },
        TAG_COLUMN => match style_val {
            Some(expr) => quote_spanned! {expr.span()=> ::euv::NodeInitPatch::mount_column(#expr) },
            None => quote! { ::euv::NodeInitPatch::mount_column_default() },
        },
        TAG_GRID => match style_val {
            Some(expr) => quote_spanned! {expr.span()=> ::euv::NodeInitPatch::mount_grid(#expr) },
            None => quote! { ::euv::NodeInitPatch::mount_grid_default() },
        },
        TAG_SCROLL => match style_val {
            Some(expr) => quote_spanned! {expr.span()=> ::euv::NodeInitPatch::mount_scroll(#expr) },
            None => quote! { ::euv::NodeInitPatch::mount_scroll_default() },
        },
        TAG_PORTAL => match style_val {
            Some(expr) => quote_spanned! {expr.span()=> ::euv::NodeInitPatch::mount_portal(#expr) },
            None => quote! { ::euv::NodeInitPatch::mount_portal_default() },
        },
        TAG_FRAGMENT => quote! { ::euv::NodeInitPatch::mount_fragment() },
        TAG_TEXT => {
            if element.children.len() > 1 {
                return Error::new(tag_span, ERR_TEXT_CHILD_INVALID).to_compile_error();
            }
            if let Some(first_child) = element.children.first() {
                match first_child {
                    ViewNode::StaticText(literal_str) => match style_val {
                        Some(style_expr) => quote_spanned! {literal_str.span()=>
                            ::euv::NodeInitPatch::mount_text_str(#literal_str, #style_expr)
                        },
                        None => quote_spanned! {literal_str.span()=>
                            ::euv::NodeInitPatch::mount_plain_text_str(#literal_str)
                        },
                    },
                    ViewNode::Expr(expr) => match expr.as_ref() {
                        Expr::Closure(closure_expr) => quote_spanned! {closure_expr.span()=>
                            ::euv::ReactiveBinding::mount_reactive_text(#style_tokens, #closure_expr)
                        },
                        other_expr => quote_spanned! {other_expr.span()=>
                            ::euv::ReactiveTextContent::mount_text_current(#other_expr, #style_tokens)
                        },
                    },
                    _ => return Error::new(tag_span, ERR_TEXT_CHILD_INVALID).to_compile_error(),
                }
            } else {
                match style_val {
                    Some(style_expr) => {
                        quote! { ::euv::NodeInitPatch::mount_text_str("", #style_expr) }
                    }
                    None => quote! { ::euv::NodeInitPatch::mount_plain_text_str("") },
                }
            }
        }
        TAG_INPUT => {
            let val_expr: proc_macro2::TokenStream = match input_value {
                Some(val_prop) => quote! { ::euv::Context::into_text(#val_prop) },
                None => quote! { ::std::string::String::new() },
            };
            let placeholder_expr: proc_macro2::TokenStream = match input_placeholder {
                Some(placeholder_prop) => quote! { ::euv::Context::into_text(#placeholder_prop) },
                None => quote! { ::std::string::String::new() },
            };
            let caret_expr: proc_macro2::TokenStream = match input_caret {
                Some(caret_prop) => quote! { #caret_prop },
                None => quote! { 0usize },
            };
            let password_expr: proc_macro2::TokenStream = match input_password {
                Some(password_prop) => quote! { #password_prop },
                None => quote! { false },
            };
            let multiline_expr: proc_macro2::TokenStream = match input_multiline {
                Some(multiline_prop) => quote! { #multiline_prop },
                None => quote! { false },
            };
            let disabled_expr: proc_macro2::TokenStream = match input_disabled {
                Some(disabled_prop) => quote! { #disabled_prop },
                None => quote! { false },
            };
            quote! {
                ::euv::NodeInitPatch::mount_input_node(
                    ::euv::InputNodeState::new(
                        #val_expr,
                        #placeholder_expr,
                        #caret_expr,
                        #password_expr,
                        #multiline_expr,
                        #disabled_expr,
                    ),
                    #style_tokens,
                )
            }
        }
        TAG_IMAGE => {
            let Some(source_expr) = image_source else {
                return Error::new(tag_span, ERR_IMAGE_MISSING_SOURCE).to_compile_error();
            };
            quote_spanned! {source_expr.span()=>
                ::euv::NodeInitPatch::mount_image_node(#source_expr, #style_tokens)
            }
        }
        TAG_CANVAS => {
            let Some(painter_expr) = canvas_painter else {
                return Error::new(tag_span, ERR_CANVAS_MISSING_PAINTER).to_compile_error();
            };
            let caching_expr: proc_macro2::TokenStream = match canvas_caching {
                Some(caching_prop) => quote_spanned! {caching_prop.span()=> #caching_prop },
                None => quote! { ::euv::CanvasCaching::DynamicPerFrame },
            };
            quote_spanned! {painter_expr.span()=>
                ::euv::NodeInitPatch::mount_canvas_node(
                    #style_tokens,
                    #caching_expr,
                    ::euv::NodeInitPatch::into_canvas_painter(#painter_expr),
                )
            }
        }
        TAG_SLOT => {
            let Some(id_expr) = slot_id else {
                return Error::new(tag_span, ERR_SLOT_MISSING_ID).to_compile_error();
            };
            let fallback_expr: proc_macro2::TokenStream =
                build_slot_fallback(slot_fallback, &element.children);
            let hub_expr: proc_macro2::TokenStream = match slot_hub {
                Some(hub_prop) => {
                    quote_spanned! {hub_prop.span()=> ::core::option::Option::Some(#hub_prop) }
                }
                None => quote! { ::core::option::Option::None },
            };
            quote! {
                ::euv::NodeInitPatch::mount_dynamic_slot(
                    ::euv::Context::into_text(#id_expr),
                    #style_tokens,
                    #hub_expr,
                    #fallback_expr,
                )
            }
        }
        TAG_PAGE_SLOT => {
            let Some(route_expr) = slot_route else {
                return Error::new(tag_span, ERR_PAGE_SLOT_MISSING_ROUTE).to_compile_error();
            };
            let fallback_expr: proc_macro2::TokenStream =
                build_slot_fallback(slot_fallback, &element.children);
            let hub_expr: proc_macro2::TokenStream = match slot_hub {
                Some(hub_prop) => {
                    quote_spanned! {hub_prop.span()=> ::core::option::Option::Some(#hub_prop) }
                }
                None => quote! { ::core::option::Option::None },
            };
            quote! {
                ::euv::NodeInitPatch::mount_dynamic_page_slot(
                    ::euv::Context::into_text(#route_expr),
                    #style_tokens,
                    #hub_expr,
                    #fallback_expr,
                )
            }
        }
        _ => quote! { ::euv::NodeInitPatch::mount_fragment() },
    };
    let mut patch_calls: Vec<proc_macro2::TokenStream> = Vec::new();
    let only_on_click: bool = on_click.is_some()
        && focusable.is_none()
        && on_change.is_none()
        && on_scroll.is_none()
        && on_pointer_down.is_none()
        && on_pointer_move.is_none()
        && on_pointer_up.is_none()
        && on_pointer_enter.is_none()
        && on_pointer_leave.is_none()
        && on_hover.is_none()
        && on_key.is_none()
        && on_focus.is_none()
        && on_blur.is_none()
        && a11y_full.is_none()
        && !has_individual_a11y;
    if !only_on_click {
        if let Some(focusable_expr) = focusable {
            patch_calls.push(quote_spanned! {focusable_expr.span()=> .set_focusable(::core::option::Option::Some(#focusable_expr)) });
        }
        if let Some(callback) = on_click {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_click(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) },
            );
        }
        if let Some(callback) = on_change {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_change(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) },
            );
        }
        if let Some(callback) = on_scroll {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_scroll(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) },
            );
        }
        if let Some(callback) = on_pointer_down {
            patch_calls.push(quote_spanned! {callback.span()=> .set_on_pointer_down(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) });
        }
        if let Some(callback) = on_pointer_move {
            patch_calls.push(quote_spanned! {callback.span()=> .set_on_pointer_move(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) });
        }
        if let Some(callback) = on_pointer_up {
            patch_calls.push(quote_spanned! {callback.span()=> .set_on_pointer_up(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) });
        }
        if let Some(callback) = on_pointer_enter {
            patch_calls.push(quote_spanned! {callback.span()=> .set_on_pointer_enter(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) });
        }
        if let Some(callback) = on_pointer_leave {
            patch_calls.push(quote_spanned! {callback.span()=> .set_on_pointer_leave(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) });
        }
        if let Some(callback) = on_hover {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_hover(::euv::NodeInitPatch::into_ui_event_handler(#callback)) },
            );
        }
        if let Some(callback) = on_key {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_key_down(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) },
            );
        }
        if let Some(callback) = on_focus {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_focus(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) },
            );
        }
        if let Some(callback) = on_blur {
            patch_calls.push(
                quote_spanned! {callback.span()=> .set_on_blur(::core::option::Option::Some(::euv::NodeInitPatch::into_ui_event_handler(#callback))) },
            );
        }
        if let Some(props_expr) = a11y_full {
            patch_calls.push(quote_spanned! {props_expr.span()=> .set_a11y(::core::option::Option::Some(#props_expr)) });
        } else if has_individual_a11y {
            let role_expr: proc_macro2::TokenStream = match a11y_role {
                Some(role_prop) => quote_spanned! {role_prop.span()=> #role_prop },
                None => quote! { ::euv::A11yRole::Group },
            };
            let label_expr: proc_macro2::TokenStream = match a11y_label {
                Some(label_prop) => quote! { ::euv::Context::into_text(#label_prop) },
                None => quote! { ::std::string::String::new() },
            };
            let hint_stmt: proc_macro2::TokenStream = match a11y_hint {
                Some(hint_prop) => {
                    quote! { __euv_a11y.set_hint(::euv::Context::into_text(#hint_prop)); }
                }
                None => quote! {},
            };
            let val_stmt: proc_macro2::TokenStream = match a11y_value {
                Some(val_prop) => {
                    quote! { __euv_a11y.set_value(::euv::Context::into_text(#val_prop)); }
                }
                None => quote! {},
            };
            let dis_stmt: proc_macro2::TokenStream = match a11y_disabled {
                Some(dis_prop) => quote! { __euv_a11y.set_disabled(#dis_prop); },
                None => quote! {},
            };
            let chk_stmt: proc_macro2::TokenStream = match a11y_checked {
                Some(chk_prop) => quote! { __euv_a11y.set_checked(#chk_prop); },
                None => quote! {},
            };
            let live_stmt: proc_macro2::TokenStream = match a11y_live_region {
                Some(live_prop) => quote! { __euv_a11y.set_live_region(#live_prop); },
                None => quote! {},
            };
            let hidden_stmt: proc_macro2::TokenStream = match a11y_hidden {
                Some(hidden_prop) => quote! { __euv_a11y.set_hidden(#hidden_prop); },
                None => quote! {},
            };
            let heading_stmt: proc_macro2::TokenStream = match a11y_heading_level {
                Some(heading_prop) => quote! { __euv_a11y.set_heading_level(#heading_prop); },
                None => quote! {},
            };
            let expanded_stmt: proc_macro2::TokenStream = match a11y_expanded {
                Some(expanded_prop) => quote! { __euv_a11y.set_expanded(#expanded_prop); },
                None => quote! {},
            };
            let selected_stmt: proc_macro2::TokenStream = match a11y_selected {
                Some(selected_prop) => quote! { __euv_a11y.set_selected(#selected_prop); },
                None => quote! {},
            };
            let modal_stmt: proc_macro2::TokenStream = match a11y_modal {
                Some(modal_prop) => quote! { __euv_a11y.set_modal(#modal_prop); },
                None => quote! {},
            };
            patch_calls.push(quote! {
                .set_a11y(::core::option::Option::Some({
                    let mut __euv_a11y: ::euv::A11yProps = ::euv::A11yProps::new(#role_expr, #label_expr);
                    #hint_stmt
                    #val_stmt
                    #dis_stmt
                    #chk_stmt
                    #live_stmt
                    #hidden_stmt
                    #heading_stmt
                    #expanded_stmt
                    #selected_stmt
                    #modal_stmt
                    __euv_a11y
                }))
            });
        }
    }
    if only_on_click && let Some(callback) = on_click {
        node_expr = quote_spanned! {callback.span()=>
            ::euv::NodeInitPatch::finish_node_on_click(#node_expr, ::euv::NodeInitPatch::into_ui_event_handler(#callback))
        };
    } else if !patch_calls.is_empty() {
        node_expr = quote! {
            ::euv::NodeInitPatch::finish_node_patch(
                #node_expr,
                {
                    let mut __euv_patch: ::euv::NodeInitPatch = ::euv::NodeInitPatch::default();
                    let _: &mut ::euv::NodeInitPatch = __euv_patch #(#patch_calls)*;
                    __euv_patch
                },
            )
        };
    }
    let has_children: bool = tag_name != TAG_TEXT
        && tag_name != TAG_SLOT
        && tag_name != TAG_PAGE_SLOT
        && !element.children.is_empty();
    let needs_local_binding: bool =
        node_ref.is_some() || bind_style.is_some() || bind_children.is_some();
    let all_children_static: bool = element.children.iter().all(is_single_node_expr);
    if !needs_local_binding {
        if !has_children {
            return node_expr;
        }
        if all_children_static {
            if element.children.len() == 1 {
                let single_child: proc_macro2::TokenStream =
                    expand_single_node(&element.children[0]);
                return quote! {
                    ::euv::NodeInitPatch::finish_node_child(#node_expr, #single_child)
                };
            }
            let child_exprs: Vec<proc_macro2::TokenStream> =
                element.children.iter().map(expand_single_node).collect();
            return quote! {
                ::euv::NodeInitPatch::finish_node_children(#node_expr, &[#(#child_exprs),*])
            };
        }
    }
    let node_ident: Ident = Ident::new(IDENT_NODE, Span::call_site());
    let mut post_stmts: Vec<proc_macro2::TokenStream> = Vec::new();
    if let Some(ref_target) = node_ref {
        post_stmts.push(quote_spanned! {ref_target.span()=>
            ::euv::NodeRefTarget::bind_node_ref(&mut (#ref_target), #node_ident);
        });
    }
    if let Some(callback) = bind_style {
        post_stmts.push(quote_spanned! {callback.span()=>
            ::euv::ReactiveBinding::bind_style_current(#node_ident, #callback);
        });
    }
    if let Some(callback) = bind_children {
        post_stmts.push(quote_spanned! {callback.span()=>
            ::euv::ReactiveBinding::bind_children_current(#node_ident, #callback);
        });
    }
    let children_stmts: proc_macro2::TokenStream = if has_children {
        expand_children_into(&node_ident, &element.children)
    } else {
        quote! {}
    };
    quote! {{
        let #node_ident: ::euv::NodeId = #node_expr;
        #(#post_stmts)*
        #children_stmts
        #node_ident
    }}
}

/// Builds the `::euv::DynamicBuilderFn` fallback closure for `slot` and `page_slot` elements with minimal AST size.
///
/// # Arguments
///
/// - `Option<&Expr>` - Optional explicit `fallback:` closure expression.
/// - `&[ViewNode]` - Inline fallback children declared inside the slot block.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded `DynamicBuilderFn` expression.
fn build_slot_fallback(
    explicit_fallback: Option<&Expr>,
    children: &[ViewNode],
) -> proc_macro2::TokenStream {
    if let Some(fallback_expr) = explicit_fallback {
        return quote_spanned! {fallback_expr.span()=> ::std::rc::Rc::new(#fallback_expr) };
    }
    if children.is_empty() {
        return quote! { ::euv::NodeInitPatch::empty_slot_fallback() };
    }
    if children.len() == 1 && is_single_node_expr(&children[0]) {
        let single_child: proc_macro2::TokenStream = expand_single_node(&children[0]);
        return quote! {
            ::std::rc::Rc::new(move || -> ::euv::NodeId { #single_child })
        };
    }
    let fallback_root: Ident = Ident::new(IDENT_FB_ROOT, Span::call_site());
    let attach_stmts: proc_macro2::TokenStream = expand_children_into(&fallback_root, children);
    quote! {
        ::std::rc::Rc::new(move || -> ::euv::NodeId {
            let #fallback_root: ::euv::NodeId = ::euv::NodeInitPatch::mount_slot_fallback_column();
            #attach_stmts
            #fallback_root
        })
    }
}
