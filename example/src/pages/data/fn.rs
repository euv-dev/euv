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
        let live: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let row_label: String = format!("{DATA_ROW_PREFIX}{idx}");
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(DATA_VLIST_ROW_H))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
            Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
        };
        let text_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Color(live_p.get_foreground())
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
    let on_scroll_down = move |_: &Event| {
        vlist_down.scroll_by(160.0);
    };
    let on_scroll_top = move |_: &Event| {
        let _: bool = scroll_y.set_if_changed(0.0);
    };
    let scroll_readout = move || -> String {
        let pos_y: f32 = scroll_y.get();
        let safe_y: f32 = if pos_y.is_finite() && pos_y > 0.0 {
            pos_y
        } else {
            0.0
        };
        let top_row: usize = (safe_y / DATA_VLIST_ROW_H).floor() as usize;
        format!("scroll_y={safe_y:.0}px | top_row=#{top_row} / {DATA_VLIST_ROWS}")
    };
    let column_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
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
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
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
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let text_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(palette.get_muted_foreground())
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
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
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

/// Builds the multi-level demonstration project tree showcasing embedded `vscode-icons` folders, language files, and Git status badges.
///
/// # Returns
///
/// - `Vec<EuvFileTreeNode>` - Hierarchical project tree for the interactive `EuvFileExplorer` showcase card.
#[must_use]
pub(crate) fn build_showcase_file_tree_nodes() -> Vec<EuvFileTreeNode> {
    vec![
        EuvFileTreeNode::dir(
            DATA_EXP_DIR_SRC,
            DATA_EXP_DIR_SRC,
            vec![
                {
                    let mut item_val: EuvFileTreeNode =
                        EuvFileTreeNode::file(DATA_EXP_PATH_LIB_RS, DATA_EXP_NAME_LIB_RS);
                    let _: &mut EuvFileTreeNode =
                        item_val.set_git_status(VscodeGitStatus::Modified);
                    item_val
                },
                EuvFileTreeNode::file(DATA_EXP_PATH_MAIN_RS, DATA_EXP_NAME_MAIN_RS),
                EuvFileTreeNode::file(DATA_EXP_PATH_STYLES_CSS, DATA_EXP_NAME_STYLES_CSS),
                {
                    let mut item_val: EuvFileTreeNode =
                        EuvFileTreeNode::file(DATA_EXP_PATH_INDEX_HTML, DATA_EXP_NAME_INDEX_HTML);
                    let _: &mut EuvFileTreeNode =
                        item_val.set_git_status(VscodeGitStatus::Untracked);
                    item_val
                },
            ],
        ),
        EuvFileTreeNode::dir(
            DATA_EXP_DIR_CRATES,
            DATA_EXP_DIR_CRATES,
            vec![
                EuvFileTreeNode::dir(
                    DATA_EXP_DIR_CRATES_UI,
                    DATA_EXP_NAME_UI,
                    vec![
                        {
                            let mut item_val: EuvFileTreeNode = EuvFileTreeNode::file(
                                DATA_EXP_PATH_UI_CARGO,
                                DATA_EXP_NAME_CARGO_TOML,
                            );
                            let _: &mut EuvFileTreeNode =
                                item_val.set_git_status(VscodeGitStatus::Modified);
                            item_val
                        },
                        {
                            let mut item_val: EuvFileTreeNode = EuvFileTreeNode::file(
                                DATA_EXP_PATH_UI_EXPLORER,
                                DATA_EXP_NAME_EXPLORER_RS,
                            );
                            let _: &mut EuvFileTreeNode =
                                item_val.set_git_status(VscodeGitStatus::Added);
                            item_val
                        },
                    ],
                ),
                EuvFileTreeNode::dir(
                    DATA_EXP_DIR_CRATES_WEB,
                    DATA_EXP_NAME_WEB,
                    vec![
                        EuvFileTreeNode::file(DATA_EXP_PATH_WEB_PKG, DATA_EXP_NAME_PKG_JSON),
                        EuvFileTreeNode::file(DATA_EXP_PATH_WEB_TSCONFIG, DATA_EXP_NAME_TSCONFIG),
                    ],
                ),
            ],
        ),
        EuvFileTreeNode::dir(
            DATA_EXP_DIR_ASSETS,
            DATA_EXP_DIR_ASSETS,
            vec![
                EuvFileTreeNode::file(DATA_EXP_PATH_SCHEMA_SQL, DATA_EXP_NAME_SCHEMA_SQL),
                {
                    let mut item_val: EuvFileTreeNode =
                        EuvFileTreeNode::file(DATA_EXP_PATH_DEPLOY_YML, DATA_EXP_NAME_DEPLOY_YML);
                    let _: &mut EuvFileTreeNode = item_val.set_git_status(VscodeGitStatus::Added);
                    item_val
                },
            ],
        ),
        EuvFileTreeNode::dir(
            DATA_EXP_DIR_GITHUB,
            DATA_EXP_DIR_GITHUB,
            vec![EuvFileTreeNode::dir(
                DATA_EXP_DIR_WORKFLOWS,
                DATA_EXP_NAME_WORKFLOWS,
                vec![EuvFileTreeNode::file(
                    DATA_EXP_PATH_CI_YML,
                    DATA_EXP_NAME_CI_YML,
                )],
            )],
        ),
        {
            let mut item_val: EuvFileTreeNode = EuvFileTreeNode::dir(
                DATA_EXP_DIR_TARGET,
                DATA_EXP_DIR_TARGET,
                vec![{
                    let mut debug_node: EuvFileTreeNode =
                        EuvFileTreeNode::file(DATA_EXP_PATH_DEBUG_LOG, DATA_EXP_NAME_DEBUG_LOG);
                    let _: &mut EuvFileTreeNode =
                        debug_node.set_git_status(VscodeGitStatus::Ignored);
                    debug_node
                }],
            );
            let _: &mut EuvFileTreeNode = item_val.set_git_status(VscodeGitStatus::Ignored);
            item_val
        },
        {
            let mut item_val: EuvFileTreeNode =
                EuvFileTreeNode::file(DATA_EXP_NAME_CARGO_TOML, DATA_EXP_NAME_CARGO_TOML);
            let _: &mut EuvFileTreeNode = item_val.set_git_status(VscodeGitStatus::Modified);
            item_val
        },
        EuvFileTreeNode::file(DATA_EXP_NAME_DOCKERFILE, DATA_EXP_NAME_DOCKERFILE),
        EuvFileTreeNode::file(DATA_EXP_NAME_README_MD, DATA_EXP_NAME_README_MD),
        EuvFileTreeNode::file(DATA_EXP_NAME_GITIGNORE, DATA_EXP_NAME_GITIGNORE),
    ]
}

/// Mounts the interactive VS Code File Explorer showcase card powered by `EuvFileExplorer` and the embedded 1,664-icon `vscode-icons` bundle.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive File Explorer card node.
pub(crate) fn mount_data_file_explorer_card(tokens: ThemeTokens) -> NodeId {
    let nodes: Vec<EuvFileTreeNode> = build_showcase_file_tree_nodes();
    let mut initial_expanded: BTreeSet<String> = BTreeSet::new();
    let _: bool = initial_expanded.insert(DATA_EXP_DIR_SRC.to_string());
    let _: bool = initial_expanded.insert(DATA_EXP_DIR_CRATES.to_string());
    let _: bool = initial_expanded.insert(DATA_EXP_DIR_CRATES_UI.to_string());
    let _: bool = initial_expanded.insert(DATA_EXP_DIR_ASSETS.to_string());
    let expanded_dirs: Signal<BTreeSet<String>> = Signal::new(initial_expanded);
    let selected_path: Signal<String> = Signal::new(DATA_EXP_PATH_LIB_RS.to_string());
    let filter_query: Signal<String> = Signal::new(String::new());
    let explorer_node: NodeId = EuvFileExplorer::new(nodes, tokens)
        .title(DATA_EXPLORER_ROOT_TITLE)
        .expanded_dirs(expanded_dirs)
        .selected_path(selected_path)
        .filter_query(filter_query)
        .filter_placeholder(DATA_EXPLORER_FILTER_PH)
        .show_filter(true)
        .show_toolbar(true)
        .max_height(DATA_EXPLORER_VIEWPORT_H)
        .mount();
    let status_readout = move || -> String {
        let cur_path: String = selected_path.get();
        let active_label: &str = if cur_path.is_empty() {
            DATA_TREE_NONE
        } else {
            cur_path.as_str()
        };
        let open_count: usize = expanded_dirs.get().len();
        format!(
            "{DATA_EXPLORER_SELECTED_PREFIX}: {active_label}  |  {DATA_EXPLORER_EXPANDED_PREFIX}: {open_count}"
        )
    };
    let wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let footer_bar_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_pal: ThemePalette = live_tok.get_palette();
        let live_geom: ThemeGeometry = live_tok.get_geometry();
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(live_pal.get_muted())
            Paint::Border(Border::new(live_geom.get_border_width(), live_pal.get_border()))
            Paint::Radius(Length::Number(live_geom.get_radius_sm()))
        }
    };
    let status_text_style = move || -> Style {
        let live_pal: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(live_pal.get_foreground())
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
        }
    };
    let legend_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    view! {
        EuvSection {
            title: DATA_EXPLORER_TITLE.to_string()
            subtitle: DATA_EXPLORER_SUB.to_string()
            tokens: tokens
            column {
                style: wrap_style
                { explorer_node }
                row {
                    bind_style: footer_bar_style
                    text {
                        bind_style: status_text_style
                        { status_readout }
                    }
                    row {
                        style: legend_row_style
                        EuvTag {
                            label: DATA_EXPLORER_GIT_LEGEND_MOD.to_string()
                            tone: EuvTone::Primary
                            tokens: tokens
                        }
                        EuvTag {
                            label: DATA_EXPLORER_GIT_LEGEND_ADD.to_string()
                            tone: EuvTone::Success
                            tokens: tokens
                        }
                        EuvTag {
                            label: DATA_EXPLORER_GIT_LEGEND_UNT.to_string()
                            tone: EuvTone::Warning
                            tokens: tokens
                        }
                        EuvTag {
                            label: DATA_EXPLORER_GIT_LEGEND_IGN.to_string()
                            tone: EuvTone::Neutral
                            tokens: tokens
                        }
                    }
                }
            }
        }
    }
}

/// Mounts the Data Display page featuring `EuvStatGrid`, interactive `EuvFileExplorer`, 100k `EuvVirtualList`, `EuvDataTable`, fullscreen `EuvTable`, `EuvTree`, and `EuvProgress`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted data display page node.
pub(crate) fn mount_data_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let explorer_card: NodeId = mount_data_file_explorer_card(tokens);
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
            { explorer_card }
            { bottom_grid }
        }
    }
}
