use super::*;

/// Maps a segmented selector index (`0..=3`) to its corresponding `EuvCodeBlockSizeMode` variant.
///
/// # Arguments
///
/// - `usize` - Active size-mode selector index.
///
/// # Returns
///
/// - `EuvCodeBlockSizeMode` - Resolved sizing policy for `EuvCodeBlock`.
fn resolve_code_block_size_mode(idx: usize) -> EuvCodeBlockSizeMode {
    match idx {
        1 => EuvCodeBlockSizeMode::AutoExpandHeight,
        2 => EuvCodeBlockSizeMode::AutoExpandWidth,
        3 => EuvCodeBlockSizeMode::Fixed,
        _ => EuvCodeBlockSizeMode::AutoExpand,
    }
}

/// Returns the human-readable description for a `EuvCodeBlockSizeMode` selector index.
///
/// # Arguments
///
/// - `usize` - Active size-mode selector index.
///
/// # Returns
///
/// - `&'static str` - Concise explanation of the selected sizing mode.
fn size_mode_description(idx: usize) -> &'static str {
    match idx {
        1 => MD_SIZE_DESC_AUTO_H,
        2 => MD_SIZE_DESC_AUTO_W,
        3 => MD_SIZE_DESC_FIXED,
        _ => MD_SIZE_DESC_AUTO,
    }
}

/// Returns the canonical variant label for a `EuvCodeBlockSizeMode` selector index.
///
/// # Arguments
///
/// - `usize` - Active size-mode selector index.
///
/// # Returns
///
/// - `&'static str` - Enum variant display label.
fn size_mode_label(idx: usize) -> &'static str {
    match idx {
        1 => MD_SIZE_MODE_AUTO_H,
        2 => MD_SIZE_MODE_AUTO_W,
        3 => MD_SIZE_MODE_FIXED,
        _ => MD_SIZE_MODE_AUTO,
    }
}

/// Mutates text selectability modes in-place across a mounted subtree without tearing down `bind_children` or mounted canvases.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Root node of the subtree to update.
/// - `bool` - Target selectability state (`true` restores content nodes, `false` disables selectable content nodes).
/// - `&mut Vec<(NodeId, TextSelectMode)>` - Stored list of `(node_id, previous_mode)` pairs disabled while `enabled == false`.
pub(crate) fn apply_subtree_selectable_in_place(
    tree: &mut SceneTree,
    root: NodeId,
    enabled: bool,
    disabled_ids: &mut Vec<(NodeId, TextSelectMode)>,
) {
    if !enabled {
        disabled_ids.clear();
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(id) = stack.pop() {
            let mut prev_mode: Option<TextSelectMode> = None;
            if let Some(node) = tree.get_node(id) {
                if !node.get_alive() {
                    continue;
                }
                if let Some(mode) = node.style_ref().get_text().text_select_mode()
                    && mode != TextSelectMode::None
                {
                    prev_mode = Some(mode);
                }
            }
            stack.extend(tree.children_iter(id));
            if let Some(mode) = prev_mode
                && let Some(node_mut) = tree.get_node_mut(id)
            {
                node_mut
                    .get_mut_style()
                    .get_mut_text()
                    .set_text_select(Some(TextSelectMode::None));
                disabled_ids.push((id, mode));
                tree.mark_dirty(id, DIRTY_PAINT);
            }
        }
        tree.clear_text_selection();
    } else {
        for (id, prev_mode) in disabled_ids.drain(..) {
            if let Some(node_mut) = tree.get_node_mut(id)
                && node_mut.get_alive()
            {
                node_mut
                    .get_mut_style()
                    .get_mut_text()
                    .set_text_select(Some(prev_mode));
                tree.mark_dirty(id, DIRTY_PAINT);
            }
        }
    }
}

/// Converts a Markdown heading title into a deterministic kebab-case ASCII anchor slug.
///
/// # Arguments
///
/// - `&str` - Raw heading title slice.
///
/// # Returns
///
/// - `String` - Normalized lowercase slug string.
fn heading_title_to_slug(title: &str) -> String {
    let mut slug: String = String::with_capacity(title.len());
    let mut prev_dash: bool = true;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        let _: Option<char> = slug.pop();
    }
    slug
}

/// Strips `:shortcode:` markers from a Markdown heading title for concise TOC display and text-node matching.
///
/// # Arguments
///
/// - `&str` - Raw Markdown heading line.
///
/// # Returns
///
/// - `String` - Cleaned heading label without trailing shortcode tokens.
fn clean_markdown_heading_label(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut rest: &str = raw;
    while let Some(open_idx) = rest.find(':') {
        out.push_str(&rest[..open_idx]);
        let after_open: &str = &rest[open_idx + 1..];
        if let Some(close_idx) = after_open.find(':') {
            let token: &str = &after_open[..close_idx];
            if !token.is_empty()
                && token.bytes().all(|byte_val: u8| {
                    byte_val.is_ascii_alphanumeric() || byte_val == SHORTCODE_UNDERSCORE
                })
            {
                rest = &after_open[close_idx + 1..];
                continue;
            }
        }
        out.push(':');
        rest = after_open;
    }
    out.push_str(rest);
    out.trim().to_string()
}

/// Collects ordered `(EuvDocTocItem, match_text)` entries for Showcase Docs headings and studio cards.
///
/// # Arguments
///
/// - `&str` - Markdown document source string.
///
/// # Returns
///
/// - `Vec<(EuvDocTocItem, String)>` - Ordered TOC items paired with exact heading/title text prefixes used for scroll-spy and jump navigation.
fn collect_markdown_toc_entries(md_source: &str) -> Vec<(EuvDocTocItem, String)> {
    let mut entries: Vec<(EuvDocTocItem, String)> = Vec::new();
    entries.push((
        EuvDocTocItem::new(
            2,
            MD_TOC_SLUG_THEME.to_string(),
            MD_TOC_LABEL_THEME.to_string(),
        ),
        MD_THEME_CARD_TITLE.to_string(),
    ));
    let blocks: Vec<EuvMarkdownBlock> = EuvMarkdown::parse_blocks(md_source);
    for blk in blocks.into_iter() {
        if let EuvMarkdownBlock::Heading { level, text } = blk
            && level <= 3
        {
            let clean_label: String = clean_markdown_heading_label(text.as_str());
            if !clean_label.is_empty() {
                let slug: String = heading_title_to_slug(clean_label.as_str());
                let toc_level: u8 = if level <= 2 { 2 } else { 3 };
                entries.push((
                    EuvDocTocItem::new(toc_level, slug, clean_label.clone()),
                    clean_label,
                ));
            }
        }
    }
    entries.push((
        EuvDocTocItem::new(
            2,
            MD_TOC_SLUG_CODE.to_string(),
            MD_TOC_LABEL_CODE.to_string(),
        ),
        MD_CODE_CARD_TITLE.to_string(),
    ));
    entries.push((
        EuvDocTocItem::new(
            2,
            MD_TOC_SLUG_LINKS.to_string(),
            MD_TOC_LABEL_LINKS.to_string(),
        ),
        MD_LINK_BENCH_TITLE.to_string(),
    ));
    entries.push((
        EuvDocTocItem::new(
            2,
            MD_TOC_SLUG_TELEMETRY.to_string(),
            MD_TOC_LABEL_TELEMETRY.to_string(),
        ),
        MD_TELEMETRY_CARD_TITLE.to_string(),
    ));
    entries
}

/// Walks ancestors from `start` to locate the enclosing vertical `NodeKind::ScrollView`.
///
/// # Arguments
///
/// - `&SceneTree` - Active scene tree.
/// - `NodeId` - Descendant node inside the page.
///
/// # Returns
///
/// - `Option<NodeId>` - Enclosing `ScrollView` node identifier when mounted inside a scrollable viewport.
fn find_enclosing_scroll_view(tree: &SceneTree, start: NodeId) -> Option<NodeId> {
    let mut cur: Option<NodeId> = tree.get_node(start).and_then(SceneNode::parent_id);
    while let Some(nid) = cur {
        let node: &SceneNode = tree.get_node(nid)?;
        if matches!(node.get_kind(), NodeKind::ScrollView) {
            return Some(nid);
        }
        cur = node.parent_id();
    }
    None
}

/// Searches `root` depth-first for the first alive text node whose content starts with `needle`.
///
/// # Arguments
///
/// - `&SceneTree` - Active scene tree.
/// - `NodeId` - Subtree root to search.
/// - `&str` - Heading or card title prefix to locate.
///
/// # Returns
///
/// - `Option<NodeId>` - Matching text node handle when found.
fn find_section_text_node(tree: &SceneTree, root: NodeId, needle: &str) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if !node.get_alive() {
            continue;
        }
        if let NodeKind::Text(content) = node.get_kind() {
            let trimmed: &str = content.trim();
            if trimmed == needle || trimmed.starts_with(needle) {
                return Some(nid);
            }
        }
        let kids: Vec<NodeId> = tree.children_iter(nid).collect();
        for kid in kids.into_iter().rev() {
            stack.push(kid);
        }
    }
    None
}

/// Chains a non-destructive scroll observer onto `scroll_id` once so page scrolling pulses `scroll_tick` without overriding existing scroll handlers.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `NodeId` - Enclosing page `ScrollView` node handle.
/// - `&Rc<Cell<Option<NodeId>>>` - Memoized currently hooked scroll node slot.
/// - `Signal<u64>` - Reactive scroll tick signal incremented on every scroll event.
fn ensure_markdown_scroll_observer(
    tree: &mut SceneTree,
    scroll_id: NodeId,
    attached_slot: &Rc<Cell<Option<NodeId>>>,
    scroll_tick: Signal<u64>,
) {
    if attached_slot.get() == Some(scroll_id) {
        return;
    }
    let prev_opt: Option<EventHandler> = tree.get_node(scroll_id).and_then(|node: &SceneNode| {
        node.get_handlers()
            .handler_for(&EventKind::Scroll(Point::default()))
    });
    let wrapped: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
        if let Some(prev) = prev_opt.as_ref()
            && let Ok(mut guard) = prev.try_borrow_mut()
        {
            guard(ev);
        }
        let next_tick: u64 = scroll_tick.get_untracked().wrapping_add(1);
        let _: bool = scroll_tick.set(next_tick);
    }));
    if let Some(node_mut) = tree.get_node_mut(scroll_id) {
        node_mut.get_mut_handlers().set_on_scroll(Some(wrapped));
        attached_slot.set(Some(scroll_id));
    }
}

/// Mounts the dedicated Markdown & Code Studio page showcasing GFM prose, alerts, math, footnotes, no-ellipsis fullscreen tables, sticky PC TOC, and Eva Bold `EuvCodeBlock` with interactive `EuvCodeBlockSizeMode` switching.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Markdown & Code Studio page handle.
pub(crate) fn mount_markdown_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let st_toggle: ShowcaseState = state.clone();
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let lang_tab: Signal<usize> = state.get_markdown_lang_tab();
    let size_mode_sig: Signal<usize> = Signal::new(0);
    let selectable_sig: Signal<bool> = state.get_markdown_selectable();
    let copy_log: Signal<String> = state.get_markdown_copy_log();
    let link_log: Signal<String> = state.get_markdown_link_log();
    let tasks_toggled: Signal<u32> = state.get_markdown_tasks_toggled();
    let copy_log_doc: Signal<String> = copy_log;
    let link_log_doc: Signal<String> = link_log;
    let link_log_wv_btn: Signal<String> = link_log;
    let link_log_ext_btn: Signal<String> = link_log;
    let tasks_doc: Signal<u32> = tasks_toggled;
    let link_open_mode_sig: Signal<usize> = Signal::new(0);
    let webview_sheet_open_sig: Signal<bool> = Signal::new(false);
    let webview_sheet_url_sig: Signal<String> = Signal::new(MD_TEST_WEBVIEW_URL.to_string());
    let disabled_code_ids: Signal<Vec<(NodeId, TextSelectMode)>> = Signal::new(Vec::new());
    let disabled_doc_ids: Signal<Vec<(NodeId, TextSelectMode)>> = Signal::new(Vec::new());
    let md_ctx: Context = Context::current();
    let active_theme_desc = move || -> String {
        match theme_mode_sig.get() {
            ThemeMode::Light => MD_THEME_DESC_LIGHT.to_string(),
            ThemeMode::Dark => MD_THEME_DESC_DARK.to_string(),
        }
    };
    let theme_desc_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_eva: CodeThemePalette = CodeThemePalette::resolve(live.get_mode());
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live_eva.get_keyword())
        }
    };
    let mode_label_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let mode_desc_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let telemetry_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(live.get_palette().get_primary())
        }
    };
    let active_mode_desc = move || -> String {
        let idx: usize = size_mode_sig.get();
        size_mode_description(idx).to_string()
    };
    let swatch_nodes: Vec<NodeId> = (0usize..6usize)
        .map(|slot: usize| {
            let swatch_style = move || -> Style {
                let live_eva: CodeThemePalette = CodeThemePalette::resolve(theme_mode_sig.get());
                let live_g: ThemeGeometry = UiThemeState::use_live_tokens(tokens).get_geometry();
                let col: Color = match slot {
                    0 => live_eva.get_background(),
                    1 => live_eva.get_keyword(),
                    2 => live_eva.get_function(),
                    3 => live_eva.get_number(),
                    4 => live_eva.get_constant(),
                    _ => live_eva.get_property(),
                };
                style! {
                    Width::Size(Length::Number(24.0))
                    Height::Size(Length::Number(24.0))
                    Paint::Radius(Length::Number(live_g.get_radius_sm()))
                    Paint::Background(col)
                    Paint::Border(Border::new(live_g.get_border_width(), live_eva.get_border()))
                }
            };
            view! {
                view {
                    bind_style: swatch_style
                }
            }
        })
        .collect();
    let on_toggle_eva = move |_: &Event| {
        st_toggle.toggle_theme_mode();
    };
    let on_emit_pulse = move |_: &Event| {
        emit!(ShowcasePulseEvent {
            source: ROUTE_MARKDOWN.to_string(),
            seq: 1,
        });
    };
    let code_ctx: Context = md_ctx.clone();
    let build_code_tab = move || -> Vec<NodeId> {
        let tab: usize = lang_tab.get();
        let mode_idx: usize = size_mode_sig.get();
        let mode: EuvCodeBlockSizeMode = resolve_code_block_size_mode(mode_idx);
        let is_sel: bool = selectable_sig.get_untracked();
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let (src, lang, fname): (&str, EuvCodeLanguage, &str) = match tab {
            1 => (MD_SAMPLE_TS, EuvCodeLanguage::TypeScript, MD_FILE_TS),
            2 => (MD_SAMPLE_JSON, EuvCodeLanguage::Json, MD_FILE_JSON),
            3 => (MD_SAMPLE_DIFF, EuvCodeLanguage::Diff, MD_FILE_DIFF),
            4 => (
                MD_SAMPLE_MARKDOWN,
                EuvCodeLanguage::Markdown,
                MD_FILE_MARKDOWN,
            ),
            5 => (MD_SAMPLE_HTML, EuvCodeLanguage::Html, MD_FILE_HTML),
            _ => (MD_SAMPLE_RUST, EuvCodeLanguage::Rust, MD_FILE_RUST),
        };
        let lang_name: String = lang.as_str().to_string();
        let cb_log: Signal<String> = copy_log;
        let block: NodeId = EuvCodeBlock::new(src.to_string(), live_tok)
            .language(lang)
            .filename(fname)
            .line_numbers(true)
            .size_mode(mode)
            .max_height(MD_CODE_MAX_HEIGHT)
            .text_select(TextSelectMode::SelectAndCopy)
            .on_copy(move |txt: &str| {
                let _: bool = cb_log.set(format!(
                    "Copied {} bytes ({lang_name}) via Eva Bold EuvCodeBlock",
                    txt.len()
                ));
            })
            .mount();
        let _: bool = {
            if let Some(mut updated_value) = disabled_code_ids.try_get_untracked() {
                {
                    let ids: &mut Vec<(NodeId, TextSelectMode)> = &mut updated_value;
                    ids.clear();
                    if !is_sel {
                        code_ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                apply_subtree_selectable_in_place(tree, block, false, ids);
                            },
                            (),
                        );
                    }
                }
                disabled_code_ids.set(updated_value)
            } else {
                false
            }
        };
        if mode == EuvCodeBlockSizeMode::AutoExpandWidth {
            let scroll_style: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            let wrapped: NodeId = view! {
                scroll {
                    style: scroll_style
                    { block }
                }
            };
            vec![wrapped]
        } else {
            vec![block]
        }
    };
    let telemetry_text = move || -> String {
        format!(
            "Mode: {} | Selectable: {} | Tasks: {} | Copy: {} | Link: {}",
            size_mode_label(size_mode_sig.get()),
            selectable_sig.get(),
            tasks_toggled.get(),
            copy_log.get(),
            link_log.get()
        )
    };
    let live_tok_doc: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let md_doc_node: NodeId = EuvMarkdown::new(MD_FULL_DOCUMENT.to_string(), live_tok_doc)
        .code_selectable(true)
        .on_link(move |url: &str| {
            if link_open_mode_sig.get_untracked() == 0 {
                let _: bool = webview_sheet_url_sig.set(url.to_string());
                let _: bool = webview_sheet_open_sig.set(true);
                let _: bool = link_log_doc.set(format!("WebView Sheet: {url}"));
            } else {
                let launched: bool = SystemCapabilities::open_external_url(url);
                let _: bool = link_log_doc.set(format!("System Browser ({launched}): {url}"));
            }
        })
        .on_copy(move |code: &str| {
            let _: bool =
                copy_log_doc.set(format!("Copied {} bytes from Markdown block", code.len()));
        })
        .on_toggle_task(move |_idx: usize, _checked: bool| {
            let _: bool = tasks_doc.set(tasks_doc.get_untracked().saturating_add(1));
        })
        .mount();
    let mut code_host_id: NodeId = NodeId::default();
    let column_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Flex::Wrap(FlexWrap::Wrap)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    let theme_card: NodeId = view! {
        EuvCard {
            title: MD_THEME_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: MD_THEME_CARD_SUB
            text {
                bind_style: theme_desc_style
                { active_theme_desc }
            }
            row {
                style: row_style
                ..swatch_nodes
            }
            EuvActionRow {
                EuvButton {
                    label: BTN_TOGGLE_EVA_MODE.to_string()
                    tokens: tokens
                    small()
                    on_click: on_toggle_eva
                }
                EuvButton {
                    label: BTN_EMIT_PULSE.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_emit_pulse
                }
            }
            EuvSwitch {
                checked: selectable_sig
                label: MD_SELECTABLE_LABEL.to_string()
                tokens: tokens
            }
        }
    };
    let doc_card: NodeId = view! {
        EuvSection {
            title: MD_DOC_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: MD_DOC_CARD_SUB
            column {
                style: column_tertiary_style
                { md_doc_node }
            }
        }
    };
    let code_card: NodeId = view! {
        EuvSection {
            title: MD_CODE_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: MD_CODE_CARD_SUB
            EuvSegmented {
                options: vec![
                    MD_TAB_RUST.to_string(),
                    MD_TAB_TS.to_string(),
                    MD_TAB_JSON.to_string(),
                    MD_TAB_DIFF.to_string(),
                    MD_TAB_MARKDOWN.to_string(),
                    MD_TAB_HTML.to_string(),
                ]
                selected: lang_tab
                tokens: tokens
            }
            text {
                bind_style: mode_label_style
                { MD_SIZE_MODE_LABEL }
            }
            EuvSegmented {
                options: vec![
                    MD_SIZE_MODE_AUTO.to_string(),
                    MD_SIZE_MODE_AUTO_H.to_string(),
                    MD_SIZE_MODE_AUTO_W.to_string(),
                    MD_SIZE_MODE_FIXED.to_string(),
                ]
                selected: size_mode_sig
                tokens: tokens
            }
            text {
                bind_style: mode_desc_style
                { active_mode_desc }
            }
            column {
                node_ref: code_host_id
                style: column_secondary_style
                bind_children: build_code_tab
            }
        }
    };
    let on_open_webview_sheet = move |_: &Event| {
        let _: bool = webview_sheet_url_sig.set(MD_TEST_WEBVIEW_URL.to_string());
        let _: bool = webview_sheet_open_sig.set(true);
        let _: bool = link_log_wv_btn.set(format!("WebView Sheet: {MD_TEST_WEBVIEW_URL}"));
    };
    let on_open_browser_link = move |opened_url: &str, launched_ok: bool| {
        let _: bool = link_log_ext_btn.set(format!("System Browser ({launched_ok}): {opened_url}"));
    };
    let link_card: NodeId = view! {
        EuvCard {
            title: MD_LINK_BENCH_TITLE.to_string()
            tokens: tokens
            subtitle: MD_LINK_BENCH_SUB
            EuvSegmented {
                options: vec![
                    MD_LINK_MODE_WEBVIEW.to_string(),
                    MD_LINK_MODE_BROWSER.to_string(),
                ]
                selected: link_open_mode_sig
                tokens: tokens
            }
            EuvActionRow {
                EuvButton {
                    label: MD_BTN_OPEN_WEBVIEW.to_string()
                    tokens: tokens
                    small()
                    on_click: on_open_webview_sheet
                }
                EuvExternalLink {
                    label: MD_BTN_OPEN_BROWSER.to_string()
                    url: MD_TEST_BROWSER_URL.to_string()
                    tokens: tokens
                    on_open: on_open_browser_link
                }
            }
        }
    };
    let telemetry_card: NodeId = view! {
        EuvCard {
            title: MD_TELEMETRY_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: MD_TELEMETRY_CARD_SUB
            text {
                bind_style: telemetry_style
                { telemetry_text }
            }
        }
    };
    let toc_entries: Vec<(EuvDocTocItem, String)> = collect_markdown_toc_entries(MD_FULL_DOCUMENT);
    let toc_items: Vec<EuvDocTocItem> = toc_entries
        .iter()
        .map(|entry: &(EuvDocTocItem, String)| entry.0.clone())
        .collect();
    let initial_slug: String = toc_items
        .first()
        .map(|item: &EuvDocTocItem| item.get_slug().clone())
        .unwrap_or_default();
    let active_toc_slug: Signal<String> = Signal::new(initial_slug);
    let scroll_tick_sig: Signal<u64> = Signal::new(0);
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let init_wide: bool = vp_sig.get_untracked().get_width() >= DESKTOP_WIDE_LAYOUT_BREAKPOINT;
    let init_toc_max_h: f32 =
        (vp_sig.get_untracked().get_height() - SHELL_DESKTOP_HEADER_HEIGHT - SPACE_MD * 2.0)
            .max(MD_TOC_MIN_SCROLL_HEIGHT);
    let mut wide_row_node: NodeId = NodeId::default();
    let mut article_col_node: NodeId = NodeId::default();
    let mut sticky_toc_host: NodeId = NodeId::default();
    let mut sticky_toc_scroll: NodeId = NodeId::default();
    let jump_entries: Rc<Vec<(EuvDocTocItem, String)>> = Rc::new(toc_entries);
    let jump_entries_click: Rc<Vec<(EuvDocTocItem, String)>> = Rc::clone(&jump_entries);
    let jump_scene: SceneHandle = md_ctx.get_scene().clone();
    let article_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let article_cell_click: Rc<Cell<NodeId>> = Rc::clone(&article_node_cell);
    let toc_widget: NodeId = EuvDocToc::new(toc_items, active_toc_slug, tokens)
        .title(MD_TOC_TITLE)
        .on_select(move |slug: &str| {
            let Some((_, match_text)) = jump_entries_click
                .iter()
                .find(|entry: &&(EuvDocTocItem, String)| entry.0.get_slug() == slug)
            else {
                return;
            };
            let target_root: NodeId = article_cell_click.get();
            jump_scene.with_write(
                |tree: &mut SceneTree| {
                    let Some(scroll_id) = find_enclosing_scroll_view(tree, target_root) else {
                        return;
                    };
                    let Some(target_node) =
                        find_section_text_node(tree, target_root, match_text.as_str())
                    else {
                        return;
                    };
                    let Some(scroll_rect) = tree.node_screen_bounds(scroll_id) else {
                        return;
                    };
                    let Some(target_rect) = tree.node_screen_bounds(target_node) else {
                        return;
                    };
                    let (cur_x, cur_y, content_h): (f32, f32, f32) = tree
                        .get_node(scroll_id)
                        .map(|sn: &SceneNode| {
                            (
                                sn.get_layout_box().get_scroll_offset().get_x(),
                                sn.get_layout_box().get_scroll_offset().get_y(),
                                sn.get_layout_box().get_content_size().get_height(),
                            )
                        })
                        .unwrap_or((0.0, 0.0, 0.0));
                    let desired_y: f32 =
                        cur_y + (target_rect.get_y() - (scroll_rect.get_y() + SPACE_MD));
                    let max_scroll_y: f32 = (content_h - scroll_rect.get_height()).max(0.0);
                    let clamped_y: f32 = desired_y.clamp(0.0, max_scroll_y);
                    tree.set_scroll_offset(scroll_id, Point::new(cur_x, clamped_y));
                },
                (),
            );
            let next_tick: u64 = scroll_tick_sig.get_untracked().wrapping_add(1);
            let _: bool = scroll_tick_sig.set(next_tick);
        })
        .mount();
    let wide_row_style = move || -> Style {
        let wide: bool = vp_sig.get().get_width() >= DESKTOP_WIDE_LAYOUT_BREAKPOINT;
        let base: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_LG))
            Flex::AlignItems(AlignItems::Start)
        };
        if wide { base.row() } else { base.column() }
    };
    let article_col_style = move || -> Style {
        let wide: bool = vp_sig.get().get_width() >= DESKTOP_WIDE_LAYOUT_BREAKPOINT;
        let base: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Width::Min(Length::Number(0.0))
        };
        if wide {
            base.flex_grow(1.0)
                .flex_shrink(1.0)
                .max_width(Length::Number(DOCS_PROSE_MAX_WIDTH))
        } else {
            base.width(Length::Percent(100.0))
        }
    };
    let sticky_toc_host_style: Style = style! {
        Layout::Display(if init_wide { Display::Flex } else { Display::None })
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Number(DOCS_TOC_WIDTH))
        Flex::Shrink(FlexFactor::None)
    };
    let sticky_toc_scroll_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(init_toc_max_h))
        Layout::Overflow(Overflow::Scroll)
    };
    let docs_layout_node: NodeId = view! {
        view {
            node_ref: wide_row_node
            bind_style: wide_row_style
            column {
                node_ref: article_col_node
                bind_style: article_col_style
                { theme_card }
                { doc_card }
                { code_card }
                { link_card }
                { telemetry_card }
            }
            column {
                node_ref: sticky_toc_host
                style: sticky_toc_host_style
                scroll {
                    node_ref: sticky_toc_scroll
                    style: sticky_toc_scroll_style
                    { toc_widget }
                }
            }
        }
    };
    article_node_cell.set(article_col_node);
    let webview_sheet_node: NodeId = view! {
        EuvWebViewSheet {
            open: webview_sheet_open_sig
            url: webview_sheet_url_sig
            title: MD_WEBVIEW_SHEET_TITLE.to_string()
            tokens: tokens
        }
    };
    let docs_page_style: Style = style! {
        Width::Max(Length::Number(DOCS_SHELL_MAX_WIDTH))
    };
    let page_node: NodeId = view! {
        EuvPage {
            title: MD_STUDIO_TITLE.to_string()
            subtitle: MD_STUDIO_SUBTITLE.to_string()
            tokens: tokens
            style: docs_page_style
            { docs_layout_node }
            { webview_sheet_node }
        }
    };
    let attached_scroll: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let attached_enter: Rc<Cell<Option<NodeId>>> = Rc::clone(&attached_scroll);
    let attached_move: Rc<Cell<Option<NodeId>>> = Rc::clone(&attached_scroll);
    let attached_on_scroll: Rc<Cell<Option<NodeId>>> = Rc::clone(&attached_scroll);
    let attached_effect: Rc<Cell<Option<NodeId>>> = Rc::clone(&attached_scroll);
    let enter_scene: WeakSceneHandle = md_ctx.get_scene().downgrade();
    let move_scene: WeakSceneHandle = md_ctx.get_scene().downgrade();
    let scroll_scene: WeakSceneHandle = md_ctx.get_scene().downgrade();
    let mut ctx_hooks: Context = md_ctx.clone();
    ctx_hooks.on_pointer_enter(page_node, move |_: &Event| {
        if attached_enter.get().is_some() {
            return;
        }
        enter_scene.with_write(
            |tree: &mut SceneTree| {
                if let Some(scroll_id) = find_enclosing_scroll_view(tree, page_node) {
                    ensure_markdown_scroll_observer(
                        tree,
                        scroll_id,
                        &attached_enter,
                        scroll_tick_sig,
                    );
                }
            },
            (),
        );
    });
    ctx_hooks.on_pointer_move(page_node, move |_: &Event| {
        if attached_move.get().is_some() {
            return;
        }
        move_scene.with_write(
            |tree: &mut SceneTree| {
                if let Some(scroll_id) = find_enclosing_scroll_view(tree, page_node) {
                    ensure_markdown_scroll_observer(
                        tree,
                        scroll_id,
                        &attached_move,
                        scroll_tick_sig,
                    );
                }
            },
            (),
        );
    });
    ctx_hooks.on_scroll(page_node, move |_: &Event| {
        scroll_scene.with_write(
            |tree: &mut SceneTree| {
                if let Some(scroll_id) = find_enclosing_scroll_view(tree, page_node) {
                    ensure_markdown_scroll_observer(
                        tree,
                        scroll_id,
                        &attached_on_scroll,
                        scroll_tick_sig,
                    );
                }
            },
            (),
        );
        let next_tick: u64 = scroll_tick_sig.get_untracked().wrapping_add(1);
        let _: bool = scroll_tick_sig.set(next_tick);
    });
    let sticky_scene: SceneHandle = md_ctx.get_scene().clone();
    let route_sig: Signal<String> = state.get_route();
    let spy_entries: Rc<Vec<(EuvDocTocItem, String)>> = Rc::clone(&jump_entries);
    let (toc_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: u64 = scroll_tick_sig.get();
            let vp_now: Size = vp_sig.get();
            let cur_route: String = route_sig.get();
            let is_wide: bool = vp_now.get_width() >= DESKTOP_WIDE_LAYOUT_BREAKPOINT;
            let mut next_slug: Option<String> = None;
            sticky_scene.with_write(
                |tree: &mut SceneTree| {
                    let mut host_dirty: u16 = 0;
                    if let Some(host_node) = tree.get_node_mut(sticky_toc_host) {
                        let target_disp: Display = if is_wide {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        if host_node.style_ref().get_layout().get_display() != target_disp {
                            host_node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(target_disp);
                            let dirty_layout_mask: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            host_dirty |= dirty_layout_mask | DIRTY_PAINT;
                        }
                        if !is_wide {
                            host_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            host_dirty |= DIRTY_PAINT;
                        }
                    }
                    if host_dirty != 0 {
                        tree.mark_dirty(sticky_toc_host, host_dirty);
                    }
                    if !is_wide || cur_route != ROUTE_MARKDOWN {
                        return;
                    }
                    let Some(scroll_id) = find_enclosing_scroll_view(tree, page_node) else {
                        return;
                    };
                    ensure_markdown_scroll_observer(
                        tree,
                        scroll_id,
                        &attached_effect,
                        scroll_tick_sig,
                    );
                    let Some(scroll_rect) = tree.node_screen_bounds(scroll_id) else {
                        return;
                    };
                    if scroll_rect.get_height() < 2.0 {
                        return;
                    }
                    let avail_h: f32 =
                        (scroll_rect.get_height() - SPACE_MD * 2.0).max(MD_TOC_MIN_SCROLL_HEIGHT);
                    if let Some(sc_node) = tree.get_node_mut(sticky_toc_scroll) {
                        let cur_max: Length = sc_node.style_ref().get_layout().get_max_height();
                        let needs_update: bool = match cur_max {
                            Length::Number(px) => (px - avail_h).abs() > 1.0,
                            _ => true,
                        };
                        if needs_update {
                            sc_node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_max_height(Length::Number(avail_h));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(sticky_toc_scroll, dirty_l | DIRTY_PAINT);
                        }
                    }
                    if let Some(wide_rect) = tree.node_screen_bounds(wide_row_node) {
                        let toc_h: f32 = tree
                            .get_node(sticky_toc_host)
                            .map(|node_ref: &SceneNode| {
                                node_ref.get_layout_box().get_bounds().get_height()
                            })
                            .unwrap_or(0.0)
                            .min(avail_h);
                        let pin_screen_y: f32 = scroll_rect.get_y() + SPACE_MD;
                        let max_sticky: f32 = (wide_rect.get_height() - toc_h).max(0.0);
                        let sticky_y: f32 =
                            (pin_screen_y - wide_rect.get_y()).clamp(0.0, max_sticky);
                        if let Some(host_node) = tree.get_node_mut(sticky_toc_host) {
                            let cur_ty: f32 = host_node
                                .style_ref()
                                .get_paint()
                                .get_transform()
                                .get_translate_y();
                            if (cur_ty - sticky_y).abs() > 0.25 {
                                host_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::new(0.0, sticky_y, 1.0, 1.0, 0.0));
                                tree.mark_dirty(sticky_toc_host, DIRTY_PAINT);
                            }
                        }
                        let spy_line_y: f32 = scroll_rect.get_y() + SPACE_MD + 40.0;
                        let mut active_candidate: Option<String> = None;
                        for (item, match_text) in spy_entries.iter() {
                            if let Some(node_id) =
                                find_section_text_node(tree, article_col_node, match_text.as_str())
                                && let Some(rect_b) = tree.node_screen_bounds(node_id)
                                && rect_b.get_y() <= spy_line_y
                            {
                                active_candidate = Some(item.get_slug().clone());
                            }
                        }
                        next_slug = active_candidate.or_else(|| {
                            spy_entries
                                .first()
                                .map(|entry: &(EuvDocTocItem, String)| entry.0.get_slug().clone())
                        });
                    }
                },
                (),
            );
            if let Some(slug_str) = next_slug {
                let _: bool = active_toc_slug.set_if_changed(slug_str);
            }
        })
    });
    let prev_sel: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let sel_ctx: Context = md_ctx.clone();
    let (sel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_sel: bool = selectable_sig.get();
            if prev_sel.replace(next_sel) == next_sel {
                return;
            }
            let _: bool = {
                if let Some(mut updated_value) = disabled_code_ids.try_get_untracked() {
                    {
                        let ids: &mut Vec<(NodeId, TextSelectMode)> = &mut updated_value;
                        sel_ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                apply_subtree_selectable_in_place(
                                    tree,
                                    code_host_id,
                                    next_sel,
                                    ids,
                                );
                            },
                            (),
                        );
                    }
                    disabled_code_ids.set(updated_value)
                } else {
                    false
                }
            };
            let _: bool = {
                if let Some(mut updated_value) = disabled_doc_ids.try_get_untracked() {
                    {
                        let ids: &mut Vec<(NodeId, TextSelectMode)> = &mut updated_value;
                        sel_ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                apply_subtree_selectable_in_place(tree, md_doc_node, next_sel, ids);
                            },
                            (),
                        );
                    }
                    disabled_doc_ids.set(updated_value)
                } else {
                    false
                }
            };
        })
    });
    md_ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page_node, toc_scope);
            tree.attach_scope(page_node, sel_scope);
        },
        (),
    );
    page_node
}
