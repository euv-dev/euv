use super::*;

/// Appends one intercepted fault summary line to the live forensics log signal.
///
/// # Arguments
///
/// - `Signal<Vec<String>>` - Reactive forensics log lines signal.
/// - `Signal<u64>` - Cumulative intercepted fault counter signal.
/// - `&FaultRecord` - Intercepted fault diagnostic snapshot.
/// - `ErrorBoundaryTelemetry` - Boundary telemetry snapshot.
fn record_showcase_fault_log(
    log_sig: Signal<Vec<String>>,
    total_sig: Signal<u64>,
    record: &FaultRecord,
    telemetry: ErrorBoundaryTelemetry,
) {
    let line: String = format!(
        "#{} [{}] {:?} · {} (total={}, consecutive={})",
        record.get_sequence(),
        record.get_scope(),
        record.get_origin(),
        record.get_message(),
        telemetry.get_total_faults(),
        telemetry.get_consecutive_faults(),
    );
    let mut entries: Vec<String> = log_sig.get_untracked();
    entries.insert(0, line);
    if entries.len() > EB_LOG_MAX_ENTRIES {
        entries.truncate(EB_LOG_MAX_ENTRIES);
    }
    let _: bool = log_sig.set(entries);
    let next_total: u64 = total_sig.get_untracked().saturating_add(1);
    let _: bool = total_sig.set(next_total);
}

/// Triggers a simulated fault using real unwinding on `panic = "unwind"` targets or the typed fault channel on `panic = "abort"` targets.
///
/// # Arguments
///
/// - `FaultOrigin` - Runtime phase attributed to the simulated fault.
/// - `&'static str` - Diagnostic message payload.
fn trigger_showcase_fault(origin: FaultOrigin, message: &'static str) {
    if ErrorBoundary::is_panic_unwind_supported() {
        panic_any(message);
    }
    let _: bool = ErrorBoundary::report_active_fault(origin, message.to_string());
}

/// Mounts the interactive Error Boundary & Fault Isolation Showcase page (`/error-boundary`).
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted showcase page root node.
pub(crate) fn mount_error_boundary_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let sibling_pings: Signal<u32> = Signal::new(0);
    let total_faults: Signal<u64> = Signal::new(0);
    let global_reset_key: Signal<u64> = Signal::new(1);
    let fault_log: Signal<Vec<String>> = Signal::new(Vec::new());
    let mount_armed: Signal<bool> = Signal::new(false);
    let mount_local_key: Signal<u64> = Signal::new(1);
    let effect_val: Signal<u32> = Signal::new(0);
    let event_safe_clicks: Signal<u32> = Signal::new(0);
    let canvas_crash_armed: Signal<bool> = Signal::new(false);
    let canvas_tick: Signal<u64> = Signal::new(0);
    let outer_pings: Signal<u32> = Signal::new(0);
    let page_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_LG))
    };
    let card_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let status_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
    };
    let muted_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(palette.get_muted_foreground())
    };
    let mono_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_foreground())
    };
    let nested_inner_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(SPACE_SM))
        Paint::Background(palette.surface(SurfaceRole::Muted).get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
    };
    let on_ping_sibling = move |_: &Event| {
        let _: bool = sibling_pings.set(sibling_pings.get_untracked().saturating_add(1));
    };
    let on_reset_all = move |_: &Event| {
        let _: bool = mount_armed.set(false);
        let _: bool = effect_val.set(0);
        let _: bool = canvas_crash_armed.set(false);
        let _: bool = global_reset_key.set(global_reset_key.get_untracked().saturating_add(1));
        let _: bool = mount_local_key.set(mount_local_key.get_untracked().saturating_add(1));
    };
    let sibling_summary = move || -> String {
        format!(
            "Sibling Pings: {} · Intercepted Faults: {} · Global Reset Generation: #{}",
            sibling_pings.get(),
            total_faults.get(),
            global_reset_key.get()
        )
    };
    let mode_badge_label: &'static str = if ErrorBoundary::is_panic_unwind_supported() {
        EB_MODE_UNWIND_BADGE
    } else {
        EB_MODE_ABORT_BADGE
    };
    let mode_badge_tone: EuvTone = if ErrorBoundary::is_panic_unwind_supported() {
        EuvTone::Success
    } else {
        EuvTone::Warning
    };
    let mode_badge: NodeId =
        EuvBadge::new(mode_badge_label.to_string(), mode_badge_tone, tokens).mount();
    let sibling_card: NodeId = view! {
        EuvCard {
            title: EB_SIBLING_TITLE.to_string()
            tokens: tokens
            subtitle: EB_SIBLING_SUBTITLE
            column {
                style: card_col_style
                { mode_badge }
                text {
                    style: status_text_style
                    { sibling_summary }
                }
                row {
                    style: c_action_row()
                    EuvButton {
                        label: EB_BTN_PING_SIBLING.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Primary
                        size: EuvButtonSize::Small
                        on_click: on_ping_sibling
                    }
                    EuvButton {
                        label: EB_BTN_RESET_ALL.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Outline
                        size: EuvButtonSize::Small
                        on_click: on_reset_all
                    }
                }
            }
        }
    };
    let on_crash_mount = move |_: &Event| {
        let _: bool = mount_armed.set(true);
        let _: bool = mount_local_key.set(mount_local_key.get_untracked().saturating_add(1));
    };
    let on_disarm_mount = move |_: &Event| {
        let _: bool = mount_armed.set(false);
    };
    let mount_boundary: NodeId = EuvErrorBoundary::new(EB_SCOPE_MOUNT.to_string(), tokens)
        .max_retries(2)
        .reset_key(mount_local_key)
        .on_error(move |rec: &FaultRecord, tel: ErrorBoundaryTelemetry| {
            record_showcase_fault_log(fault_log, total_faults, rec, tel);
        })
        .content(move || {
            if mount_armed.get_untracked() {
                trigger_showcase_fault(FaultOrigin::ComponentMount, EB_PANIC_MOUNT_MSG);
            }
            let badge: NodeId =
                EuvBadge::new(EB_HEALTHY_BADGE.to_string(), EuvTone::Success, tokens).mount();
            let state_line = move || -> String {
                format!(
                    "Mount crash armed: {} · Local key: #{}",
                    mount_armed.get(),
                    mount_local_key.get()
                )
            };
            view! {
                column {
                    style: card_col_style
                    { badge }
                    text {
                        style: muted_text_style
                        { state_line }
                    }
                }
            }
        })
        .mount();
    let mount_card: NodeId = view! {
        EuvCard {
            title: EB_CARD_MOUNT_TITLE.to_string()
            tokens: tokens
            subtitle: EB_CARD_MOUNT_SUB
            column {
                style: card_col_style
                row {
                    style: c_action_row()
                    EuvButton {
                        label: EB_BTN_CRASH_MOUNT.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Destructive
                        size: EuvButtonSize::Small
                        on_click: on_crash_mount
                    }
                    EuvButton {
                        label: EB_BTN_DISARM_MOUNT.to_string()
                        tokens: tokens
                        variant: EuvButtonVariant::Outline
                        size: EuvButtonSize::Small
                        on_click: on_disarm_mount
                    }
                }
                { mount_boundary }
            }
        }
    };
    let on_effect_inc = move |_: &Event| {
        let _: bool = effect_val.set(effect_val.get_untracked().saturating_add(1));
    };
    let on_effect_crash = move |_: &Event| {
        let _: bool = effect_val.set(3);
    };
    let effect_boundary: NodeId = EuvErrorBoundary::new(EB_SCOPE_EFFECT.to_string(), tokens)
        .max_retries(3)
        .reset_key(global_reset_key)
        .on_error(move |rec: &FaultRecord, tel: ErrorBoundaryTelemetry| {
            let _: bool = effect_val.set(0);
            record_showcase_fault_log(fault_log, total_faults, rec, tel);
        })
        .content(move || {
            let _: Effect = Effect::new(move || {
                if effect_val.get() >= 3 {
                    trigger_showcase_fault(FaultOrigin::ReactiveEffect, EB_PANIC_EFFECT_MSG);
                }
            });
            let badge: NodeId =
                EuvBadge::new(EB_HEALTHY_BADGE.to_string(), EuvTone::Success, tokens).mount();
            let val_text = move || -> String {
                format!(
                    "Reactive Signal Value: {} / 3 (panics at 3)",
                    effect_val.get()
                )
            };
            view! {
                column {
                    style: card_col_style
                    { badge }
                    text {
                        style: status_text_style
                        { val_text }
                    }
                    row {
                        style: c_action_row()
                        EuvButton {
                            label: EB_BTN_EFFECT_INC.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Secondary
                            size: EuvButtonSize::Small
                            on_click: on_effect_inc
                        }
                        EuvButton {
                            label: EB_BTN_CRASH_EFFECT.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Destructive
                            size: EuvButtonSize::Small
                            on_click: on_effect_crash
                        }
                    }
                }
            }
        })
        .mount();
    let effect_card: NodeId = view! {
        EuvCard {
            title: EB_CARD_EFFECT_TITLE.to_string()
            tokens: tokens
            subtitle: EB_CARD_EFFECT_SUB
            { effect_boundary }
        }
    };
    let on_event_safe = move |_: &Event| {
        let _: bool = event_safe_clicks.set(event_safe_clicks.get_untracked().saturating_add(1));
    };
    let on_event_crash = move |_: &Event| {
        trigger_showcase_fault(FaultOrigin::UserCallback, EB_PANIC_EVENT_MSG);
    };
    let event_boundary: NodeId = EuvErrorBoundary::new(EB_SCOPE_EVENT.to_string(), tokens)
        .max_retries(3)
        .reset_key(global_reset_key)
        .on_error(move |rec: &FaultRecord, tel: ErrorBoundaryTelemetry| {
            record_showcase_fault_log(fault_log, total_faults, rec, tel);
        })
        .content(move || {
            let badge: NodeId =
                EuvBadge::new(EB_HEALTHY_BADGE.to_string(), EuvTone::Success, tokens).mount();
            let clicks_text = move || -> String {
                format!("Safe Clicks Inside Boundary: {}", event_safe_clicks.get())
            };
            view! {
                column {
                    style: card_col_style
                    { badge }
                    text {
                        style: status_text_style
                        { clicks_text }
                    }
                    row {
                        style: c_action_row()
                        EuvButton {
                            label: EB_BTN_EVENT_SAFE.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Secondary
                            size: EuvButtonSize::Small
                            on_click: on_event_safe
                        }
                        EuvButton {
                            label: EB_BTN_CRASH_EVENT.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Destructive
                            size: EuvButtonSize::Small
                            on_click: on_event_crash
                        }
                    }
                }
            }
        })
        .mount();
    let event_card: NodeId = view! {
        EuvCard {
            title: EB_CARD_EVENT_TITLE.to_string()
            tokens: tokens
            subtitle: EB_CARD_EVENT_SUB
            { event_boundary }
        }
    };
    let on_canvas_crash = move |_: &Event| {
        let _: bool = canvas_crash_armed.set(true);
        let _: bool = canvas_tick.set(canvas_tick.get_untracked().saturating_add(1));
    };
    let canvas_boundary: NodeId = EuvErrorBoundary::new(EB_SCOPE_CANVAS.to_string(), tokens)
        .max_retries(3)
        .reset_key(global_reset_key)
        .on_error(move |rec: &FaultRecord, tel: ErrorBoundaryTelemetry| {
            let _: bool = canvas_crash_armed.set(false);
            record_showcase_fault_log(fault_log, total_faults, rec, tel);
        })
        .content(move || {
            let mut ctx: Context = Context::current();
            let cv_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(EB_CANVAS_HEIGHT))
                Paint::Background(palette.surface(SurfaceRole::Muted).get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
            };
            let primary_col: Color = palette.get_primary();
            let success_col: Color = palette.get_success();
            let canvas_node: NodeId =
                ctx.canvas(cv_style, move |bounds: Rect, dl: &mut DisplayList| {
                    dl.push(DrawCommand::PushClip(bounds));
                    if canvas_crash_armed.get_untracked() {
                        trigger_showcase_fault(FaultOrigin::RenderHook, EB_PANIC_CANVAS_MSG);
                        dl.push(DrawCommand::PopClip);
                        return;
                    }
                    let bar_w: f32 = (bounds.get_width() - 24.0).max(12.0);
                    dl.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(
                            bounds.get_x() + 12.0,
                            bounds.get_y() + 18.0,
                            bar_w * 0.72,
                            16.0,
                        ),
                        radius: CornerRadius::all(6.0),
                        color: primary_col,
                        border: Border::default(),
                    });
                    dl.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(
                            bounds.get_x() + 12.0,
                            bounds.get_y() + 44.0,
                            bar_w * 0.48,
                            16.0,
                        ),
                        radius: CornerRadius::all(6.0),
                        color: success_col,
                        border: Border::default(),
                    });
                    dl.push(DrawCommand::PopClip);
                });
            let dirty_handle: SceneHandle = ctx.get_scene().clone();
            let _: Effect = Effect::new(move || {
                let _: u64 = canvas_tick.get();
                dirty_handle.mutate(move |tree: &mut SceneTree| {
                    tree.mark_dirty(canvas_node, DIRTY_PAINT);
                });
            });
            view! {
                column {
                    style: card_col_style
                    { canvas_node }
                    row {
                        style: c_action_row()
                        EuvButton {
                            label: EB_BTN_CRASH_CANVAS.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Destructive
                            size: EuvButtonSize::Small
                            on_click: on_canvas_crash
                        }
                    }
                }
            }
        })
        .mount();
    let canvas_card: NodeId = view! {
        EuvCard {
            title: EB_CARD_CANVAS_TITLE.to_string()
            tokens: tokens
            subtitle: EB_CARD_CANVAS_SUB
            { canvas_boundary }
        }
    };
    let on_ping_outer = move |_: &Event| {
        let _: bool = outer_pings.set(outer_pings.get_untracked().saturating_add(1));
    };
    let on_crash_outer = move |_: &Event| {
        trigger_showcase_fault(FaultOrigin::UserCallback, EB_PANIC_OUTER_MSG);
    };
    let on_crash_inner = move |_: &Event| {
        trigger_showcase_fault(FaultOrigin::UserCallback, EB_PANIC_INNER_MSG);
    };
    let nested_boundary: NodeId = EuvErrorBoundary::new(EB_SCOPE_OUTER.to_string(), tokens)
        .max_retries(3)
        .reset_key(global_reset_key)
        .on_error(move |rec: &FaultRecord, tel: ErrorBoundaryTelemetry| {
            record_showcase_fault_log(fault_log, total_faults, rec, tel);
        })
        .content(move || {
            let outer_text = move || -> String {
                let pings: u32 = outer_pings.get();
                format!("Outer Boundary Pings: {pings}")
            };
            let inner_eb: NodeId = EuvErrorBoundary::new(EB_SCOPE_INNER.to_string(), tokens)
                .max_retries(2)
                .reset_key(global_reset_key)
                .on_error(move |rec: &FaultRecord, tel: ErrorBoundaryTelemetry| {
                    record_showcase_fault_log(fault_log, total_faults, rec, tel);
                })
                .content(move || {
                    view! {
                        column {
                            style: nested_inner_box_style
                            text {
                                style: muted_text_style
                                { EB_INNER_HEALTHY_TEXT }
                            }
                            row {
                                style: c_action_row()
                                EuvButton {
                                    label: EB_BTN_CRASH_INNER.to_string()
                                    tokens: tokens
                                    variant: EuvButtonVariant::Destructive
                                    size: EuvButtonSize::Small
                                    on_click: on_crash_inner
                                }
                            }
                        }
                    }
                })
                .mount();
            view! {
                column {
                    style: card_col_style
                    text {
                        style: status_text_style
                        { outer_text }
                    }
                    row {
                        style: c_action_row()
                        EuvButton {
                            label: EB_BTN_PING_OUTER.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Secondary
                            size: EuvButtonSize::Small
                            on_click: on_ping_outer
                        }
                        EuvButton {
                            label: EB_BTN_CRASH_OUTER.to_string()
                            tokens: tokens
                            variant: EuvButtonVariant::Destructive
                            size: EuvButtonSize::Small
                            on_click: on_crash_outer
                        }
                    }
                    { inner_eb }
                }
            }
        })
        .mount();
    let nested_card: NodeId = view! {
        EuvCard {
            title: EB_CARD_NESTED_TITLE.to_string()
            tokens: tokens
            subtitle: EB_CARD_NESTED_SUB
            { nested_boundary }
        }
    };
    let log_host: NodeId = view! {
        column {
            style: card_col_style
        }
    };
    let mut ctx: Context = Context::current();
    ctx.bind_children(log_host, move || {
        let lines: Vec<String> = fault_log.get();
        if lines.is_empty() {
            let empty_node: NodeId = view! {
                text {
                    style: muted_text_style
                    { EB_LOG_EMPTY }
                }
            };
            return vec![empty_node];
        }
        lines
            .into_iter()
            .map(|entry: String| {
                view! {
                    text {
                        style: mono_text_style
                        { entry }
                    }
                }
            })
            .collect()
    });
    let log_card: NodeId = view! {
        EuvCard {
            title: EB_CARD_LOG_TITLE.to_string()
            tokens: tokens
            subtitle: EB_CARD_LOG_SUB
            { log_host }
        }
    };
    let grid: NodeId =
        mount_responsive_grid(vec![mount_card, effect_card, event_card, canvas_card], 2);
    view! {
        column {
            style: page_style
            EuvHeader {
                title: EB_PAGE_TITLE.to_string()
                subtitle: EB_PAGE_SUBTITLE.to_string()
                tokens: tokens
            }
            { sibling_card }
            { grid }
            { nested_card }
            { log_card }
        }
    }
}
