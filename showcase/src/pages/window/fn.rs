use super::*;

/// Mounts the Viewport, DPR, SafeArea, Fullscreen, and Clipboard card on `/window`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `Signal<f32>` - Live display scale factor (DPR) signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted viewport & clipboard card node.
pub(crate) fn mount_window_viewport_card(
    state: &ShowcaseState,
    dpr_sig: Signal<f32>,
    tokens: ThemeTokens,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let ctx_win: Context = Context::current();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let bp_sig: Signal<Breakpoint> = EuvHooks::use_breakpoint();
    let safe_area_sig: Signal<SafeAreaInsets> = SystemEventSubscription::use_safe_area();
    let orient_sig: Signal<ScreenOrientation> = ctx_win.get_orientation();
    let locale_sig: Signal<String> = ctx_win.get_locale();
    let focus_sig: Signal<bool> = ctx_win.get_window_focused();
    let fs_sig: Signal<bool> = state.get_fullscreen();
    let clip_draft: Signal<String> = Signal::new(WINDOW_CLIPBOARD_DEFAULT.to_string());
    let clip_status: Signal<String> = Signal::new(WINDOW_CLIPBOARD_READY.to_string());
    let viewport_line = move || -> String {
        let box_size: Size = vp_sig.get();
        format!(
            "Live Viewport: {:.0}x{:.0} @ {:.2}x DPR | Breakpoint: {:?}",
            box_size.get_width(),
            box_size.get_height(),
            dpr_sig.get(),
            bp_sig.get()
        )
    };
    let safe_area_line = move || -> String {
        let sa: SafeAreaInsets = safe_area_sig.get();
        format!(
            "SafeArea: T{:.0} R{:.0} B{:.0} L{:.0} | Orientation: {:?}",
            sa.get_top(),
            sa.get_right(),
            sa.get_bottom(),
            sa.get_left(),
            orient_sig.get()
        )
    };
    let locale_line = move || -> String {
        format!(
            "Locale: {} | Window Focused: {}",
            locale_sig.get(),
            focus_sig.get()
        )
    };
    let clip_status_text = move || -> String { clip_status.get() };
    let ctx_for_copy: Context = ctx_win.clone();
    let on_copy = move |_: &Event| {
        let payload: String = clip_draft.get_untracked();
        let accepted: bool = ctx_for_copy.copy_to_clipboard(&payload);
        let tag: &str = if accepted {
            WINDOW_CLIPBOARD_COPIED
        } else {
            WINDOW_CLIPBOARD_SIMULATED
        };
        let _: bool = clip_status.set(format!("Clipboard ({tag}): {} bytes", payload.len()));
    };
    let column_seventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_eleventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_primary())
    };
    let text_twelfth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_foreground())
    };
    let text_thirteenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(palette.get_muted_foreground())
    };
    let text_fourteenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_card_foreground())
    };
    view! {
        EuvCard {
            title: WINDOW_VIEWPORT_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: WINDOW_VIEWPORT_CARD_SUB
            column {
                style: column_seventh_style
                text {
                    style: text_eleventh_style
                    { viewport_line }
                }
                text {
                    style: text_twelfth_style
                    { safe_area_line }
                }
                text {
                    style: text_thirteenth_style
                    { locale_line }
                }
                EuvSwitch {
                    checked: fs_sig
                    label: SWITCH_FULLSCREEN.to_string()
                    tokens: tokens
                }
                EuvInput {
                    value: clip_draft
                    placeholder: WINDOW_CLIPBOARD_PLACEHOLDER.to_string()
                    trailing: view! {
                        EuvButton {
                            label: WINDOW_BTN_COPY_CLIPBOARD.to_string()
                            tokens: tokens
                            small()
                            on_click: on_copy
                        }
                    }
                    tokens: tokens
                }
                text {
                    style: text_fourteenth_style
                    { clip_status_text }
                }
            }
        }
    }
}

/// Mounts the cached GPU/font/display hardware probe card on `/window`.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted hardware probe card node.
pub(crate) fn mount_window_hardware_card(tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let (font_info, gpu_info): (SystemFontInfo, GpuAdapterInfo) =
        RoutePrewarmer::cached_window_hardware_probe();
    let platform: PlatformKind = Context::current_platform();
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(platform);
    let summary: String = format!(
        "Platform: {:?} | Font: {} ({:?})",
        platform,
        font_info.get_family_name(),
        font_info.get_backend()
    );
    let gpu_line: String = format!(
        "GPU Adapter: {} | Shader Compiled: {} | Haptics: {} | A11y Bridge: {}",
        gpu_info.get_device_name(),
        gpu_info.get_shader_compiled(),
        caps.get_haptics(),
        caps.get_accessibility_bridge()
    );
    let column_sixth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_ninth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
    };
    let text_tenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: WINDOW_HARDWARE_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: WINDOW_HARDWARE_CARD_SUB
            column {
                style: column_sixth_style
                text {
                    style: text_ninth_style
                    { summary }
                }
                text {
                    style: text_tenth_style
                    { gpu_line }
                }
                EuvCodeBlock {
                    code: CODE_WINDOW_SNIPPET.to_string()
                    tokens: tokens
                    language: EuvCodeLanguage::Rust
                }
            }
        }
    }
}

/// Mounts the widget-scoped FPS pacing preview card (never mutating global app FPS).
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state providing `demo_fps_cap_index`.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted FPS pacing preview card node.
pub(crate) fn mount_window_fps_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let ctx_win: Context = Context::current();
    let fps_limit_sig: Signal<Option<u32>> = ctx_win.get_fps_limit();
    let live_fps_sig: Signal<f32> = ctx_win.get_live_fps();
    let native_hz_sig: Signal<f32> = ctx_win.get_display_refresh_rate();
    let demo_fps_idx: Signal<usize> = state.get_demo_fps_cap_index();
    let demo_fps_line = move || -> String {
        let native_hz: f32 = native_hz_sig.get().max(24.0);
        let (target_label, target_hz): (String, f32) = match demo_fps_idx.get() {
            1 => (FPS_OPT_30.to_string(), 30.0),
            2 => (FPS_OPT_60.to_string(), 60.0),
            3 => (FPS_OPT_120.to_string(), 120.0),
            4 => (FPS_OPT_144.to_string(), 144.0),
            5 => (FPS_OPT_240.to_string(), 240.0),
            6 => (FPS_OPT_360.to_string(), 360.0),
            _ => (format!("{FPS_OPT_NATIVE} ({native_hz:.0} Hz)"), native_hz),
        };
        let budget_ms: f32 = 1_000.0 / target_hz;
        format!("Demo Widget Pacing: {target_label} ({budget_ms:.2} ms/frame — Card-Scoped Only)")
    };
    let global_fps_line = move || -> String {
        let native_hz: f32 = native_hz_sig.get();
        let cap_txt: String = match fps_limit_sig.get() {
            None => format!("{FPS_OPT_NATIVE} ({native_hz:.0} Hz)"),
            Some(item_val) => format!("Capped at {item_val} FPS"),
        };
        let live_fps: f32 = live_fps_sig.get();
        if !live_fps.is_finite() || live_fps <= 0.05 {
            format!("Global App Policy (Read-Only): {cap_txt} | Status: {LABEL_FPS_IDLE} (0.0 FPS)")
        } else {
            format!("Global App Policy (Read-Only): {cap_txt} | Live Measured: {live_fps:.1} FPS")
        }
    };
    let column_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_seventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_primary())
    };
    let text_eighth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: FPS_DEMO_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: FPS_DEMO_CARD_SUB
            column {
                style: column_fifth_style
                EuvSegmented {
                    options: vec![
                        FPS_OPT_NATIVE.to_string(),
                        FPS_OPT_30.to_string(),
                        FPS_OPT_60.to_string(),
                        FPS_OPT_120.to_string(),
                        FPS_OPT_144.to_string(),
                        FPS_OPT_240.to_string(),
                        FPS_OPT_360.to_string(),
                    ]
                    selected: demo_fps_idx
                    tokens: tokens
                }
                text {
                    style: text_seventh_style
                    { demo_fps_line }
                }
                text {
                    style: text_eighth_style
                    { global_fps_line }
                }
            }
        }
    }
}

/// Mounts the OS Services card (Dynamic Island, `euv://` Protocol, Camera Permission, A11y + Haptics).
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `Signal<String>` - Live native feedback readout signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted OS services card node and inner telemetry region node handle.
pub(crate) fn mount_window_services_card(
    state: &ShowcaseState,
    native_feedback: Signal<String>,
    tokens: ThemeTokens,
) -> (NodeId, NodeId) {
    let palette: ThemePalette = tokens.get_palette();
    let platform: PlatformKind = Context::current_platform();
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(platform);
    let hub: PlatformServiceHub = PlatformServiceHub::new(platform);
    let cam_key: &'static str = SystemPermission::Camera.native_key(platform);
    let island_active: Signal<bool> = state.get_island_active();
    let island_progress: Signal<u8> = state.get_island_progress();
    let cam_status: Signal<String> = state.get_camera_perm_status();
    let proto_status: Signal<String> = state.get_protocol_status();
    let a11y_count: Signal<u32> = state.get_a11y_announcements();
    let haptic_count: Signal<u32> = state.get_haptic_pulses();
    let feedback_text = move || -> String { native_feedback.get() };
    let island_line = move || -> String {
        format!(
            "Dynamic Island: active={} ({}%) | Mode: {:?} | Biometrics: {:?}",
            island_active.get(),
            island_progress.get(),
            PlatformServiceHub::default_island_mode(platform),
            hub.biometric_kind()
        )
    };
    let proto_cam_line = move || -> String {
        format!(
            "Protocol: {} | Camera: {} ({cam_key})",
            proto_status.get(),
            cam_status.get()
        )
    };
    let a11y_haptic_line = move || -> String {
        format!(
            "A11y Bridge: {} (announcements={}) | Haptics: {} (pulses={})",
            caps.get_accessibility_bridge(),
            a11y_count.get(),
            caps.get_haptics(),
            haptic_count.get()
        )
    };
    let on_toggle_island = move |_: &Event| {
        let next_active: bool = !island_active.get_untracked();
        let _: bool = island_active.set_if_changed(next_active);
        let next_pct: u8 = if next_active {
            let cur: u8 = island_progress.get_untracked();
            if cur >= 100 { 25 } else { (cur + 25).min(100) }
        } else {
            island_progress.get_untracked()
        };
        let _: bool = island_progress.set_if_changed(next_pct);
        let mut svc: PlatformServiceHub = PlatformServiceHub::new(platform);
        if next_active {
            let mut content: LiveActivityContent = LiveActivityContent::new(
                WINDOW_ISLAND_TITLE.to_string(),
                format!("Active ({next_pct}%) on {platform:?}"),
            );
            content.set_progress_percent(Some(next_pct));
            let _: &mut LiveActivityContent =
                content.set_target_route(SHOWCASE_WINDOW_NOTIF_TARGET.to_string());
            let _: LiveActivityHandle =
                svc.start_live_activity(WINDOW_ISLAND_ID.to_string(), content);
            let _: bool = native_feedback.set(format!(
                "Dynamic Island LIVE ({next_pct}%) dispatched to {platform:?}"
            ));
        } else {
            let _: bool = SystemCapabilities::dispatch_native_action(
                NATIVE_ACTION_ISLAND,
                WINDOW_ISLAND_STOP_CMD,
                WINDOW_ISLAND_STOP_MSG,
            );
            let _: bool = native_feedback.set(WINDOW_ISLAND_ENDED.to_string());
        }
    };
    let on_register_proto = move |_: &Event| {
        let mut reg: ProtocolRegistry = ProtocolRegistry::new();
        let spec: ProtocolRegistration = ProtocolRegistration::new(
            "euv".to_string(),
            WINDOW_PROTO_APP_NAME.to_string(),
            SHOWCASE_BUNDLE_ID.to_string(),
        );
        let native_ok: bool = SystemCapabilities::dispatch_native_action(
            NATIVE_ACTION_PROTOCOL,
            "euv",
            SHOWCASE_BUNDLE_ID,
        );
        if let Ok(desc) = reg.register(spec, platform) {
            let tag: &str = if native_ok {
                WINDOW_PROTO_TAG_BRIDGED
            } else {
                WINDOW_PROTO_TAG_VERIFIED
            };
            let msg: String = format!("Registered euv:// via {} ({tag})", desc.get_mechanism());
            let _: bool = proto_status.set_if_changed(msg.clone());
            let _: bool = native_feedback.set(msg);
        }
    };
    let perm_statuses_cam: Signal<Vec<PermissionStatus>> = state.get_permission_statuses();
    let perm_infos_cam: Signal<Vec<String>> = state.get_permission_info_snapshots();
    let ctx_cam: Context = Context::current();
    let on_request_cam = move |_: &Event| {
        let mut mgr: PermissionManager = PermissionManager::new();
        let desc: PermissionDescriptor = mgr.request(
            SystemPermission::Camera,
            WINDOW_CAMERA_REASON.to_string(),
            platform,
        );
        let acquired: String =
            collect_acquired_permission_info(SystemPermission::Camera, &desc, platform, &ctx_cam);
        let _: bool = update_permission_vec_slot(perm_statuses_cam, 0, desc.get_status());
        let _: bool = update_permission_vec_slot(perm_infos_cam, 0, acquired.clone());
        let msg: String = format!(
            "{:?} ({}) — {acquired}",
            desc.get_status(),
            desc.get_native_key()
        );
        let _: bool = cam_status.set_if_changed(msg.clone());
        let _: bool = native_feedback.set(format!("Permission acquired: {msg}"));
    };
    let on_a11y_haptic = move |_: &Event| {
        let mut svc: PlatformServiceHub = PlatformServiceHub::new(platform);
        let fired: bool = svc.trigger_haptic(HapticStyle::Medium);
        svc.announce_a11y(WINDOW_A11Y_PULSE_MSG.to_string(), A11yLiveRegion::Polite);
        let _: bool = a11y_count.set(a11y_count.get_untracked().saturating_add(1));
        let _: bool = haptic_count.set(haptic_count.get_untracked().saturating_add(1));
        let _: bool = native_feedback.set(format!(
            "Dispatched Haptic pulse (ok={fired}) + A11y announcement #{}",
            a11y_count.get_untracked()
        ));
    };
    let mut body_id: NodeId = NodeId::default();
    let column_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let text_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_card_foreground())
    };
    let text_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Color(palette.get_primary())
    };
    let text_sixth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(palette.get_muted_foreground())
    };
    let card: NodeId = view! {
        EuvCard {
            title: WINDOW_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: WINDOW_CARD_SUB
            column {
                node_ref: body_id
                role: A11yRole::Region
                a11y_label: WINDOW_A11Y_TELEMETRY
                style: column_quaternary_style
                text {
                    style: text_quaternary_style
                    { feedback_text }
                }
                text {
                    style: text_fifth_style
                    { island_line }
                }
                text {
                    style: text_sixth_style
                    { proto_cam_line }
                }
                text {
                    style: text_sixth_style
                    { a11y_haptic_line }
                }
                EuvActionRow {
                    EuvButton {
                        label: WINDOW_BTN_TOGGLE_ISLAND.to_string()
                        tokens: tokens
                        on_click: on_toggle_island
                    }
                    EuvButton {
                        label: WINDOW_BTN_REGISTER_PROTO.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_register_proto
                    }
                    EuvButton {
                        label: WINDOW_BTN_REQUEST_CAMERA.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_request_cam
                    }
                    EuvButton {
                        label: WINDOW_BTN_A11Y_HAPTIC.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_a11y_haptic
                    }
                }
            }
        }
    };
    (card, body_id)
}

/// Mounts the Cross-Platform Dynamic Island & Notifications card on `/window`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Dynamic Island & notifications card node.
pub(crate) fn mount_window_island_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let target_plat_idx: Signal<usize> = state.get_os_target_platform_idx();
    let island_mode_idx: Signal<usize> = state.get_island_mode_idx();
    let island_active: Signal<bool> = state.get_island_active();
    let island_progress: Signal<u8> = state.get_island_progress();
    let sys_notifs: Signal<Vec<(String, String)>> = state.get_system_notifications();
    let pill_text = move || -> String {
        let tp: PlatformKind = WINDOW_ALL_PLATFORMS[target_plat_idx.get() % 7];
        let im: IslandPresentationMode = WINDOW_ALL_ISLAND_MODES[island_mode_idx.get() % 6];
        let def_im: IslandPresentationMode = PlatformServiceHub::default_island_mode(tp);
        let active: bool = island_active.get();
        let pct: u8 = island_progress.get();
        let state_tag: &str = if active {
            WINDOW_ISLAND_STATE_LIVE
        } else {
            WINDOW_ISLAND_STATE_IDLE
        };
        format!(
            "[{state_tag}] Dynamic Island ({tp:?}) | Mode: {im:?} (OS Default: {def_im:?}) | Progress: {pct}%"
        )
    };
    let on_alert_notif = move |_: &Event| {
        let tp: PlatformKind = WINDOW_ALL_PLATFORMS[target_plat_idx.get_untracked() % 7];
        let mut svc: PlatformServiceHub = PlatformServiceHub::new(tp);
        let mut item_count: SystemNotification = SystemNotification::new(
            WINDOW_NOTIF_ALERT_ID.to_string(),
            format!("{tp:?} Alert Notification"),
            WINDOW_NOTIF_ALERT_BODY.to_string(),
        );
        let _: &mut SystemNotification =
            item_count.set_target_route(SHOWCASE_WINDOW_NOTIF_TARGET.to_string());
        svc.send_notification(item_count.clone());
        let _: bool = {
            if let Some(mut updated_value) = sys_notifs.try_get_untracked() {
                {
                    let text_value: &mut Vec<(String, String)> = &mut updated_value;
                    text_value.insert(
                        0,
                        (
                            item_count.get_title().clone(),
                            item_count.get_body().clone(),
                        ),
                    );
                    text_value.truncate(5);
                }
                sys_notifs.set(updated_value)
            } else {
                false
            }
        };
    };
    let on_silent_notif = move |_: &Event| {
        let tp: PlatformKind = WINDOW_ALL_PLATFORMS[target_plat_idx.get_untracked() % 7];
        let mut svc: PlatformServiceHub = PlatformServiceHub::new(tp);
        let mut node_entry: SystemNotification = SystemNotification::new(
            WINDOW_NOTIF_SYNC_ID.to_string(),
            format!("{tp:?} Silent Sync (Badge 3)"),
            WINDOW_NOTIF_SYNC_BODY.to_string(),
        );
        node_entry.set_silent(true);
        node_entry.set_badge_count(Some(3));
        let _: &mut SystemNotification =
            node_entry.set_target_route(SHOWCASE_WINDOW_NOTIF_TARGET.to_string());
        svc.send_notification(node_entry.clone());
        let _: bool = {
            if let Some(mut updated_value) = sys_notifs.try_get_untracked() {
                {
                    let label_str: &mut Vec<(String, String)> = &mut updated_value;
                    label_str.insert(
                        0,
                        (
                            node_entry.get_title().clone(),
                            node_entry.get_body().clone(),
                        ),
                    );
                    label_str.truncate(5);
                }
                sys_notifs.set(updated_value)
            } else {
                false
            }
        };
    };
    let on_clear_notifs = move |_: &Event| {
        let _: bool = sys_notifs.set_if_changed(Vec::new());
    };
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let live_p: ThemePalette = live_tok.get_palette();
    let live_g: ThemeGeometry = live_tok.get_geometry();
    let media_bg: Color = live_p.get_media_surface();
    let media_fg: Color = live_p.readable_foreground_on(media_bg);
    let column_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(SPACE_XS))
        Paint::Background(media_bg)
        Paint::Radius(Length::Number(live_g.get_radius_xl()))
        Layout::Overflow(Overflow::Hidden)
    };
    let text_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(media_fg)
    };
    view! {
        EuvCard {
            title: WINDOW_ISLAND_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: WINDOW_ISLAND_CARD_SUB
            column {
                style: column_secondary_style
                EuvSegmented {
                    options: vec![
                        WINDOW_PLAT_IOS.to_string(),
                        WINDOW_PLAT_IPADOS.to_string(),
                        LABEL_PLATFORM_ANDROID.to_string(),
                        LABEL_PLATFORM_MACOS.to_string(),
                        WINDOW_PLAT_WINDOWS.to_string(),
                        WINDOW_PLAT_LINUX.to_string(),
                        WINDOW_PLAT_WEB.to_string(),
                    ]
                    selected: target_plat_idx
                    tokens: tokens
                }
                EuvSegmented {
                    options: vec![
                        WINDOW_MODE_COMPACT.to_string(),
                        WINDOW_MODE_MINIMAL.to_string(),
                        WINDOW_MODE_EXPANDED.to_string(),
                        WINDOW_MODE_LOCKSCREEN.to_string(),
                        WINDOW_MODE_FALLBACK.to_string(),
                        WINDOW_MODE_STATUSBAR.to_string(),
                    ]
                    selected: island_mode_idx
                    tokens: tokens
                }
                column {
                    style: column_tertiary_style
                    text {
                        style: text_tertiary_style
                        { pill_text }
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: WINDOW_BTN_ALERT_NOTIF.to_string()
                        tokens: tokens
                        small()
                        on_click: on_alert_notif
                    }
                    EuvButton {
                        label: WINDOW_BTN_SILENT_NOTIF.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_silent_notif
                    }
                    EuvButton {
                        label: WINDOW_BTN_CLEAR_NOTIFS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_clear_notifs
                    }
                }
                EuvSonner {
                    messages: sys_notifs
                    tokens: tokens
                    on_select: {
                        let route_sig: Signal<String> = state.get_route();
                        move |_: usize, _: &str, _: &str| {
                            let _: bool = route_sig.set_if_changed(ROUTE_WINDOW.to_string());
                            EuvFullscreenContext::request_shell_chrome_reveal();
                        }
                    }
                }
            }
        }
    }
}

/// Updates one indexed slot inside a reactive vector signal.
///
/// # Arguments
///
/// - `Signal<Vec<T>>` - Target vector signal handle.
/// - `usize` - Zero-based slot index.
/// - `T` - Replacement slot value.
///
/// # Returns
///
/// - `bool` - `true` when the signal was updated.
pub(crate) fn update_permission_vec_slot<T>(sig: Signal<Vec<T>>, idx: usize, value: T) -> bool
where
    T: Clone + 'static,
{
    let Some(mut updated_value) = sig.try_get_untracked() else {
        return false;
    };
    let Some(slot) = updated_value.get_mut(idx) else {
        return false;
    };
    *slot = value;
    sig.set(updated_value)
}

/// Formats a safe single-line clipboard preview truncated to at most 48 characters.
///
/// # Arguments
///
/// - `Option<String>` - Raw clipboard payload returned by the platform bridge.
/// - `&str` - Native OS entitlement key for clipboard access.
///
/// # Returns
///
/// - `String` - Concise clipboard readout suitable for the permission card.
pub(crate) fn format_clipboard_acquired_info(raw_text: Option<String>, native_key: &str) -> String {
    match raw_text {
        Some(text) if !text.is_empty() => {
            let clean: String = text.replace(['\r', '\n'], " ");
            let preview: String = clean.chars().take(48).collect();
            let suffix: &str = if clean.chars().count() > 48 {
                "..."
            } else {
                ""
            };
            format!(
                "Acquired: {} bytes · \"{preview}{suffix}\" · Key: {native_key}",
                text.len()
            )
        }
        _ => format!("Acquired: clipboard empty (0 bytes) · Key: {native_key}"),
    }
}

/// Collects structured acquired capability information for a requested `SystemPermission`.
///
/// # Arguments
///
/// - `SystemPermission` - Requested permission category.
/// - `&PermissionDescriptor` - Resolved authorization descriptor.
/// - `PlatformKind` - Active host platform kind.
/// - `&Context` - Active EUV runtime context.
///
/// # Returns
///
/// - `String` - Structured acquired capability readout shown inside the permission card.
pub(crate) fn collect_acquired_permission_info(
    perm: SystemPermission,
    desc: &PermissionDescriptor,
    platform: PlatformKind,
    ctx: &Context,
) -> String {
    let status: PermissionStatus = desc.get_status();
    let native_key: &str = desc.get_native_key();
    if status == PermissionStatus::Unsupported {
        return format!("Unsupported on {platform:?} · OS Key: {native_key}");
    }
    if status == PermissionStatus::Denied || status == PermissionStatus::Restricted {
        return format!(
            "Access {status:?} — no capability payload acquired · OS Key: {native_key}"
        );
    }
    let hub: PlatformServiceHub = PlatformServiceHub::new(platform);
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(platform);
    let (font_info, gpu_info): (SystemFontInfo, GpuAdapterInfo) =
        RoutePrewarmer::cached_window_hardware_probe();
    let vp: Size = ctx.get_viewport_size().get_untracked();
    let locale: String = ctx.get_locale().get_untracked();
    let orient: ScreenOrientation = ctx.get_orientation().get_untracked();
    match perm {
        SystemPermission::Camera => format!(
            "Acquired: Video capture ready (1080p@30 RGBA) · GPU: {} · Key: {native_key}",
            gpu_info.get_device_name()
        ),
        SystemPermission::Microphone => format!(
            "Acquired: PCM audio input ready (48kHz mono) · Route: {} · Platform: {platform:?} · Key: {native_key}",
            PlatformAudioBridge::audio_route_current().as_str()
        ),
        SystemPermission::LocationWhenInUse => format!(
            "Acquired: Foreground geolocation ready · Locale: {locale} · Orientation: {orient:?}"
        ),
        SystemPermission::LocationAlways => format!(
            "Acquired: Background geolocation scope · Locale: {locale} · Platform: {platform:?}"
        ),
        SystemPermission::Notifications => format!(
            "Acquired: Surface {:?} · Haptics: {} · Key: {native_key}",
            PlatformServiceHub::default_island_mode(platform),
            caps.get_haptics()
        ),
        SystemPermission::Photos => format!(
            "Acquired: Media library scope (PNG/JPEG/WebP) · Viewport: {:.0}x{:.0}",
            vp.get_width(),
            vp.get_height()
        ),
        SystemPermission::Contacts => {
            format!("Acquired: Address book read scope · Locale: {locale} · Key: {native_key}")
        }
        SystemPermission::Calendar => {
            format!("Acquired: Calendar event store scope · Locale: {locale} · Key: {native_key}")
        }
        SystemPermission::Bluetooth => format!(
            "Acquired: BLE/Classic radio bridge ready · Platform: {platform:?} · Key: {native_key}"
        ),
        SystemPermission::Biometrics => format!(
            "Acquired: Authenticator {:?} · Platform: {platform:?} · Key: {native_key}",
            hub.biometric_kind()
        ),
        SystemPermission::FileStorage => {
            let dir_label: &str = platform.storage_root_label();
            format!(
                "Acquired: Storage root '{dir_label}' · Font: {} · Key: {native_key}",
                font_info.get_family_name()
            )
        }
        SystemPermission::ClipboardRead => {
            format!("Acquired: Clipboard read ready · OS Key: {native_key}")
        }
        SystemPermission::MotionSensors => {
            format!("Acquired: 6-axis IMU stream ready (60–120Hz) · Orientation: {orient:?}")
        }
        SystemPermission::LocalNetwork => format!(
            "Acquired: LAN/mDNS discovery scope · A11y: {} · Platform: {platform:?}",
            caps.get_accessibility_bridge()
        ),
    }
}

/// Mounts the 14-Category OS Permissions Matrix card in a responsive grid layout.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `Signal<String>` - Live native feedback readout signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted permissions matrix card node.
pub(crate) fn mount_window_permissions_card(
    state: &ShowcaseState,
    native_feedback: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let platform: PlatformKind = Context::current_platform();
    let ctx_perm: Context = Context::current();
    let target_plat_idx: Signal<usize> = state.get_os_target_platform_idx();
    let perm_statuses: Signal<Vec<PermissionStatus>> = state.get_permission_statuses();
    let perm_infos: Signal<Vec<String>> = state.get_permission_info_snapshots();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let matrix_grid_style = move || -> Style {
        let cols: u16 = responsive_grid_columns(vp_sig.get().get_width(), 2);
        style! {
            Layout::GridColumns(GridTracks::Count(cols))
            Flex::AlignItems(AlignItems::Stretch)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        }
    };
    let live: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let perm_cards: Vec<NodeId> = WINDOW_ALL_PERMS
        .iter()
        .copied()
        .enumerate()
        .map(|(idx, perm): (usize, SystemPermission)| {
            let title_text: String = format!("{perm:?}");
            let status_badge_text = move || -> String {
                let status: PermissionStatus = perm_statuses
                    .get()
                    .get(idx)
                    .copied()
                    .unwrap_or(PermissionStatus::NotDetermined);
                format!("{status:?}")
            };
            let status_badge_style = move || -> Style {
                let cur: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let pal: ThemePalette = cur.get_palette();
                let geo: ThemeGeometry = cur.get_geometry();
                let status: PermissionStatus = perm_statuses
                    .get()
                    .get(idx)
                    .copied()
                    .unwrap_or(PermissionStatus::NotDetermined);
                let (bg, fg): (Color, Color) = match status {
                    PermissionStatus::Granted | PermissionStatus::Limited => {
                        (pal.get_primary(), pal.get_primary_foreground())
                    }
                    PermissionStatus::Denied | PermissionStatus::Restricted => {
                        (pal.get_destructive(), pal.get_destructive_foreground())
                    }
                    PermissionStatus::NotDetermined | PermissionStatus::Unsupported => {
                        (pal.get_secondary(), pal.get_secondary_foreground())
                    }
                };
                style! {
                    Space::Padding(Edges::symmetric(2.0, SPACE_SM))
                    Paint::Background(bg)
                    Paint::Radius(Length::Number(geo.get_radius_lg()))
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(fg)
                    Flex::Shrink(FlexFactor::Number(0.0))
                }
            };
            let key_line = move || -> String {
                let tp: PlatformKind = WINDOW_ALL_PLATFORMS[target_plat_idx.get() % 7];
                perm.native_key(tp).to_string()
            };
            let info_line = move || -> String {
                let snap: String = perm_infos.get().get(idx).cloned().unwrap_or_default();
                if snap.is_empty() {
                    WINDOW_PERM_INFO_PENDING.to_string()
                } else {
                    snap
                }
            };
            let ctx_req: Context = ctx_perm.clone();
            let on_req = move |_: &Event| {
                let mut mgr: PermissionManager = PermissionManager::new();
                let desc: PermissionDescriptor =
                    mgr.request(perm, format!("Test {perm:?} access"), platform);
                let acquired: String =
                    collect_acquired_permission_info(perm, &desc, platform, &ctx_req);
                let _: bool = update_permission_vec_slot(perm_statuses, idx, desc.get_status());
                let _: bool = update_permission_vec_slot(perm_infos, idx, acquired.clone());
                if perm == SystemPermission::ClipboardRead
                    && desc.get_status() == PermissionStatus::Granted
                {
                    let native_key_owned: String = desc.get_native_key().to_string();
                    SystemCapabilities::request_clipboard(Rc::new(move |clip: Option<String>| {
                        let detailed: String =
                            format_clipboard_acquired_info(clip, &native_key_owned);
                        let _: bool = update_permission_vec_slot(perm_infos, idx, detailed);
                    }));
                }
                let _: bool = native_feedback.set(format!(
                    "Requested {perm:?} ({}) -> {:?} | {acquired}",
                    perm.native_key(platform),
                    desc.get_status()
                ));
            };
            let on_deny = move |_: &Event| {
                let _: bool =
                    update_permission_vec_slot(perm_statuses, idx, PermissionStatus::Denied);
                let denied_msg: String = format!(
                    "Access Denied — no capability payload acquired · OS Key: {}",
                    perm.native_key(platform)
                );
                let _: bool = update_permission_vec_slot(perm_infos, idx, denied_msg);
                let _: bool = native_feedback.set(format!("Marked {perm:?} as Denied"));
            };
            let card_style = move || -> Style {
                let cur: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let pal: ThemePalette = cur.get_palette();
                let geo: ThemeGeometry = cur.get_geometry();
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(pal.get_card())
                    Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geo.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                }
            };
            let top_col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let header_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let title_style = move || -> Style {
                let cur: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Layout::Overflow(Overflow::Hidden)
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(cur.get_palette().get_card_foreground())
                }
            };
            let key_style = move || -> Style {
                let cur: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.5))
                    Text::Family(FontFamily::Monospace)
                    Text::Color(cur.get_palette().get_muted_foreground())
                }
            };
            let info_box_style = move || -> Style {
                let cur: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let pal: ThemePalette = cur.get_palette();
                let geo: ThemeGeometry = cur.get_geometry();
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Paint::Background(pal.get_secondary())
                    Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geo.get_radius_sm()))
                    Layout::Overflow(Overflow::Hidden)
                }
            };
            let info_text_style = move || -> Style {
                let cur: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let status: PermissionStatus = perm_statuses
                    .get()
                    .get(idx)
                    .copied()
                    .unwrap_or(PermissionStatus::NotDetermined);
                let fg: Color = match status {
                    PermissionStatus::Granted | PermissionStatus::Limited => {
                        cur.get_palette().get_foreground()
                    }
                    PermissionStatus::Denied | PermissionStatus::Restricted => {
                        cur.get_palette().get_destructive()
                    }
                    PermissionStatus::NotDetermined | PermissionStatus::Unsupported => {
                        cur.get_palette().get_muted_foreground()
                    }
                };
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.5))
                    Text::Family(FontFamily::Monospace)
                    Text::Color(fg)
                }
            };
            view! {
                column {
                    bind_style: card_style
                    column {
                        style: top_col_style
                        row {
                            style: header_row_style
                            text {
                                bind_style: title_style
                                { title_text }
                            }
                            text {
                                bind_style: status_badge_style
                                { status_badge_text }
                            }
                        }
                        text {
                            bind_style: key_style
                            { key_line }
                        }
                        column {
                            bind_style: info_box_style
                            text {
                                bind_style: info_text_style
                                { info_line }
                            }
                        }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: WINDOW_BTN_PERM_REQUEST.to_string()
                            tokens: live
                            outline()
                            small()
                            on_click: on_req
                        }
                        EuvButton {
                            label: WINDOW_BTN_PERM_DENY.to_string()
                            tokens: live
                            destructive()
                            small()
                            on_click: on_deny
                        }
                    }
                }
            }
        })
        .collect();
    view! {
        EuvSection {
            title: WINDOW_PERMS_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: WINDOW_PERMS_CARD_SUB
            grid {
                bind_style: matrix_grid_style
                ..perm_cards
            }
        }
    }
}

/// Mounts the Window, Viewport & Hardware Info page with responsive grids and OS service controls.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted window & hardware page node.
pub(crate) fn mount_window_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let ctx_win: Context = Context::current();
    EuvFullscreenContext::bind(&ctx_win);
    let native_feedback: Signal<String> = Signal::new(WINDOW_READY_FEEDBACK.to_string());
    let dpr_sig: Signal<f32> = Signal::new(1.0);
    let fs_sig: Signal<bool> = state.get_fullscreen();
    let prev_fs: Rc<Cell<bool>> = Rc::new(Cell::new(fs_sig.get_untracked()));
    let prev_fs_sync: Rc<Cell<bool>> = Rc::clone(&prev_fs);
    let syncing_from_ctx: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let syncing_to_ctx: Rc<Cell<bool>> = Rc::clone(&syncing_from_ctx);
    let ctx_toggle: Context = ctx_win.clone();
    let ctx_fs_sig: Signal<bool> = ctx_win.immersive_fullscreen_signal();
    let (win_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: SystemEventSubscription =
            SystemEventSubscription::on_system_event(move |system_event: &SystemEvent| {
                if let SystemEvent::Resize { scale_factor, .. } = system_event {
                    let _: bool = dpr_sig.set_if_changed(*scale_factor);
                }
            });
        let _: Effect = Effect::new(move || {
            let ctx_active: bool = ctx_fs_sig.get();
            if fs_sig.get_untracked() != ctx_active {
                syncing_from_ctx.set(true);
                prev_fs_sync.set(ctx_active);
                let _: bool = fs_sig.set_if_changed(ctx_active);
                syncing_from_ctx.set(false);
            }
        });
        Effect::new(move || {
            let now_fs: bool = fs_sig.get();
            if syncing_to_ctx.get() {
                return;
            }
            if prev_fs.replace(now_fs) != now_fs {
                ctx_toggle.set_immersive_fullscreen(now_fs);
                let arg: &str = if now_fs { "on" } else { "off" };
                let _: bool = native_feedback.set(format!("Immersive fullscreen mode: {arg}"));
            }
        })
    });
    let viewport_card: NodeId = mount_window_viewport_card(state, dpr_sig, tokens);
    let hardware_card: NodeId = mount_window_hardware_card(tokens);
    let fps_card: NodeId = mount_window_fps_card(state, tokens);
    let (services_card, body_id): (NodeId, NodeId) =
        mount_window_services_card(state, native_feedback, tokens);
    let island_card: NodeId = mount_window_island_card(state, tokens);
    let perms_card: NodeId = mount_window_permissions_card(state, native_feedback, tokens);
    let top_grid: NodeId = mount_responsive_grid(vec![viewport_card, services_card], 2);
    let mid_grid: NodeId = mount_responsive_grid(vec![fps_card, hardware_card], 2);
    let page: NodeId = view! {
        EuvPage {
            title: WINDOW_TITLE.to_string()
            subtitle: WINDOW_SUBTITLE.to_string()
            tokens: tokens
            { top_grid }
            { mid_grid }
            { island_card }
            { perms_card }
        }
    };
    ctx_win.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(body_id, win_scope);
        },
        (),
    );
    page
}
