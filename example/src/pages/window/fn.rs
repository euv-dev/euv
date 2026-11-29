use super::*;

/// Mounts the OS capabilities page with interactive A11y, Protocol Registration, Dynamic Island, Permissions, and Haptics.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted window & OS services page node.
pub fn mount_window_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let (font_info, gpu_info): (SystemFontInfo, GpuAdapterInfo) = cached_window_hardware_probe();
    let platform: PlatformKind = current_platform();
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(platform);
    let hub: PlatformServiceHub = PlatformServiceHub::new(platform);
    let cam_key: &'static str = SystemPermission::Camera.native_key(platform);
    let island_active: Signal<bool> = state.get_island_active();
    let island_progress: Signal<u8> = state.get_island_progress();
    let cam_status: Signal<String> = state.get_camera_perm_status();
    let proto_status: Signal<String> = state.get_protocol_status();
    let a11y_count: Signal<u32> = state.get_a11y_announcements();
    let haptic_count: Signal<u32> = state.get_haptic_pulses();
    let bp_sig: Signal<Breakpoint> = use_breakpoint();
    let vp_sig: Signal<Size> = use_viewport_size();
    let summary: String = format!(
        "Platform: {:?} | Font: {} ({:?}) | GPU: {} (shader_ok={})",
        platform,
        font_info.get_family_name(),
        font_info.get_backend(),
        gpu_info.get_device_name(),
        gpu_info.get_shader_compiled()
    );
    let native_feedback: Signal<String> = Signal::new(
        "Ready — tap any OS capability below to trigger native platform feedback".to_string(),
    );
    let fs_sig: Signal<bool> = state.get_fullscreen();
    let ctx_win: Context = current_context();
    let prev_fs: Rc<Cell<bool>> = Rc::new(Cell::new(fs_sig.get_untracked()));
    let (fs_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let now_fs: bool = fs_sig.get();
            if prev_fs.replace(now_fs) != now_fs {
                let arg: &str = if now_fs { "on" } else { "off" };
                let _: bool = dispatch_native_action(NATIVE_ACTION_FULLSCREEN, arg, "");
                let _: bool = native_feedback.set(format!("Immersive fullscreen mode: {arg}"));
            }
        })
    });
    let target_plat_idx: Signal<usize> = state.get_os_target_platform_idx();
    let island_mode_idx: Signal<usize> = state.get_island_mode_idx();
    let sys_notifs: Signal<Vec<(String, String)>> = state.get_system_notifications();
    let perm_statuses: Signal<Vec<PermissionStatus>> = state.get_permission_statuses();
    let all_platforms: [PlatformKind; 7] = [
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::Android,
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Web,
    ];
    let all_island_modes: [IslandPresentationMode; 6] = [
        IslandPresentationMode::Compact,
        IslandPresentationMode::Minimal,
        IslandPresentationMode::Expanded,
        IslandPresentationMode::LockScreen,
        IslandPresentationMode::FallbackNotification,
        IslandPresentationMode::FallbackStatusBar,
    ];
    let all_perms: [SystemPermission; 14] = [
        SystemPermission::Camera,
        SystemPermission::Microphone,
        SystemPermission::LocationWhenInUse,
        SystemPermission::LocationAlways,
        SystemPermission::Notifications,
        SystemPermission::Photos,
        SystemPermission::Contacts,
        SystemPermission::Calendar,
        SystemPermission::Bluetooth,
        SystemPermission::Biometrics,
        SystemPermission::FileStorage,
        SystemPermission::ClipboardRead,
        SystemPermission::MotionSensors,
        SystemPermission::LocalNetwork,
    ];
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
            Some(v) => format!("Capped at {v} FPS"),
        };
        let live_fps: f32 = live_fps_sig.get();
        if !live_fps.is_finite() || live_fps <= 0.05 {
            format!("Global App Policy (Read-Only): {cap_txt} | Status: {LABEL_FPS_IDLE} (0.0 FPS)")
        } else {
            format!("Global App Policy (Read-Only): {cap_txt} | Live Measured: {live_fps:.1} FPS")
        }
    };
    let mut body_id: NodeId = NodeId::default();
    let app_state_sig: Signal<AppState> = use_app_state();
    let sys_theme_sig: Signal<ThemeMode> = use_system_theme();
    let net_status_sig: Signal<NetworkStatus> = use_network_status();
    let kb_height_sig: Signal<f32> = use_keyboard_height();
    let safe_area_sig: Signal<SafeAreaInsets> = use_safe_area();
    let sys_log_sig: Signal<Vec<String>> = state.get_system_event_log();
    let sys_count_sig: Signal<u32> = state.get_system_event_count();
    let bg_frozen_sig: Signal<bool> = state.get_bg_frozen();
    let bg_freeze_cnt: Signal<u32> = state.get_bg_freeze_count();
    let bg_restore_cnt: Signal<u32> = state.get_bg_restore_count();
    let page_appear_count: Signal<u32> = Signal::new(0);
    let page_disappear_count: Signal<u32> = Signal::new(0);
    let _: SystemEventSubscription = on_appear(move || {
        let _: bool = page_appear_count.update(|n: &mut u32| *n = n.saturating_add(1));
    });
    let _: SystemEventSubscription = on_disappear(move || {
        let _: bool = page_disappear_count.update(|n: &mut u32| *n = n.saturating_add(1));
    });
    let sys_primary_line = move || -> String {
        format!(
            "AppState: {:?} | OS Theme: {:?} | Network: {:?}",
            app_state_sig.get(),
            sys_theme_sig.get(),
            net_status_sig.get()
        )
    };
    let sys_freeze_line = move || -> String {
        let mode: &str = if bg_frozen_sig.get() {
            BG_FREEZE_STATUS_FROZEN
        } else {
            BG_FREEZE_STATUS_ACTIVE
        };
        format!(
            "Background Freeze: {mode} | Freezes: {} | Restores: {}",
            bg_freeze_cnt.get(),
            bg_restore_cnt.get()
        )
    };
    let sys_secondary_line = move || -> String {
        let sa: SafeAreaInsets = safe_area_sig.get();
        format!(
            "Keyboard: {:.0}px | SafeArea: T{:.0} R{:.0} B{:.0} L{:.0} | Page Appear: {} / Disappear: {} | Total Events: {}",
            kb_height_sig.get(),
            sa.get_top(),
            sa.get_right(),
            sa.get_bottom(),
            sa.get_left(),
            page_appear_count.get(),
            page_disappear_count.get(),
            sys_count_sig.get()
        )
    };
    let build_sys_log_rows = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        sys_log_sig
            .get()
            .into_iter()
            .map(|entry: String| {
                view! {
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.0
                            font_family: FontFamily::Monospace
                            color: live_p.get_muted_foreground()
                        }
                        { entry }
                    }
                }
            })
            .collect()
    };
    let page: NodeId = view! {
        EuvPage {
            title: WINDOW_TITLE.to_string()
            subtitle: WINDOW_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: SYS_EVENTS_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: SYS_EVENTS_CARD_SUB
                selectable: true
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_primary()
                    }
                    { sys_primary_line }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        font_weight: FontWeight::Medium
                        color: p.get_success()
                    }
                    { sys_freeze_line }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        font_family: FontFamily::Monospace
                        color: p.get_foreground()
                    }
                    { sys_secondary_line }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_SM)
                        gap: SPACE_XS
                        background: p.get_muted()
                        radius: tokens.get_geometry().get_radius_md()
                        overflow: Overflow::Hidden
                    }
                    bind_children: build_sys_log_rows
                }
            }
            EuvCard {
                title: WINDOW_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: WINDOW_CARD_SUB
                column {
                    node_ref: body_id
                    role: A11yRole::Region
                    a11y_label: "Platform Telemetry"
                    style: {
                        gap: SPACE_MD
                    }
                    text {
                        style: {
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_success()
                        }
                        { move || native_feedback.get() }
                    }
                    text {
                        style: {
                            font_size: 14.0
                            font_weight: FontWeight::Medium
                            color: p.get_foreground()
                        }
                        { summary }
                    }
                    text {
                        style: {
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_primary()
                        }
                        { move || {
                            let vp: Size = vp_sig.get();
                            format!("Live Viewport: {:.0}x{:.0} | Breakpoint: {:?}", vp.get_width(), vp.get_height(), bp_sig.get())
                        } }
                    }
                    text {
                        style: {
                            font_size: 13.0
                            color: p.get_primary()
                        }
                        { move || format!("Dynamic Island: active={} ({}%) | Mode: {:?} | Biometrics: {:?}", island_active.get(), island_progress.get(), PlatformServiceHub::default_island_mode(platform), hub.biometric_kind()) }
                    }
                    text {
                        style: {
                            font_size: 13.0
                            color: p.get_muted_foreground()
                        }
                        { move || format!("Protocol: {} | Camera: {} ({cam_key})", proto_status.get(), cam_status.get()) }
                    }
                    text {
                        style: {
                            font_size: 13.0
                            color: p.get_muted_foreground()
                        }
                        { move || format!("A11y Bridge: {} (announcements={}) | Haptics: {} (pulses={})", caps.get_accessibility_bridge(), a11y_count.get(), caps.get_haptics(), haptic_count.get()) }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: "Toggle Dynamic Island".to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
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
                                        "Euv Live Activity".to_string(),
                                        format!("Active ({next_pct}%) on {platform:?}"),
                                    );
                                    content.set_progress_percent(Some(next_pct));
                                    let _ = svc.start_live_activity("euv-showcase-island".to_string(), content);
                                    let _: bool = native_feedback.set(format!(
                                        "Dynamic Island LIVE ({next_pct}%) dispatched to {platform:?}"
                                    ));
                                } else {
                                    let _: bool = dispatch_native_action(
                                        NATIVE_ACTION_ISLAND,
                                        "stop",
                                        "Dynamic Island paused",
                                    );
                                    let _: bool = native_feedback.set("Dynamic Island session ended".to_string());
                                }
                            }
                        }
                        EuvButton {
                            label: "Register euv:// Protocol".to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let mut reg: ProtocolRegistry = ProtocolRegistry::new();
                                let spec: ProtocolRegistration = ProtocolRegistration::new(
                                    "euv".to_string(),
                                    "euv Native Showcase".to_string(),
                                    SHOWCASE_BUNDLE_ID.to_string(),
                                );
                                let native_ok: bool =
                                dispatch_native_action(NATIVE_ACTION_PROTOCOL, "euv", SHOWCASE_BUNDLE_ID);
                                if let Ok(desc) = reg.register(spec, platform) {
                                    let tag: &str = if native_ok { "OS Bridged" } else { "Verified" };
                                    let msg: String = format!("Registered euv:// via {} ({tag})", desc.get_mechanism());
                                    let _: bool = proto_status.set_if_changed(msg.clone());
                                    let _: bool = native_feedback.set(msg);
                                }
                            }
                        }
                        EuvButton {
                            label: "Request Camera Permission".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let mut mgr: PermissionManager = PermissionManager::new();
                                let desc: PermissionDescriptor = mgr.request(
                                    SystemPermission::Camera,
                                    "Native camera preview".to_string(),
                                    platform,
                                );
                                let msg: String = format!("{:?} ({})", desc.get_status(), desc.get_native_key());
                                let _: bool = cam_status.set_if_changed(msg.clone());
                                let _: bool = native_feedback.set(format!("Permission requested: {msg}"));
                            }
                        }
                        EuvButton {
                            label: "Announce A11y + Haptic".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let mut svc: PlatformServiceHub = PlatformServiceHub::new(platform);
                                let fired: bool = svc.trigger_haptic(HapticStyle::Medium);
                                svc.announce_a11y(
                                    "euv native accessibility pulse".to_string(),
                                    A11yLiveRegion::Polite,
                                );
                                let _: bool = a11y_count.update(|v: &mut u32| *v += 1);
                                let _: bool = haptic_count.update(|v: &mut u32| *v += 1);
                                let _: bool = native_feedback.set(format!(
                                    "Dispatched Haptic pulse (ok={fired}) + A11y announcement #{}",
                                    a11y_count.get_untracked()
                                ));
                            }
                        }
                    }
                    EuvSwitch {
                        checked: fs_sig
                        label: SWITCH_FULLSCREEN.to_string()
                        tokens: tokens
                    }
                    EuvCodeBlock {
                        code: CODE_WINDOW_SNIPPET.to_string()
                        tokens: tokens
                    }
                }
            }
            EuvCard {
                title: FPS_DEMO_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: FPS_DEMO_CARD_SUB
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
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.0
                        font_weight: FontWeight::SemiBold
                        color: p.get_primary()
                    }
                    { demo_fps_line }
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.5
                        font_weight: FontWeight::Medium
                        color: p.get_muted_foreground()
                    }
                    { global_fps_line }
                }
            }
            EuvCard {
                title: "Cross-Platform Dynamic Island & Notifications".to_string()
                tokens: tokens
                subtitle: "Test Live Activities across all 7 platforms and dispatch native OS notifications"
                EuvSegmented {
                    options: vec![
                        "iOS".to_string(),
                        "iPadOS".to_string(),
                        LABEL_PLATFORM_ANDROID.to_string(),
                        LABEL_PLATFORM_MACOS.to_string(),
                        "Windows".to_string(),
                        "Linux".to_string(),
                        "Web".to_string(),
                    ]
                    selected: target_plat_idx
                    tokens: tokens
                }
                EuvSegmented {
                    options: vec![
                        "Compact".to_string(),
                        "Minimal".to_string(),
                        "Expanded".to_string(),
                        "LockScreen".to_string(),
                        "FallbackNotif".to_string(),
                        "StatusBar".to_string(),
                    ]
                    selected: island_mode_idx
                    tokens: tokens
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        gap: SPACE_XS
                        background: Color::hex(0x09090B)
                        radius: 20.0
                    }
                    text {
                        style: {
                            font_size: 12.0
                            font_weight: FontWeight::SemiBold
                            color: Color::hex(0xF8FAFC)
                        }
                        { move || {
                            let tp: PlatformKind = all_platforms[target_plat_idx.get() % 7];
                            let im: IslandPresentationMode = all_island_modes[island_mode_idx.get() % 6];
                            let def_im: IslandPresentationMode = PlatformServiceHub::default_island_mode(tp);
                            let active: bool = island_active.get();
                            let pct: u8 = island_progress.get();
                            let state_tag: &str = if active { "LIVE" } else { "IDLE" };
                            format!(
                                "[{state_tag}] Dynamic Island ({tp:?}) | Mode: {im:?} (OS Default: {def_im:?}) | Progress: {pct}%"
                            )
                        } }
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: "Trigger Alert Notification".to_string()
                        tokens: tokens
                        sm()
                        on_click: move |_: &UiEvent| {
                            let tp: PlatformKind = all_platforms[target_plat_idx.get_untracked() % 7];
                            let mut svc: PlatformServiceHub = PlatformServiceHub::new(tp);
                            let n: SystemNotification = SystemNotification::new(
                                "euv-alert".to_string(),
                                format!("{tp:?} Alert Notification"),
                                "High-priority native OS alert dispatched cleanly".to_string(),
                            );
                            svc.send_notification(n.clone());
                            let _: bool = sys_notifs.update(|v: &mut Vec<(String, String)>| {
                                v.insert(0, (n.get_title().clone(), n.get_body().clone()));
                                v.truncate(5);
                            });
                        }
                    }
                    EuvButton {
                        label: "Trigger Silent + Badge(3)".to_string()
                        tokens: tokens
                        secondary()
                        sm()
                        on_click: move |_: &UiEvent| {
                            let tp: PlatformKind = all_platforms[target_plat_idx.get_untracked() % 7];
                            let mut svc: PlatformServiceHub = PlatformServiceHub::new(tp);
                            let mut n: SystemNotification = SystemNotification::new(
                                "euv-sync".to_string(),
                                format!("{tp:?} Silent Sync (Badge 3)"),
                                "Background OTA sync completed silently".to_string(),
                            );
                            n.set_silent(true);
                            n.set_badge_count(Some(3));
                            svc.send_notification(n.clone());
                            let _: bool = sys_notifs.update(|v: &mut Vec<(String, String)>| {
                                v.insert(0, (n.get_title().clone(), n.get_body().clone()));
                                v.truncate(5);
                            });
                        }
                    }
                    EuvButton {
                        label: "Clear Notifications".to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: move |_: &UiEvent| {
                            let _: bool = sys_notifs.set_if_changed(Vec::new());
                        }
                    }
                }
                EuvSonner {
                    messages: sys_notifs
                    tokens: tokens
                }
            }
            EuvCard {
                title: "Complete 14-Category OS Permissions Matrix".to_string()
                tokens: tokens
                subtitle: "Inspect per-platform native entitlement keys and test Grant / Deny flows"
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_SM
                    }
                    bind_children: move || {
                        let tp: PlatformKind = all_platforms[target_plat_idx.get() % 7];
                        let statuses: Vec<PermissionStatus> = perm_statuses.get();
                        let g: ThemeGeometry = tokens.get_geometry();
                        all_perms
                        .iter()
                        .copied()
                        .enumerate()
                        .map(|(idx, perm): (usize, SystemPermission)| {
                            let st: PermissionStatus = statuses
                            .get(idx)
                            .copied()
                            .unwrap_or(PermissionStatus::NotDetermined);
                            let native_key: &'static str = perm.native_key(tp);
                            view! {
                                column {
                                    style: {
                                        width: Length::Percent(100.0)
                                        padding: Edges::all(SPACE_MD)
                                        gap: SPACE_SM
                                        background: p.get_card()
                                        border: (g.get_border_width(), p.get_border())
                                        radius: g.get_radius_sm()
                                    }
                                    text {
                                        style: {
                                            width: Length::Percent(100.0)
                                            font_size: 12.0
                                            color: p.get_foreground()
                                        }
                                        { format!("{perm:?} [{st:?}] · {native_key}") }
                                    }
                                    EuvActionRow {
                                        EuvButton {
                                            label: "Request".to_string()
                                            tokens: tokens
                                            outline()
                                            sm()
                                            on_click: move |_: &UiEvent| {
                                                let mut mgr: PermissionManager = PermissionManager::new();
                                                let desc: PermissionDescriptor =
                                                mgr.request(perm, format!("Test {perm:?} access"), platform);
                                                let _: bool = perm_statuses.update(|vec: &mut Vec<PermissionStatus>| {
                                                    if let Some(slot) = vec.get_mut(idx) {
                                                        *slot = desc.get_status();
                                                    }
                                                });
                                                let _: bool = native_feedback.set(format!(
                                                    "Requested {perm:?} ({}) -> {:?}",
                                                    perm.native_key(platform),
                                                    desc.get_status()
                                                ));
                                            }
                                        }
                                        EuvButton {
                                            label: "Deny".to_string()
                                            tokens: tokens
                                            destructive()
                                            sm()
                                            on_click: move |_: &UiEvent| {
                                                let _: bool = perm_statuses.update(|vec: &mut Vec<PermissionStatus>| {
                                                    if let Some(slot) = vec.get_mut(idx) {
                                                        *slot = PermissionStatus::Denied;
                                                    }
                                                });
                                                let _: bool = native_feedback.set(format!("Marked {perm:?} as Denied"));
                                            }
                                        }
                                    }
                                }
                            }
                        })
                        .collect()
                    }
                }
            }
        }
    };
    ctx_win.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(body_id, fs_scope);
        },
        (),
    );
    page
}
