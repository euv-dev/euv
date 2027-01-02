use super::*;

/// Verifies whether `raw` extends `prev` as an exact incremental append prefix using SIMD-accelerated slice equality.
///
/// # Arguments
///
/// - `&str` - Incoming full Markdown buffer.
/// - `&str` - Previously parsed Markdown buffer.
///
/// # Returns
///
/// - `bool` - `true` when `raw` matches `prev` as an exact appendable prefix.
#[must_use]
pub(crate) fn is_incremental_prefix_match(raw: &str, prev: &str) -> bool {
    let prev_len: usize = prev.len();
    if prev_len == 0 {
        return true;
    }
    if raw.len() < prev_len || !raw.is_char_boundary(prev_len) {
        return false;
    }
    let _: usize = SMD_PREFIX_EXACT_MAX_BYTES;
    raw.as_bytes()[..prev_len] == *prev.as_bytes()
}

/// Classifies an inline AST span eligible for zero-teardown in-place formatted paragraph tail updates.
///
/// # Arguments
///
/// - `&StreamingMdInline` - Candidate trailing inline span.
///
/// # Returns
///
/// - `Option<(FormattedTailSpanKind, &str)>` - Span styling category and raw text slice when patchable.
#[must_use]
pub(crate) fn classify_formatted_tail_inline(
    span: &StreamingMdInline,
) -> Option<(FormattedTailSpanKind, &str)> {
    match span {
        StreamingMdInline::Text(s) => Some((FormattedTailSpanKind::Text, s.as_str())),
        StreamingMdInline::Bold(s) => Some((FormattedTailSpanKind::Bold, s.as_str())),
        StreamingMdInline::Italic(s) => Some((FormattedTailSpanKind::Italic, s.as_str())),
        StreamingMdInline::BoldItalic(s) => Some((FormattedTailSpanKind::BoldItalic, s.as_str())),
        StreamingMdInline::Underline(s) => Some((FormattedTailSpanKind::Underline, s.as_str())),
        StreamingMdInline::Strike(s) => Some((FormattedTailSpanKind::Strike, s.as_str())),
        _ => None,
    }
}

/// Extracts concatenated plain paragraph text when `tail_blocks` is a single unformatted text paragraph.
///
/// # Arguments
///
/// - `&[StreamingMdBlock]` - Active healed tail block slice.
///
/// # Returns
///
/// - `Option<String>` - Flattened plain paragraph text when all inlines are plain text spans.
#[must_use]
pub(crate) fn extract_plain_tail_paragraph(tail_blocks: &[StreamingMdBlock]) -> Option<String> {
    if tail_blocks.len() != 1 {
        return None;
    }
    let StreamingMdBlockKind::Paragraph(inlines) = tail_blocks[0].get_kind() else {
        return None;
    };
    if !inlines
        .iter()
        .all(|sp: &StreamingMdInline| matches!(sp, StreamingMdInline::Text(_)))
    {
        return None;
    }
    let total_len: usize = inlines
        .iter()
        .map(|sp: &StreamingMdInline| match sp {
            StreamingMdInline::Text(s) => s.len(),
            _ => 0,
        })
        .sum();
    let mut buf: String = String::with_capacity(total_len);
    for sp in inlines.iter() {
        if let StreamingMdInline::Text(s) = sp {
            buf.push_str(s.as_str());
        }
    }
    Some(buf)
}

/// Evaluates whether the active `LiveTailSlot` can absorb `tail_blocks` in place without remounting tail nodes.
///
/// # Arguments
///
/// - `&LiveTailSlot` - Currently mounted patchable tail slot.
/// - `&[StreamingMdBlock]` - Newly computed healed tail blocks.
///
/// # Returns
///
/// - `Option<TailUpdatePlan>` - In-place patch plan when compatible, or `None` to trigger a remount.
#[must_use]
pub(crate) fn try_plan_in_place_tail_update(
    slot: &LiveTailSlot,
    tail_blocks: &[StreamingMdBlock],
) -> Option<TailUpdatePlan> {
    if tail_blocks.len() != 1 {
        return None;
    }
    match (slot, tail_blocks[0].get_kind()) {
        (LiveTailSlot::PlainParagraph { text_node }, StreamingMdBlockKind::Paragraph(_)) => {
            let next_text: String = extract_plain_tail_paragraph(tail_blocks)?;
            Some(TailUpdatePlan::PatchPlainParagraph {
                text_node: *text_node,
                next_text,
            })
        }
        (
            LiveTailSlot::FormattedParagraph {
                row_node,
                last_text_node,
                prefix_inlines,
                last_kind,
                prev_span_text,
                prev_last_piece,
            },
            StreamingMdBlockKind::Paragraph(inlines),
        ) => {
            let expected_len: usize = prefix_inlines.len() + 1;
            if inlines.len() != expected_len || prev_last_piece.is_empty() {
                return None;
            }
            if inlines[..prefix_inlines.len()] != prefix_inlines[..] {
                return None;
            }
            let (next_kind, next_span_text): (FormattedTailSpanKind, &str) =
                classify_formatted_tail_inline(inlines.last()?)?;
            if next_kind != *last_kind || next_span_text.is_empty() {
                return None;
            }
            let prefix_keep_len: usize = prev_span_text.len().saturating_sub(prev_last_piece.len());
            if !prev_span_text.is_char_boundary(prefix_keep_len)
                || !next_span_text.is_char_boundary(prefix_keep_len)
                || next_span_text.len() < prefix_keep_len
                || !next_span_text
                    .as_bytes()
                    .starts_with(&prev_span_text.as_bytes()[..prefix_keep_len])
            {
                return None;
            }
            let tail_src: &str = &next_span_text[prefix_keep_len..];
            if tail_src.is_empty() {
                return None;
            }
            let tail_pieces: Vec<String> = split_inline_wrap_pieces(tail_src);
            if tail_pieces.is_empty() {
                return None;
            }
            let updated_last_piece: Option<String> = if tail_pieces[0] != *prev_last_piece {
                Some(tail_pieces[0].clone())
            } else {
                None
            };
            let appended_pieces: Vec<String> = if tail_pieces.len() > 1 {
                tail_pieces[1..].to_vec()
            } else {
                Vec::new()
            };
            let next_last_piece: String = tail_pieces
                .last()
                .cloned()
                .unwrap_or_else(|| prev_last_piece.clone());
            Some(TailUpdatePlan::PatchFormattedParagraph {
                row_node: *row_node,
                last_text_node: *last_text_node,
                updated_last_piece,
                appended_pieces,
                prefix_keep_len,
                tail_source: tail_src.to_string(),
                next_last_piece,
            })
        }
        (
            LiveTailSlot::OpenCodeFence {
                code_text_node,
                live_code_buf,
                language,
                title,
                highlight_lines,
            },
            StreamingMdBlockKind::CodeFence {
                language: next_lang,
                title: next_title,
                highlight_lines: next_hl,
                code: next_code,
                is_streaming_open: true,
            },
        ) => {
            if language == next_lang && title == next_title && highlight_lines == next_hl {
                Some(TailUpdatePlan::PatchOpenCodeFence {
                    code_text_node: *code_text_node,
                    live_code_buf: Rc::clone(live_code_buf),
                    next_code: next_code.clone(),
                })
            } else {
                None
            }
        }
        (
            LiveTailSlot::OpenThinking { body_text_node },
            StreamingMdBlockKind::Thinking {
                content,
                is_open: true,
                ..
            },
        ) => Some(TailUpdatePlan::PatchOpenThinking {
            body_text_node: *body_text_node,
            next_content: content.clone(),
        }),
        (
            LiveTailSlot::Heading {
                row_node,
                text_node,
                level,
            },
            StreamingMdBlockKind::Heading {
                level: next_level,
                text,
                inlines,
            },
        ) if *next_level == *level
            && (inlines.is_empty()
                || inlines
                    .iter()
                    .all(|sp: &StreamingMdInline| matches!(sp, StreamingMdInline::Text(_)))) =>
        {
            Some(TailUpdatePlan::PatchHeading {
                row_node: *row_node,
                text_node: *text_node,
                next_text: text.clone(),
            })
        }
        _ => None,
    }
}

/// Formats the header label for a collapsible `<think>` reasoning block.
///
/// # Arguments
///
/// - `bool` - `true` while the reasoning block is still streaming open.
/// - `u64` - Recorded elapsed duration in milliseconds.
///
/// # Returns
///
/// - `String` - Human-readable status heading (`"Thinking..."` or `"Thought for X.Xs"`).
#[must_use]
pub(crate) fn format_thinking_header(is_open: bool, elapsed_ms: u64) -> String {
    if is_open {
        if elapsed_ms >= 100 {
            let secs: f32 = (elapsed_ms as f32) / 1000.0;
            return format!("{SMD_LABEL_THINKING} ({secs:.1}s)");
        }
        return SMD_LABEL_THINKING.to_string();
    }
    if elapsed_ms > 0 {
        let secs: f32 = (elapsed_ms as f32) / 1000.0;
        return format!("{SMD_LABEL_THOUGHT_FOR}{secs:.1}s");
    }
    SMD_LABEL_THOUGHT_PROCESS.to_string()
}

/// Converts a `StreamingMdInline` span into an `EuvMarkdownInline` span when no citation or structured inline math widget is needed.
///
/// # Arguments
///
/// - `&StreamingMdInline` - Source streaming inline AST span.
///
/// # Returns
///
/// - `EuvMarkdownInline` - Equivalent standard Markdown inline span.
fn to_standard_inline(span: &StreamingMdInline) -> EuvMarkdownInline {
    match span {
        StreamingMdInline::Text(val) => EuvMarkdownInline::Text(val.clone()),
        StreamingMdInline::Bold(val) => EuvMarkdownInline::Bold(val.clone()),
        StreamingMdInline::Italic(val) => EuvMarkdownInline::Italic(val.clone()),
        StreamingMdInline::BoldItalic(val) => EuvMarkdownInline::BoldItalic(val.clone()),
        StreamingMdInline::Underline(val) => EuvMarkdownInline::Text(val.clone()),
        StreamingMdInline::Strike(val) => EuvMarkdownInline::Strike(val.clone()),
        StreamingMdInline::Highlight(val) => EuvMarkdownInline::Text(val.clone()),
        StreamingMdInline::Kbd(val) => EuvMarkdownInline::Code(val.clone()),
        StreamingMdInline::Sup(val) => EuvMarkdownInline::Text(val.clone()),
        StreamingMdInline::Sub(val) => EuvMarkdownInline::Text(val.clone()),
        StreamingMdInline::Code(val) => EuvMarkdownInline::Code(val.clone()),
        StreamingMdInline::InlineMath(val) => EuvMarkdownInline::Math(format_latex_math(val)),
        StreamingMdInline::Link { label, url } => EuvMarkdownInline::Link {
            label: label.clone(),
            url: url.clone(),
        },
        StreamingMdInline::Image { alt, url } => EuvMarkdownInline::Image {
            alt: alt.clone(),
            url: url.clone(),
        },
        StreamingMdInline::Citation(idx) => EuvMarkdownInline::Text(format!("[{idx}]")),
        StreamingMdInline::FootnoteRef(id) => EuvMarkdownInline::FootnoteRef(id.clone()),
        StreamingMdInline::HardBreak => EuvMarkdownInline::HardBreak,
    }
}

/// Resolves the theme-adaptive highlight pill background and high-contrast foreground colors.
///
/// # Arguments
///
/// - `ThemeTokens` - Active theme tokens.
///
/// # Returns
///
/// - `(Color, Color)` - Highlight background and foreground colors.
fn resolve_highlight_colors(tokens: ThemeTokens) -> (Color, Color) {
    match tokens.get_mode() {
        ThemeMode::Dark => (Color::rgba(133, 77, 14, 220), Color::rgb(254, 249, 195)),
        ThemeMode::Light => (Color::rgba(254, 240, 138, 235), Color::rgb(66, 32, 6)),
    }
}

/// Mounts a heading block (`H1`–`H6`) featuring a stretched 4px primary accent bar on `H1`/`H2` and rich inline span rendering.
///
/// # Arguments
///
/// - `u8` - Heading depth (`1..=6`).
/// - `&str` - Heading plain text.
/// - `&[StreamingMdInline]` - Parsed inline spans inside the heading.
/// - `ThemeTokens` - Active theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted heading node handle.
pub(crate) fn mount_streaming_heading(
    level: u8,
    text: &str,
    inlines: &[StreamingMdInline],
    tokens: ThemeTokens,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let geom: ThemeGeometry = live_tok.get_geometry();
    let bg_surface: SurfaceColors = palette.surface(SurfaceRole::Background);
    let font_size: f32 = match level {
        1 => 22.0,
        2 => 18.0,
        3 => 16.0,
        4 => 14.5,
        _ => 13.5,
    };
    let show_bar: bool = level <= 2;
    let heading_label: String = text.to_string();
    let row_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_XS, 0.0, SPACE_XS, 0.0))
    };
    let bar_st: Style = style! {
        Width::Size(Length::Number(SMD_HEADING_BAR_WIDTH))
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::Shrink(FlexFactor::None)
        Paint::Background(palette.get_primary())
        Paint::Radius(Length::Number(RADIUS_PILL))
    };
    let is_plain: bool = inlines.is_empty()
        || inlines
            .iter()
            .all(|sp: &StreamingMdInline| matches!(sp, StreamingMdInline::Text(_)));
    if is_plain {
        let text_st: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(font_size))
            Text::Weight(FontWeight::Bold)
            Text::Color(bg_surface.get_fg())
            Text::Overflow(TextOverflow::Wrap)
        };
        return view! {
            row {
                style: row_st
                role: A11yRole::Heading
                a11y_label: heading_label.clone()
                if show_bar {
                    view {
                        style: bar_st
                    }
                }
                text {
                    style: text_st
                    { heading_label }
                }
            }
        };
    }
    let mut ctx: Context = Context::current();
    let wrap_st: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::RowGap(Length::Number(2.0))
    };
    let (hl_bg, hl_fg): (Color, Color) = resolve_highlight_colors(live_tok);
    let mut span_nodes: Vec<NodeId> = Vec::with_capacity(inlines.len());
    for span in inlines.iter() {
        match span {
            StreamingMdInline::Code(snippet) => {
                span_nodes.push(EuvMarkdownInlineCode::new(snippet.clone(), tokens).mount());
            }
            StreamingMdInline::Highlight(val) => {
                let pill_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Space::Padding(Edges::symmetric(1.0, 5.0))
                    Paint::Background(hl_bg)
                    Paint::Radius(Length::Number(geom.get_radius_sm()))
                };
                let txt_st: Style = style! {
                    Text::Size(Length::Number(font_size))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(hl_fg)
                };
                let s: String = val.clone();
                span_nodes.push(view! {
                    view {
                        style: pill_st
                        text {
                            style: txt_st
                            { s }
                        }
                    }
                });
            }
            StreamingMdInline::Italic(val) | StreamingMdInline::BoldItalic(val) => {
                for piece in split_inline_wrap_pieces(val.as_str()).into_iter() {
                    let mut st: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(font_size))
                        Text::Weight(FontWeight::Bold)
                        Text::Color(bg_surface.get_fg())
                    };
                    let _: &mut TextStyle = st
                        .get_mut_text()
                        .set_italic(true)
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    span_nodes.push(view! {
                        text {
                            style: st
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Text(val)
            | StreamingMdInline::Bold(val)
            | StreamingMdInline::Underline(val)
            | StreamingMdInline::Strike(val)
            | StreamingMdInline::Kbd(val)
            | StreamingMdInline::Sup(val)
            | StreamingMdInline::Sub(val)
            | StreamingMdInline::InlineMath(val) => {
                for piece in split_inline_wrap_pieces(val.as_str()).into_iter() {
                    let mut st: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(font_size))
                        Text::Weight(FontWeight::Bold)
                        Text::Color(bg_surface.get_fg())
                    };
                    let _: &mut TextStyle = st
                        .get_mut_text()
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    span_nodes.push(view! {
                        text {
                            style: st
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Link { label, .. } => {
                for piece in split_inline_wrap_pieces(label.as_str()).into_iter() {
                    let mut st: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(font_size))
                        Text::Weight(FontWeight::Bold)
                        Text::Color(palette.get_primary())
                    };
                    let _: &mut TextStyle = st
                        .get_mut_text()
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    span_nodes.push(view! {
                        text {
                            style: st
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Citation(idx) => {
                let st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number((font_size * 0.78).max(11.0)))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(palette.get_primary())
                };
                let s: String = format!("[{idx}]");
                span_nodes.push(view! {
                    text {
                        style: st
                        { s }
                    }
                });
            }
            StreamingMdInline::FootnoteRef(id) => {
                let st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number((font_size * 0.78).max(11.0)))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(palette.get_primary())
                };
                let s: String = format!("[^{id}]");
                span_nodes.push(view! {
                    text {
                        style: st
                        { s }
                    }
                });
            }
            StreamingMdInline::Image { alt, .. } => {
                let st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number(font_size))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(bg_surface.get_fg())
                };
                let s: String = alt.clone();
                span_nodes.push(view! {
                    text {
                        style: st
                        { s }
                    }
                });
            }
            StreamingMdInline::HardBreak => {}
        }
    }
    let mut wrap_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        row {
            style: row_st
            role: A11yRole::Heading
            a11y_label: heading_label
            if show_bar {
                view {
                    style: bar_st
                }
            }
            row {
                node_ref: wrap_node
                style: wrap_st
            }
        }
    };
    if !span_nodes.is_empty() {
        ctx.append_many(wrap_node, span_nodes.as_slice());
    }
    root
}

/// Mounts a collapsible `<details><summary>...</summary>...</details>` disclosure card with interactive Show/Hide toggle.
///
/// # Arguments
///
/// - `&str` - Summary label.
/// - `&str` - Disclosure body Markdown.
/// - `bool` - Initial expanded state.
/// - `ThemeTokens` - Active theme tokens.
/// - `Option<Signal<Vec<CitationSource>>>` - Optional citation sources.
/// - `Signal<Option<usize>>` - Selected citation index.
/// - `&StreamingRenderCallbacks` - Render callbacks.
///
/// # Returns
///
/// - `NodeId` - Mounted disclosure card node.
pub(crate) fn mount_details_card(
    summary: &str,
    body: &str,
    is_open: bool,
    tokens: ThemeTokens,
    citations: Option<Signal<Vec<CitationSource>>>,
    selected_citation: Signal<Option<usize>>,
    callbacks: &StreamingRenderCallbacks,
) -> NodeId {
    let ctx: Context = Context::current();
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let geom: ThemeGeometry = live_tok.get_geometry();
    let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
    let expanded_sig: Signal<bool> = Signal::new(is_open);
    let summary_text: String = if summary.is_empty() {
        "Details".to_string()
    } else {
        summary.to_string()
    };
    let toggle_label: String = if is_open {
        SMD_BTN_COLLAPSE.to_string()
    } else {
        SMD_BTN_EXPAND.to_string()
    };
    let card_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(card_surf.get_bg())
        Paint::Border(Border::new(geom.get_border_width(), card_surf.get_border()))
        Paint::Radius(Length::Number(geom.get_radius_md()))
    };
    let head_row_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let title_st: Style = style! {
        Flex::Grow(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(card_surf.get_fg())
        Text::Overflow(TextOverflow::Wrap)
    };
    let body_wrap_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::Display(if is_open { Display::Flex } else { Display::None })
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, SPACE_SM))
    };
    let toggle_btn_node: NodeId = EuvButton::new(toggle_label, tokens)
        .ghost()
        .small()
        .on_click(move |_: &Event| {
            let cur: bool = expanded_sig.get_untracked();
            let _: bool = expanded_sig.set_if_changed(!cur);
        })
        .mount();
    let body_inlines: Vec<StreamingMdInline> = parse_streaming_inlines(body);
    let body_content_node: NodeId = mount_streaming_paragraph(
        body_inlines.as_slice(),
        tokens,
        citations,
        selected_citation,
        callbacks,
    );
    let mut body_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            style: card_st
            role: A11yRole::Region
            a11y_label: SMD_A11Y_DETAILS.to_string()
            row {
                style: head_row_st
                text {
                    style: title_st
                    { summary_text }
                }
                { toggle_btn_node }
            }
            column {
                node_ref: body_node
                style: body_wrap_st
                { body_content_node }
            }
        }
    };
    let handle: SceneHandle = ctx.get_scene().clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let show_body: bool = expanded_sig.get();
            let next_btn_lbl: &'static str = if show_body {
                SMD_BTN_COLLAPSE
            } else {
                SMD_BTN_EXPAND
            };
            handle.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(body_node) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if show_body {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(body_node, dirty_layout_sub | DIRTY_PAINT);
                    }
                    if let Some(lbl_child) = tree.first_child(toggle_btn_node)
                        && let Some(lbl_node) = tree.get_node_mut(lbl_child)
                    {
                        let _: &mut SceneNode =
                            lbl_node.set_kind(NodeKind::Text(next_btn_lbl.to_string()));
                        tree.mark_dirty(lbl_child, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, scope);
        },
        (),
    );
    root
}

/// Mounts a collapsible `<think>...</think>` reasoning trace card with an isolated leaf timer effect when streaming open.
///
/// # Arguments
///
/// - `&str` - Accumulated reasoning text.
/// - `bool` - `true` while reasoning is still open.
/// - `u64` - Recorded elapsed duration in milliseconds.
/// - `Option<Signal<u64>>` - Optional live elapsed timer signal bound solely to the open header text leaf.
/// - `ThemeTokens` - Active theme tokens.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted card root and reasoning body text leaf handle.
pub(crate) fn mount_thinking_card_live(
    content: &str,
    is_open: bool,
    elapsed_ms: u64,
    thinking_ms_sig: Option<Signal<u64>>,
    tokens: ThemeTokens,
) -> (NodeId, NodeId) {
    let ctx: Context = Context::current();
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let geom: ThemeGeometry = live_tok.get_geometry();
    let muted_surf: SurfaceColors = palette.surface(SurfaceRole::Muted);
    let expanded_sig: Signal<bool> = Signal::new(is_open);
    let init_elapsed_ms: u64 = if is_open {
        thinking_ms_sig
            .map(|sig: Signal<u64>| sig.get_untracked())
            .unwrap_or(elapsed_ms)
    } else {
        elapsed_ms
    };
    let header_title: String = format_thinking_header(is_open, init_elapsed_ms);
    let body_text: String = content.to_string();
    let toggle_label: String = if is_open {
        SMD_BTN_COLLAPSE.to_string()
    } else {
        SMD_BTN_EXPAND.to_string()
    };
    let card_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(muted_surf.get_bg())
        Paint::Border(Border::new(geom.get_border_width(), muted_surf.get_border()))
        Paint::Radius(Length::Number(geom.get_radius_md()))
    };
    let head_row_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let title_wrap_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Stretch)
        Flex::Grow(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let bar_st: Style = style! {
        Width::Size(Length::Number(SMD_HEADING_BAR_WIDTH))
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::Shrink(FlexFactor::None)
        Paint::Background(palette.get_primary())
        Paint::Radius(Length::Number(RADIUS_PILL))
    };
    let title_st: Style = style! {
        Flex::Grow(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::AlignSelf(AlignSelf::Center)
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(muted_surf.get_fg())
    };
    let body_wrap_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::Display(Display::Flex)
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, SPACE_MD))
    };
    let body_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(palette.get_muted_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let toggle_btn_node: NodeId = EuvButton::new(toggle_label, tokens)
        .ghost()
        .small()
        .on_click(move |_: &Event| {
            let cur: bool = expanded_sig.get_untracked();
            let _: bool = expanded_sig.set_if_changed(!cur);
        })
        .mount();
    let mut header_text_node: NodeId = NodeId::default();
    let mut body_node: NodeId = NodeId::default();
    let mut body_text_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            style: card_st
            role: A11yRole::Region
            a11y_label: SMD_A11Y_THINKING.to_string()
            row {
                style: head_row_st
                row {
                    style: title_wrap_st
                    view {
                        style: bar_st
                    }
                    text {
                        node_ref: header_text_node
                        style: title_st
                        { header_title }
                    }
                }
                { toggle_btn_node }
            }
            column {
                node_ref: body_node
                style: body_wrap_st
                text {
                    node_ref: body_text_node
                    style: body_st
                    { body_text }
                }
            }
        }
    };
    let handle: SceneHandle = ctx.get_scene().clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        if is_open && let Some(ms_sig) = thinking_ms_sig {
            let handle_timer: SceneHandle = handle.clone();
            let _: Effect = Effect::new(move || {
                let ms: u64 = ms_sig.get();
                let next_header: String = format_thinking_header(true, ms);
                handle_timer.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(header_text_node) {
                            let unchanged: bool = matches!(
                                node.get_kind(),
                                NodeKind::Text(cur) if cur == &next_header
                            );
                            if !unchanged {
                                let _: &mut SceneNode = node.set_kind(NodeKind::Text(next_header));
                                tree.mark_dirty(
                                    header_text_node,
                                    (DIRTY_TEXT | DIRTY_LAYOUT) | DIRTY_PAINT,
                                );
                            }
                        }
                    },
                    (),
                );
            });
        }
        Effect::new(move || {
            let show_body: bool = expanded_sig.get();
            let next_btn_lbl: &'static str = if show_body {
                SMD_BTN_COLLAPSE
            } else {
                SMD_BTN_EXPAND
            };
            handle.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(body_node) {
                        let _: &mut LayoutStyle = node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if show_body {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(body_node, dirty_layout_sub | DIRTY_PAINT);
                    }
                    if let Some(lbl_child) = tree.first_child(toggle_btn_node)
                        && let Some(lbl_node) = tree.get_node_mut(lbl_child)
                    {
                        let _: &mut SceneNode =
                            lbl_node.set_kind(NodeKind::Text(next_btn_lbl.to_string()));
                        tree.mark_dirty(lbl_child, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, scope);
        },
        (),
    );
    (root, body_text_node)
}

/// Mounts a collapsible `<think>...</think>` reasoning trace card with live status header and expand/collapse toggle.
///
/// # Arguments
///
/// - `&str` - Accumulated reasoning text.
/// - `bool` - `true` while reasoning is still open.
/// - `u64` - Recorded elapsed duration in milliseconds.
/// - `ThemeTokens` - Active theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible reasoning card handle.
pub(crate) fn mount_thinking_card(
    content: &str,
    is_open: bool,
    elapsed_ms: u64,
    tokens: ThemeTokens,
) -> NodeId {
    let (root, _): (NodeId, NodeId) =
        mount_thinking_card_live(content, is_open, elapsed_ms, None, tokens);
    root
}

/// Mounts a lightweight Eva-themed open streaming code block card whose single monospace text leaf updates in place until the closing fence upgrades it to `EuvCodeBlock`.
///
/// # Arguments
///
/// - `&str` - Fence language tag.
/// - `Option<&str>` - Optional fence title or filename label.
/// - `&str` - Current accumulated code body.
/// - `ThemeTokens` - Active theme tokens.
/// - `Option<MarkdownStrCallback>` - Optional copy callback invoked with the live code buffer.
/// - `bool` - Whether the streaming code card starts collapsed.
///
/// # Returns
///
/// - `(NodeId, NodeId, Rc<RefCell<String>>)` - `(root_node, code_text_node, live_code_buf)`.
pub(crate) fn mount_streaming_open_code_card(
    language: &str,
    title: Option<&str>,
    code: &str,
    tokens: ThemeTokens,
    on_copy_opt: Option<MarkdownStrCallback>,
    collapsed_by_default: bool,
) -> (NodeId, NodeId, Rc<RefCell<String>>) {
    let ctx: Context = Context::current();
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let geom: ThemeGeometry = live_tok.get_geometry();
    let header_surf: SurfaceColors = resolve_toolbar_header_surface(palette);
    let eva: CodeThemePalette = CodeThemePalette::resolve(live_tok.get_mode());
    let live_code_buf: Rc<RefCell<String>> = Rc::new(RefCell::new(code.to_string()));
    let collapsed_sig: Signal<bool> = Signal::new(collapsed_by_default);
    let header_label: String = if let Some(fname) = title {
        fname.to_string()
    } else if is_diagram_fence_lang(language) {
        SMD_BADGE_STREAMING_PREVIEW.to_string()
    } else if language.trim().is_empty() {
        SMD_CODE_LABEL_FALLBACK.to_string()
    } else {
        language.to_string()
    };
    let toggle_label: String = if collapsed_by_default {
        SMD_BTN_EXPAND.to_string()
    } else {
        SMD_BTN_COLLAPSE.to_string()
    };
    let card_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Layout::Overflow(Overflow::Hidden)
        Paint::Background(eva.get_background())
        Paint::Border(Border::new(geom.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geom.get_radius_md()))
    };
    let head_row_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
        Paint::Background(header_surf.get_bg())
    };
    let left_row_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let actions_row_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let dot_red_st: Style = style! {
        Width::Size(Length::Number(9.0))
        Height::Size(Length::Number(9.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(palette.get_destructive())
        Paint::Radius(Length::Number(RADIUS_PILL))
    };
    let dot_yellow_st: Style = style! {
        Width::Size(Length::Number(9.0))
        Height::Size(Length::Number(9.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(palette.get_warning())
        Paint::Radius(Length::Number(RADIUS_PILL))
    };
    let dot_green_st: Style = style! {
        Width::Size(Length::Number(9.0))
        Height::Size(Length::Number(9.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Background(palette.get_success())
        Paint::Radius(Length::Number(RADIUS_PILL))
    };
    let badge_st: Style = style! {
        Space::Margin(Edges::new(0.0, 0.0, 0.0, SPACE_XS))
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(header_surf.get_fg())
    };
    let div_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(1.0))
        Layout::Display(if collapsed_by_default { Display::None } else { Display::Flex })
        Paint::Background(palette.get_border())
    };
    let body_wrap_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::Display(if collapsed_by_default { Display::None } else { Display::Flex })
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(eva.get_background())
    };
    let mut code_txt_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(CODE_FONT_SIZE))
        Text::LineHeight(LineHeight::Number(1.62))
        Text::Color(eva.get_foreground())
        Text::Overflow(TextOverflow::Wrap)
    };
    let _: &mut TextStyle = code_txt_st.get_mut_text().set_family(FontFamily::Monospace);
    let toggle_btn_node: NodeId = EuvButton::new(toggle_label, tokens)
        .ghost()
        .small()
        .on_click(move |_: &Event| {
            let cur: bool = collapsed_sig.get_untracked();
            let _: bool = collapsed_sig.set_if_changed(!cur);
        })
        .mount();
    let copy_buf: Rc<RefCell<String>> = Rc::clone(&live_code_buf);
    let copy_btn_node: NodeId =
        EuvButton::new(UiI18nStrings::current().get_copy().to_string(), tokens)
            .ghost()
            .small()
            .on_click(move |_: &Event| {
                let snapshot: Option<String> = copy_buf
                    .try_borrow()
                    .ok()
                    .map(|guard: Ref<'_, String>| guard.clone());
                if let (Some(cb), Some(text_snapshot)) = (&on_copy_opt, snapshot) {
                    cb(text_snapshot.as_str());
                }
            })
            .mount();
    let mut div_node: NodeId = NodeId::default();
    let mut body_node: NodeId = NodeId::default();
    let mut code_text_node: NodeId = NodeId::default();
    let initial_code: String = code.to_string();
    let root: NodeId = view! {
        column {
            style: card_st
            role: A11yRole::Region
            a11y_label: SMD_A11Y_STREAMING_CODE.to_string()
            row {
                style: head_row_st
                row {
                    style: left_row_st
                    view {
                        style: dot_red_st
                    }
                    view {
                        style: dot_yellow_st
                    }
                    view {
                        style: dot_green_st
                    }
                    text {
                        style: badge_st
                        { header_label }
                    }
                }
                row {
                    style: actions_row_st
                    { toggle_btn_node }
                    { copy_btn_node }
                }
            }
            view {
                node_ref: div_node
                style: div_st
            }
            column {
                node_ref: body_node
                style: body_wrap_st
                text {
                    node_ref: code_text_node
                    style: code_txt_st
                    { initial_code }
                }
            }
        }
    };
    let handle: SceneHandle = ctx.get_scene().clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_collapsed: bool = collapsed_sig.get();
            let next_disp: Display = if is_collapsed {
                Display::None
            } else {
                Display::Flex
            };
            let next_btn_lbl: &'static str = if is_collapsed {
                SMD_BTN_EXPAND
            } else {
                SMD_BTN_COLLAPSE
            };
            handle.with_write(
                |tree: &mut SceneTree| {
                    for target_id in [div_node, body_node] {
                        if let Some(node) = tree.get_node_mut(target_id) {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_display(next_disp);
                            let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(target_id, dirty_layout_sub | DIRTY_PAINT);
                        }
                    }
                    if let Some(lbl_child) = tree.first_child(toggle_btn_node)
                        && let Some(lbl_node) = tree.get_node_mut(lbl_child)
                    {
                        let _: &mut SceneNode =
                            lbl_node.set_kind(NodeKind::Text(next_btn_lbl.to_string()));
                        tree.mark_dirty(lbl_child, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, scope);
        },
        (),
    );
    (root, code_text_node, live_code_buf)
}

/// Mounts a rich inline paragraph supporting clickable `[1]` citation chips, vector inline math, links, code pills, and emphasis.
///
/// # Arguments
///
/// - `&[StreamingMdInline]` - Parsed streaming inline spans.
/// - `ThemeTokens` - Active theme tokens.
/// - `Option<Signal<Vec<CitationSource>>>` - Optional reactive citation lookup list.
/// - `Signal<Option<usize>>` - Shared active citation popover selection signal.
/// - `&StreamingRenderCallbacks` - `(on_link_click, on_citation_click, on_copy)`.
///
/// # Returns
///
/// - `NodeId` - Mounted paragraph container handle.
pub(crate) fn mount_streaming_paragraph(
    inlines: &[StreamingMdInline],
    tokens: ThemeTokens,
    citations: Option<Signal<Vec<CitationSource>>>,
    selected_citation: Signal<Option<usize>>,
    callbacks: &StreamingRenderCallbacks,
) -> NodeId {
    let is_plain_text: bool = inlines
        .iter()
        .all(|item: &StreamingMdInline| matches!(item, StreamingMdInline::Text(_)));
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let geom: ThemeGeometry = live_tok.get_geometry();
    let bg_surface: SurfaceColors = palette.surface(SurfaceRole::Background);
    if is_plain_text {
        let mut plain_buf: String = String::new();
        for span in inlines.iter() {
            if let StreamingMdInline::Text(txt) = span {
                plain_buf.push_str(txt.as_str());
            }
        }
        let plain_st: Style = style! {
            Width::Max(Length::Percent(100.0))
            Text::Size(Length::Number(geom.get_font_body()))
            Text::LineHeight(LineHeight::Number(1.45))
            Text::Color(bg_surface.get_fg())
            Text::Overflow(TextOverflow::Wrap)
        };
        return view! {
            text {
                style: plain_st
                { plain_buf }
            }
        };
    }
    let has_special: bool = inlines.iter().any(|item: &StreamingMdInline| {
        matches!(
            item,
            StreamingMdInline::Citation(_)
                | StreamingMdInline::InlineMath(_)
                | StreamingMdInline::Underline(_)
                | StreamingMdInline::Highlight(_)
                | StreamingMdInline::Kbd(_)
                | StreamingMdInline::Sup(_)
                | StreamingMdInline::Sub(_)
        )
    });
    let (on_link_opt, on_citation_opt, _): &StreamingRenderCallbacks = callbacks;
    if !has_special {
        let converted: Vec<EuvMarkdownInline> = inlines.iter().map(to_standard_inline).collect();
        let mut para: EuvMarkdownParagraph = EuvMarkdownParagraph::new(converted, tokens);
        if let Some(link_cb) = on_link_opt {
            let _: &mut EuvMarkdownParagraph = para.set_on_link(Some(Rc::clone(link_cb)));
        }
        let para_node: NodeId = para.mount();
        let para_ctx: Context = Context::current();
        para_ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut is_col: bool = false;
                if let Some(node) = tree.get_node_mut(para_node) {
                    let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                    is_col = layout.get_flex_direction() == FlexDirection::Column;
                    let _: &mut LayoutStyle = layout
                        .set_width(Length::Auto)
                        .set_max_width(Length::Percent(100.0));
                    if is_col {
                        let _: &mut LayoutStyle = layout.set_align_items(AlignItems::Start);
                    }
                }
                if is_col {
                    let line_kids: Vec<NodeId> = tree.children_vec(para_node);
                    for kid_id in line_kids.into_iter() {
                        if let Some(kid_node) = tree.get_node_mut(kid_id) {
                            let _: &mut LayoutStyle = kid_node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Auto)
                                .set_max_width(Length::Percent(100.0));
                        }
                    }
                }
            },
            (),
        );
        return para_node;
    }
    let mut ctx: Context = Context::current();
    let eva: CodeThemePalette = CodeThemePalette::resolve(live_tok.get_mode());
    let flow_st: Style = style! {
        Width::Max(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Visible)
        Space::RowGap(Length::Number(4.0))
        Space::ColumnGap(Length::Number(0.0))
    };
    let root: NodeId = view! {
        row {
            style: flow_st
            role: A11yRole::Group
        }
    };
    let mut child_nodes: Vec<NodeId> = Vec::with_capacity(inlines.len() * 2);
    for span in inlines.iter() {
        match span {
            StreamingMdInline::Text(txt) => {
                for piece in split_inline_wrap_pieces(txt.as_str()).into_iter() {
                    let st: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(geom.get_font_body()))
                        Text::LineHeight(LineHeight::Number(1.45))
                        Text::Color(bg_surface.get_fg())
                    };
                    let mut styled: Style = st;
                    let _: &mut TextStyle = styled
                        .get_mut_text()
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    child_nodes.push(view! {
                        text {
                            style: styled
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Bold(txt) => {
                for piece in split_inline_wrap_pieces(txt.as_str()).into_iter() {
                    let st: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(geom.get_font_body()))
                        Text::LineHeight(LineHeight::Number(1.45))
                        Text::Weight(FontWeight::Bold)
                        Text::Color(bg_surface.get_fg())
                    };
                    let mut styled: Style = st;
                    let _: &mut TextStyle = styled
                        .get_mut_text()
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    child_nodes.push(view! {
                        text {
                            style: styled
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Italic(txt) => {
                for piece in split_inline_wrap_pieces(txt.as_str()).into_iter() {
                    let mut styled: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(geom.get_font_body()))
                        Text::LineHeight(LineHeight::Number(1.45))
                        Text::Color(bg_surface.get_fg())
                    };
                    let _: &mut TextStyle = styled
                        .get_mut_text()
                        .set_italic(true)
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    child_nodes.push(view! {
                        text {
                            style: styled
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::BoldItalic(txt) => {
                for piece in split_inline_wrap_pieces(txt.as_str()).into_iter() {
                    let mut styled: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(geom.get_font_body()))
                        Text::LineHeight(LineHeight::Number(1.45))
                        Text::Weight(FontWeight::Bold)
                        Text::Color(bg_surface.get_fg())
                    };
                    let _: &mut TextStyle = styled
                        .get_mut_text()
                        .set_italic(true)
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    child_nodes.push(view! {
                        text {
                            style: styled
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Underline(txt) => {
                for piece in split_inline_wrap_pieces(txt.as_str()).into_iter() {
                    let mut styled: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(geom.get_font_body()))
                        Text::LineHeight(LineHeight::Number(1.45))
                        Text::Color(bg_surface.get_fg())
                    };
                    let _: &mut TextStyle = styled
                        .get_mut_text()
                        .set_underline(true)
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    child_nodes.push(view! {
                        text {
                            style: styled
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Strike(txt) => {
                for piece in split_inline_wrap_pieces(txt.as_str()).into_iter() {
                    let mut styled: Style = style! {
                        Flex::Shrink(FlexFactor::None)
                        Width::Max(Length::Percent(100.0))
                        Text::Size(Length::Number(geom.get_font_body()))
                        Text::LineHeight(LineHeight::Number(1.45))
                        Text::Color(palette.get_muted_foreground())
                    };
                    let _: &mut TextStyle = styled
                        .get_mut_text()
                        .set_strikethrough(true)
                        .set_overflow(inline_word_overflow(piece.as_str()));
                    child_nodes.push(view! {
                        text {
                            style: styled
                            { piece }
                        }
                    });
                }
            }
            StreamingMdInline::Highlight(txt) => {
                let (hl_bg, hl_fg): (Color, Color) = resolve_highlight_colors(live_tok);
                let pill_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Space::Padding(Edges::symmetric(1.0, 5.0))
                    Space::Margin(Edges::symmetric(0.0, 2.0))
                    Paint::Background(hl_bg)
                    Paint::Radius(Length::Number(geom.get_radius_sm()))
                };
                let txt_st: Style = style! {
                    Text::Size(Length::Number(geom.get_font_body()))
                    Text::LineHeight(LineHeight::Number(1.35))
                    Text::Color(hl_fg)
                };
                let label: String = txt.clone();
                child_nodes.push(view! {
                    view {
                        style: pill_st
                        text {
                            style: txt_st
                            { label }
                        }
                    }
                });
            }
            StreamingMdInline::Kbd(key_txt) => {
                let sec_surf: SurfaceColors = palette.surface(SurfaceRole::Secondary);
                let sec_fg: Color = sec_surf.get_fg();
                let kbd_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Space::Padding(Edges::symmetric(1.0, 6.0))
                    Space::Margin(Edges::symmetric(0.0, 2.0))
                    Paint::Background(sec_surf.get_bg())
                    Paint::Border(Border::new(geom.get_border_width(), sec_surf.get_border()))
                    Paint::Radius(Length::Number(geom.get_radius_sm()))
                };
                let kbd_txt_st: Style = style! {
                    Text::Size(Length::Number((geom.get_font_body() * 0.85).max(11.0)))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(sec_fg)
                };
                let label: String = key_txt.clone();
                child_nodes.push(view! {
                    view {
                        style: kbd_st
                        text {
                            style: kbd_txt_st
                            { label }
                        }
                    }
                });
            }
            StreamingMdInline::Sup(txt) => {
                let sup_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Flex::AlignSelf(AlignSelf::Start)
                    Text::Size(Length::Number((geom.get_font_body() * 0.78).max(10.0)))
                    Text::Color(bg_surface.get_fg())
                };
                let label: String = txt.clone();
                child_nodes.push(view! {
                    text {
                        style: sup_st
                        { label }
                    }
                });
            }
            StreamingMdInline::Sub(txt) => {
                let sub_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Flex::AlignSelf(AlignSelf::End)
                    Text::Size(Length::Number((geom.get_font_body() * 0.78).max(10.0)))
                    Text::Color(bg_surface.get_fg())
                };
                let label: String = txt.clone();
                child_nodes.push(view! {
                    text {
                        style: sub_st
                        { label }
                    }
                });
            }
            StreamingMdInline::Code(snippet) => {
                child_nodes.push(EuvMarkdownInlineCode::new(snippet.clone(), tokens).mount());
            }
            StreamingMdInline::InlineMath(expr) => {
                let math_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Space::Margin(Edges::symmetric(0.0, 2.0))
                };
                child_nodes.push(
                    EuvMathCanvas::new(expr.clone(), tokens)
                        .display_mode(false)
                        .font_size(13.0)
                        .style(math_st)
                        .mount(),
                );
            }
            StreamingMdInline::Link { label, url } => {
                let target_url: String = url.clone();
                let link_cb_opt: Option<MarkdownStrCallback> = on_link_opt.as_ref().map(Rc::clone);
                let mut btn: EuvButton = EuvButton::new(label.clone(), tokens).link().small();
                btn = btn.on_click(move |_: &Event| {
                    if let Some(cb) = &link_cb_opt {
                        cb(target_url.as_str());
                    }
                });
                child_nodes.push(btn.mount());
            }
            StreamingMdInline::Image { alt, url } => {
                child_nodes.push(EuvMarkdownImage::new(alt.clone(), url.clone(), tokens).mount());
            }
            StreamingMdInline::Citation(cit_idx) => {
                let idx_val: usize = *cit_idx;
                let chip_lbl: String = format!("[{idx_val}]");
                let cite_cb_opt: Option<StreamingCitationCallback> =
                    on_citation_opt.as_ref().map(Rc::clone);
                let chip_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Height::Size(Length::Number(22.0))
                    Space::Padding(Edges::symmetric(0.0, 6.0))
                    Space::Margin(Edges::symmetric(0.0, 2.0))
                    Paint::Radius(Length::Number(RADIUS_PILL))
                };
                child_nodes.push(
                    EuvButton::new(chip_lbl, tokens)
                        .outline()
                        .small()
                        .style(chip_st)
                        .on_click(move |_: &Event| {
                            let cur: Option<usize> = selected_citation.get_untracked();
                            let next: Option<usize> = if cur == Some(idx_val) {
                                None
                            } else {
                                Some(idx_val)
                            };
                            let _: bool = selected_citation.set_if_changed(next);
                            if let Some(cb) = &cite_cb_opt {
                                let found: Option<CitationSource> =
                                    citations.and_then(|sig: Signal<Vec<CitationSource>>| {
                                        sig.get_untracked()
                                            .into_iter()
                                            .find(|src: &CitationSource| src.get_index() == idx_val)
                                    });
                                cb(idx_val, found.as_ref());
                            }
                        })
                        .mount(),
                );
            }
            StreamingMdInline::FootnoteRef(id) => {
                let foot_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Space::Margin(Edges::symmetric(0.0, 2.0))
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(eva.get_link())
                };
                let label: String = format!("[^{id}]");
                child_nodes.push(view! {
                    text {
                        style: foot_st
                        { label }
                    }
                });
            }
            StreamingMdInline::HardBreak => {
                let br_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(2.0))
                };
                child_nodes.push(view! {
                    view {
                        style: br_st
                    }
                });
            }
        }
    }
    if !child_nodes.is_empty() {
        ctx.append_many(root, child_nodes.as_slice());
    }
    root
}

/// Mounts a single `StreamingMdBlock` into the active `Context`.
///
/// # Arguments
///
/// - `&StreamingMdBlock` - Committed or active healed tail block AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `Option<Signal<Vec<CitationSource>>>` - Optional reactive citation source registry.
/// - `Signal<Option<usize>>` - Active selected citation preview index signal.
/// - `&StreamingRenderCallbacks` - Shared `(on_link_click, on_citation_click, on_copy)` callbacks.
/// - `(bool, Option<TextSelectMode>)` - Pair of `(code_blocks_collapsed_by_default, text_select)` forwarded to embedded `EuvCodeBlock` children.
///
/// # Returns
///
/// - `NodeId` - Mounted block subtree root handle.
pub(crate) fn mount_streaming_block(
    block: &StreamingMdBlock,
    tokens: ThemeTokens,
    citations: Option<Signal<Vec<CitationSource>>>,
    selected_citation: Signal<Option<usize>>,
    callbacks: &StreamingRenderCallbacks,
    code_block_opts: (bool, Option<TextSelectMode>),
) -> NodeId {
    let (code_blocks_collapsed_by_default, text_select): (bool, Option<TextSelectMode>) =
        code_block_opts;
    let (on_link_opt, _, on_copy_opt): &StreamingRenderCallbacks = callbacks;
    match block.get_kind() {
        StreamingMdBlockKind::Heading {
            level,
            text,
            inlines,
        } => mount_streaming_heading(*level, text.as_str(), inlines.as_slice(), tokens),
        StreamingMdBlockKind::Paragraph(inlines) => mount_streaming_paragraph(
            inlines.as_slice(),
            tokens,
            citations,
            selected_citation,
            callbacks,
        ),
        StreamingMdBlockKind::CodeFence {
            language,
            title,
            highlight_lines,
            code,
            is_streaming_open,
        } => {
            let mut cb_block: EuvCodeBlock = EuvCodeBlock::new(code.clone(), tokens)
                .language(language.clone())
                .line_numbers(true)
                .collapsed_by_default(code_blocks_collapsed_by_default)
                .show_collapse_button(code_blocks_collapsed_by_default);
            if let Some(fname) = title {
                cb_block = cb_block.filename(fname.clone());
            } else if *is_streaming_open && is_diagram_fence_lang(language.as_str()) {
                cb_block = cb_block.filename(SMD_BADGE_STREAMING_PREVIEW);
            }
            if !highlight_lines.is_empty() {
                cb_block = cb_block.highlight_lines(highlight_lines.clone());
            }
            if let Some(sel_mode) = text_select {
                cb_block = cb_block.text_select(sel_mode);
            }
            if let Some(copy_cb) = on_copy_opt {
                let _: &mut EuvCodeBlock = cb_block.set_on_copy(Some(Rc::clone(copy_cb)));
            }
            cb_block.mount()
        }
        StreamingMdBlockKind::Mermaid { source } => {
            let mut diagram: EuvMermaid = EuvMermaid::new(source.clone(), tokens);
            if let Some(copy_cb) = on_copy_opt {
                let _: &mut EuvMermaid = diagram.set_on_copy(Some(Rc::clone(copy_cb)));
            }
            diagram.mount()
        }
        StreamingMdBlockKind::EChart { source } => {
            let opt: EuvChartOption = parse_markdown_echart_option(source.as_str());
            let chart_st: Style = style! {
                Height::Size(Length::Number(SMD_ECHART_HEIGHT))
            };
            EuvEChart::new(opt, tokens).style(chart_st).mount()
        }
        StreamingMdBlockKind::Html { source } => {
            let ctx: Context = Context::current();
            let live_tok: ThemeTokens = live_tokens_untracked(tokens);
            let palette: ThemePalette = live_tok.get_palette();
            let geom: ThemeGeometry = live_tok.get_geometry();
            let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
            let preview_node: NodeId = render_html_preview(&ctx, source.as_str(), tokens);
            let frame_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(card_surf.get_bg())
                Paint::Border(Border::new(geom.get_border_width(), card_surf.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_md()))
            };
            view! {
                column {
                    style: frame_st
                    role: A11yRole::Region
                    a11y_label: SMD_A11Y_HTML_PREVIEW.to_string()
                    { preview_node }
                }
            }
        }
        StreamingMdBlockKind::Details {
            summary,
            body,
            is_open,
        } => mount_details_card(
            summary.as_str(),
            body.as_str(),
            *is_open,
            tokens,
            citations,
            selected_citation,
            callbacks,
        ),
        StreamingMdBlockKind::Alert { kind, title, lines } => {
            let mut quote: EuvMarkdownQuote = EuvMarkdownQuote::new(*kind, lines.clone(), tokens);
            let _: &mut EuvMarkdownQuote = quote.set_title(title.clone());
            if let Some(link_cb) = on_link_opt {
                let _: &mut EuvMarkdownQuote = quote.set_on_link(Some(Rc::clone(link_cb)));
            }
            quote.mount()
        }
        StreamingMdBlockKind::Thinking {
            content,
            is_open,
            elapsed_ms,
        } => mount_thinking_card(content.as_str(), *is_open, *elapsed_ms, tokens),
        StreamingMdBlockKind::Table {
            headers,
            alignments,
            rows,
        } => {
            let mut tbl: EuvMarkdownTable =
                EuvMarkdownTable::new(headers.clone(), alignments.clone(), rows.clone(), tokens);
            if let Some(link_cb) = on_link_opt {
                let _: &mut EuvMarkdownTable = tbl.set_on_link(Some(Rc::clone(link_cb)));
            }
            tbl.mount()
        }
        StreamingMdBlockKind::List {
            ordered,
            start,
            items,
        } => {
            let std_items: Vec<EuvMarkdownListItem> = items
                .iter()
                .map(|item: &StreamingMdListItem| {
                    EuvMarkdownListItem::new(
                        item.get_raw_text().clone(),
                        item.get_depth(),
                        item.get_checked(),
                    )
                })
                .collect();
            let mut list: EuvMarkdownList =
                EuvMarkdownList::new(*ordered, std_items, tokens).start(*start);
            if let Some(link_cb) = on_link_opt {
                let _: &mut EuvMarkdownList = list.set_on_link(Some(Rc::clone(link_cb)));
            }
            list.mount()
        }
        StreamingMdBlockKind::Blockquote { lines } => {
            let mut quote: EuvMarkdownQuote =
                EuvMarkdownQuote::new(EuvMarkdownAlertKind::Quote, lines.clone(), tokens);
            if let Some(link_cb) = on_link_opt {
                let _: &mut EuvMarkdownQuote = quote.set_on_link(Some(Rc::clone(link_cb)));
            }
            quote.mount()
        }
        StreamingMdBlockKind::DisplayMath { expression } => {
            EuvMathCanvas::new(expression.clone(), tokens)
                .display_mode(true)
                .mount()
        }
        StreamingMdBlockKind::HorizontalRule => EuvMarkdownDivider::new(tokens).mount(),
        StreamingMdBlockKind::FootnoteDef { id, content } => {
            let entries: Vec<EuvMarkdownFootnote> =
                vec![EuvMarkdownFootnote::new(id.clone(), content.clone())];
            let mut foot_widget: EuvMarkdownFootnotes = EuvMarkdownFootnotes::new(entries, tokens);
            if let Some(link_cb) = on_link_opt {
                let _: &mut EuvMarkdownFootnotes =
                    foot_widget.set_on_link(Some(Rc::clone(link_cb)));
            }
            foot_widget.mount()
        }
    }
}

/// Mounts the blinking/pulsing live streaming caret pill shown at the active tail while streaming.
///
/// # Arguments
///
/// - `ThemeTokens` - Active theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted caret indicator handle.
pub(crate) fn mount_streaming_caret(tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let row_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::new(2.0, 0.0, 2.0, 0.0))
    };
    let caret_st: Style = style! {
        Width::Size(Length::Number(SMD_CARET_WIDTH))
        Height::Size(Length::Number(SMD_CARET_HEIGHT))
        Paint::Background(palette.get_primary())
        Paint::Radius(Length::Number(2.0))
    };
    view! {
        row {
            style: row_st
            role: A11yRole::Group
            a11y_label: SMD_A11Y_CARET.to_string()
            view {
                style: caret_st
            }
        }
    }
}

/// Mounts the interactive citation source preview card when a `[n]` citation chip is selected.
///
/// # Arguments
///
/// - `usize` - Selected 1-based citation index.
/// - `Option<CitationSource>` - Resolved citation metadata if registered.
/// - `ThemeTokens` - Active theme tokens.
/// - `Signal<Option<usize>>` - Active citation selection signal dismissed on Close.
/// - `Option<MarkdownStrCallback>` - Optional link-open callback.
///
/// # Returns
///
/// - `NodeId` - Mounted source preview card handle.
pub(crate) fn mount_citation_popover_card(
    index: usize,
    source_opt: Option<CitationSource>,
    tokens: ThemeTokens,
    selected_citation: Signal<Option<usize>>,
    on_link_opt: Option<MarkdownStrCallback>,
) -> NodeId {
    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
    let palette: ThemePalette = live_tok.get_palette();
    let geom: ThemeGeometry = live_tok.get_geometry();
    let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
    let title_str: String = source_opt
        .as_ref()
        .map(|src: &CitationSource| format!("[{index}] {}", src.get_title()))
        .unwrap_or_else(|| format!("[{index}] {SMD_CITATION_FALLBACK_TITLE}"));
    let url_str: String = source_opt
        .as_ref()
        .map(|src: &CitationSource| src.get_url().clone())
        .unwrap_or_default();
    let snippet_str: String = source_opt
        .as_ref()
        .map(|src: &CitationSource| src.get_snippet().clone())
        .unwrap_or_default();
    let has_url: bool = !url_str.is_empty();
    let has_snippet: bool = !snippet_str.is_empty();
    let card_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(card_surf.get_bg())
        Paint::Border(Border::new(geom.get_border_width(), card_surf.get_border()))
        Paint::Radius(Length::Number(geom.get_radius_md()))
    };
    let head_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let title_st: Style = style! {
        Flex::Grow(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(card_surf.get_fg())
    };
    let url_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(palette.get_muted_foreground())
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let snippet_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(card_surf.get_fg())
        Text::Overflow(TextOverflow::Wrap)
    };
    let actions_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let close_btn: NodeId =
        EuvButton::new(UiI18nStrings::current().get_close().to_string(), tokens)
            .ghost()
            .small()
            .on_click(move |_: &Event| {
                let _: bool = selected_citation.set_if_changed(None);
            })
            .mount();
    let open_url: String = url_str.clone();
    let open_btn: NodeId = EuvButton::new(SMD_BTN_OPEN_SOURCE.to_string(), tokens)
        .outline()
        .small()
        .on_click(move |_: &Event| {
            if let Some(cb) = &on_link_opt {
                cb(open_url.as_str());
            }
        })
        .mount();
    view! {
        column {
            style: card_st
            role: A11yRole::Dialog
            a11y_label: SMD_A11Y_CITATION_CARD.to_string()
            row {
                style: head_st
                text {
                    style: title_st
                    { title_str }
                }
                row {
                    style: actions_st
                    if has_url {
                        { open_btn }
                    }
                    { close_btn }
                }
            }
            if has_url {
                text {
                    style: url_st
                    { url_str }
                }
            }
            if has_snippet {
                text {
                    style: snippet_st
                    { snippet_str }
                }
            }
        }
    }
}
