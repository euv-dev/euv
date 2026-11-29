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
    let mut nodes: Vec<ViewNode> = Vec::new();
    while !input.is_empty() {
        if input.peek(Token![;]) {
            let semi: Token![;] = input.parse()?;
            return Err(Error::new(semi.span(), ERR_VIEW_UNEXPECTED_SEMI));
        }
        let node: ViewNode = input.parse()?;
        if input.peek(Token![;]) {
            let semi: Token![;] = input.parse()?;
            return Err(Error::new(semi.span(), ERR_VIEW_UNEXPECTED_SEMI));
        }
        nodes.push(node);
    }
    Ok(nodes)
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
    let Some(ident) = path.get_ident() else {
        return false;
    };
    let name: String = ident.to_string();
    matches!(
        name.as_str(),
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

/// Maps a built-in `view!` primitive tag name to its exported `euv` Go-to-Definition schema struct name.
///
/// # Arguments
///
/// - `&str` - Built-in primitive tag keyword.
///
/// # Returns
///
/// - `&'static str` - Corresponding schema struct identifier name in `::euv`.
fn primitive_schema_name(tag: &str) -> &'static str {
    match tag {
        TAG_VIEW => SCHEMA_VIEW,
        TAG_ROW => SCHEMA_ROW,
        TAG_COLUMN => SCHEMA_COLUMN,
        TAG_GRID => SCHEMA_GRID,
        TAG_SCROLL => SCHEMA_SCROLL,
        TAG_PORTAL => SCHEMA_PORTAL,
        TAG_FRAGMENT => SCHEMA_FRAGMENT,
        TAG_TEXT => SCHEMA_TEXT,
        TAG_INPUT => SCHEMA_INPUT,
        TAG_IMAGE => SCHEMA_IMAGE,
        TAG_CANVAS => SCHEMA_CANVAS,
        TAG_SLOT => SCHEMA_SLOT,
        TAG_PAGE_SLOT => SCHEMA_PAGE_SLOT,
        _ => SCHEMA_VIEW,
    }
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
        Expr::Range(range) => {
            let should_split: bool = match (&range.start, &range.limits, &range.end) {
                (Some(start), RangeLimits::HalfOpen(dots), Some(_)) => {
                    start.span().end().line < dots.span().start().line
                }
                _ => false,
            };
            if should_split {
                let ExprRange {
                    start: Some(start),
                    limits: RangeLimits::HalfOpen(dots),
                    end: Some(end),
                    ..
                } = range
                else {
                    return (Expr::Range(range), None);
                };
                return (*start, Some(ViewNode::Spread(dots.span(), end)));
            }
            (Expr::Range(range), None)
        }
        Expr::Closure(mut closure) => {
            let (body, spread): (Expr, Option<ViewNode>) =
                split_trailing_line_spread(*closure.body);
            closure.body = Box::new(body);
            (Expr::Closure(closure), spread)
        }
        other => (other, None),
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
fn parse_lowercase_flag_peek(fork: ParseStream<'_>) -> Result<bool> {
    let ident: Ident = fork.parse()?;
    let name: String = ident.to_string();
    let starts_lower: bool = name
        .chars()
        .next()
        .map(|ch: char| ch.is_ascii_lowercase())
        .unwrap_or(false);
    if !starts_lower || !fork.peek(Paren) {
        return Ok(false);
    }
    let _inner: ParseBuffer<'_>;
    parenthesized!(_inner in fork);
    Ok(!fork.peek(Brace))
}

/// Expands a parsed `ViewMacroInput` into zero-VDOM arena node construction tokens borrowing the ambient `Context` without cloning it.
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
        return quote! {
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_fragment(),
                    ::euv::NodeId::default(),
                )
            })
        };
    }
    if input.roots.len() == 1 && is_single_node_expr(&input.roots[0]) {
        return expand_single_node(&input.roots[0]);
    }
    let root_ident: Ident = Ident::new(IDENT_ROOT, Span::call_site());
    let attach: proc_macro2::TokenStream = expand_children_into(&root_ident, &input.roots);
    quote! {{
        let #root_ident: ::euv::NodeId = ::euv::with_current_context(
            |__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_fragment(),
                    ::euv::NodeId::default(),
                )
            },
        );
        #attach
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

/// Returns a helpful native migration error if `tag` is a legacy Web/HTML element name or removed `col` alias.
///
/// # Arguments
///
/// - `&Ident` - Element tag identifier.
///
/// # Returns
///
/// - `Option<proc_macro2::TokenStream>` - Compile error tokens if `tag` is rejected, else `None`.
fn legacy_or_removed_tag_error(tag: &Ident) -> Option<proc_macro2::TokenStream> {
    let name: String = tag.to_string();
    if name == TAG_COL_REMOVED {
        return Some(Error::new(tag.span(), ERR_TAG_COL_REMOVED).to_compile_error());
    }
    let replacement: &str = if HTML_CONTAINER_TAGS.contains(&name.as_str()) {
        HTML_REPLACE_CONTAINER
    } else if HTML_TEXT_TAGS.contains(&name.as_str()) {
        HTML_REPLACE_TEXT
    } else if HTML_BUTTON_TAGS.contains(&name.as_str()) {
        HTML_REPLACE_BUTTON
    } else if HTML_IMAGE_TAGS.contains(&name.as_str()) {
        HTML_REPLACE_IMAGE
    } else {
        return None;
    };
    let msg: String =
        format!("HTML tag `{name}` is not part of native euv `view!` — use {replacement} instead");
    Some(Error::new(tag.span(), msg).to_compile_error())
}

/// Expands a single-node `ViewNode` into a span-preserving `::euv::NodeId` expression.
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
        ViewNode::StaticText(lit) => {
            quote_spanned! {lit.span()=>
                {
                    let __euv_txt: ::std::string::String = ::euv::into_text(#lit);
                    ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| {
                                __euv_tree.create_text(__euv_txt, ::euv::Style::default())
                            },
                            ::euv::NodeId::default(),
                        )
                    })
                }
            }
        }
        ViewNode::Expr(expr) => match expr.as_ref() {
            Expr::Closure(_) => {
                quote_spanned! {expr.span()=>
                    ::euv::mount_reactive_text(::euv::Style::default(), #expr)
                }
            }
            other => {
                quote_spanned! {other.span()=>
                    ::euv::Component::mount(#other)
                }
            }
        },
        ViewNode::Element(elem) => expand_element(elem),
        ViewNode::Spread(span, _) => {
            Error::new(*span, ERR_SPREAD_IN_EXPR_CONTEXT).to_compile_error()
        }
        ViewNode::If(_) | ViewNode::For(_) | ViewNode::Match(_) => {
            let frag_ident: Ident = Ident::new(IDENT_FRAG, Span::call_site());
            let attach: proc_macro2::TokenStream = expand_node_into(&frag_ident, node);
            quote! {{
                let #frag_ident: ::euv::NodeId = ::euv::with_current_context(
                    |__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_fragment(),
                            ::euv::NodeId::default(),
                        )
                    },
                );
                #attach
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

/// Expands a slice of sibling `ViewNode` items into optimal batched `append_many` / `append` calls onto `parent`.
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
        && let ViewNode::Spread(span, expr) = &children[0]
    {
        return quote_spanned! {*span=>
            {
                let __euv_batch: ::std::vec::Vec<::euv::NodeId> =
                    ::core::iter::Iterator::collect(::core::iter::Iterator::map(
                        ::core::iter::IntoIterator::into_iter(#expr),
                        ::euv::Component::mount,
                    ));
                if !__euv_batch.is_empty() {
                    ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| {
                                __euv_tree.append_children(#parent, &__euv_batch);
                            },
                            (),
                        );
                    });
                }
            }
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
        return quote! {
            {
                let mut #batch_ident: ::std::vec::Vec<::euv::NodeId> = #vec_init;
                #push_stmts
                if !#batch_ident.is_empty() {
                    ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| {
                                __euv_tree.append_children(#parent, &#batch_ident);
                            },
                            (),
                        );
                    });
                }
            }
        };
    }
    let mut out: Vec<proc_macro2::TokenStream> = Vec::new();
    let mut batch: Vec<proc_macro2::TokenStream> = Vec::new();
    for child in children.iter() {
        if is_single_node_expr(child) {
            batch.push(expand_single_node(child));
        } else {
            flush_child_batch(parent, &mut batch, &mut out);
            out.push(expand_node_into(parent, child));
        }
    }
    flush_child_batch(parent, &mut batch, &mut out);
    quote! { #(#out)* }
}

/// Expands sibling `ViewNode` items into statements pushing mounted `NodeId` values into `batch`.
///
/// # Arguments
///
/// - `&Ident` - Mutable `Vec<NodeId>` accumulator identifier.
/// - `&[ViewNode]` - Ordered sibling children.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Statements appending all mounted child IDs to `batch`.
fn expand_children_into_vec(batch: &Ident, children: &[ViewNode]) -> proc_macro2::TokenStream {
    let stmts: Vec<proc_macro2::TokenStream> = children
        .iter()
        .map(|child: &ViewNode| match child {
            ViewNode::Spread(span, expr) => quote_spanned! {*span=>
                ::core::iter::Extend::extend(
                    &mut #batch,
                    ::core::iter::Iterator::map(
                        ::core::iter::IntoIterator::into_iter(#expr),
                        ::euv::Component::mount,
                    ),
                );
            },
            ViewNode::If(if_node) => expand_if_into_vec(batch, if_node),
            ViewNode::For(for_node) => {
                let pat: &Pat = &for_node.pat;
                let iter: &Expr = &for_node.iter;
                let body: proc_macro2::TokenStream =
                    expand_children_into_vec(batch, &for_node.body);
                quote_spanned! {for_node.span=>
                    {
                        let __euv_iter = ::core::iter::IntoIterator::into_iter(#iter);
                        #batch.reserve(::core::iter::Iterator::size_hint(&__euv_iter).0);
                        for #pat in __euv_iter {
                            #body
                        }
                    }
                }
            }
            ViewNode::Match(match_node) => {
                let expr: &Expr = &match_node.expr;
                let arms: Vec<proc_macro2::TokenStream> = match_node
                    .arms
                    .iter()
                    .map(|arm: &ViewMatchArm| {
                        let pat: &Pat = &arm.pat;
                        let guard: proc_macro2::TokenStream = match &arm.guard {
                            Some(g) => quote! { if #g },
                            None => quote! {},
                        };
                        let body: proc_macro2::TokenStream =
                            expand_children_into_vec(batch, &arm.body);
                        quote! { #pat #guard => { #body } }
                    })
                    .collect();
                quote_spanned! {match_node.span=>
                    match #expr {
                        #(#arms)*
                    }
                }
            }
            other => {
                let expr: proc_macro2::TokenStream = expand_single_node(other);
                quote! {
                    let __euv_child: ::euv::NodeId = #expr;
                    #batch.push(__euv_child);
                }
            }
        })
        .collect();
    quote! { #(#stmts)* }
}

/// Expands a `ViewIf` node recursively into statements pushing mounted child IDs into `batch`.
///
/// # Arguments
///
/// - `&Ident` - Mutable `Vec<NodeId>` accumulator identifier.
/// - `&ViewIf` - Conditional AST node.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Conditional statements pushing mounted child IDs into `batch`.
fn expand_if_into_vec(batch: &Ident, if_node: &ViewIf) -> proc_macro2::TokenStream {
    let cond_tokens: proc_macro2::TokenStream = match &if_node.cond {
        ViewIfCond::Expr(expr) => quote! { #expr },
        ViewIfCond::Let(pat, expr) => quote! { let #pat = #expr },
    };
    let then_body: proc_macro2::TokenStream = expand_children_into_vec(batch, &if_node.then_nodes);
    let else_tokens: proc_macro2::TokenStream = match &if_node.else_branch {
        Some(ViewElseBranch::ElseIf(nested)) => {
            let nested_if: proc_macro2::TokenStream = expand_if_into_vec(batch, nested);
            quote! { else #nested_if }
        }
        Some(ViewElseBranch::ElseBlock(nodes)) => {
            let else_body: proc_macro2::TokenStream = expand_children_into_vec(batch, nodes);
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

/// Flushes accumulated contiguous single-node children into a single `append_many` (or `append` for 1 child).
///
/// # Arguments
///
/// - `&Ident` - Parent `NodeId` identifier.
/// - `&mut Vec<proc_macro2::TokenStream>` - Accumulated child expressions to drain.
/// - `&mut Vec<proc_macro2::TokenStream>` - Output statement sink.
fn flush_child_batch(
    parent: &Ident,
    batch: &mut Vec<proc_macro2::TokenStream>,
    out: &mut Vec<proc_macro2::TokenStream>,
) {
    if batch.is_empty() {
        return;
    }
    if batch.len() == 1 {
        let single: proc_macro2::TokenStream = batch.remove(0);
        out.push(quote! {
            let __euv_child: ::euv::NodeId = #single;
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| {
                        __euv_tree.append_child(#parent, __euv_child);
                    },
                    (),
                );
            });
        });
    } else {
        let items: Vec<proc_macro2::TokenStream> = take(batch);
        let len: usize = items.len();
        out.push(quote! {
            let __euv_children: [::euv::NodeId; #len] = [#(#items),*];
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| {
                        __euv_tree.append_children(#parent, &__euv_children);
                    },
                    (),
                );
            });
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
        ViewNode::Spread(span, expr) => quote_spanned! {*span=>
            {
                let __euv_batch: ::std::vec::Vec<::euv::NodeId> =
                    ::core::iter::Iterator::collect(::core::iter::Iterator::map(
                        ::core::iter::IntoIterator::into_iter(#expr),
                        ::euv::Component::mount,
                    ));
                if !__euv_batch.is_empty() {
                    ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| {
                                __euv_tree.append_children(#parent, &__euv_batch);
                            },
                            (),
                        );
                    });
                }
            }
        },
        ViewNode::If(if_node) => expand_if_into(parent, if_node),
        ViewNode::For(for_node) => {
            let batch_ident: Ident = Ident::new(IDENT_BATCH, Span::call_site());
            let pat: &Pat = &for_node.pat;
            let iter: &Expr = &for_node.iter;
            let body: proc_macro2::TokenStream =
                expand_children_into_vec(&batch_ident, &for_node.body);
            quote_spanned! {for_node.span=>
                {
                    let __euv_iter = ::core::iter::IntoIterator::into_iter(#iter);
                    let mut #batch_ident: ::std::vec::Vec<::euv::NodeId> =
                        ::std::vec::Vec::with_capacity(
                            ::core::iter::Iterator::size_hint(&__euv_iter).0,
                        );
                    for #pat in __euv_iter {
                        #body
                    }
                    if !#batch_ident.is_empty() {
                        ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                            __euv_ctx.get_scene().with_write(
                                |__euv_tree: &mut ::euv::SceneTree| {
                                    __euv_tree.append_children(#parent, &#batch_ident);
                                },
                                (),
                            );
                        });
                    }
                }
            }
        }
        ViewNode::Match(match_node) => {
            let expr: &Expr = &match_node.expr;
            let arms: Vec<proc_macro2::TokenStream> = match_node
                .arms
                .iter()
                .map(|arm: &ViewMatchArm| {
                    let pat: &Pat = &arm.pat;
                    let guard: proc_macro2::TokenStream = match &arm.guard {
                        Some(g) => quote! { if #g },
                        None => quote! {},
                    };
                    let body: proc_macro2::TokenStream = expand_children_into(parent, &arm.body);
                    quote! { #pat #guard => { #body } }
                })
                .collect();
            quote_spanned! {match_node.span=>
                match #expr {
                    #(#arms)*
                }
            }
        }
        other => {
            let expr: proc_macro2::TokenStream = expand_single_node(other);
            quote! {
                let __euv_child: ::euv::NodeId = #expr;
                ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                    __euv_ctx.get_scene().with_write(
                        |__euv_tree: &mut ::euv::SceneTree| {
                            __euv_tree.append_child(#parent, __euv_child);
                        },
                        (),
                    );
                });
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
        ViewIfCond::Expr(expr) => quote! { #expr },
        ViewIfCond::Let(pat, expr) => quote! { let #pat = #expr },
    };
    let then_body: proc_macro2::TokenStream = expand_children_into(parent, &if_node.then_nodes);
    let else_tokens: proc_macro2::TokenStream = match &if_node.else_branch {
        Some(ViewElseBranch::ElseIf(nested)) => {
            let nested_if: proc_macro2::TokenStream = expand_if_into(parent, nested);
            quote! { else #nested_if }
        }
        Some(ViewElseBranch::ElseBlock(nodes)) => {
            let else_body: proc_macro2::TokenStream = expand_children_into(parent, nodes);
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
fn expand_element(elem: &ViewElement) -> proc_macro2::TokenStream {
    if elem.args.is_none()
        && let Some(ident) = elem.path.get_ident()
        && let Some(tag_err) = legacy_or_removed_tag_error(ident)
    {
        return tag_err;
    }
    if is_component_element(&elem.path, elem.args.is_some()) {
        return expand_component_element(elem);
    }
    expand_primitive_element(elem)
}

/// Expands a typed component invocation `Comp { flag() prop: val children... }` with zero runtime overhead.
///
/// # Arguments
///
/// - `&ViewElement` - Component AST node.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded component mount expression returning `::euv::NodeId`.
fn expand_component_element(elem: &ViewElement) -> proc_macro2::TokenStream {
    let path: &Path = &elem.path;
    let last_name: String = path
        .segments
        .last()
        .map(|seg: &PathSegment| seg.ident.to_string())
        .unwrap_or_default();
    let is_type_ctor: bool = last_name
        .chars()
        .next()
        .map(|ch: char| ch.is_ascii_uppercase())
        .unwrap_or(false);
    let args: &[Expr] = elem.args.as_deref().unwrap_or(&[]);
    let init_expr: proc_macro2::TokenStream = if is_type_ctor {
        quote! { <#path as ::euv::ComponentProps>::init_props() }
    } else {
        quote! { #path(#(#args),*) }
    };
    let comp_ident: Ident = Ident::new(IDENT_COMP, Span::call_site());
    let mut seen_props: HashSet<String> = HashSet::new();
    let mut node_ref_expr: Option<&Expr> = None;
    let mut builder_stmts: Vec<proc_macro2::TokenStream> =
        Vec::with_capacity(elem.flags.len() + elem.props.len());
    for flag in elem.flags.iter() {
        let fname: &Ident = &flag.name;
        let fargs: &[Expr] = &flag.args;
        builder_stmts.push(quote! {
            #comp_ident = #comp_ident.#fname(#(#fargs),*);
        });
    }
    for prop in elem.props.iter() {
        let pname_str: String = prop.name.to_string();
        if pname_str == PROP_NODE_REF {
            if node_ref_expr.is_some() {
                let msg: String = format!("{ERR_DUPLICATE_PROP_PREFIX} `{pname_str}`");
                return Error::new(prop.name.span(), msg).to_compile_error();
            }
            if let ViewPropValue::Expr(expr) = &prop.value {
                node_ref_expr = Some(expr.as_ref());
            }
            continue;
        }
        let repeatable_methods: [&str; 5] = [
            METHOD_CHILD,
            METHOD_SECTION,
            METHOD_FIELD,
            METHOD_ACTION,
            METHOD_CARD,
        ];
        let repeatable: bool = repeatable_methods.contains(&pname_str.as_str());
        if !repeatable && !seen_props.insert(pname_str.clone()) {
            let msg: String = format!("{ERR_DUPLICATE_PROP_PREFIX} `{pname_str}`");
            return Error::new(prop.name.span(), msg).to_compile_error();
        }
        let pname: &Ident = &prop.name;
        let val_tokens: proc_macro2::TokenStream = match &prop.value {
            ViewPropValue::Expr(expr) => quote! { #expr },
            ViewPropValue::StyleBlock(stmts) => {
                match expand_style_body_with_init(stmts, &last_name, quote! {}) {
                    Ok(ts) => ts,
                    Err(err) => return err.to_compile_error(),
                }
            }
        };
        builder_stmts.push(quote! {
            #comp_ident = #comp_ident.#pname(#val_tokens);
        });
    }
    let child_method_name: &str = match last_name.as_str() {
        COMP_EUV_PAGE => METHOD_SECTION,
        COMP_EUV_FORM => METHOD_FIELD,
        COMP_EUV_NAVBAR => METHOD_ACTION,
        COMP_EUV_STAT_GRID => METHOD_CARD,
        _ => METHOD_CHILD,
    };
    let child_method: Ident = Ident::new(child_method_name, Span::call_site());
    let has_mutations: bool = !builder_stmts.is_empty() || !elem.children.is_empty();
    if !has_mutations {
        return match node_ref_expr {
            Some(ref_target) => quote! {{
                let __euv_mounted: ::euv::NodeId = ::euv::Component::mount(#init_expr);
                ::euv::NodeRefTarget::bind_node_ref(&mut (#ref_target), __euv_mounted);
                __euv_mounted
            }},
            None => quote! { ::euv::Component::mount(#init_expr) },
        };
    }
    let child_stmts: proc_macro2::TokenStream = if elem.children.is_empty() {
        quote! {}
    } else {
        expand_component_children_into(&comp_ident, &child_method, &elem.children)
    };
    match node_ref_expr {
        Some(ref_target) => quote! {{
            let mut #comp_ident = #init_expr;
            #(#builder_stmts)*
            #child_stmts
            let __euv_mounted: ::euv::NodeId = ::euv::Component::mount(#comp_ident);
            ::euv::NodeRefTarget::bind_node_ref(&mut (#ref_target), __euv_mounted);
            __euv_mounted
        }},
        None => quote! {{
            let mut #comp_ident = #init_expr;
            #(#builder_stmts)*
            #child_stmts
            ::euv::Component::mount(#comp_ident)
        }},
    }
}

/// Expands mixed static/control-flow/spread children into `.child(...)` / `.section(...)` mutations on `comp`.
///
/// # Arguments
///
/// - `&Ident` - Mutable component builder local identifier.
/// - `&Ident` - Builder child method (`child`, `section`, `field`, or `action`).
/// - `&[ViewNode]` - Child AST nodes.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Statements chaining each produced child onto `comp`.
fn expand_component_children_into(
    comp: &Ident,
    method: &Ident,
    children: &[ViewNode],
) -> proc_macro2::TokenStream {
    let stmts: Vec<proc_macro2::TokenStream> = children
        .iter()
        .map(|child: &ViewNode| match child {
            ViewNode::Spread(span, expr) => quote_spanned! {*span=>
                for __euv_spread_item in #expr {
                    let __euv_child: ::euv::NodeId = ::euv::Component::mount(__euv_spread_item);
                    #comp = #comp.#method(__euv_child);
                }
            },
            ViewNode::If(if_node) => expand_component_if_into(comp, method, if_node),
            ViewNode::For(for_node) => {
                let pat: &Pat = &for_node.pat;
                let iter: &Expr = &for_node.iter;
                let body: proc_macro2::TokenStream =
                    expand_component_children_into(comp, method, &for_node.body);
                quote_spanned! {for_node.span=>
                    for #pat in #iter {
                        #body
                    }
                }
            }
            ViewNode::Match(match_node) => {
                let expr: &Expr = &match_node.expr;
                let arms: Vec<proc_macro2::TokenStream> = match_node
                    .arms
                    .iter()
                    .map(|arm: &ViewMatchArm| {
                        let pat: &Pat = &arm.pat;
                        let guard: proc_macro2::TokenStream = match &arm.guard {
                            Some(g) => quote! { if #g },
                            None => quote! {},
                        };
                        let body: proc_macro2::TokenStream =
                            expand_component_children_into(comp, method, &arm.body);
                        quote! { #pat #guard => { #body } }
                    })
                    .collect();
                quote_spanned! {match_node.span=>
                    match #expr {
                        #(#arms)*
                    }
                }
            }
            other => {
                let child_expr: proc_macro2::TokenStream = expand_single_node(other);
                quote! {
                    let __euv_child: ::euv::NodeId = #child_expr;
                    #comp = #comp.#method(__euv_child);
                }
            }
        })
        .collect();
    quote! { #(#stmts)* }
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
    comp: &Ident,
    method: &Ident,
    if_node: &ViewIf,
) -> proc_macro2::TokenStream {
    let cond_tokens: proc_macro2::TokenStream = match &if_node.cond {
        ViewIfCond::Expr(expr) => quote! { #expr },
        ViewIfCond::Let(pat, expr) => quote! { let #pat = #expr },
    };
    let then_body: proc_macro2::TokenStream =
        expand_component_children_into(comp, method, &if_node.then_nodes);
    let else_tokens: proc_macro2::TokenStream = match &if_node.else_branch {
        Some(ViewElseBranch::ElseIf(nested)) => {
            let nested_if: proc_macro2::TokenStream =
                expand_component_if_into(comp, method, nested);
            quote! { else #nested_if }
        }
        Some(ViewElseBranch::ElseBlock(nodes)) => {
            let else_body: proc_macro2::TokenStream =
                expand_component_children_into(comp, method, nodes);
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

/// Expands a built-in primitive `ViewElement` enforcing strict `style:` encapsulation and span-preserving Go-to-Definition.
///
/// # Arguments
///
/// - `&ViewElement` - Primitive element AST.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded block returning `::euv::NodeId`.
fn expand_primitive_element(elem: &ViewElement) -> proc_macro2::TokenStream {
    let tag_ident: &Ident = match elem.path.get_ident() {
        Some(id) => id,
        None => {
            return quote! {
                ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                    __euv_ctx.get_scene().with_write(
                        |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_fragment(),
                        ::euv::NodeId::default(),
                    )
                })
            };
        }
    };
    let tag_name: String = tag_ident.to_string();
    let tag_span: Span = tag_ident.span();
    let schema_name: &str = primitive_schema_name(&tag_name);
    let schema_tag_ident: Ident = Ident::new(schema_name, tag_span);
    let schema_callsite: Ident = Ident::new(schema_name, Span::call_site());
    let mut schema_refs: Vec<proc_macro2::TokenStream> = Vec::with_capacity(elem.props.len() + 1);
    schema_refs.push(quote! {
        const _: fn() = ::euv::#schema_tag_ident::element;
    });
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
    let is_leaf: bool = leaf_tags.contains(&tag_name.as_str());
    if is_leaf && !elem.children.is_empty() {
        return Error::new(tag_span, ERR_LEAF_CHILDREN_FORBIDDEN).to_compile_error();
    }
    let mut seen_props: HashSet<String> = HashSet::new();
    let mut base_style: proc_macro2::TokenStream = quote! { ::euv::Style::default() };
    let mut has_custom_style: bool = false;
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
    for prop in elem.props.iter() {
        let pname: String = prop.name.to_string();
        let pspan: Span = prop.name.span();
        if !seen_props.insert(pname.clone()) {
            let msg: String =
                format!("{ERR_DUPLICATE_PROP_PREFIX} `{pname}` in `view!` element `{tag_name}`");
            return Error::new(pspan, msg).to_compile_error();
        }
        let loose_alias_target: Option<&str> =
            LOOSE_STYLE_ALIAS_PROPS
                .iter()
                .find_map(|(alias, target): &(&str, &str)| {
                    if *alias == pname.as_str() {
                        Some(*target)
                    } else {
                        None
                    }
                });
        if KNOWN_STYLE_PROPS.contains(&pname.as_str())
            || pname == STYLE_KEY_GRID_REMOVED
            || loose_alias_target.is_some()
        {
            let target_prop: &str = if pname == STYLE_KEY_GRID_REMOVED {
                STYLE_KEY_COLUMNS
            } else if let Some(mapped) = loose_alias_target {
                mapped
            } else {
                pname.as_str()
            };
            let msg: String = format!(
                "{ERR_LOOSE_STYLE_PROP_PREFIX} `{pname}` is not allowed directly on `view!` element `{tag_name}` — move it inside `style: {{ {target_prop}: ... }}` or `style: style! {{ {target_prop}: ... }}`"
            );
            return Error::new(pspan, msg).to_compile_error();
        }
        if tag_name == TAG_FRAGMENT && pname != PROP_NODE_REF && pname != PROP_BIND_CHILDREN {
            return Error::new(pspan, ERR_FRAGMENT_PROP_FORBIDDEN).to_compile_error();
        }
        let pname_ident: &Ident = &prop.name;
        if pname == PROP_STYLE {
            match &prop.value {
                ViewPropValue::Expr(val) => {
                    base_style = quote_spanned! {val.span()=> #val };
                    has_custom_style = true;
                }
                ViewPropValue::StyleBlock(stmts) => {
                    let init_ops: proc_macro2::TokenStream = if tag_name == TAG_SCROLL {
                        quote! {
                            __s.get_mut_layout()
                                .set_flex_direction(::euv::FlexDirection::Column);
                        }
                    } else {
                        quote! {}
                    };
                    match expand_style_body_with_init(stmts, &tag_name, init_ops) {
                        Ok(ts) => {
                            base_style = ts;
                            has_custom_style = true;
                        }
                        Err(err) => return err.to_compile_error(),
                    }
                }
            }
            schema_refs.push(quote! {
                const _: fn() = ::euv::#schema_callsite::#pname_ident;
            });
            continue;
        }
        let ViewPropValue::Expr(val_box) = &prop.value else {
            return Error::new(pspan, ERR_EXPECTED_BODY_OR_ARGS).to_compile_error();
        };
        let val: &Expr = val_box.as_ref();
        match pname.as_str() {
            PROP_BIND_STYLE => bind_style = Some(val),
            PROP_BIND_CHILDREN => {
                if !container_tags.contains(&tag_name.as_str()) {
                    return Error::new(pspan, ERR_BIND_CHILDREN_CONTAINER_ONLY).to_compile_error();
                }
                bind_children = Some(val);
            }
            PROP_NODE_REF => node_ref = Some(val),
            PROP_FOCUSABLE => focusable = Some(val),
            PROP_ON_CLICK => on_click = Some(val),
            PROP_ON_CHANGE => on_change = Some(val),
            PROP_ON_SCROLL => on_scroll = Some(val),
            PROP_ON_POINTER_DOWN => on_pointer_down = Some(val),
            PROP_ON_POINTER_MOVE => on_pointer_move = Some(val),
            PROP_ON_POINTER_UP => on_pointer_up = Some(val),
            PROP_ON_POINTER_ENTER => on_pointer_enter = Some(val),
            PROP_ON_POINTER_LEAVE => on_pointer_leave = Some(val),
            PROP_ON_HOVER => on_hover = Some(val),
            PROP_ON_KEY => on_key = Some(val),
            PROP_ON_FOCUS => on_focus = Some(val),
            PROP_ON_BLUR => on_blur = Some(val),
            PROP_VALUE => {
                if tag_name != TAG_INPUT {
                    return Error::new(pspan, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_value = Some(val);
            }
            PROP_PLACEHOLDER => {
                if tag_name != TAG_INPUT {
                    return Error::new(pspan, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_placeholder = Some(val);
            }
            PROP_PASSWORD => {
                if tag_name != TAG_INPUT {
                    return Error::new(pspan, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_password = Some(val);
            }
            PROP_MULTILINE => {
                if tag_name != TAG_INPUT {
                    return Error::new(pspan, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_multiline = Some(val);
            }
            PROP_DISABLED => {
                if tag_name != TAG_INPUT {
                    return Error::new(pspan, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_disabled = Some(val);
            }
            PROP_CARET => {
                if tag_name != TAG_INPUT {
                    return Error::new(pspan, ERR_INPUT_PROP_ONLY_ON_INPUT).to_compile_error();
                }
                input_caret = Some(val);
            }
            PROP_SOURCE => {
                if tag_name != TAG_IMAGE {
                    return Error::new(pspan, ERR_SOURCE_ONLY_ON_IMAGE).to_compile_error();
                }
                image_source = Some(val);
            }
            PROP_PAINTER => {
                if tag_name != TAG_CANVAS {
                    return Error::new(pspan, ERR_PAINTER_ONLY_ON_CANVAS).to_compile_error();
                }
                canvas_painter = Some(val);
            }
            PROP_CACHING => {
                if tag_name != TAG_CANVAS {
                    return Error::new(pspan, ERR_CACHING_ONLY_ON_CANVAS).to_compile_error();
                }
                canvas_caching = Some(val);
            }
            PROP_A11Y => a11y_full = Some(val),
            PROP_ROLE => a11y_role = Some(val),
            PROP_A11Y_LABEL => a11y_label = Some(val),
            PROP_A11Y_HINT => a11y_hint = Some(val),
            PROP_A11Y_VALUE => a11y_value = Some(val),
            PROP_A11Y_DISABLED => a11y_disabled = Some(val),
            PROP_A11Y_CHECKED => a11y_checked = Some(val),
            PROP_ID => {
                if tag_name != TAG_SLOT {
                    return Error::new(pspan, ERR_ID_ONLY_ON_SLOT).to_compile_error();
                }
                slot_id = Some(val);
            }
            PROP_ROUTE => {
                if tag_name != TAG_PAGE_SLOT {
                    return Error::new(pspan, ERR_ROUTE_ONLY_ON_PAGE_SLOT).to_compile_error();
                }
                slot_route = Some(val);
            }
            PROP_HUB => {
                if tag_name != TAG_SLOT && tag_name != TAG_PAGE_SLOT {
                    return Error::new(pspan, ERR_HUB_ONLY_ON_DYNAMIC_SLOT).to_compile_error();
                }
                slot_hub = Some(val);
            }
            PROP_FALLBACK => {
                if tag_name != TAG_SLOT && tag_name != TAG_PAGE_SLOT {
                    return Error::new(pspan, ERR_HUB_ONLY_ON_DYNAMIC_SLOT).to_compile_error();
                }
                slot_fallback = Some(val);
            }
            _ => {
                let scope: String = format!("view! element `{tag_name}`");
                return unknown_prop_error(&prop.name, &scope, KNOWN_VIEW_PROPS).to_compile_error();
            }
        }
        schema_refs.push(quote! {
            const _: fn() = ::euv::#schema_callsite::#pname_ident;
        });
    }
    if bind_children.is_some() && !elem.children.is_empty() {
        return Error::new(tag_span, ERR_BIND_CHILDREN_CONFLICT).to_compile_error();
    }
    if (tag_name == TAG_SLOT || tag_name == TAG_PAGE_SLOT)
        && slot_fallback.is_some()
        && !elem.children.is_empty()
    {
        return Error::new(tag_span, ERR_SLOT_FALLBACK_CONFLICT).to_compile_error();
    }
    let has_individual_a11y: bool = a11y_role.is_some()
        || a11y_label.is_some()
        || a11y_hint.is_some()
        || a11y_value.is_some()
        || a11y_disabled.is_some()
        || a11y_checked.is_some();
    if a11y_full.is_some() && has_individual_a11y {
        return Error::new(tag_span, ERR_A11Y_CONFLICT).to_compile_error();
    }
    let dir_stmts: proc_macro2::TokenStream = match tag_name.as_str() {
        TAG_ROW if has_custom_style => quote! {
            let __euv_dir_layout: &mut ::euv::LayoutStyle = __euv_style.get_mut_layout();
            if __euv_dir_layout.get_display() != ::euv::Display::None {
                __euv_dir_layout.set_display(::euv::Display::Flex);
            }
            __euv_dir_layout.set_flex_direction(::euv::FlexDirection::Row);
        },
        TAG_COLUMN if has_custom_style => quote! {
            let __euv_dir_layout: &mut ::euv::LayoutStyle = __euv_style.get_mut_layout();
            if __euv_dir_layout.get_display() != ::euv::Display::None {
                __euv_dir_layout.set_display(::euv::Display::Flex);
            }
            __euv_dir_layout.set_flex_direction(::euv::FlexDirection::Column);
        },
        TAG_COLUMN => quote! {
            __euv_style
                .get_mut_layout()
                .set_flex_direction(::euv::FlexDirection::Column);
        },
        TAG_SCROLL if !has_custom_style => quote! {
            __euv_style
                .get_mut_layout()
                .set_flex_direction(::euv::FlexDirection::Column);
        },
        TAG_GRID if has_custom_style => quote! {
            let __euv_dir_layout: &mut ::euv::LayoutStyle = __euv_style.get_mut_layout();
            if __euv_dir_layout.get_display() != ::euv::Display::Grid
                && __euv_dir_layout.get_display() != ::euv::Display::None
            {
                __euv_dir_layout
                    .set_display(::euv::Display::Grid)
                    .set_grid_columns(2);
            }
        },
        TAG_GRID => quote! {
            __euv_style
                .get_mut_layout()
                .set_display(::euv::Display::Grid)
                .set_grid_columns(2);
        },
        _ => quote! {},
    };
    let style_expr: proc_macro2::TokenStream = if dir_stmts.is_empty() {
        base_style
    } else {
        quote! {{
            let mut __euv_style: ::euv::Style = #base_style;
            #dir_stmts
            __euv_style
        }}
    };
    let node_creation: proc_macro2::TokenStream = match tag_name.as_str() {
        TAG_VIEW | TAG_ROW | TAG_COLUMN | TAG_GRID => quote! {{
            let __euv_s: ::euv::Style = #style_expr;
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_view(__euv_s),
                    ::euv::NodeId::default(),
                )
            })
        }},
        TAG_SCROLL => quote! {{
            let __euv_s: ::euv::Style = #style_expr;
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_scroll_view(__euv_s),
                    ::euv::NodeId::default(),
                )
            })
        }},
        TAG_PORTAL => quote! {{
            let __euv_s: ::euv::Style = #style_expr;
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_portal(__euv_s),
                    ::euv::NodeId::default(),
                )
            })
        }},
        TAG_FRAGMENT => quote! {
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_fragment(),
                    ::euv::NodeId::default(),
                )
            })
        },
        TAG_TEXT => {
            if elem.children.len() > 1 {
                return Error::new(tag_span, ERR_TEXT_CHILD_INVALID).to_compile_error();
            }
            if let Some(first) = elem.children.first() {
                match first {
                    ViewNode::StaticText(lit) => quote_spanned! {lit.span()=>
                        {
                            let __euv_txt: ::std::string::String = ::euv::into_text(#lit);
                            let __euv_s: ::euv::Style = #style_expr;
                            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                                __euv_ctx.get_scene().with_write(
                                    |__euv_tree: &mut ::euv::SceneTree| {
                                        __euv_tree.create_text(__euv_txt, __euv_s)
                                    },
                                    ::euv::NodeId::default(),
                                )
                            })
                        }
                    },
                    ViewNode::Expr(expr) => match expr.as_ref() {
                        Expr::Closure(closure) => {
                            quote_spanned! {closure.span()=> ::euv::mount_reactive_text(#style_expr, #closure) }
                        }
                        other => {
                            quote! {
                                ::euv::TextNodeContent::mount_text_current(#other, #style_expr)
                            }
                        }
                    },
                    _ => return Error::new(tag_span, ERR_TEXT_CHILD_INVALID).to_compile_error(),
                }
            } else {
                quote! {{
                    let __euv_s: ::euv::Style = #style_expr;
                    ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| {
                                __euv_tree.create_text(::std::string::String::new(), __euv_s)
                            },
                            ::euv::NodeId::default(),
                        )
                    })
                }}
            }
        }
        TAG_INPUT => {
            let val_expr: proc_macro2::TokenStream = match input_value {
                Some(v) => quote! { ::euv::into_text(#v) },
                None => quote! { ::std::string::String::new() },
            };
            let ph_expr: proc_macro2::TokenStream = match input_placeholder {
                Some(p) => quote! { ::euv::into_text(#p) },
                None => quote! { ::std::string::String::new() },
            };
            let caret_expr: proc_macro2::TokenStream = match input_caret {
                Some(c) => quote! { #c },
                None => quote! { 0usize },
            };
            let pw_expr: proc_macro2::TokenStream = match input_password {
                Some(pw) => quote! { #pw },
                None => quote! { false },
            };
            let ml_expr: proc_macro2::TokenStream = match input_multiline {
                Some(ml) => quote! { #ml },
                None => quote! { false },
            };
            let dis_expr: proc_macro2::TokenStream = match input_disabled {
                Some(d) => quote! { #d },
                None => quote! { false },
            };
            quote! {{
                let __euv_inp: ::euv::InputNodeState = ::euv::InputNodeState::new(
                    #val_expr, #ph_expr, #caret_expr, #pw_expr, #ml_expr, #dis_expr,
                );
                let __euv_s: ::euv::Style = #style_expr;
                ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                    __euv_ctx.get_scene().with_write(
                        |__euv_tree: &mut ::euv::SceneTree| {
                            __euv_tree.create_input(__euv_inp, __euv_s)
                        },
                        ::euv::NodeId::default(),
                    )
                })
            }}
        }
        TAG_IMAGE => {
            let Some(src) = image_source else {
                return Error::new(tag_span, ERR_IMAGE_MISSING_SOURCE).to_compile_error();
            };
            quote_spanned! {src.span()=>
                {
                    let __euv_img = #src;
                    let __euv_s: ::euv::Style = #style_expr;
                    ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                        __euv_ctx.get_scene().with_write(
                            |__euv_tree: &mut ::euv::SceneTree| {
                                __euv_tree.create_image(__euv_img, __euv_s)
                            },
                            ::euv::NodeId::default(),
                        )
                    })
                }
            }
        }
        TAG_CANVAS => {
            let Some(painter) = canvas_painter else {
                return Error::new(tag_span, ERR_CANVAS_MISSING_PAINTER).to_compile_error();
            };
            let wrapped_painter: proc_macro2::TokenStream = wrap_canvas_painter(painter);
            match canvas_caching {
                Some(caching_expr) => quote_spanned! {painter.span()=>
                    {
                        let __euv_s: ::euv::Style = #style_expr;
                        let __euv_caching: ::euv::CanvasCaching = #caching_expr;
                        let __euv_cb: ::euv::CanvasDrawCallback = #wrapped_painter;
                        ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                            __euv_ctx.get_scene().with_write(
                                |__euv_tree: &mut ::euv::SceneTree| {
                                    __euv_tree.create_canvas_with_caching(
                                        __euv_s,
                                        __euv_caching,
                                        __euv_cb,
                                    )
                                },
                                ::euv::NodeId::default(),
                            )
                        })
                    }
                },
                None => quote_spanned! {painter.span()=>
                    {
                        let __euv_s: ::euv::Style = #style_expr;
                        let __euv_cb: ::euv::CanvasDrawCallback = #wrapped_painter;
                        ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                            __euv_ctx.get_scene().with_write(
                                |__euv_tree: &mut ::euv::SceneTree| {
                                    __euv_tree.create_canvas(__euv_s, __euv_cb)
                                },
                                ::euv::NodeId::default(),
                            )
                        })
                    }
                },
            }
        }
        TAG_SLOT => {
            let Some(id_expr) = slot_id else {
                return Error::new(tag_span, ERR_SLOT_MISSING_ID).to_compile_error();
            };
            let fb_expr: proc_macro2::TokenStream =
                build_slot_fallback(slot_fallback, &elem.children);
            let hub_stmt: proc_macro2::TokenStream = match slot_hub {
                Some(h) => {
                    quote_spanned! {h.span()=> __euv_slot.set_hub(::core::option::Option::Some(#h)); }
                }
                None => quote! {},
            };
            quote! {{
                let mut __euv_slot: ::euv::DynamicComponentSlot = ::euv::DynamicComponentSlot::new(
                    ::euv::into_text(#id_expr),
                    #fb_expr,
                );
                __euv_slot.set_style(#style_expr);
                #hub_stmt
                ::euv::Component::mount(__euv_slot)
            }}
        }
        TAG_PAGE_SLOT => {
            let Some(route_expr) = slot_route else {
                return Error::new(tag_span, ERR_PAGE_SLOT_MISSING_ROUTE).to_compile_error();
            };
            let fb_expr: proc_macro2::TokenStream =
                build_slot_fallback(slot_fallback, &elem.children);
            let hub_stmt: proc_macro2::TokenStream = match slot_hub {
                Some(h) => {
                    quote_spanned! {h.span()=> __euv_slot.set_hub(::core::option::Option::Some(#h)); }
                }
                None => quote! {},
            };
            quote! {{
                let mut __euv_slot: ::euv::DynamicPageSlot = ::euv::DynamicPageSlot::new(
                    ::euv::into_text(#route_expr),
                    #fb_expr,
                );
                __euv_slot.set_style(#style_expr);
                #hub_stmt
                ::euv::Component::mount(__euv_slot)
            }}
        }
        _ => quote! {
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_fragment(),
                    ::euv::NodeId::default(),
                )
            })
        },
    };
    let node_ident: Ident = Ident::new(IDENT_NODE, Span::call_site());
    let mut pre_lock_stmts: Vec<proc_macro2::TokenStream> = Vec::new();
    let mut sync_tree_ops: Vec<proc_macro2::TokenStream> = Vec::new();
    if let Some(f) = focusable {
        pre_lock_stmts.push(quote_spanned! {f.span()=> let __euv_focusable: bool = #f; });
        sync_tree_ops.push(quote! {
            __euv_n.get_mut_interaction().set_focusable(__euv_focusable);
        });
    }
    if let Some(cb) = on_click {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_click: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_click(::core::option::Option::Some(__euv_on_click));
            __euv_n.get_mut_interaction().set_focusable(true);
            let __euv_p: &mut ::euv::PaintStyle = __euv_n.get_mut_style().get_mut_paint();
            if __euv_p.get_cursor() == ::euv::CursorIcon::Default {
                __euv_p.set_cursor(::euv::CursorIcon::Pointer);
            }
        });
    }
    if let Some(cb) = on_change {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_change: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_change(::core::option::Option::Some(__euv_on_change));
        });
    }
    if let Some(cb) = on_scroll {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_scroll: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_scroll(::core::option::Option::Some(__euv_on_scroll));
        });
    }
    if let Some(cb) = on_pointer_down {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_pdown: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_pointer_down(::core::option::Option::Some(__euv_on_pdown));
            let __euv_p: &mut ::euv::PaintStyle = __euv_n.get_mut_style().get_mut_paint();
            if __euv_p.get_cursor() == ::euv::CursorIcon::Default {
                __euv_p.set_cursor(::euv::CursorIcon::Pointer);
            }
        });
    }
    if let Some(cb) = on_pointer_move {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_pmove: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_pointer_move(::core::option::Option::Some(__euv_on_pmove));
        });
    }
    if let Some(cb) = on_pointer_up {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_pup: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_pointer_up(::core::option::Option::Some(__euv_on_pup));
        });
    }
    if let Some(cb) = on_pointer_enter {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_penter: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_pointer_enter(::core::option::Option::Some(__euv_on_penter));
        });
    }
    if let Some(cb) = on_pointer_leave {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_pleave: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_pointer_leave(::core::option::Option::Some(__euv_on_pleave));
        });
    }
    if let Some(cb) = on_hover {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! {
            let __euv_on_hover_enter: ::euv::UiEventHandler = #wrapped;
            let __euv_on_hover_leave: ::euv::UiEventHandler =
                ::std::rc::Rc::clone(&__euv_on_hover_enter);
        });
        sync_tree_ops.push(quote! {
            let __euv_h: &mut ::euv::EventHandlers = __euv_n.get_mut_handlers();
            __euv_h.set_on_pointer_enter(::core::option::Option::Some(__euv_on_hover_enter));
            __euv_h.set_on_pointer_leave(::core::option::Option::Some(__euv_on_hover_leave));
        });
    }
    if let Some(cb) = on_key {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_key: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_key_down(::core::option::Option::Some(__euv_on_key));
            __euv_n.get_mut_interaction().set_focusable(true);
        });
    }
    if let Some(cb) = on_focus {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_focus: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_focus(::core::option::Option::Some(__euv_on_focus));
            __euv_n.get_mut_interaction().set_focusable(true);
        });
    }
    if let Some(cb) = on_blur {
        let wrapped: proc_macro2::TokenStream = wrap_ui_event_handler(cb);
        pre_lock_stmts.push(quote! { let __euv_on_blur: ::euv::UiEventHandler = #wrapped; });
        sync_tree_ops.push(quote! {
            __euv_n
                .get_mut_handlers()
                .set_on_blur(::core::option::Option::Some(__euv_on_blur));
        });
    }
    if let Some(props_expr) = a11y_full {
        pre_lock_stmts.push(
            quote_spanned! {props_expr.span()=> let __euv_a11y: ::euv::A11yProps = #props_expr; },
        );
        sync_tree_ops.push(quote! {
            __euv_n.set_a11y(::core::option::Option::Some(__euv_a11y));
        });
    } else if has_individual_a11y {
        let role_expr: proc_macro2::TokenStream = match a11y_role {
            Some(r) => quote_spanned! {r.span()=> #r },
            None => quote! { ::euv::A11yRole::Group },
        };
        let label_expr: proc_macro2::TokenStream = match a11y_label {
            Some(l) => quote! { ::euv::into_text(#l) },
            None => quote! { ::std::string::String::new() },
        };
        let hint_stmt: proc_macro2::TokenStream = match a11y_hint {
            Some(h) => quote! { __euv_a11y.set_hint(::euv::into_text(#h)); },
            None => quote! {},
        };
        let val_stmt: proc_macro2::TokenStream = match a11y_value {
            Some(v) => quote! { __euv_a11y.set_value(::euv::into_text(#v)); },
            None => quote! {},
        };
        let dis_stmt: proc_macro2::TokenStream = match a11y_disabled {
            Some(d) => quote! { __euv_a11y.set_disabled(#d); },
            None => quote! {},
        };
        let chk_stmt: proc_macro2::TokenStream = match a11y_checked {
            Some(c) => quote! { __euv_a11y.set_checked(#c); },
            None => quote! {},
        };
        let build_a11y: proc_macro2::TokenStream = quote! {
            let mut __euv_a11y: ::euv::A11yProps = ::euv::A11yProps::new(#role_expr, #label_expr);
            #hint_stmt
            #val_stmt
            #dis_stmt
            #chk_stmt
        };
        pre_lock_stmts.push(build_a11y);
        sync_tree_ops.push(quote! {
            __euv_n.set_a11y(::core::option::Option::Some(__euv_a11y));
        });
    }
    let mut async_post_stmts: Vec<proc_macro2::TokenStream> = Vec::new();
    if let Some(ref_target) = node_ref {
        async_post_stmts.push(quote_spanned! {ref_target.span()=>
            ::euv::NodeRefTarget::bind_node_ref(&mut (#ref_target), #node_ident);
        });
    }
    if let Some(cb) = bind_style {
        async_post_stmts
            .push(quote_spanned! {cb.span()=> ::euv::bind_style_current(#node_ident, #cb); });
    }
    if let Some(cb) = bind_children {
        async_post_stmts
            .push(quote_spanned! {cb.span()=> ::euv::bind_children_current(#node_ident, #cb); });
    }
    let has_children: bool = tag_name != TAG_TEXT
        && tag_name != TAG_SLOT
        && tag_name != TAG_PAGE_SLOT
        && !elem.children.is_empty();
    if sync_tree_ops.is_empty() && async_post_stmts.is_empty() && !has_children {
        return quote! {{
            #(#schema_refs)*
            #node_creation
        }};
    }
    let direct_create_parts: Option<(proc_macro2::TokenStream, proc_macro2::TokenStream)> =
        if !sync_tree_ops.is_empty() && bind_style.is_none() {
            match tag_name.as_str() {
                TAG_VIEW | TAG_ROW | TAG_COLUMN | TAG_GRID => Some((
                    quote! { let __euv_s: ::euv::Style = #style_expr; },
                    quote! { __euv_tree.create_view(__euv_s) },
                )),
                TAG_SCROLL => Some((
                    quote! { let __euv_s: ::euv::Style = #style_expr; },
                    quote! { __euv_tree.create_scroll_view(__euv_s) },
                )),
                TAG_PORTAL => Some((
                    quote! { let __euv_s: ::euv::Style = #style_expr; },
                    quote! { __euv_tree.create_portal(__euv_s) },
                )),
                TAG_FRAGMENT => Some((quote! {}, quote! { __euv_tree.create_fragment() })),
                TAG_TEXT => match elem.children.first() {
                    None => Some((
                        quote! { let __euv_s: ::euv::Style = #style_expr; },
                        quote! { __euv_tree.create_text(::std::string::String::new(), __euv_s) },
                    )),
                    Some(ViewNode::StaticText(lit)) => Some((
                        quote_spanned! {lit.span()=>
                            let __euv_txt: ::std::string::String = ::euv::into_text(#lit);
                            let __euv_s: ::euv::Style = #style_expr;
                        },
                        quote! { __euv_tree.create_text(__euv_txt, __euv_s) },
                    )),
                    _ => None,
                },
                TAG_INPUT => {
                    let val_expr: proc_macro2::TokenStream = match input_value {
                        Some(v) => quote! { ::euv::into_text(#v) },
                        None => quote! { ::std::string::String::new() },
                    };
                    let ph_expr: proc_macro2::TokenStream = match input_placeholder {
                        Some(p) => quote! { ::euv::into_text(#p) },
                        None => quote! { ::std::string::String::new() },
                    };
                    let caret_expr: proc_macro2::TokenStream = match input_caret {
                        Some(c) => quote! { #c },
                        None => quote! { 0usize },
                    };
                    let pw_expr: proc_macro2::TokenStream = match input_password {
                        Some(pw) => quote! { #pw },
                        None => quote! { false },
                    };
                    let ml_expr: proc_macro2::TokenStream = match input_multiline {
                        Some(ml) => quote! { #ml },
                        None => quote! { false },
                    };
                    let dis_expr: proc_macro2::TokenStream = match input_disabled {
                        Some(d) => quote! { #d },
                        None => quote! { false },
                    };
                    Some((
                        quote! {
                            let __euv_inp: ::euv::InputNodeState = ::euv::InputNodeState::new(
                                #val_expr, #ph_expr, #caret_expr, #pw_expr, #ml_expr, #dis_expr,
                            );
                            let __euv_s: ::euv::Style = #style_expr;
                        },
                        quote! { __euv_tree.create_input(__euv_inp, __euv_s) },
                    ))
                }
                TAG_IMAGE => image_source.map(|src: &Expr| {
                    (
                        quote_spanned! {src.span()=>
                            let __euv_img = #src;
                            let __euv_s: ::euv::Style = #style_expr;
                        },
                        quote! { __euv_tree.create_image(__euv_img, __euv_s) },
                    )
                }),
                TAG_CANVAS => canvas_painter.map(|painter: &Expr| {
                    let wrapped_painter: proc_macro2::TokenStream = wrap_canvas_painter(painter);
                    match canvas_caching {
                        Some(caching_expr) => (
                            quote! {
                                let __euv_s: ::euv::Style = #style_expr;
                                let __euv_caching: ::euv::CanvasCaching = #caching_expr;
                                let __euv_cb: ::euv::CanvasDrawCallback = #wrapped_painter;
                            },
                            quote! {
                                __euv_tree.create_canvas_with_caching(
                                    __euv_s,
                                    __euv_caching,
                                    __euv_cb,
                                )
                            },
                        ),
                        None => (
                            quote! {
                                let __euv_s: ::euv::Style = #style_expr;
                                let __euv_cb: ::euv::CanvasDrawCallback = #wrapped_painter;
                            },
                            quote! { __euv_tree.create_canvas(__euv_s, __euv_cb) },
                        ),
                    }
                }),
                _ => None,
            }
        } else {
            None
        };
    let children_stmts: proc_macro2::TokenStream = if has_children {
        expand_children_into(&node_ident, &elem.children)
    } else {
        quote! {}
    };
    if let Some((create_prep, create_in_tree)) = direct_create_parts {
        return quote! {{
            #(#schema_refs)*
            #create_prep
            #(#pre_lock_stmts)*
            let #node_ident: ::euv::NodeId = ::euv::with_current_context(
                |__euv_ctx: &::euv::Context| {
                    __euv_ctx.get_scene().with_write(
                        |__euv_tree: &mut ::euv::SceneTree| {
                            let __euv_id: ::euv::NodeId = #create_in_tree;
                            if let ::core::option::Option::Some(__euv_n) =
                                __euv_tree.get_node_mut(__euv_id)
                            {
                                #(#sync_tree_ops)*
                            }
                            __euv_id
                        },
                        ::euv::NodeId::default(),
                    )
                },
            );
            #(#async_post_stmts)*
            #children_stmts
            #node_ident
        }};
    }
    let sync_post_block: proc_macro2::TokenStream = if sync_tree_ops.is_empty() {
        quote! {}
    } else {
        quote! {
            #(#pre_lock_stmts)*
            ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                __euv_ctx.get_scene().with_write(
                    |__euv_tree: &mut ::euv::SceneTree| {
                        if let ::core::option::Option::Some(__euv_n) =
                            __euv_tree.get_node_mut(#node_ident)
                        {
                            #(#sync_tree_ops)*
                        }
                    },
                    (),
                );
            });
        }
    };
    quote! {{
        #(#schema_refs)*
        let #node_ident: ::euv::NodeId = #node_creation;
        #(#async_post_stmts)*
        #sync_post_block
        #children_stmts
        #node_ident
    }}
}

/// Wraps a `view!` UI event callback expression into a `::euv::UiEventHandler` while preserving closure parameter type inference.
///
/// # Arguments
///
/// - `&Expr` - User event callback expression.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Typed `::euv::UiEventHandler` construction expression.
fn wrap_ui_event_handler(cb: &Expr) -> proc_macro2::TokenStream {
    quote_spanned! {cb.span()=>
        {
            /// Wraps a user event closure into a `::euv::UiEventHandler`.
            ///
            /// # Arguments
            ///
            /// - `__EuvF` - User event callback closure.
            ///
            /// # Returns
            ///
            /// - `::euv::UiEventHandler` - Boxed shared event handler.
            fn __euv_wrap_ev<__EuvF>(__euv_f: __EuvF) -> ::euv::UiEventHandler
            where
                __EuvF: ::core::ops::FnMut(&::euv::UiEvent) + 'static,
            {
                ::std::rc::Rc::new(::std::cell::RefCell::new(__euv_f))
            }
            __euv_wrap_ev(#cb)
        }
    }
}

/// Wraps a `view!` canvas painter callback expression into a `::euv::CanvasDrawCallback` while preserving closure parameter type inference.
///
/// # Arguments
///
/// - `&Expr` - User canvas painter expression.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Typed `::euv::CanvasDrawCallback` construction expression.
fn wrap_canvas_painter(painter: &Expr) -> proc_macro2::TokenStream {
    quote_spanned! {painter.span()=>
        {
            /// Wraps a user canvas painter closure into a `::euv::CanvasDrawCallback`.
            ///
            /// # Arguments
            ///
            /// - `__EuvF` - User canvas painter closure.
            ///
            /// # Returns
            ///
            /// - `::euv::CanvasDrawCallback` - Boxed shared canvas painter.
            fn __euv_wrap_canvas<__EuvF>(__euv_f: __EuvF) -> ::euv::CanvasDrawCallback
            where
                __EuvF: ::core::ops::FnMut(::euv::Rect, &mut ::euv::DisplayList) + 'static,
            {
                ::std::rc::Rc::new(::std::cell::RefCell::new(__euv_f))
            }
            __euv_wrap_canvas(#painter)
        }
    }
}

/// Builds the `::euv::DynamicBuilderFn` fallback closure for `slot` and `page_slot` elements.
///
/// # Arguments
///
/// - `Option<&Expr>` - Optional explicit `fallback:` closure expression.
/// - `&[ViewNode]` - Inline fallback children declared inside the slot block.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded `Rc::new(...)` builder closure.
fn build_slot_fallback(
    explicit_fallback: Option<&Expr>,
    children: &[ViewNode],
) -> proc_macro2::TokenStream {
    if let Some(fb) = explicit_fallback {
        return quote_spanned! {fb.span()=> ::std::rc::Rc::new(#fb) };
    }
    if children.is_empty() {
        return quote! {
            ::std::rc::Rc::new(move || -> ::euv::NodeId {
                ::euv::with_current_context(|__euv_ctx: &::euv::Context| {
                    __euv_ctx.get_scene().with_write(
                        |__euv_tree: &mut ::euv::SceneTree| {
                            __euv_tree.create_view(::euv::Style::default())
                        },
                        ::euv::NodeId::default(),
                    )
                })
            })
        };
    }
    if children.len() == 1 && is_single_node_expr(&children[0]) {
        let single: proc_macro2::TokenStream = expand_single_node(&children[0]);
        return quote! {
            ::std::rc::Rc::new(move || -> ::euv::NodeId {
                #single
            })
        };
    }
    let fb_root: Ident = Ident::new(IDENT_FB_ROOT, Span::call_site());
    let attach: proc_macro2::TokenStream = expand_children_into(&fb_root, children);
    quote! {
        ::std::rc::Rc::new(move || -> ::euv::NodeId {
            let mut __euv_fb_style: ::euv::Style = ::euv::Style::default();
            __euv_fb_style
                .get_mut_layout()
                .set_flex_direction(::euv::FlexDirection::Column)
                .set_width(::euv::Length::Percent(100.0));
            let #fb_root: ::euv::NodeId = ::euv::with_current_context(
                |__euv_ctx: &::euv::Context| {
                    __euv_ctx.get_scene().with_write(
                        |__euv_tree: &mut ::euv::SceneTree| __euv_tree.create_view(__euv_fb_style),
                        ::euv::NodeId::default(),
                    )
                },
            );
            #attach
            #fb_root
        })
    }
}
