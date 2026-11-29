use super::*;

/// Mounts the reactive 10,000-row virtualized scrollable list plus pagination, steps, accordion, and progress.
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
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let scroll_y: Signal<f32> = state.get_list_scroll_y();
    let vlist: EuvVirtualList =
        EuvVirtualList::new(10_000, 32.0, scroll_y, tokens).viewport_height(224.0);
    let vlist_down: EuvVirtualList = vlist.clone();
    let list_node: NodeId = vlist.mount_with(move |idx: usize| {
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(32.0)
                    padding: Edges::symmetric(SPACE_XS, SPACE_MD)
                    align: AlignItems::Center
                    border: (g.get_border_width(), p.get_border())
                }
                text {
                    style: {
                        font_size: 13.0
                        color: p.get_foreground()
                    }
                    { format!("{ROW_PREFIX}{idx}") }
                }
            }
        }
    });
    let aspect_inner: NodeId = view! {
        column {
            style: {
                align: AlignItems::Center
                gap: SPACE_XS
            }
            text {
                style: {
                    font_size: 14.0
                    font_weight: FontWeight::SemiBold
                    color: p.get_foreground()
                }
                "16:9 shadcn AspectRatio"
            }
            text {
                style: {
                    font_size: 12.0
                    color: p.get_muted_foreground()
                }
                "Responsive container locked to 16:9 ratio"
            }
        }
    };
    let tree_sel: Signal<Option<String>> = state.get_tree_selected();
    view! {
        EuvPage {
            title: DATA_TITLE.to_string()
            subtitle: DATA_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: DATA_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: DATA_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvMenubar {
                        menus: vec!["File".to_string(), "Edit".to_string(), "View".to_string(), "Profiles".to_string()]
                        active_menu: state.get_menubar_active()
                        tokens: tokens
                    }
                    row {
                        style: c_action_row()
                        EuvBadge {
                            label: BADGE_READY.to_string()
                            tone: EuvTone::Success
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BADGE_LIVE.to_string()
                            tone: EuvTone::Primary
                            tokens: tokens
                        }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_SCROLL_DOWN.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                vlist_down.scroll_by(160.0);
                            }
                        }
                        EuvButton {
                            label: BTN_SCROLL_TOP.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: bool = scroll_y.set_if_changed(0.0);
                            }
                        }
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || format!("scroll_y={:.0}px | top_row=#{}", scroll_y.get(), (scroll_y.get() / 32.0).floor() as usize) }
                    }
                    EuvProgress {
                        value: 0.84
                        tokens: tokens
                    }
                    { list_node }
                    EuvCommand {
                        items: vec!["Switch to Dark Mode".to_string(), "Open OTA Updates".to_string(), "Run Physics Tick".to_string()]
                        selected: state.get_command_selected()
                        tokens: tokens
                        query: state.get_command_query()
                        placeholder: "Search commands..."
                    }
                    EuvCarousel {
                        slides: vec![
                            "Slide 1: Native Metal & Vulkan".to_string(),
                            "Slide 2: Complete shadcn/ui Parity".to_string(),
                            "Slide 3: Instant Responsive Resize".to_string(),
                        ]
                        active_slide: state.get_carousel_index()
                        tokens: tokens
                    }
                    column {
                        style: {
                            width: Length::Percent(100.0)
                            max_width: Length::Px(360.0)
                        }
                        EuvAspectRatio {
                            ratio: 16.0 / 9.0
                            child: aspect_inner
                            tokens: tokens
                        }
                    }
                    EuvPagination {
                        current: state.get_page_index()
                        total_pages: 12
                        tokens: tokens
                    }
                    EuvSteps {
                        labels: vec!["Layout".to_string(), "Paint".to_string(), "Present".to_string()]
                        active: state.get_step_index()
                        tokens: tokens
                    }
                    EuvTree {
                        roots: vec![EuvTreeNode::new(
                            TREE_NODE_WORKSPACE.to_string(),
                            vec![
                                EuvTreeNode::new(
                                    TREE_NODE_CORE.to_string(),
                                    vec![
                                        EuvTreeNode::new(TREE_NODE_RENDER.to_string(), Vec::new()),
                                        EuvTreeNode::new(TREE_NODE_REACTIVE.to_string(), Vec::new()),
                                    ],
                                ),
                                EuvTreeNode::new(TREE_NODE_UI.to_string(), Vec::new()),
                                EuvTreeNode::new(TREE_NODE_PERF.to_string(), Vec::new()),
                            ],
                        )]
                        tokens: tokens
                        selected: state.get_tree_selected()
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || {
                            let cur: String = tree_sel
                            .get()
                            .unwrap_or_else(|| TREE_NONE_SELECTED.to_string());
                            format!("{TREE_SELECTED_PREFIX}: {cur}")
                        } }
                    }
                    EuvAccordion {
                        items: vec![EuvAccordionItem::new(
                            "Virtualization".to_string(),
                            "Only visible rows + overscan are materialized in O(visible).".to_string(),
                        )]
                        open_index: state.get_accordion_open()
                        tokens: tokens
                    }
                }
            }
        }
    }
}
