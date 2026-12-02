use super::*;

/// Mounts the 100,000-Row Virtual Viewport card preserving `Scroll Down (+160px)` and `Back to Top` controls.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_data_vlist_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let scroll_y: Signal<f32> = state.get_list_scroll_y();
    let vlist: EuvVirtualList =
        EuvVirtualList::new(DATA_VLIST_ROWS, DATA_VLIST_ROW_H, scroll_y, tokens)
            .viewport_height(DATA_VLIST_VIEWPORT_H);
    let vlist_down: EuvVirtualList = vlist.clone();
    let list_node: NodeId = vlist.mount_with(move |idx: usize| {
        let live: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let row_label: String = format!("{DATA_ROW_PREFIX}{idx}");
        let row_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(DATA_VLIST_ROW_H))
            Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            AlignItems::Center
            Border::new(live_g.get_border_width(), live_p.get_border())
        };
        let text_fifth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            TextColor(live_p.get_foreground())
        };
        view! {
            row {
                style: row_style
                text {
                    style: text_fifth_style
                    { row_label }
                }
            }
        }
    });
    let on_scroll_down = move |_: &UiEvent| {
        vlist_down.scroll_by(160.0);
    };
    let on_scroll_top = move |_: &UiEvent| {
        let _: bool = scroll_y.set_if_changed(0.0);
    };
    let scroll_readout = move || -> String {
        let pos_y: f32 = scroll_y.get();
        let top_row: usize = (pos_y / DATA_VLIST_ROW_H).floor() as usize;
        format!("scroll_y={pos_y:.0}px | top_row=#{top_row} / {DATA_VLIST_ROWS}")
    };
    let column_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let text_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DATA_VLIST_TITLE.to_string()
            tokens: tokens
            subtitle: DATA_VLIST_SUB
            column {
                style: column_quaternary_style
                EuvActionRow {
                    EuvButton {
                        label: DATA_BTN_SCROLL_DOWN.to_string()
                        tokens: tokens
                        small()
                        on_click: on_scroll_down
                    }
                    EuvButton {
                        label: DATA_BTN_SCROLL_TOP.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_scroll_top
                    }
                }
                text {
                    style: text_quaternary_style
                    { scroll_readout }
                }
                { list_node }
            }
        }
    }
}

/// Mounts the Sortable & Filterable `EuvDataTable` card.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_data_datatable_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let sort_asc: Signal<bool> = state.get_lab_table_sort_asc();
    let selected_row: Signal<Option<usize>> = state.get_lab_table_selected();
    let headers: Vec<String> = vec![
        DATA_DTABLE_H_TARGET.to_string(),
        DATA_DTABLE_H_FONT.to_string(),
        DATA_DTABLE_H_STATUS.to_string(),
    ];
    let rows: Vec<Vec<String>> = vec![
        vec![
            LABEL_PLATFORM_ANDROID.to_string(),
            DATA_DTABLE_R1_FONT.to_string(),
            DATA_DTABLE_R1_STATUS.to_string(),
        ],
        vec![
            DATA_DTABLE_R2_TARGET.to_string(),
            DATA_DTABLE_R2_FONT.to_string(),
            DATA_DTABLE_R2_STATUS.to_string(),
        ],
        vec![
            LABEL_PLATFORM_MACOS.to_string(),
            DATA_DTABLE_R3_FONT.to_string(),
            DATA_DTABLE_R3_STATUS.to_string(),
        ],
        vec![
            DATA_DTABLE_R4_TARGET.to_string(),
            DATA_DTABLE_R4_FONT.to_string(),
            DATA_DTABLE_R4_STATUS.to_string(),
        ],
    ];
    let table_readout = move || -> String {
        let dir: &str = if sort_asc.get() { "ASC" } else { "DESC" };
        let sel: String = selected_row
            .get()
            .map(|idx: usize| format!("Row #{idx}"))
            .unwrap_or_else(|| DATA_TREE_NONE.to_string());
        format!("Sort: {dir} | Selected: {sel}")
    };
    let column_tertiary_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let text_tertiary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DATA_DTABLE_TITLE.to_string()
            tokens: tokens
            subtitle: DATA_DTABLE_SUB
            column {
                style: column_tertiary_style
                EuvDataTable {
                    headers: headers
                    rows: rows
                    tokens: tokens
                    filter: state.get_lab_table_filter()
                    sort_ascending: sort_asc
                    selected_row: selected_row
                }
                text {
                    style: text_tertiary_style
                    { table_readout }
                }
            }
        }
    }
}

/// Mounts the Structured `EuvTable` card featuring no-ellipsis wrapped cells and fullscreen expansion.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_data_table_card(tokens: ThemeTokens) -> NodeId {
    let headers: Vec<String> = vec![
        DATA_TABLE_H_CRATE.to_string(),
        DATA_TABLE_H_ROLE.to_string(),
        DATA_TABLE_H_BUDGET.to_string(),
    ];
    let rows: Vec<Vec<String>> = vec![
        vec![
            DATA_TABLE_R1_CRATE.to_string(),
            DATA_TABLE_R1_ROLE.to_string(),
            DATA_TABLE_R1_BUDGET.to_string(),
        ],
        vec![
            DATA_TABLE_R2_CRATE.to_string(),
            DATA_TABLE_R2_ROLE.to_string(),
            DATA_TABLE_R2_BUDGET.to_string(),
        ],
        vec![
            DATA_TABLE_R3_CRATE.to_string(),
            DATA_TABLE_R3_ROLE.to_string(),
            DATA_TABLE_R3_BUDGET.to_string(),
        ],
    ];
    view! {
        EuvCard {
            title: DATA_TABLE_TITLE.to_string()
            tokens: tokens
            subtitle: DATA_TABLE_SUB
            EuvTable {
                headers: headers
                rows: rows
                tokens: tokens
            }
        }
    }
}

/// Mounts the Workspace Tree & Progress card combining `EuvTree` and `EuvProgress` bars.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted card node.
pub(crate) fn mount_data_tree_progress_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let tree_sel: Signal<Option<String>> = state.get_tree_selected();
    let roots: Vec<EuvTreeNode> = vec![EuvTreeNode::new(
        DATA_TREE_WORKSPACE.to_string(),
        vec![
            EuvTreeNode::new(
                DATA_TREE_CORE.to_string(),
                vec![
                    EuvTreeNode::new(DATA_TREE_RENDER.to_string(), Vec::new()),
                    EuvTreeNode::new(DATA_TREE_REACTIVE.to_string(), Vec::new()),
                ],
            ),
            EuvTreeNode::new(DATA_TREE_UI.to_string(), Vec::new()),
            EuvTreeNode::new(DATA_TREE_PERF.to_string(), Vec::new()),
        ],
    )];
    let tree_readout = move || -> String {
        let cur: String = tree_sel.get().unwrap_or_else(|| DATA_TREE_NONE.to_string());
        format!("{DATA_TREE_SELECTED_PREFIX}: {cur}")
    };
    let progress_specs: [(&str, f32); 3] = [
        (DATA_PROG_LAYOUT, 0.92),
        (DATA_PROG_ATLAS, 0.64),
        (DATA_PROG_VRAM, 0.84),
    ];
    let progress_rows: Vec<NodeId> = progress_specs
        .iter()
        .map(|(label_text, val): &(&str, f32)| {
            let caption: String = (*label_text).to_string();
            let pct: f32 = *val;
            let column_secondary_style: Style = style! {
                Width(Length::Percent(100.0))
                Gap(SPACE_XS)
            };
            let text_secondary_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(12.0)
                TextColor(palette.get_muted_foreground())
            };
            view! {
                column {
                    style: column_secondary_style
                    text {
                        style: text_secondary_style
                        { caption }
                    }
                    EuvProgress {
                        value: pct
                        tokens: tokens
                    }
                }
            }
        })
        .collect();
    let column_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let text_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DATA_TREE_TITLE.to_string()
            tokens: tokens
            subtitle: DATA_TREE_SUB
            column {
                style: column_style
                EuvTree {
                    roots: roots
                    tokens: tokens
                    selected: tree_sel
                }
                text {
                    style: text_style
                    { tree_readout }
                }
                ..progress_rows
            }
        }
    }
}

/// Mounts the Data Display page featuring `EuvStatGrid`, 100k `EuvVirtualList`, `EuvDataTable`, fullscreen `EuvTable`, `EuvTree`, and `EuvProgress`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted data display page node.
pub fn mount_data_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let top_cards: Vec<NodeId> = vec![
        mount_data_vlist_card(state, tokens),
        mount_data_datatable_card(state, tokens),
    ];
    let bottom_cards: Vec<NodeId> = vec![
        mount_data_table_card(tokens),
        mount_data_tree_progress_card(state, tokens),
    ];
    let top_grid: NodeId = mount_responsive_grid(top_cards, 2);
    let bottom_grid: NodeId = mount_responsive_grid(bottom_cards, 2);
    view! {
        EuvPage {
            title: DATA_TITLE.to_string()
            subtitle: DATA_SUBTITLE.to_string()
            tokens: tokens
            EuvStatGrid {
                EuvStatCard {
                    label: DATA_KPI_ROWS_LABEL.to_string()
                    value: DATA_KPI_ROWS_VAL.to_string()
                    caption: DATA_KPI_ROWS_CAP.to_string()
                    tokens: tokens
                }
                EuvStatCard {
                    label: DATA_KPI_COMPLEXITY_LABEL.to_string()
                    value: DATA_KPI_COMPLEXITY_VAL.to_string()
                    caption: DATA_KPI_COMPLEXITY_CAP.to_string()
                    tokens: tokens
                }
                EuvStatCard {
                    label: DATA_KPI_TREE_LABEL.to_string()
                    value: DATA_KPI_TREE_VAL.to_string()
                    caption: DATA_KPI_TREE_CAP.to_string()
                    tokens: tokens
                }
            }
            { top_grid }
            { bottom_grid }
        }
    }
}
