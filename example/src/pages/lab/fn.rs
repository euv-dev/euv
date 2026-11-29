use super::*;

/// Mounts the complete shadcn/ui component showcase and production edge-case regression lab.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted UI & Edge Lab page node.
pub fn mount_lab_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let ctx: Context = current_context();
    let chart_data: Vec<EuvChartPoint> = vec![
        EuvChartPoint::new("Mon".to_string(), 60.0),
        EuvChartPoint::new("Tue".to_string(), 88.0),
        EuvChartPoint::new("Wed".to_string(), 118.0),
        EuvChartPoint::new("Thu".to_string(), 104.0),
        EuvChartPoint::new("Fri".to_string(), 120.0),
        EuvChartPoint::new("Sat".to_string(), 116.0),
    ];
    let left_split: NodeId = view! {
        text {
            style: {
                font_size: 13.0
                color: p.get_foreground()
            }
            "Left Split Pane (Drag handle ->)"
        }
    };
    let right_split: NodeId = view! {
        text {
            style: {
                font_size: 13.0
                color: p.get_muted_foreground()
            }
            "Right Split Pane (Zero rebuild on drag)"
        }
    };
    let rtl_sig: Signal<bool> = state.get_lab_rtl_mode();
    let block_scroll: Signal<bool> = state.get_lab_block_scroll_chain();
    let stop_bubble: Signal<bool> = state.get_lab_stop_click_bubble();
    let parent_clicks: Signal<u32> = state.get_lab_parent_clicks();
    let child_clicks: Signal<u32> = state.get_lab_child_clicks();
    let preserve_cnt: Signal<u32> = state.get_lab_resize_preserve_count();
    let modal_open: Signal<bool> = state.get_modal_open();
    let drawer_open: Signal<bool> = state.get_drawer_open();
    let attach_vis: Signal<bool> = Signal::new(true);
    let q_sel: Signal<Option<usize>> = Signal::new(Some(0));
    let touches_sig: Signal<Vec<(u64, Point)>> = ctx.get_active_touches();
    let pad_bounds_cell: Rc<Cell<Rect>> = Rc::new(Cell::new(Rect::default()));
    let pad_bounds_memo: Rc<Cell<Rect>> = Rc::clone(&pad_bounds_cell);
    let pad_bounds_paint: Rc<Cell<Rect>> = Rc::clone(&pad_bounds_cell);
    let touch_ids_memo: Memo<Vec<u64>> = Memo::new(move || {
        let pad_rect: Rect = pad_bounds_memo.get();
        if pad_rect.get_width() <= 0.0 || pad_rect.get_height() <= 0.0 {
            return Vec::new();
        }
        touches_sig
            .get()
            .into_iter()
            .filter(|(_, pt): &(u64, Point)| pad_rect.contains(*pt))
            .map(|(id, _): (u64, Point)| id)
            .collect()
    });
    let ai_tick: Signal<u32> = Signal::new(0);
    let ai_fps_sig: Signal<f32> = ctx.get_live_fps();
    let ai_hz_sig: Signal<f32> = ctx.get_display_refresh_rate();
    let ai_route_sig: Signal<String> = state.get_route();
    let ai_scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mut touch_pad_id: NodeId = NodeId::default();
    let page: NodeId = view! {
        EuvPage {
            title: "UI & Edge-Case Lab".to_string()
            subtitle: "Full shadcn/ui component parity + multi-touch, propagation, overlay stack, AI Schema v1, and resize-preservation tests".to_string()
            tokens: tokens
            EuvCard {
                title: "Multi-Touch & Gesture Isolation Pad".to_string()
                tokens: tokens
                subtitle: "Simultaneous multi-finger tracking with pointer IDs, pinch distance line, and gesture non-penetration"
                row {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(22.0)
                        align: AlignItems::Center
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.5
                            font_weight: FontWeight::Medium
                            color: p.get_primary()
                            overflow: Overflow::Hidden
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { move || {
                            let ids: Vec<u64> = touch_ids_memo.get();
                            if ids.is_empty() {
                                TOUCH_PAD_READY_TEXT.to_string()
                            } else {
                                let labels: String = ids
                                .iter()
                                .map(|id: &u64| format!("#{id}"))
                                .collect::<Vec<String>>()
                                .join(" ");
                                format!("Inside Pad: {} | Pointers: {labels}", ids.len())
                            }
                        } }
                    }
                }
                canvas {
                    node_ref: touch_pad_id
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(170.0)
                        background: p.get_muted()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_md()
                        stop_scroll_propagation: true
                        stop_event_propagation: true
                    }
                    painter: move |bounds: Rect, dl: &mut DisplayList| {
                        pad_bounds_paint.set(bounds);
                        let pts: Vec<(u64, Point)> = touches_sig.get_untracked();
                        let palette: [Color; 5] = [
                            Color::hex(0x2563EB),
                            Color::hex(0x16A34A),
                            Color::hex(0xEA580C),
                            Color::hex(0x9333EA),
                            Color::hex(0xDC2626),
                        ];
                        let inside_pts: Vec<(u64, Point)> = pts
                        .into_iter()
                        .filter(|(_, pt): &(u64, Point)| bounds.contains(*pt))
                        .collect();
                        if inside_pts.is_empty() {
                            let mut hint_style: TextStyle = TextStyle::default();
                            hint_style
                            .set_font_size(12.0)
                            .set_color(p.get_muted_foreground())
                            .set_align(TextAlign::Center);
                            dl.push(DrawCommand::TextRun {
                                rect: Rect::new(
                                    bounds.get_x() + 12.0,
                                    bounds.get_y() + (bounds.get_height() - 18.0) * 0.5,
                                    (bounds.get_width() - 24.0).max(1.0),
                                    20.0,
                                ),
                                text: TOUCH_PAD_CANVAS_HINT.to_string(),
                                style: hint_style,
                            });
                            return;
                        }
                        if inside_pts.len() >= 2 {
                            for pair in inside_pts.windows(2) {
                                dl.push(DrawCommand::Line {
                                    from: pair[0].1,
                                    to: pair[1].1,
                                    color: p.get_primary().multiply_alpha(0.75),
                                    width: 2.0,
                                });
                            }
                        }
                        for (idx, (pid, pt)) in inside_pts.iter().enumerate() {
                            let col: Color = palette[idx % palette.len()];
                            dl.push(DrawCommand::Circle {
                                center: *pt,
                                radius: 26.0,
                                color: col.multiply_alpha(0.24),
                            });
                            dl.push(DrawCommand::Circle {
                                center: *pt,
                                radius: 10.0,
                                color: col,
                            });
                            let mut tag_style: TextStyle = TextStyle::default();
                            tag_style
                            .set_font_size(11.0)
                            .set_weight(FontWeight::Bold)
                            .set_color(col);
                            dl.push(DrawCommand::TextRun {
                                rect: Rect::new(pt.get_x() + 14.0, pt.get_y() - 24.0, 96.0, 16.0),
                                text: format!("#{pid}({:.0},{:.0})", pt.get_x(), pt.get_y()),
                                style: tag_style,
                            });
                        }
                        let mut hud_style: TextStyle = TextStyle::default();
                        hud_style
                        .set_font_size(11.5)
                        .set_weight(FontWeight::Medium)
                        .set_color(p.get_foreground());
                        dl.push(DrawCommand::TextRun {
                            rect: Rect::new(
                                bounds.get_x() + 10.0,
                                bounds.get_y() + 8.0,
                                (bounds.get_width() - 20.0).max(1.0),
                                18.0,
                            ),
                            text: format!("Live Contacts Inside Pad: {}", inside_pts.len()),
                            style: hud_style,
                        });
                    }
                }
            }
            EuvCard {
                title: "AI Schema v1 & Reactive Telemetry Bridge".to_string()
                tokens: tokens
                subtitle: "Live introspection of SceneTree bounds, A11y tree, reactive graph, FPS, and interactive agent actions"
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        color: p.get_foreground()
                    }
                    { move || {
                        let _: u32 = ai_tick.get();
                        let rs: ReactiveStats = reactive_stats();
                        #[cfg(debug_assertions)]
                        let proto_label: &str = AI_SCHEMA_PROTOCOL_VERSION;
                        #[cfg(not(debug_assertions))]
                        let proto_label: &str = AI_SCHEMA_RELEASE_STRIPPED;
                        let bridge_label: &str = if DevAutomationBridge::is_enabled() {
                            AI_BRIDGE_STATUS_ACTIVE
                        } else {
                            AI_BRIDGE_STATUS_OFF
                        };
                        let ai_fps: f32 = ai_fps_sig.get();
                        let ai_hz: f32 = ai_hz_sig.get().clamp(30.0, 480.0);
                        let fps_display: String = if !ai_fps.is_finite() || ai_fps <= 0.05 {
                            LABEL_FPS_IDLE.to_string()
                        } else {
                            format!("{ai_fps:.1}")
                        };
                        format!(
                            "Protocol: {} ({}) | Route: {} | Scheme: {} | Display: {:.0}Hz | Live FPS: {} | Signals: {} | Memos: {} | Effects: {} | Scopes: {} | Clock: {}",
                            proto_label,
                            bridge_label,
                            ai_route_sig.get(),
                            ai_scheme_sig.get().as_str(),
                            ai_hz,
                            fps_display,
                            rs.get_live_signals(),
                            rs.get_live_memos(),
                            rs.get_live_effects(),
                            rs.get_live_scopes(),
                            rs.get_clock()
                        )
                    } }
                }
                EuvActionRow {
                    EuvButton {
                        label: "Refresh AI Telemetry".to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: move |_: &UiEvent| {
                            let _: bool = ai_tick.update(|v: &mut u32| *v = v.wrapping_add(1));
                        }
                    }
                }
                EuvCodeBlock {
                    code: "GET /ai/schema | /ai/snapshot | /ai/a11y | /ai/health\nPOST /ai/query | /ai/action | /ai/script (dev-only; 0B in release)".to_string()
                    tokens: tokens
                }
            }
            EuvCard {
                title: "Complete shadcn/ui Component Parity".to_string()
                tokens: tokens
                subtitle: "Trace, Attachment, Bubble, Marker, Questionnaire, Chart, Combobox, DataTable, DatePicker, InputGroup, Item, NativeSelect, NavigationMenu, Resizable, Separator, Direction, Avatar, Kbd, Spinner, Skeleton, Breadcrumb, Empty"
                row {
                    style: c_action_row()
                    EuvMarker {
                        code: "01".to_string()
                        label: "Zero WebView".to_string()
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                    EuvMarker {
                        code: "02".to_string()
                        label: "120+ FPS".to_string()
                        tone: EuvTone::Success
                        tokens: tokens
                    }
                    EuvMarker {
                        code: "03".to_string()
                        label: "Multi-Touch".to_string()
                        tone: EuvTone::Warning
                        tokens: tokens
                    }
                    EuvAvatar {
                        initials: "EU".to_string()
                        size: 32.0
                        tokens: tokens
                    }
                    EuvKbd {
                        key: "Cmd+K".to_string()
                        tokens: tokens
                    }
                    EuvSpinner {
                        size: 18.0
                        tokens: tokens
                    }
                }
                EuvTrace {
                    title: "Frame Pipeline Trace (1.42ms Total)".to_string()
                    spans: vec![
                        EuvTraceSpan::new("layout.compute".to_string(), 0.14, 0.0, 0.12, EuvTone::Primary),
                        EuvTraceSpan::new("bvh.raytrace_gi".to_string(), 0.88, 0.12, 0.60, EuvTone::Success),
                        EuvTraceSpan::new("fxaa.tonemap".to_string(), 0.24, 0.72, 0.16, EuvTone::Warning),
                        EuvTraceSpan::new("present.blit".to_string(), 0.16, 0.88, 0.12, EuvTone::Neutral),
                    ]
                    tokens: tokens
                }
                EuvAttachment {
                    filename: "vice-boulevard-rt.wasm".to_string()
                    meta: "48.2 KB · application/wasm · SHA-verified".to_string()
                    visible: attach_vis
                    tokens: tokens
                }
                EuvBubble {
                    author: "Euv Runtime".to_string()
                    content: "All 60+ shadcn/ui components rendered directly via Rust SceneTree with zero WebView.".to_string()
                    tokens: tokens
                    timestamp: "09:41"
                }
                EuvBubble {
                    author: "Developer".to_string()
                    content: "Verify multi-touch, text wrapping, blinking input caret & uncapped FPS live!".to_string()
                    tokens: tokens
                    timestamp: "09:42"
                    outgoing: true
                }
                EuvQuestionnaire {
                    prompt: "Preferred native target deployment pipeline?".to_string()
                    options: vec![
                        "Universal Native (Android + iOS + Desktop + Web)".to_string(),
                        "Dynamic OTA .wasm Hot-Swap Modules".to_string(),
                        "Embedded 3D Ray-Traced Engine Viewport".to_string(),
                    ]
                    selected: q_sel
                    tokens: tokens
                }
                EuvNavigationMenu {
                    items: vec![
                        (
                            "Architecture".to_string(),
                            "Arena signals + deterministic Flexbox/Grid + retained scene graph.".to_string(),
                        ),
                        (
                            "3D Engine".to_string(),
                            "PBR metallic-roughness + BVH ray-traced shadows/reflections + FXAA.".to_string(),
                        ),
                        (
                            "Media Suite".to_string(),
                            "Pure-Rust Image, SVG, GIF, LIVE Photo, Video, WAV Audio, PDF, HTML.".to_string(),
                        ),
                    ]
                    active: state.get_lab_nav_menu_active()
                    tokens: tokens
                }
                EuvChart {
                    title: "Frame Rate Telemetry (Bar)".to_string()
                    kind: EuvChartKind::Bar
                    data: chart_data.clone()
                    tokens: tokens
                }
                EuvChart {
                    title: "3D Ray-Tracing Throughput (Area)".to_string()
                    kind: EuvChartKind::Area
                    data: chart_data
                    tokens: tokens
                }
                EuvCombobox {
                    options: vec![
                        "euv Native Rust".to_string(),
                        "WebAssembly Zero-JS".to_string(),
                        "Android ARM64 JNI".to_string(),
                        "iOS CoreText Metal".to_string(),
                        "macOS AppKit Retina".to_string(),
                    ]
                    selected: state.get_lab_combobox_selected()
                    open: state.get_lab_combobox_open()
                    tokens: tokens
                    query: state.get_lab_combobox_query()
                    placeholder: "Filter frameworks..."
                }
                EuvDatePicker {
                    month_label: LABEL_CALENDAR_MONTH.to_string()
                    selected_day: state.get_lab_date_day()
                    open: state.get_lab_date_open()
                    tokens: tokens
                }
                EuvInputGroup {
                    value: state.get_lab_input_group_val()
                    tokens: tokens
                    prefix: "https://"
                    placeholder: "subdomain"
                    suffix: ".euv.dev"
                }
                EuvNativeSelect {
                    options: vec![
                        LAB_HZ_60.to_string(),
                        LAB_HZ_120.to_string(),
                        LAB_HZ_240.to_string(),
                        LAB_HZ_360.to_string(),
                    ]
                    selected: state.get_lab_native_select_idx()
                    tokens: tokens
                }
                EuvDataTable {
                    headers: vec!["Target".to_string(), "Font Engine".to_string(), "Status".to_string()]
                    rows: vec![
                        vec![LABEL_PLATFORM_ANDROID.to_string(), "Skia Paint AA".to_string(), "1:1 DPI".to_string()],
                        vec!["iOS / iPadOS".to_string(), "CoreText @3x".to_string(), "ProMotion".to_string()],
                        vec![LABEL_PLATFORM_MACOS.to_string(), "CoreText Retina".to_string(), "Live Resize".to_string()],
                        vec!["WebAssembly".to_string(), "Canvas2D AA".to_string(), "Zero-JS".to_string()],
                    ]
                    tokens: tokens
                    filter: state.get_lab_table_filter()
                    sort_ascending: state.get_lab_table_sort_asc()
                    selected_row: state.get_lab_table_selected()
                }
                EuvResizable {
                    left: left_split
                    right: right_split
                    split_ratio: state.get_lab_split_ratio()
                    tokens: tokens
                }
                EuvItem {
                    title: "Production shadcn/ui Alignment".to_string()
                    tokens: tokens
                    leading: "EU"
                    description: "Unified layout grammar across all 17 design schemes with per-theme surface/radius tokens"
                    trailing: LAB_ITEM_VER
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_MD
                    }
                    EuvBreadcrumb {
                        segments: vec!["Euv Studio".to_string(), "Design System".to_string(), "Components".to_string()]
                        tokens: tokens
                        active: state.get_breadcrumb_active()
                    }
                    EuvTypography {
                        text: "Unified shadcn/ui Typography & Surface Tokens".to_string()
                        variant: EuvTypographyVariant::H3
                        tokens: tokens
                    }
                    EuvSkeleton {
                        width: 260.0
                        height: 18.0
                        tokens: tokens
                    }
                    EuvEmpty {
                        title: "No Pending Warnings".to_string()
                        description: "All layout, scroll, shadow and typography checks passed.".to_string()
                        tokens: tokens
                    }
                }
            }
            EuvCard {
                title: "Boundary & Event Penetration Regression Lab".to_string()
                tokens: tokens
                subtitle: "Verify scroll lock, flexible event bubbling, overlay back stack, RTL alignment, and zero-rebuild resize preservation"
                EuvSeparator {
                    label: "EDGE-CASE REGRESSION SUITE".to_string()
                    tokens: tokens
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                    }
                    bind_children: move || {
                        let dir: EuvTextDirection = if rtl_sig.get() {
                            EuvTextDirection::Rtl
                        } else {
                            EuvTextDirection::Ltr
                        };
                        vec![view! {
                            EuvDirection {
                                direction: dir
                                child: view! {
                                    text {
                                        style: {
                                            font_size: 13.0
                                            color: p.get_foreground()
                                        }
                                        { format!("Direction preview ({dir:?}): Unified layout alignment across LTR & RTL") }
                                    }
                                }
                                tokens: tokens
                            }
                        }]
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_SM
                    }
                    EuvSwitch {
                        checked: block_scroll
                        label: "Lock Scroll Penetration".to_string()
                        tokens: tokens
                    }
                    EuvSwitch {
                        checked: stop_bubble
                        label: "Stop Click Bubbling".to_string()
                        tokens: tokens
                    }
                    EuvSwitch {
                        checked: rtl_sig
                        label: "RTL Direction".to_string()
                        tokens: tokens
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: "Increment Preserved Counter".to_string()
                        tokens: tokens
                        sm()
                        on_click: move |_: &UiEvent| {
                            let _: bool = preserve_cnt.update(|v: &mut u32| *v += 1);
                        }
                    }
                    EuvButton {
                        label: "Open Stacked Modal + Drawer".to_string()
                        tokens: tokens
                        secondary()
                        sm()
                        on_click: move |_: &UiEvent| {
                            let _: bool = modal_open.set_if_changed(true);
                            let _: bool = drawer_open.set_if_changed(true);
                        }
                    }
                    EuvButton {
                        label: "Dismiss Top Overlay (Back)".to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: move |_: &UiEvent| {
                            let _: bool = EuvOverlayStack::dismiss_top();
                        }
                    }
                }
                text {
                    style: {
                        font_size: 12.0
                        color: p.get_muted_foreground()
                    }
                    { move || format!(
                        "Inner Clicks: {} | Outer Parent Clicks: {} | Resize-Preserved Counter: {} | Overlay Stack Depth: {}",
                        child_clicks.get(),
                        parent_clicks.get(),
                        preserve_cnt.get(),
                        EuvOverlayStack::active_count()
                    ) }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                    }
                    bind_children: move || {
                        let locked: bool = block_scroll.get();
                        let stop_clk: bool = stop_bubble.get();
                        vec![view! {
                            column {
                                style: {
                                    width: Length::Percent(100.0)
                                    padding: Edges::all(SPACE_MD)
                                    gap: SPACE_SM
                                    background: p.get_muted()
                                    border: (g.get_border_width(), p.get_border())
                                    radius: g.get_radius_md()
                                }
                                on_click: move |_: &UiEvent| {
                                    let _: bool = parent_clicks.update(|v: &mut u32| *v += 1);
                                }
                                scroll {
                                    style: {
                                        width: Length::Percent(100.0)
                                        height: Length::Px(110.0)
                                        padding: Edges::all(SPACE_SM)
                                        gap: SPACE_XS
                                        background: p.get_card()
                                        border: (g.get_border_width(), p.get_border())
                                        radius: g.get_radius_sm()
                                        stop_scroll_propagation: locked
                                        stop_event_propagation: stop_clk
                                    }
                                    for row_i in 1..=8 {
                                        text {
                                            style: {
                                                font_size: 12.0
                                                color: p.get_foreground()
                                            }
                                            { format!("Nested Scroll Row #{row_i} (scroll_lock={locked}, stop_bubble={stop_clk})") }
                                        }
                                    }
                                }
                                EuvActionRow {
                                    EuvButton {
                                        label: "Click Inner Target".to_string()
                                        tokens: tokens
                                        secondary()
                                        sm()
                                        on_click: move |_: &UiEvent| {
                                            let _: bool = child_clicks.update(|v: &mut u32| *v += 1);
                                        }
                                    }
                                }
                            }
                        }]
                    }
                }
            }
        }
    };
    let touch_handle: SceneHandle = ctx.get_scene().clone();
    let (touch_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: Vec<(u64, Point)> = touches_sig.get();
            touch_handle.mark_dirty(touch_pad_id, DIRTY_PAINT);
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(touch_pad_id, touch_scope);
        },
        (),
    );
    page
}
