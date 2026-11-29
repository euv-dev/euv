use super::*;

/// Mutates text selectability flags in-place across a mounted subtree without tearing down `bind_children` or Mermaid canvases.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active retained scene tree.
/// - `NodeId` - Root node of the subtree to update.
/// - `bool` - Target selectability state (`true` restores content nodes, `false` disables selectable content nodes).
/// - `&mut Vec<NodeId>` - Stored list of content node IDs disabled while `enabled == false`.
pub(crate) fn apply_subtree_selectable_in_place(
    tree: &mut SceneTree,
    root: NodeId,
    enabled: bool,
    disabled_ids: &mut Vec<NodeId>,
) {
    if !enabled {
        disabled_ids.clear();
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(id) = stack.pop() {
            let mut should_disable: bool = false;
            if let Some(node) = tree.get_node(id) {
                if !node.get_alive() {
                    continue;
                }
                should_disable = node.style_ref().get_text().get_selectable();
            }
            stack.extend(tree.children_iter(id));
            if should_disable && let Some(node_mut) = tree.get_node_mut(id) {
                node_mut
                    .get_mut_style()
                    .get_mut_text()
                    .set_selectable(false);
                disabled_ids.push(id);
                tree.mark_dirty(id, DIRTY_PAINT);
            }
        }
        tree.clear_text_selection();
    } else {
        for id in disabled_ids.drain(..) {
            if let Some(node_mut) = tree.get_node_mut(id)
                && node_mut.get_alive()
            {
                node_mut.get_mut_style().get_mut_text().set_selectable(true);
                tree.mark_dirty(id, DIRTY_PAINT);
            }
        }
    }
}

/// Mounts the Markdown & Code Studio page showcasing exact VS Code `Eva Light Bold` / `Eva Dark Bold` `EuvCodeBlock` and the complete native GFM Markdown component suite.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Markdown & Code Studio page handle.
pub fn mount_markdown_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
    let st_toggle: ShowcaseState = state.clone();
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let lang_tab: Signal<usize> = state.get_markdown_lang_tab();
    let selectable_sig: Signal<bool> = state.get_markdown_selectable();
    let copy_log: Signal<String> = state.get_markdown_copy_log();
    let link_log: Signal<String> = state.get_markdown_link_log();
    let tasks_toggled: Signal<u32> = state.get_markdown_tasks_toggled();
    let copy_log_doc: Signal<String> = copy_log;
    let link_log_doc: Signal<String> = link_log;
    let tasks_doc: Signal<u32> = tasks_toggled;
    let disabled_code_ids: Signal<Vec<NodeId>> = Signal::new(Vec::new());
    let disabled_doc_ids: Signal<Vec<NodeId>> = Signal::new(Vec::new());
    let md_ctx: Context = current_context();
    let active_theme_desc = move || -> String {
        match theme_mode_sig.get() {
            ThemeMode::Light => MD_THEME_DESC_LIGHT.to_string(),
            ThemeMode::Dark => MD_THEME_DESC_DARK.to_string(),
        }
    };
    let swatch_nodes: Vec<NodeId> = (0usize..6usize)
        .map(|slot: usize| {
            let swatch_style = move || -> Style {
                let live_eva: CodeThemePalette = CodeThemePalette::resolve(theme_mode_sig.get());
                let col: Color = match slot {
                    0 => live_eva.get_background(),
                    1 => live_eva.get_keyword(),
                    2 => live_eva.get_function(),
                    3 => live_eva.get_number(),
                    4 => live_eva.get_constant(),
                    _ => live_eva.get_property(),
                };
                Style::default()
                    .width(Length::Px(22.0))
                    .height(Length::Px(22.0))
                    .radius(6.0)
                    .background(col)
                    .border(1.0, live_eva.get_border())
            };
            view! {
                view {
                    bind_style: swatch_style
                }
            }
        })
        .collect();
    let on_toggle_eva = move |_: &UiEvent| {
        st_toggle.toggle_theme_mode();
    };
    let on_emit_pulse = move |_: &UiEvent| {
        emit!(ShowcasePulseEvent {
            source: ROUTE_MARKDOWN.to_string(),
            seq: 1,
        });
    };
    let code_ctx: Context = md_ctx.clone();
    let build_code_tab = move || -> Vec<NodeId> {
        let tab: usize = lang_tab.get();
        let is_sel: bool = selectable_sig.get_untracked();
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let (src, lang, fname): (&str, &str, &str) = match tab {
            1 => (MD_SAMPLE_TS, MD_LANG_TS, MD_FILE_TS),
            2 => (MD_SAMPLE_JSON, MD_LANG_JSON, MD_FILE_JSON),
            3 => (MD_SAMPLE_DIFF, MD_LANG_DIFF, MD_FILE_DIFF),
            _ => (MD_SAMPLE_RUST, MD_LANG_RUST, MD_FILE_RUST),
        };
        let cb_log: Signal<String> = copy_log;
        let block: NodeId = EuvCodeBlock::new(src.to_string(), live_tok)
            .language(lang)
            .filename(fname)
            .line_numbers(true)
            .max_height(260.0)
            .selectable(true)
            .on_copy(move |txt: &str| {
                let _: bool = cb_log.set(format!(
                    "Copied {} bytes ({lang}) via Eva Bold EuvCodeBlock",
                    txt.len()
                ));
            })
            .mount();
        let _: bool = disabled_code_ids.update(|ids: &mut Vec<NodeId>| {
            ids.clear();
            if !is_sel {
                code_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        apply_subtree_selectable_in_place(tree, block, false, ids);
                    },
                    (),
                );
            }
        });
        vec![block]
    };
    let telemetry_text = move || -> String {
        format!(
            "Copy: {} | Link: {} | Tasks Toggled: {} | Selectable: {}",
            copy_log.get(),
            link_log.get(),
            tasks_toggled.get(),
            selectable_sig.get()
        )
    };
    let live_tok_doc: ThemeTokens = live_tokens_untracked(tokens);
    let md_doc_node: NodeId = EuvMarkdown::new(MD_FULL_DOCUMENT.to_string(), live_tok_doc)
        .selectable(true)
        .on_link(move |url: &str| {
            let _: bool = link_log_doc.set(url.to_string());
        })
        .on_copy(move |code: &str| {
            let _: bool =
                copy_log_doc.set(format!("Copied {} bytes from Markdown block", code.len()));
        })
        .on_toggle_task(move |_idx: usize, _checked: bool| {
            let _: bool = tasks_doc.update(|n: &mut u32| *n += 1);
        })
        .mount();
    let mut code_host_id: NodeId = NodeId::default();
    let page_node: NodeId = view! {
        EuvPage {
            title: MD_STUDIO_TITLE.to_string()
            subtitle: MD_STUDIO_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: MD_THEME_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: MD_THEME_CARD_SUB
                text {
                    style: {
                        font_size: 12.5
                        font_family: FontFamily::Monospace
                        font_weight: FontWeight::SemiBold
                        color: eva.get_keyword()
                    }
                    { active_theme_desc }
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        align: AlignItems::Center
                        flex_wrap: FlexWrap::Wrap
                        gap: SPACE_SM
                    }
                    ..swatch_nodes
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_TOGGLE_EVA_MODE.to_string()
                        tokens: tokens
                        sm()
                        on_click: on_toggle_eva
                    }
                    EuvButton {
                        label: BTN_EMIT_PULSE.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_emit_pulse
                    }
                    EuvSwitch {
                        checked: selectable_sig
                        label: MD_SELECTABLE_LABEL.to_string()
                        tokens: tokens
                    }
                }
            }
            EuvCard {
                title: MD_CODE_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: MD_CODE_CARD_SUB
                EuvSegmented {
                    options: vec![
                        MD_TAB_RUST.to_string(),
                        MD_TAB_TS.to_string(),
                        MD_TAB_JSON.to_string(),
                        MD_TAB_DIFF.to_string(),
                    ]
                    selected: lang_tab
                    tokens: tokens
                }
                column {
                    node_ref: code_host_id
                    style: {
                        width: Length::Percent(100.0)
                    }
                    bind_children: build_code_tab
                }
                text {
                    style: {
                        font_size: 12.0
                        font_family: FontFamily::Monospace
                        color: p.get_primary()
                    }
                    { telemetry_text }
                }
            }
            EuvCard {
                title: MD_DOC_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: MD_DOC_CARD_SUB
                column {
                    style: {
                        width: Length::Percent(100.0)
                    }
                    { md_doc_node }
                }
            }
        }
    };
    let prev_sel: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let sel_ctx: Context = md_ctx.clone();
    let (sel_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_sel: bool = selectable_sig.get();
            if prev_sel.replace(next_sel) == next_sel {
                return;
            }
            let _: bool = disabled_code_ids.update(|ids: &mut Vec<NodeId>| {
                sel_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        apply_subtree_selectable_in_place(tree, code_host_id, next_sel, ids);
                    },
                    (),
                );
            });
            let _: bool = disabled_doc_ids.update(|ids: &mut Vec<NodeId>| {
                sel_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        apply_subtree_selectable_in_place(tree, md_doc_node, next_sel, ids);
                    },
                    (),
                );
            });
        })
    });
    md_ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page_node, sel_scope);
        },
        (),
    );
    page_node
}
