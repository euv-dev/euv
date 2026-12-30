use super::*;

/// Builds the default highest-performance `RenderConfig` for `mode` (hardware-first, dirty rects enabled, device-max-refresh `PresentMode::VSync`).
///
/// # Arguments
///
/// - `RenderMode` - Requested pipeline mode.
/// - `bool` - When `true`, enables zero-readback GPU direct-draw on `RenderMode::Hardware` and `RenderMode::Auto`.
///
/// # Returns
///
/// - `RenderConfig` - Device-max-refresh rendering configuration (`PresentMode::VSync`, `max_fps = 0`).
#[must_use]
pub(crate) fn default_showcase_render_config(
    mode: RenderMode,
    prefer_direct_gpu: bool,
) -> RenderConfig {
    let mut config_spec: RenderConfig = match mode {
        RenderMode::Software => RenderConfig::software(),
        RenderMode::Hardware => {
            if prefer_direct_gpu {
                RenderConfig::hardware_direct()
            } else {
                RenderConfig::hardware()
            }
        }
        RenderMode::Hybrid => RenderConfig::hybrid(),
        RenderMode::Auto => {
            if prefer_direct_gpu {
                RenderConfig::adaptive()
            } else {
                RenderConfig::default()
            }
        }
    };
    config_spec
        .set_hdr(true)
        .set_antialiasing(AntialiasingMode::AnalyticalSdf)
        .set_dirty_rect_optimization(true)
        .set_present_mode(PresentMode::VSync)
        .set_max_fps(0);
    config_spec
}

/// Synchronizes `/settings` adaptive switch mode and telemetry signals from `app` ONLY when stack-compared counters or backend states actually changed (zero per-frame heap allocations on steady frames).
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state reference.
/// - `&mut App` - Active showcase application.
/// - `&mut Option<ShowcaseAdaptiveSyncKey>` - Caller-owned cache of the most recently synced telemetry key.
///
/// # Returns
///
/// - `bool` - `true` when telemetry changed and signals were updated; `false` when skipped cleanly.
pub(crate) fn sync_showcase_adaptive_if_changed(
    state: &ShowcaseState,
    app: &mut App,
    last_key: &mut Option<ShowcaseAdaptiveSyncKey>,
) -> bool {
    let auto_switch: bool = state.get_adaptive_auto_switch().get_untracked();
    let desired_mode: AdaptiveSwitchMode = if auto_switch {
        AdaptiveSwitchMode::AutoSwitch
    } else {
        AdaptiveSwitchMode::RecommendOnly
    };
    if app.adaptive_switch_mode() != desired_mode {
        app.set_adaptive_switch_mode(desired_mode);
    }
    let next_key: ShowcaseAdaptiveSyncKey = ShowcaseAdaptiveSyncKey::capture_app(app, auto_switch);
    if *last_key == Some(next_key) {
        return false;
    }
    *last_key = Some(next_key);
    state.sync_adaptive_from_app(app);
    true
}

/// Returns whether any interactive game/simulation viewport (`/game`, `/game3d`, `/water`) is mounted and unpaused without allocating a route `String`.
///
/// # Arguments
///
/// - `&App` - Active showcase application.
/// - `&ShowcaseState` - Shared showcase state owning game hosts.
/// - `&mut Vec<Rect>` - Reusable caller-owned scratch buffer avoiding per-frame allocations.
///
/// # Returns
///
/// - `bool` - `true` when at least one unpaused game viewport requires continuous frames.
pub(crate) fn showcase_has_active_game_viewport(
    app: &App,
    state: &ShowcaseState,
    scratch: &mut Vec<Rect>,
) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let game_active: bool = !state.get_game_host().is_paused()
                && state
                    .get_game_host()
                    .collect_active_viewport_bounds(tree, scratch);
            if game_active {
                return true;
            }
            let game3d_active: bool = !state.get_game3d_host().is_paused()
                && state
                    .get_game3d_host()
                    .collect_active_viewport_bounds(tree, scratch);
            if game3d_active {
                return true;
            }
            let water_active: bool = !state.get_water_host().is_paused()
                && state
                    .get_water_host()
                    .collect_active_viewport_bounds(tree, scratch);
            if water_active {
                return true;
            }
            !state.get_blender_host().is_paused()
                && state
                    .get_blender_host()
                    .collect_active_viewport_bounds(tree, scratch)
        },
        false,
    )
}

/// Builds an `App` and reactive `ShowcaseState` using the default max-performance configuration (`RenderMode::Auto`).
///
/// # Arguments
///
/// - `bool` - When `true`, uses deterministic `HeadlessPlatform`; otherwise uses the active native OS backend.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
pub(crate) fn create_showcase_app_default(
    headless: bool,
) -> Result<(App, ShowcaseState), PlatformError> {
    create_showcase_app(headless, RenderMode::Auto)
}

/// Maps an active `PlatformKind` to its selector index in the `/window` platform matrix.
///
/// # Arguments
///
/// - `PlatformKind` - Active host platform kind.
///
/// # Returns
///
/// - `usize` - Index in `0..7`.
fn host_platform_matrix_index(platform: PlatformKind) -> usize {
    match platform {
        PlatformKind::Ios => 0,
        PlatformKind::IpadOs => 1,
        PlatformKind::Android | PlatformKind::HarmonyOs | PlatformKind::Wearable => 2,
        PlatformKind::MacOs => 3,
        PlatformKind::Windows => 4,
        PlatformKind::Linux | PlatformKind::Terminal | PlatformKind::TerminalCli => 5,
        PlatformKind::Web
        | PlatformKind::MiniApp
        | PlatformKind::QuickApp
        | PlatformKind::Headless => 6,
    }
}

/// Wires `GuestHotSwapManager` and native `ShowcaseHotSwapStateV1` snapshot/restore hooks onto `app`.
///
/// # Arguments
///
/// - `&mut App` - Showcase application host.
/// - `&ShowcaseState` - Reactive showcase state owning the shared hot-swap manager.
pub(crate) fn wire_showcase_guest_hot_swap(app: &mut App, state: &ShowcaseState) {
    app.enable_guest_hot_swap(Rc::clone(state.get_guest_hot_swap()));
    let state_snap: ShowcaseState = state.clone();
    let state_restore: ShowcaseState = state.clone();
    let state_cmd: ShowcaseState = state.clone();
    app.set_native_state_hooks(
        Rc::new(move || -> GuestSwapEnvelope { state_snap.snapshot_hot_swap_envelope() }),
        Rc::new(
            move |envelope: GuestSwapEnvelope| -> Result<(), GuestAbiError> {
                state_restore.restore_hot_swap_envelope(&envelope)
            },
        ),
    );
    app.set_guest_updater_command_handler(Some(Rc::new(move |cmd: GuestUpdaterCommand| {
        state_cmd.execute_guest_updater_command(cmd);
    })));
}

/// Resolves the initial `ThemeMode` before Frame 0 by reading persisted `UiPersistedPrefs` when present, falling back to `system_prefers_dark`.
///
/// # Arguments
///
/// - `Option<&PlatformStorageHandle>` - Optional persistent storage handle to probe prior to `App` construction.
/// - `bool` - Current host OS dark-mode preference.
///
/// # Returns
///
/// - `ThemeMode` - Effective initial theme mode preventing cold-start background color flashes.
#[must_use]
fn resolve_initial_showcase_clear_mode(
    storage_opt: Option<&PlatformStorageHandle>,
    system_prefers_dark: bool,
) -> ThemeMode {
    if let Some(storage) = storage_opt
        && let Some(raw) = storage.get(SHOWCASE_THEME_PREFS_KEY)
        && let Some(prefs) = UiPersistedPrefs::decode(&raw)
    {
        return prefs.get_mode_preference().resolve(system_prefers_dark);
    }
    if system_prefers_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// Builds an `App` and reactive `ShowcaseState` configured with explicit initial logical viewport dimensions and DPR scale.
///
/// # Arguments
///
/// - `bool` - When `true`, uses deterministic `HeadlessPlatform`; otherwise uses the active native OS backend.
/// - `RenderMode` - Initial rendering pipeline mode.
/// - `u32` - Initial logical viewport width in pixels.
/// - `u32` - Initial logical viewport height in pixels.
/// - `f32` - Initial device pixel ratio (`>= 0.5`).
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
pub(crate) fn create_showcase_app_with_viewport(
    headless: bool,
    mode: RenderMode,
    logical_width: u32,
    logical_height: u32,
    initial_scale: f32,
) -> Result<(App, ShowcaseState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let init_w: u32 = logical_width.max(320);
    let init_h: u32 = logical_height.max(320);
    let init_scale: f32 = if initial_scale.is_finite() && initial_scale > 0.0 {
        initial_scale.clamp(0.5, 6.0)
    } else {
        1.0
    };
    let prefer_direct_gpu: bool = headless
        || cfg!(target_os = "macos")
        || cfg!(target_arch = "wasm32")
        || cfg!(target_os = "windows")
        || cfg!(target_os = "linux");
    let render_cfg: RenderConfig = default_showcase_render_config(mode, prefer_direct_gpu);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(SHOWCASE_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    if !headless {
        window_cfg.set_min_window_size(800, 600);
    }
    let sys_dark: bool = SystemCapabilities::query_system_theme_mode() == ThemeMode::Dark;
    let initial_theme_mode: ThemeMode = if headless {
        if sys_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    } else {
        let default_storage: PlatformStorageHandle = PlatformStorageHandle::platform_default();
        resolve_initial_showcase_clear_mode(Some(&default_storage), sys_dark)
    };
    let mut app_cfg: AppConfig = AppConfig::default().with_theme_clear_color(initial_theme_mode);
    let app_mode: AppMode = if headless {
        AppMode::Headless
    } else {
        AppMode::Windowed
    };
    let _: &mut AppConfig = app_cfg.set_window(window_cfg).set_mode(app_mode);
    let mut app: App = App::new(app_cfg)?;
    if (init_scale - 1.0).abs() > 0.005 {
        let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
        let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
        app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
    }
    let enable_bg_workers: bool = !headless && cfg!(not(target_arch = "wasm32"));
    if enable_bg_workers {
        NativeGpuDriver::precompile_shaders_async(NativeGpuDriver::default_native_backend());
        World3D::prewarm_open_world_city_template_async();
    }
    let state: ShowcaseState = ShowcaseState::with_game_audio(
        app.get_dynamic_hub().clone(),
        enable_bg_workers,
        GameAudioSession::with_headless(headless),
    );
    state.set_default_host_platform_idx(host_platform_matrix_index(app.platform_kind()));
    app.attach_game_host(state.get_game_host().clone());
    app.attach_game_host(state.get_game3d_host().clone());
    app.attach_game_host(state.get_water_host().clone());
    app.attach_game_host(state.get_blender_host().clone());
    wire_showcase_guest_hot_swap(&mut app, &state);
    let mount_state: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&mount_state));
    state.sync_adaptive_from_app(&mut app);
    if !headless {
        bootstrap_showcase_hot_updates(state.get_dynamic_hub());
    }
    Ok((app, state))
}

/// Builds an `App` and reactive `ShowcaseState` configured for either native OS or headless mode.
///
/// # Arguments
///
/// - `bool` - When `true`, uses deterministic `HeadlessPlatform`; otherwise uses the active native OS backend.
/// - `RenderMode` - Initial rendering pipeline mode.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
pub(crate) fn create_showcase_app(
    headless: bool,
    mode: RenderMode,
) -> Result<(App, ShowcaseState), PlatformError> {
    create_showcase_app_with_viewport(
        headless,
        mode,
        SHOWCASE_WINDOW_WIDTH,
        SHOWCASE_WINDOW_HEIGHT,
        1.0,
    )
}

/// Builds a headless showcase `App` backed by a custom `PlatformStorageHandle` and initial OS dark-mode state for persistence verification.
///
/// # Arguments
///
/// - `PlatformStorageHandle` - Persistent KV storage handle shared across simulated app restarts.
/// - `bool` - Initial host OS dark-mode preference (`true` for dark, `false` for light).
/// - `RenderMode` - Initial rendering pipeline mode.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
pub(crate) fn create_showcase_app_with_storage(
    storage: PlatformStorageHandle,
    system_prefers_dark: bool,
    mode: RenderMode,
) -> Result<(App, ShowcaseState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let render_cfg: RenderConfig = default_showcase_render_config(mode, true);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(SHOWCASE_WINDOW_TITLE.to_string())
        .set_size(SHOWCASE_WINDOW_WIDTH, SHOWCASE_WINDOW_HEIGHT)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    let initial_theme_mode: ThemeMode =
        resolve_initial_showcase_clear_mode(Some(&storage), system_prefers_dark);
    let mut app_cfg: AppConfig = AppConfig::default().with_theme_clear_color(initial_theme_mode);
    app_cfg.set_window(window_cfg);
    let backend: Box<dyn PlatformBackend> = Box::new(
        {
            let mut item_val: HeadlessPlatform = HeadlessPlatform::default();
            let _: &mut HeadlessPlatform = item_val.set_storage(storage);
            item_val
        }
        .with_system_dark_mode(system_prefers_dark),
    );
    let mut app: App = App::with_platform(app_cfg, backend)?;
    let state: ShowcaseState = ShowcaseState::with_game_audio(
        app.get_dynamic_hub().clone(),
        false,
        GameAudioSession::with_headless(true),
    );
    state.set_default_host_platform_idx(host_platform_matrix_index(app.platform_kind()));
    app.attach_game_host(state.get_game_host().clone());
    app.attach_game_host(state.get_game3d_host().clone());
    app.attach_game_host(state.get_water_host().clone());
    app.attach_game_host(state.get_blender_host().clone());
    wire_showcase_guest_hot_swap(&mut app, &state);
    let mount_state: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&mount_state));
    state.sync_adaptive_from_app(&mut app);
    Ok((app, state))
}

/// Builds an `App` and reactive `ShowcaseState` reporting a specific host `PlatformKind` (for native mobile hosts).
///
/// # Arguments
///
/// - `PlatformKind` - Active native host platform identity (e.g. `PlatformKind::Android`, `PlatformKind::Ios`).
/// - `RenderMode` - Initial rendering pipeline mode.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
pub(crate) fn create_showcase_app_for_platform(
    platform: PlatformKind,
    mode: RenderMode,
) -> Result<(App, ShowcaseState), PlatformError> {
    create_showcase_app_for_platform_with_viewport(
        platform,
        mode,
        SHOWCASE_WINDOW_WIDTH,
        SHOWCASE_WINDOW_HEIGHT,
        1.0,
        SafeAreaInsets::default(),
    )
}

/// Builds an `App` and reactive `ShowcaseState` reporting a specific host `PlatformKind` with explicit logical viewport, DPR, and safe-area insets.
///
/// Supports compact smartwatch viewports down to `120x120` logical dp without enforcing desktop/mobile 320px clamping.
///
/// # Arguments
///
/// - `PlatformKind` - Active host platform identity (`MiniApp`, `QuickApp`, `Wearable`, `HarmonyOs`, `Android`, `Ios`, etc.).
/// - `RenderMode` - Initial rendering pipeline mode.
/// - `u32` - Initial logical viewport width in dp.
/// - `u32` - Initial logical viewport height in dp.
/// - `f32` - Display pixel ratio (`>= 0.5`).
/// - `SafeAreaInsets` - Initial host safe-area / capsule / round-dial insets.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
pub(crate) fn create_showcase_app_for_platform_with_viewport(
    platform: PlatformKind,
    mode: RenderMode,
    logical_width: u32,
    logical_height: u32,
    initial_scale: f32,
    safe_area: SafeAreaInsets,
) -> Result<(App, ShowcaseState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let init_w: u32 = logical_width.max(HOST_MIN_VIEWPORT_DIM);
    let init_h: u32 = logical_height.max(HOST_MIN_VIEWPORT_DIM);
    let init_scale: f32 = if initial_scale.is_finite() && initial_scale > 0.0 {
        initial_scale.clamp(0.5, 6.0)
    } else {
        1.0
    };
    let render_cfg: RenderConfig = default_showcase_render_config(mode, false);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(SHOWCASE_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    let sys_dark_plat: bool = SystemCapabilities::query_system_theme_mode() == ThemeMode::Dark;
    let mut headless_plat: HeadlessPlatform =
        HeadlessPlatform::emulating(platform, init_scale, safe_area);
    let initial_theme_mode: ThemeMode = if SHOWCASE_EMULATED_PERSISTENT_STORAGE {
        let persistent_storage: PlatformStorageHandle = PlatformStorageHandle::platform_default();
        let mode_val: ThemeMode =
            resolve_initial_showcase_clear_mode(Some(&persistent_storage), sys_dark_plat);
        let _: &mut HeadlessPlatform = headless_plat.set_storage(persistent_storage);
        mode_val
    } else {
        resolve_initial_showcase_clear_mode(None, sys_dark_plat)
    };
    let mut app_cfg: AppConfig = AppConfig::default().with_theme_clear_color(initial_theme_mode);
    app_cfg.set_window(window_cfg);
    let backend: Box<dyn PlatformBackend> = Box::new(headless_plat);
    let mut app: App = App::with_platform(app_cfg, backend)?;
    let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
    let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
    app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::SafeAreaChanged(safe_area)));
    let enable_bg_workers: bool = cfg!(any(target_os = "android", target_os = "ios"));
    if enable_bg_workers {
        World3D::prewarm_open_world_city_template_async();
    }
    // Native mobile hosts also render through this viewport. Only desktop emulation is silent.
    let emulate_audio: bool = cfg!(any(
        target_os = "macos",
        target_os = "windows",
        all(target_os = "linux", not(target_env = "ohos"))
    ));
    let state: ShowcaseState = ShowcaseState::with_game_audio(
        app.get_dynamic_hub().clone(),
        enable_bg_workers,
        GameAudioSession::with_headless(emulate_audio),
    );
    state.set_default_host_platform_idx(host_platform_matrix_index(app.platform_kind()));
    app.attach_game_host(state.get_game_host().clone());
    app.attach_game_host(state.get_game3d_host().clone());
    app.attach_game_host(state.get_water_host().clone());
    app.attach_game_host(state.get_blender_host().clone());
    wire_showcase_guest_hot_swap(&mut app, &state);
    let mount_state: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&mount_state));
    state.sync_adaptive_from_app(&mut app);
    if matches!(platform, PlatformKind::Ios)
        || matches!(platform, PlatformKind::IpadOs)
        || matches!(platform, PlatformKind::Android)
        || matches!(platform, PlatformKind::MacOs)
        || matches!(platform, PlatformKind::Windows)
        || matches!(platform, PlatformKind::Linux)
    {
        bootstrap_showcase_hot_updates(state.get_dynamic_hub());
    }
    Ok((app, state))
}

/// Maps a normalized host platform string from `GuestHostInit` onto the corresponding `PlatformKind`.
///
/// # Arguments
///
/// - `&str` - Normalized host platform identifier (for example `"macos"`, `"ios"`, `"android"`, `"web"`).
///
/// # Returns
///
/// - `PlatformKind` - Matching framework platform classification.
#[must_use]
pub(crate) fn resolve_guest_platform_kind(platform_name: &str) -> PlatformKind {
    match platform_name.trim().to_ascii_lowercase().as_str() {
        GUEST_PLATFORM_MACOS => PlatformKind::MacOs,
        GUEST_PLATFORM_WINDOWS => PlatformKind::Windows,
        GUEST_PLATFORM_LINUX => PlatformKind::Linux,
        GUEST_PLATFORM_IOS => PlatformKind::Ios,
        GUEST_PLATFORM_IPADOS => PlatformKind::IpadOs,
        GUEST_PLATFORM_ANDROID => PlatformKind::Android,
        GUEST_PLATFORM_HARMONYOS | GUEST_PLATFORM_OHOS => PlatformKind::HarmonyOs,
        GUEST_PLATFORM_WEB | GUEST_PLATFORM_WASM => PlatformKind::Web,
        GUEST_PLATFORM_MINIAPP => PlatformKind::MiniApp,
        GUEST_PLATFORM_QUICKAPP => PlatformKind::QuickApp,
        GUEST_PLATFORM_WEARABLE => PlatformKind::Wearable,
        _ => PlatformKind::MacOs,
    }
}

/// Builds the real full-featured `euv-showcase` `App` and `ShowcaseState` (all 27 interactive routes) for execution inside a `GuestApp` ABI v2 sandbox.
///
/// # Arguments
///
/// - `&GuestHostInit` - Host-supplied viewport, DPI scale, safe-area insets, dark-mode, platform, locale, and version metadata.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Mounted real showcase application and reactive state handle.
pub(crate) fn create_showcase_guest_app(
    init: &GuestHostInit,
) -> Result<(App, ShowcaseState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let init_w: u32 = if init.get_viewport_width().is_finite() {
        (init.get_viewport_width().round().max(320.0)) as u32
    } else {
        SHOWCASE_WINDOW_WIDTH
    };
    let init_h: u32 = if init.get_viewport_height().is_finite() {
        (init.get_viewport_height().round().max(240.0)) as u32
    } else {
        SHOWCASE_WINDOW_HEIGHT
    };
    let init_scale: f32 = if init.get_scale_factor().is_finite() && init.get_scale_factor() > 0.0 {
        init.get_scale_factor().clamp(0.5, 6.0)
    } else {
        1.0
    };
    let sa_arr: [f32; 4] = init.get_safe_area();
    let safe_area: SafeAreaInsets = SafeAreaInsets::new(
        sa_arr[0].max(0.0),
        sa_arr[1].max(0.0),
        sa_arr[2].max(0.0),
        sa_arr[3].max(0.0),
    );
    let platform: PlatformKind = resolve_guest_platform_kind(init.get_platform_name());
    PlatformKind::set_guest_host_platform(platform);
    if !init.get_host_arch().trim().is_empty() {
        ReleaseTarget::set_guest_host_target(ReleaseTarget::new(
            platform,
            init.get_host_arch().trim().to_string(),
            init.get_host_is_simulator(),
        ));
    }
    let render_cfg: RenderConfig = default_showcase_render_config(RenderMode::Software, false);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(SHOWCASE_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    let mut guest_plat: HeadlessPlatform =
        HeadlessPlatform::emulating(platform, init_scale, safe_area)
            .with_system_dark_mode(init.get_dark_mode());
    let guest_initial_mode: ThemeMode = if SHOWCASE_IS_GUEST_WASM_TARGET {
        let guest_storage: PlatformStorageHandle = PlatformStorageHandle::platform_default();
        let mode_val: ThemeMode =
            resolve_initial_showcase_clear_mode(Some(&guest_storage), init.get_dark_mode());
        let _: &mut HeadlessPlatform = guest_plat.set_storage(guest_storage);
        mode_val
    } else {
        resolve_initial_showcase_clear_mode(None, init.get_dark_mode())
    };
    let mut app_cfg: AppConfig = AppConfig::default().with_theme_clear_color(guest_initial_mode);
    app_cfg.set_window(window_cfg);
    let backend: Box<dyn PlatformBackend> = Box::new(guest_plat);
    let mut app: App = App::with_platform(app_cfg, backend)?;
    let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
    let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
    app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::SafeAreaChanged(safe_area)));
    let state: ShowcaseState = ShowcaseState::with_game_audio(
        app.get_dynamic_hub().clone(),
        false,
        GameAudioSession::with_headless(true),
    );
    let effective_ver: &str = if init.get_app_version().trim().is_empty() {
        SHOWCASE_RELEASE_VERSION
    } else {
        init.get_app_version().trim()
    };
    let mut rel_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = rel_snap
        .set_current_version(effective_ver.trim_start_matches('v').to_string())
        .set_latest_version(effective_ver.trim_start_matches('v').to_string())
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(rel_snap);
    state.set_default_host_platform_idx(host_platform_matrix_index(app.platform_kind()));
    app.attach_game_host(state.get_game_host().clone());
    app.attach_game_host(state.get_game3d_host().clone());
    app.attach_game_host(state.get_water_host().clone());
    app.attach_game_host(state.get_blender_host().clone());
    let mount_state: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&mount_state));
    state.sync_adaptive_from_app(&mut app);
    Ok((app, state))
}

/// Runs a complete headless smoke render of the showcase and returns frame telemetry.
///
/// # Arguments
///
/// - `RenderMode` - Rendering pipeline mode to verify.
///
/// # Returns
///
/// - `Result<FrameStats, PlatformError>` - Rendered frame statistics and deterministic pixel hash.
pub(crate) fn run_headless_smoke(mode: RenderMode) -> Result<FrameStats, PlatformError> {
    let (mut app, _): (App, ShowcaseState) = create_showcase_app(true, mode)?;
    app.step_frame()
}

/// Steps one frame and writes the rendered RGBA framebuffer to `<out_dir>/<name>.rgba`.
///
/// # Arguments
///
/// - `&mut App` - Active headless application instance.
/// - `&Path` - Output directory path.
/// - `&str` - Frame file basename without extension.
/// - `&mut String` - Manifest accumulator receiving `<name> <width> <height>` lines.
/// - `&mut usize` - Running captured frame counter.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Success or platform/filesystem error.
#[cfg(not(target_arch = "wasm32"))]
fn dump_rgba_frame(
    app: &mut App,
    out_dir: &Path,
    name: &str,
    manifest: &mut String,
    count: &mut usize,
) -> Result<(), PlatformError> {
    let _: FrameStats = app.step_frame()?;
    for _ in 0..20 {
        if !app.has_active_animations() {
            break;
        }
        let _: FrameStats = app.step_game_frame(1.0 / 60.0)?;
    }
    if let Some(frame_pixels) = app.get_renderer().framebuffer() {
        let file_name: String = format!("{name}.rgba");
        let file_path: PathBuf = out_dir.join(&file_name);
        fs::write(&file_path, frame_pixels.get_pixels().as_slice())
            .map_err(|err: Error| PlatformError::SurfaceError(err.to_string()))?;
        manifest.push_str(&format!(
            "{name} {} {}\n",
            frame_pixels.get_width(),
            frame_pixels.get_height()
        ));
        *count += 1;
    }
    Ok(())
}

/// Renders all showcase routes, responsive viewports, dark mode, scroll positions, and overlays to raw RGBA files using native system fonts.
///
/// # Arguments
///
/// - `&Path` - Destination directory for captured `.rgba` frames and `manifest.txt`.
///
/// # Returns
///
/// - `Result<usize, PlatformError>` - Total number of captured frames.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn capture_showcase_screenshots(out_dir: &Path) -> Result<usize, PlatformError> {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    fs::create_dir_all(out_dir)
        .map_err(|err: Error| PlatformError::InitializationFailed(err.to_string()))?;
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(SHOWCASE_WINDOW_TITLE.to_string())
        .set_size(1200, 800)
        .set_render(RenderConfig::software())
        .set_icon(Some(EuvBrandLogo::image()));
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(window_cfg);
    let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
        PlatformKind::Headless,
        2.0,
        SafeAreaInsets::default(),
    ));
    let mut app: App = App::with_platform(app_cfg, backend)?;
    let state: ShowcaseState = ShowcaseState::with_game_audio(
        app.get_dynamic_hub().clone(),
        false,
        GameAudioSession::with_headless(true),
    );
    app.attach_game_host(state.get_game_host().clone());
    app.attach_game_host(state.get_game3d_host().clone());
    app.attach_game_host(state.get_water_host().clone());
    app.attach_game_host(state.get_blender_host().clone());
    wire_showcase_guest_hot_swap(&mut app, &state);
    let mount_state: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&mount_state));
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    let wid: WindowId = app.get_window_state().get_id();
    let mut manifest: String = String::new();
    let mut count: usize = 0;
    app.dispatch_window_event(WindowEvent::Resized(wid, 1200, 800, 2.0));
    let desktop_routes: [(&str, &str); 12] = [
        (ROUTE_OVERVIEW, "01_overview_desktop"),
        (ROUTE_REACTIVE, "02_reactive_desktop"),
        (ROUTE_RENDER, "03_render_desktop"),
        (ROUTE_WINDOW, "04_window_desktop"),
        (ROUTE_FORMS, "05_forms_desktop"),
        (ROUTE_THEMES, "06_themes_desktop"),
        (ROUTE_DATA, "07_data_desktop"),
        (ROUTE_GAME, "08_game_desktop"),
        (ROUTE_GAME_3D, "08b_game3d_desktop"),
        (ROUTE_MEDIA, "08c_media_desktop"),
        (ROUTE_OVERLAYS, "09_overlays_desktop"),
        (ROUTE_DYNAMIC, "10_dynamic_desktop"),
    ];
    for (route, label) in desktop_routes.iter() {
        let _: bool = state.get_route().set_if_changed((*route).to_string());
        if *route == ROUTE_OVERVIEW {
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(100.0, 108.0),
            ));
        }
        dump_rgba_frame(&mut app, out_dir, label, &mut manifest, &mut count)?;
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    let _: FrameStats = app.step_frame()?;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(600.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 420.0)));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "05b_forms_scrolled",
        &mut manifest,
        &mut count,
    )?;
    let _: bool = state.get_route().set_if_changed(ROUTE_DATA.to_string());
    let _: FrameStats = app.step_frame()?;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(600.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 460.0)));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "07b_data_vlist_scrolled",
        &mut manifest,
        &mut count,
    )?;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(320.0, 120.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 720.0)));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "07c_data_bottom",
        &mut manifest,
        &mut count,
    )?;
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_frame()?;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 108.0),
    ));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "01b_overview_hovered",
        &mut manifest,
        &mut count,
    )?;
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERLAYS.to_string());
    let _: bool = state.get_modal_open().set_if_changed(true);
    dump_rgba_frame(
        &mut app,
        out_dir,
        "09b_overlays_modal",
        &mut manifest,
        &mut count,
    )?;
    let _: bool = state.get_modal_open().set_if_changed(false);
    let _: bool = state.get_alert_dialog_open().set_if_changed(true);
    dump_rgba_frame(
        &mut app,
        out_dir,
        "09c_overlays_alert",
        &mut manifest,
        &mut count,
    )?;
    let _: bool = state.get_alert_dialog_open().set_if_changed(false);
    let _: bool = state.get_hover_card_open().set_if_changed(true);
    dump_rgba_frame(
        &mut app,
        out_dir,
        "09d_overlays_hovercard",
        &mut manifest,
        &mut count,
    )?;
    let _: bool = state.get_hover_card_open().set_if_changed(false);
    let _: bool = state.get_route().set_if_changed(ROUTE_THEMES.to_string());
    state.toggle_theme_mode();
    dump_rgba_frame(
        &mut app,
        out_dir,
        "06b_themes_dark",
        &mut manifest,
        &mut count,
    )?;
    state.toggle_theme_mode();
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    app.dispatch_window_event(WindowEvent::Resized(wid, 768, 1024, 2.0));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "11_overview_tablet",
        &mut manifest,
        &mut count,
    )?;
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 2.0));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "12_overview_mobile",
        &mut manifest,
        &mut count,
    )?;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(350.0, 26.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(350.0, 26.0),
    ));
    dump_rgba_frame(
        &mut app,
        out_dir,
        "12b_mobile_menu_open",
        &mut manifest,
        &mut count,
    )?;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(240.0, 26.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(240.0, 26.0),
    ));
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    dump_rgba_frame(
        &mut app,
        out_dir,
        "13_forms_mobile",
        &mut manifest,
        &mut count,
    )?;
    fs::write(out_dir.join("manifest.txt"), manifest)
        .map_err(|err: Error| PlatformError::SurfaceError(err.to_string()))?;
    Ok(count)
}

/// Normalizes a raw browser URL hash into a valid showcase route, falling back to `"/"` for unknown routes.
///
/// # Arguments
///
/// - `&str` - Raw `window.location.hash` string (for example `""`, `"#"`, `"#/charts?x=1"`, or `"#//unknown"`).
///
/// # Returns
///
/// - `String` - Canonical known showcase route path.
#[must_use]
pub(crate) fn normalize_web_hash_route(raw_hash: &str) -> String {
    resolve_web_hash_route(raw_hash, None)
}

/// Normalizes a raw browser URL hash against both static `SHOWCASE_ROUTES` and optional dynamic `DynamicUpdateHub` routes.
///
/// # Arguments
///
/// - `&str` - Raw `window.location.hash` string.
/// - `Option<&DynamicUpdateHub>` - Optional live dynamic hub holding OTA-registered routes.
///
/// # Returns
///
/// - `String` - Canonical known route path, or `"/"` when the target is empty or unknown.
#[must_use]
pub(crate) fn resolve_web_hash_route(raw_hash: &str, hub: Option<&DynamicUpdateHub>) -> String {
    let trimmed: &str = raw_hash.trim().trim_start_matches('#');
    let without_query: &str = trimmed.split(['?', '#']).next().unwrap_or("").trim();
    let segments: Vec<&str> = without_query
        .split('/')
        .filter(|seg: &&str| !seg.is_empty())
        .collect();
    if segments.is_empty() {
        return ROUTE_OVERVIEW.to_string();
    }
    let candidate: String = format!("/{}", segments.join("/"));
    let is_static: bool = SHOWCASE_ROUTES
        .iter()
        .any(|spec: &ShowcaseRouteSpec| spec.get_path() == candidate.as_str());
    let is_dynamic: bool = hub
        .map(|height_val: &DynamicUpdateHub| height_val.has_dynamic_page(&candidate))
        .unwrap_or(false);
    if is_static || is_dynamic {
        candidate
    } else {
        ROUTE_OVERVIEW.to_string()
    }
}

/// Applies an incoming browser history route (`popstate` / `hashchange`) to `app` and `state`, dismissing overlays and exiting fullscreen first.
///
/// # Arguments
///
/// - `&mut App` - Live showcase application instance.
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `&str` - Raw `window.location.hash` string from the browser history entry.
///
/// # Returns
///
/// - `String` - Normalized route path applied to `state`.
pub(crate) fn apply_showcase_history_route(
    app: &mut App,
    state: &ShowcaseState,
    raw_hash: &str,
) -> String {
    let next: String = resolve_web_hash_route(raw_hash, Some(state.get_dynamic_hub()));
    let _: usize = EuvOverlayStack::dismiss_all();
    let _: bool = state.get_cmd_palette_open().set_if_changed(false);
    if app.is_immersive_fullscreen()
        || EuvFullscreenContext::is_active()
        || EuvOverlayStack::has_fullscreen()
    {
        let _: usize = EuvFullscreenContext::sync_external_exit();
        app.set_immersive_fullscreen(false);
    }
    let _: bool = state.get_route().set_if_changed(next.clone());
    next
}

/// Returns `true` when a browser `keydown` event belongs to an active IME composition and must not emit raw English text.
///
/// # Arguments
///
/// - `bool` - DOM `KeyboardEvent.isComposing` flag.
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `u32` - DOM `KeyboardEvent.keyCode` value.
///
/// # Returns
///
/// - `bool` - `true` when the keystroke is being consumed by an active OS/browser IME.
#[must_use]
pub(crate) fn web_is_ime_composition_key(is_composing: bool, key: &str, key_code: u32) -> bool {
    is_composing || key == WEB_KEY_PROCESS || key_code == WEB_KEY_CODE_IME_PROCESS
}

/// Returns `true` when a browser `keydown` event should also emit a printable `WindowEvent::TextInput`.
///
/// # Arguments
///
/// - `bool` - Whether the hidden browser IME proxy `<input>` is currently active.
/// - `Modifiers` - Active keyboard modifiers on the DOM `KeyboardEvent`.
/// - `&str` - DOM `KeyboardEvent.key` string.
///
/// # Returns
///
/// - `bool` - `true` only for unmodified printable single-character keys while IME proxy is inactive.
#[must_use]
pub(crate) fn web_should_dispatch_text_input(ime_active: bool, mods: Modifiers, key: &str) -> bool {
    !ime_active && !mods.get_ctrl() && !mods.get_meta() && key.chars().count() == 1
}

/// Automatically boots the WebAssembly showcase and attaches all browser canvas, input, resize, and frame listeners in pure Rust.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen(start)]
pub fn euv_web_boot() {
    PanicForensicsRecord::install_hook();
    VerifyProtocolReportV1::install_wasm_ai_protocol_bridge();
    let external_host_mode: bool =
        Reflect::get(&global(), &JsValue::from_str(HOST_GLOBAL_MODE_KEY))
            .ok()
            .and_then(|val: JsValue| val.as_string())
            .map(|text_value: String| !text_value.is_empty())
            .unwrap_or(false);
    if external_host_mode {
        return;
    }
    let Some(win): Option<Window> = window() else {
        return;
    };
    let Some(doc): Option<Document> = win.document() else {
        return;
    };
    let _: u64 = euv_showcase_web_start();
    let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS) else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    canvas.set_tab_index(0);
    web_attach_dev_automation_bridge(&win);
    web_attach_ime_proxy(&doc);
    SystemCapabilities::register_native_action_bridge(web_native_action_bridge);
    Context::register_frame_wakeup(web_mark_needs_frame);
    let refreshed_boot: bool = web_refresh_cached_viewport(&win, &canvas);
    let safe_boot: bool = web_sync_safe_area();
    let applied_boot: bool = web_apply_cached_viewport(&canvas);
    let boot_changed: bool = refreshed_boot || safe_boot;
    if boot_changed || applied_boot {
        WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    }
    let on_move: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |point_coords: web_sys::PointerEvent| {
            let ptype: String = point_coords.pointer_type();
            if ptype == WEB_PTR_TYPE_TOUCH {
                WEB_LAST_TOUCH_TS_MS
                    .with(|char_item: &Cell<f64>| char_item.set(point_coords.time_stamp()));
            } else if point_coords.buttons() == 0
                && (point_coords.time_stamp() - WEB_LAST_TOUCH_TS_MS.with(Cell::get)).abs() < 600.0
            {
                return;
            }
            let ptr: PointerEvent = web_pointer_from_dom(&point_coords, None);
            web_queue_pointer_move_event(ptr);
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_MOVE,
        on_move.as_ref().unchecked_ref(),
    ));
    on_move.forget();
    let on_pointer_lock: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let locked: bool = WebPlatform::is_pointer_locked();
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            if let Ok(mut borrow) = slot.try_borrow_mut()
                && let Some((app, _)) = borrow.as_mut()
            {
                let wid: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::PointerLockChanged(wid, locked));
            }
        });
        web_mark_needs_frame();
    })
        as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_POINTER_LOCK_CHANGE,
        on_pointer_lock.as_ref().unchecked_ref(),
    ));
    on_pointer_lock.forget();
    let on_ctx_menu: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ev: JsValue| {
        web_prevent_default(&ev);
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        canvas
            .add_event_listener_with_callback("contextmenu", on_ctx_menu.as_ref().unchecked_ref()),
    );
    on_ctx_menu.forget();
    let canvas_down: HtmlCanvasElement = canvas.clone();
    let on_down: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |cursor_point: web_sys::PointerEvent| {
            web_unlock_game_audio_from_dom_gesture();
            if cursor_point.pointer_type() == WEB_PTR_TYPE_TOUCH {
                WEB_LAST_TOUCH_TS_MS
                    .with(|color_item: &Cell<f64>| color_item.set(cursor_point.time_stamp()));
            }
            drop(canvas_down.set_pointer_capture(cursor_point.pointer_id()));
            let ptr: PointerEvent = web_pointer_from_dom(&cursor_point, Some(true));
            web_queue_pointer_down_event(ptr);
            let canvas_focused: bool = window()
                .and_then(|win: Window| win.document())
                .and_then(|doc: Document| doc.active_element())
                .is_some_and(|active_el: Element| {
                    active_el.is_equal_node(Some(canvas_down.as_ref()))
                });
            if !canvas_focused && !WEB_IME_ACTIVE.with(Cell::get) {
                drop(canvas_down.focus());
            }
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_DOWN,
        on_down.as_ref().unchecked_ref(),
    ));
    on_down.forget();
    let canvas_up: HtmlCanvasElement = canvas.clone();
    let on_up: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |sample_point: web_sys::PointerEvent| {
            web_unlock_game_audio_from_dom_gesture();
            sample_point.stop_propagation();
            if sample_point.pointer_type() == WEB_PTR_TYPE_TOUCH {
                WEB_LAST_TOUCH_TS_MS
                    .with(|cell_item: &Cell<f64>| cell_item.set(sample_point.time_stamp()));
            }
            let ptr: PointerEvent = web_pointer_from_dom(&sample_point, Some(false));
            web_queue_pointer_up_event(ptr);
            drop(canvas_up.release_pointer_capture(sample_point.pointer_id()));
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(
        canvas
            .add_event_listener_with_callback(WEB_EVENT_POINTER_UP, on_up.as_ref().unchecked_ref()),
    );
    on_up.forget();
    let on_touch_gesture: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_unlock_game_audio_from_dom_gesture();
    })
        as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_START,
        on_touch_gesture.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_END,
        on_touch_gesture.as_ref().unchecked_ref(),
    ));
    on_touch_gesture.forget();
    let on_cancel: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ui_event: web_sys::PointerEvent| {
            ui_event.stop_propagation();
            web_queue_pointer_cancel(web_pointer_id_from_dom(&ui_event));
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_LOST_POINTER_CAPTURE,
        on_cancel.as_ref().unchecked_ref(),
    ));
    on_cancel.forget();
    let on_win_up: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |dispatched_event: web_sys::PointerEvent| {
            if dispatched_event.pointer_type() == WEB_PTR_TYPE_TOUCH {
                WEB_LAST_TOUCH_TS_MS.with(|component_val: &Cell<f64>| {
                    component_val.set(dispatched_event.time_stamp())
                });
            }
            let ptr: PointerEvent = web_pointer_from_dom(&dispatched_event, Some(false));
            web_queue_pointer_up_event(ptr);
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_UP,
        on_win_up.as_ref().unchecked_ref(),
    ));
    on_win_up.forget();
    let on_win_cancel: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |event_item: web_sys::PointerEvent| {
            web_queue_pointer_cancel(web_pointer_id_from_dom(&event_item));
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_win_cancel.as_ref().unchecked_ref(),
    ));
    on_win_cancel.forget();
    let on_touch_cancel: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_queue_pointer_cancel(0);
    })
        as Box<dyn FnMut(JsValue)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_CANCEL,
        on_touch_cancel.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_CANCEL,
        on_touch_cancel.as_ref().unchecked_ref(),
    ));
    on_touch_cancel.forget();
    let on_blur: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_queue_pointer_cancel(0);
        web_dispatch_system_event(SystemEvent::FocusChanged(false));
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_BLUR, on_blur.as_ref().unchecked_ref()));
    on_blur.forget();
    web_attach_system_event_listeners(&win, &doc, &canvas);
    let on_wheel: Closure<dyn FnMut(WheelEvent)> =
        Closure::wrap(Box::new(move |ui_event_primary: WheelEvent| {
            ui_event_primary.prevent_default();
            let (left, top, _, _, _): (f64, f64, f64, f64, f32) =
                WEB_CACHED_VIEWPORT.with(Cell::get);
            let pos_x: f32 = (ui_event_primary.client_x() as f64 - left) as f32;
            let pos_y: f32 = (ui_event_primary.client_y() as f64 - top) as f32;
            let delta_mode: u32 = ui_event_primary.delta_mode();
            let normalize_axis: fn(f32, u32) -> f32 = |raw: f32, mode: u32| -> f32 {
                if !raw.is_finite() || raw == 0.0 {
                    return 0.0;
                }
                match mode {
                    1 => (raw * 18.0).clamp(-64.0, 64.0),
                    2 => (raw * 180.0).clamp(-220.0, 220.0),
                    _ => {
                        let abs_val: f32 = raw.abs();
                        if abs_val < 24.0 {
                            raw
                        } else {
                            let scaled: f32 = (24.0 + (abs_val - 24.0) * 0.42).min(64.0);
                            scaled.copysign(raw)
                        }
                    }
                }
            };
            let norm_dx: f32 = normalize_axis(ui_event_primary.delta_x() as f32, delta_mode);
            let norm_dy: f32 = normalize_axis(ui_event_primary.delta_y() as f32, delta_mode);
            web_queue_scroll_at(pos_x, pos_y, norm_dx, norm_dy);
        }) as Box<dyn FnMut(WheelEvent)>);
    web_add_non_passive_listener(
        canvas.as_ref(),
        WEB_EVENT_WHEEL,
        on_wheel.as_ref().unchecked_ref(),
    );
    on_wheel.forget();
    let on_key: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ui_event_secondary: KeyboardEvent| {
            web_unlock_game_audio_from_dom_gesture();
            let key: String = ui_event_secondary.key();
            if WEB_IME_COMPOSING.with(Cell::get)
                || web_is_ime_composition_key(
                    ui_event_secondary.is_composing(),
                    &key,
                    ui_event_secondary.key_code(),
                )
            {
                return;
            }
            let code_str: String = ui_event_secondary.code();
            let mods: Modifiers = Modifiers::new(
                ui_event_secondary.shift_key(),
                ui_event_secondary.ctrl_key(),
                ui_event_secondary.alt_key(),
                ui_event_secondary.meta_key(),
            );
            let ime_active: bool = WEB_IME_ACTIVE.with(Cell::get);
            let cmd_or_ctrl: bool = mods.get_ctrl() || mods.get_meta();
            if cmd_or_ctrl && matches!(key.as_str(), "v" | "V") {
                return;
            }
            let is_nav_or_edit_key: bool = matches!(
                key.as_str(),
                WEB_KEY_ARROW_UP
                    | WEB_KEY_ARROW_DOWN
                    | WEB_KEY_ARROW_LEFT
                    | WEB_KEY_ARROW_RIGHT
                    | WEB_KEY_HOME
                    | WEB_KEY_END
                    | WEB_KEY_BACKSPACE
                    | WEB_KEY_DELETE
            );
            let is_undo_redo: bool = matches!(key.as_str(), "z" | "Z" | "y" | "Y");
            let is_cut_key: bool = matches!(key.as_str(), "x" | "X");
            let should_prevent: bool = if cmd_or_ctrl {
                matches!(code_str.as_str(), WEB_CODE_KEY_K | WEB_CODE_KEY_A)
                    || is_undo_redo
                    || (ime_active && (is_nav_or_edit_key || is_cut_key))
            } else if ime_active {
                is_nav_or_edit_key || key.as_str() == WEB_KEY_TAB
            } else {
                is_nav_or_edit_key
                    || key.as_str() == WEB_KEY_PAGE_UP
                    || key.as_str() == WEB_KEY_PAGE_DOWN
                    || key.as_str() == WEB_KEY_SPACE
            };
            if should_prevent {
                ui_event_secondary.prevent_default();
            }
            web_queue_key_down(&key, &code_str, mods, ui_event_secondary.repeat());
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_KEY_DOWN, on_key.as_ref().unchecked_ref()));
    on_key.forget();
    let on_key_up: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ui_event_next: KeyboardEvent| {
            let key: String = ui_event_next.key();
            let code_str: String = ui_event_next.code();
            let mods: Modifiers = Modifiers::new(
                ui_event_next.shift_key(),
                ui_event_next.ctrl_key(),
                ui_event_next.alt_key(),
                ui_event_next.meta_key(),
            );
            web_queue_key_up(&key, &code_str, mods);
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_KEY_UP, on_key_up.as_ref().unchecked_ref()),
    );
    on_key_up.forget();
    let on_paste: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(move |ui_event_alt: JsValue| {
            if let Some(pasted) = web_extract_paste_text(&ui_event_alt)
                && !pasted.is_empty()
            {
                web_prevent_default(&ui_event_alt);
                web_queue_text_input(pasted);
            }
        }) as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(WEB_EVENT_PASTE, on_paste.as_ref().unchecked_ref()));
    on_paste.forget();
    let on_copy: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(move |ui_event_inner: JsValue| {
            if web_is_copy_proxy_event(&ui_event_inner) {
                return;
            }
            if let Some(selected) = web_selected_text_snapshot()
                && web_write_copy_event_text(&ui_event_inner, &selected)
            {
                web_prevent_default(&ui_event_inner);
            }
        }) as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(WEB_EVENT_COPY, on_copy.as_ref().unchecked_ref()));
    on_copy.forget();
    let on_cut: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(move |ui_event_cut: JsValue| {
            if web_is_copy_proxy_event(&ui_event_cut) {
                return;
            }
            if let Some(cut_text) = web_cut_selected_text()
                && web_write_copy_event_text(&ui_event_cut, &cut_text)
            {
                web_prevent_default(&ui_event_cut);
            }
        }) as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(WEB_EVENT_CUT, on_cut.as_ref().unchecked_ref()));
    on_cut.forget();
    let win_resize: Window = win.clone();
    let on_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_OBSERVER_HAS_RECT.with(|flag: &Cell<bool>| flag.set(false));
        web_schedule_viewport_resize(&win_resize);
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_RESIZE, on_resize.as_ref().unchecked_ref()),
    );
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && let Ok(vv_target) = vv.dyn_into::<EventTarget>()
    {
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_RESIZE,
            on_resize.as_ref().unchecked_ref(),
        ));
    }
    on_resize.forget();
    let win_ro: Window = win.clone();
    web_attach_canvas_resize_observer(&win_ro, &canvas);
    web_arm_dpr_media_watcher(&win);
    web_attach_fonts_ready_listener(&win, &doc);
    let win_raf: Window = win.clone();
    let canvas_raf: HtmlCanvasElement = canvas.clone();
    WEB_RAF_CALLBACK.with(|slot: &WebRafCallback| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(Closure::wrap(Box::new(move |timestamp_val: f64| {
                WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.set(None));
                if !web_should_pump_frames() {
                    WEB_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
                    WEB_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(0.0));
                    WEB_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(0));
                    return;
                }
                let prev_ts: f64 =
                    WEB_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.replace(timestamp_val));
                let known_hz: f32 = WEB_RAF_MEASURED_HZ.with(Cell::get).max(1.0);
                let mut dt: f32 = 1.0 / known_hz;
                if prev_ts > 0.0 {
                    let raw_dt_f64: f64 = (timestamp_val - prev_ts) * 0.001;
                    if raw_dt_f64.is_finite() && raw_dt_f64 > 0.0 {
                        if raw_dt_f64 <= WEB_RAF_MAX_MEASURE_DT_SECS {
                            let next_secs: f64 = WEB_RAF_ACCUM_SECS.with(Cell::get) + raw_dt_f64;
                            let next_frames: u32 =
                                WEB_RAF_ACCUM_FRAMES.with(Cell::get).saturating_add(1);
                            if next_secs >= WEB_RAF_SAMPLE_WINDOW_SECS
                                && next_frames >= WEB_RAF_MIN_SAMPLE_FRAMES
                            {
                                let measured_hz: f32 = (f64::from(next_frames) / next_secs) as f32;
                                WEB_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(0.0));
                                WEB_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(0));
                                WEB_RAF_CALIBRATED.with(|flag: &Cell<bool>| flag.set(true));
                                WEB_RAF_MEASURED_HZ
                                    .with(|hz_cell: &Cell<f32>| hz_cell.set(measured_hz));
                                web_report_host_refresh_rate(measured_hz);
                            } else {
                                WEB_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(next_secs));
                                WEB_RAF_ACCUM_FRAMES
                                    .with(|f_cell: &Cell<u32>| f_cell.set(next_frames));
                            }
                        }
                        dt = (raw_dt_f64 as f32).clamp(WEB_RAF_MIN_DT_SECS, WEB_RAF_MAX_STEP_SECS);
                    }
                }
                let live_dpr_raw: f64 = win_raf.device_pixel_ratio();
                let live_dpr: f32 = if live_dpr_raw.is_finite() && live_dpr_raw > 0.0 {
                    ViewportMetrics::clamp_scale(live_dpr_raw as f32)
                        .clamp(WEB_DPR_MIN, WEB_DPR_MAX)
                } else {
                    1.0
                };
                let cached_dpr: f32 = WEB_CACHED_VIEWPORT.with(Cell::get).4;
                let resize_pending: bool = WEB_PENDING_RESIZE
                    .with(|flag: &Cell<bool>| flag.replace(false))
                    || (live_dpr - cached_dpr).abs() > 0.001;
                let mut resized_or_scaled: bool = false;
                if resize_pending {
                    let refreshed: bool = if WEB_OBSERVER_HAS_RECT.with(Cell::get) {
                        let (left, top, css_w, css_h, prev_dpr): (f64, f64, f64, f64, f32) =
                            WEB_CACHED_VIEWPORT.with(Cell::get);
                        if (live_dpr - prev_dpr).abs() > 0.001 {
                            WEB_OBSERVED_PHYS_SIZE.with(|cell: &Cell<(u32, u32)>| cell.set((0, 0)));
                            WEB_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
                                cell.set((left, top, css_w, css_h, live_dpr));
                            });
                            true
                        } else {
                            false
                        }
                    } else {
                        web_refresh_cached_viewport(&win_raf, &canvas_raf)
                    };
                    let safe_changed: bool = web_sync_safe_area();
                    let applied: bool = web_apply_cached_viewport(&canvas_raf);
                    WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
                    resized_or_scaled = (refreshed || safe_changed) || applied;
                } else if WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.replace(false)) {
                    resized_or_scaled = web_apply_cached_viewport(&canvas_raf);
                }
                let input_changed: bool = web_drain_pending_inputs_for_raf();
                let on_game: bool = web_has_active_game_viewport();
                let render_work: bool = web_has_render_work();
                let dirty: bool = WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.replace(false))
                    || Context::is_frame_needed();
                let needs_continuous: bool = resized_or_scaled || on_game;
                let needs_redraw: bool = (render_work || dirty) || input_changed;
                if needs_continuous || needs_redraw {
                    web_record_raf_submission_proxy_tick(&canvas_raf);
                    let _: u64 = web_flush_frame(dt);
                    let is_active_present: bool = WEB_SHOWCASE_RUNTIME.with(
                        |slot: &RefCell<Option<(App, ShowcaseState)>>| {
                            slot.try_borrow()
                                .ok()
                                .and_then(|guard: Ref<'_, Option<(App, ShowcaseState)>>| {
                                    guard
                                        .as_ref()
                                        .map(|(app, _): &(App, ShowcaseState)| !app.is_idle())
                                })
                                .unwrap_or(false)
                        },
                    );
                    if is_active_present {
                        let stamp_ms: f64 = if timestamp_val.is_finite() && timestamp_val > 0.0 {
                            timestamp_val
                        } else {
                            web_now_ms(Some(&win_raf))
                        };
                        WEB_LAST_ACTIVE_PRESENT_MS.with(|cell: &Cell<f64>| cell.set(stamp_ms));
                    }
                }
                let still_active: bool = on_game
                    || web_has_render_work()
                    || WEB_NEEDS_FRAME.with(Cell::get)
                    || WEB_PENDING_RESIZE.with(Cell::get)
                    || WEB_PENDING_POINTER_MOVE
                        .with(|cell: &Cell<Option<PointerEvent>>| cell.get().is_some())
                    || WEB_PENDING_SCROLL
                        .with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.get().is_some())
                    || Context::is_frame_needed();
                let err_capped: bool =
                    WEB_CONSECUTIVE_FRAME_ERRORS.with(Cell::get) >= WEB_FRAME_ERROR_BACKOFF_CAP;
                if still_active && !err_capped && web_should_pump_frames() {
                    web_start_raf_pump(&win_raf);
                } else {
                    WEB_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
                    WEB_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(0.0));
                    WEB_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(0));
                    let settle_now_ms: f64 = if timestamp_val.is_finite() && timestamp_val > 0.0 {
                        timestamp_val
                    } else {
                        web_now_ms(Some(&win_raf))
                    };
                    if let Some(delay_ms) = web_idle_settle_delay_ms(settle_now_ms) {
                        if delay_ms == 0 {
                            if web_transition_to_idle_if_settled() && web_should_pump_frames() {
                                WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
                                web_start_raf_pump(&win_raf);
                            }
                        } else {
                            web_schedule_idle_settle_timer(&win_raf, delay_ms);
                        }
                    }
                }
            }) as Box<dyn FnMut(f64)>));
        }
    });
    if doc.hidden() {
        web_dispatch_system_event(SystemEvent::Background);
    } else {
        WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
        web_start_raf_pump(&win);
    }
}

/// Records a browser `requestAnimationFrame` callback strictly as `ShowcaseWebTimingSource::SubmissionProxy` without claiming hardware compositor proof.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Active showcase canvas element providing current physical pixel dimensions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_record_raf_submission_proxy_tick(canvas: &HtmlCanvasElement) {
    let pixel_bytes: u64 = u64::from(canvas.width())
        .saturating_mul(u64::from(canvas.height()))
        .saturating_mul(4);
    WEB_DUAL_CANVAS_COORDINATOR.with(|cell: &RefCell<ShowcaseWebDualCanvasCoordinator>| {
        if let Ok(mut coord) = cell.try_borrow_mut() {
            coord.record_raf_proxy_tick(pixel_bytes);
        }
    });
}

/// Starts switching the Web showcase presentation path (`GpuDirect` / `GpuUpload` / `Canvas2d`) using an independent hidden `<canvas>` whenever switching context families.
///
/// # Arguments
///
/// - `ShowcaseWebPresentationPath` - Target Web presentation mode.
/// - `u32` - Physical canvas width in pixels.
/// - `u32` - Physical canvas height in pixels.
///
/// # Returns
///
/// - `bool` - `true` when an independent hidden standby `<canvas>` was allocated for pre-warming.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_begin_independent_canvas_switch(
    target: ShowcaseWebPresentationPath,
    width: u32,
    height: u32,
) -> bool {
    WEB_DUAL_CANVAS_COORDINATOR.with(|cell: &RefCell<ShowcaseWebDualCanvasCoordinator>| {
        cell.try_borrow_mut()
            .map(|mut coord: RefMut<'_, ShowcaseWebDualCanvasCoordinator>| {
                coord.begin_switch(target, width, height)
            })
            .unwrap_or(false)
    })
}

/// Commits a pre-warmed independent standby `<canvas>` at a frame boundary once dimensions and scene revision match, retiring the previous canvas only after commit.
///
/// # Arguments
///
/// - `u32` - Expected physical width in pixels.
/// - `u32` - Expected physical height in pixels.
/// - `u64` - Expected scene revision.
///
/// # Returns
///
/// - `bool` - `true` when the atomic visibility/z-index swap committed cleanly.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_commit_independent_canvas_switch(
    expected_width: u32,
    expected_height: u32,
    expected_scene_version: u64,
) -> bool {
    WEB_DUAL_CANVAS_COORDINATOR.with(|cell: &RefCell<ShowcaseWebDualCanvasCoordinator>| {
        cell.try_borrow_mut()
            .map(|mut coord: RefMut<'_, ShowcaseWebDualCanvasCoordinator>| {
                coord.commit_at_frame_boundary(
                    expected_width,
                    expected_height,
                    expected_scene_version,
                )
            })
            .unwrap_or(false)
    })
}

/// Returns a snapshot of the live Web showcase dual-canvas handoff coordinator and honest `SubmissionProxy` telemetry.
///
/// # Returns
///
/// - `ShowcaseWebDualCanvasCoordinator` - Current coordinator snapshot.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_dual_canvas_snapshot() -> ShowcaseWebDualCanvasCoordinator {
    WEB_DUAL_CANVAS_COORDINATOR.with(|cell: &RefCell<ShowcaseWebDualCanvasCoordinator>| {
        if let Ok(guard) = cell.try_borrow() {
            guard.clone()
        } else {
            ShowcaseWebDualCanvasCoordinator::default()
        }
    })
}

/// Returns `true` when the active WebAssembly `App` should pump `requestAnimationFrame` frames.
///
/// # Returns
///
/// - `bool` - `false` while background-frozen or shutting down.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_should_pump_frames() -> bool {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        match slot.try_borrow() {
            Ok(guard) => {
                let pump: bool = guard
                    .as_ref()
                    .map(|(app, _): &(App, ShowcaseState)| app.should_pump_frames())
                    .unwrap_or(false);
                WEB_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(pump));
                pump
            }
            Err(_) => WEB_SHOULD_PUMP.with(Cell::get),
        }
    })
}

/// Schedules the retained browser `requestAnimationFrame` callback if no frame is already pending.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_start_raf_pump(win: &Window) {
    if !web_should_pump_frames() {
        return;
    }
    web_cancel_idle_settle_timer(Some(win));
    let already_scheduled: bool =
        WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_some());
    if already_scheduled {
        return;
    }
    WEB_RAF_CALLBACK.with(|slot: &WebRafCallback| {
        if let Ok(cb_ref) = slot.try_borrow()
            && let Some(callback_fn) = cb_ref.as_ref()
        {
            let func: &Function = callback_fn.as_ref().unchecked_ref();
            if let Ok(req_id) = win.request_animation_frame(func) {
                WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.set(Some(req_id)));
            }
        }
    });
}

/// Cancels any pending one-shot idle settle `setTimeout` handle on WebAssembly.
///
/// # Arguments
///
/// - `Option<&Window>` - Active browser `Window`, or `None` to query the global window.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_cancel_idle_settle_timer(win_opt: Option<&Window>) {
    let pending_timer: Option<i32> =
        WEB_IDLE_SETTLE_TIMER_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.take());
    if let Some(timer_id) = pending_timer {
        if let Some(win) = win_opt {
            win.clear_timeout_with_handle(timer_id);
        } else if let Some(win) = window() {
            win.clear_timeout_with_handle(timer_id);
        }
    }
}

/// Reads the monotonic browser clock in milliseconds from `window.performance.now()`.
///
/// # Arguments
///
/// - `Option<&Window>` - Active browser `Window`, or `None` to query the global window.
///
/// # Returns
///
/// - `f64` - High-resolution monotonic timestamp in milliseconds, or `0.0` when unavailable.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_now_ms(win_opt: Option<&Window>) -> f64 {
    if let Some(win) = win_opt {
        win.performance()
            .map(|perf: Performance| perf.now())
            .unwrap_or(0.0)
    } else {
        window()
            .and_then(|win: Window| win.performance())
            .map(|perf: Performance| perf.now())
            .unwrap_or(0.0)
    }
}

/// Queries the active WebAssembly `App` for the remaining settle delay in milliseconds before painting `Idle`, accounting for wall-clock elapsed time since the last active frame.
///
/// # Arguments
///
/// - `f64` - Current monotonic browser timestamp in milliseconds.
///
/// # Returns
///
/// - `Option<u64>` - Remaining delay in milliseconds (`0` when already elapsed), or `None` when active or already idle.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_idle_settle_delay_ms(now_ms: f64) -> Option<u64> {
    let core_delay: u64 =
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            if let Ok(borrow) = slot.try_borrow()
                && let Some((app, _)) = borrow.as_ref()
            {
                app.idle_settle_delay_ms()
            } else {
                None
            }
        })?;
    let last_ms: f64 = WEB_LAST_ACTIVE_PRESENT_MS.with(Cell::get);
    if now_ms.is_finite() && now_ms > 0.0 && last_ms > 0.0 && now_ms >= last_ms {
        let elapsed_ms: f64 = now_ms - last_ms;
        let remaining_ms: u64 = (WEB_IDLE_SETTLE_MS - elapsed_ms).max(0.0).ceil() as u64;
        Some(remaining_ms.min(core_delay))
    } else {
        Some(core_delay)
    }
}

/// Transitions the active WebAssembly `App` into `Idle` telemetry when settled and returns whether one final `Idle` badge frame must be painted.
///
/// # Returns
///
/// - `bool` - `true` when the scene requires one final `Idle` badge paint frame.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_transition_to_idle_if_settled() -> bool {
    WEB_SHOWCASE_RUNTIME.with(|rt_slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = rt_slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
        {
            app.transition_to_idle_if_settled()
        } else {
            false
        }
    })
}

/// Schedules a single one-shot `setTimeout` callback transitioning the WebAssembly FPS badge to `Idle` without any rAF polling.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `u64` - Delay in milliseconds before settling into `Idle`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_schedule_idle_settle_timer(win: &Window, delay_ms: u64) {
    if !web_should_pump_frames() {
        return;
    }
    web_cancel_idle_settle_timer(Some(win));
    let win_cb: Window = win.clone();
    WEB_IDLE_SETTLE_CALLBACK.with(|slot: &RefCell<Option<Closure<dyn FnMut()>>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            if guard.is_none() {
                *guard = Some(Closure::wrap(Box::new(move || {
                    WEB_IDLE_SETTLE_TIMER_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.set(None));
                    if web_transition_to_idle_if_settled() {
                        if web_should_pump_frames() {
                            WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
                            web_start_raf_pump(&win_cb);
                        }
                    } else if web_should_pump_frames() {
                        let has_raf: bool =
                            WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_some());
                        if !has_raf {
                            if web_has_render_work() || Context::is_frame_needed() {
                                WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
                                web_start_raf_pump(&win_cb);
                            } else if let Some(next_ms) =
                                web_idle_settle_delay_ms(web_now_ms(Some(&win_cb)))
                            {
                                web_schedule_idle_settle_timer(&win_cb, next_ms.max(1));
                            }
                        }
                    }
                }) as Box<dyn FnMut()>));
            }
            if let Some(callback_fn) = guard.as_ref() {
                let func: &Function = callback_fn.as_ref().unchecked_ref();
                let ms_i32: i32 = delay_ms.clamp(1, i32::MAX as u64) as i32;
                if let Ok(timer_id) =
                    win.set_timeout_with_callback_and_timeout_and_arguments_0(func, ms_i32)
                {
                    WEB_IDLE_SETTLE_TIMER_ID
                        .with(|id_cell: &Cell<Option<i32>>| id_cell.set(Some(timer_id)));
                }
            }
        }
    });
}

/// Cancels any pending browser `requestAnimationFrame` callback and resets rAF timing accumulators for zero-CPU background sleep.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_stop_raf_pump() {
    web_cancel_idle_settle_timer(None);
    let pending_id: Option<i32> = WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.take());
    if let Some(req_id) = pending_id
        && let Some(win) = window()
    {
        drop(win.cancel_animation_frame(req_id));
    }
    WEB_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
    WEB_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(0.0));
    WEB_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(0));
}

/// Buffers a DOM event into the non-reentrant FIFO queue and wakes rAF so callbacks firing while `WEB_SHOWCASE_RUNTIME` is borrowed are never dropped.
///
/// # Arguments
///
/// - `WebDeferredEvent` - Event to defer until the next non-reentrant drain.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_push_deferred_event(event: WebDeferredEvent) {
    WEB_DEFERRED_EVENTS.with(|queue: &RefCell<WebDeferredEventQueue>| {
        if let Ok(mut q) = queue.try_borrow_mut() {
            q.push(event);
        }
    });
    WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    if web_should_pump_frames()
        && let Some(win) = window()
    {
        web_start_raf_pump(&win);
    }
}

/// Attaches a browser `ResizeObserver` onto `canvas` using pure `Reflect` APIs (zero `new Function` / `eval` so strict CSP passes cleanly).
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&HtmlCanvasElement` - Mounted showcase `<canvas>`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_attach_canvas_resize_observer(win: &Window, canvas: &HtmlCanvasElement) {
    let Ok(ctor_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_CTOR_RESIZE_OBSERVER))
    else {
        return;
    };
    let Ok(ctor_fn) = ctor_val.dyn_into::<Function>() else {
        return;
    };
    let win_ro: Window = win.clone();
    let on_entries: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |entries: JsValue| {
        if !Array::is_array(&entries) {
            return;
        }
        let arr: Array = Array::from(&entries);
        let len: u32 = arr.length();
        if len == 0 {
            return;
        }
        let entry: JsValue = arr.get(len - 1);
        let mut phys_w: f64 = 0.0;
        let mut phys_h: f64 = 0.0;
        if let Ok(dp_box) = Reflect::get(
            &entry,
            &JsValue::from_str(WEB_PROP_DEVICE_PIXEL_CONTENT_BOX),
        ) && Array::is_array(&dp_box)
        {
            let dp_arr: Array = Array::from(&dp_box);
            if dp_arr.length() > 0 {
                let first: JsValue = dp_arr.get(0);
                phys_w = Reflect::get(&first, &JsValue::from_str(WEB_PROP_INLINE_SIZE))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .unwrap_or(0.0);
                phys_h = Reflect::get(&first, &JsValue::from_str(WEB_PROP_BLOCK_SIZE))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .unwrap_or(0.0);
            }
        }
        let mut css_w: f64 = 0.0;
        let mut css_h: f64 = 0.0;
        if let Ok(rect) = Reflect::get(&entry, &JsValue::from_str(WEB_PROP_CONTENT_RECT))
            && !rect.is_null()
            && !rect.is_undefined()
        {
            css_w = Reflect::get(&rect, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .unwrap_or(0.0);
            css_h = Reflect::get(&rect, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .unwrap_or(0.0);
        }
        let mut metrics_changed: bool = false;
        if phys_w.is_finite() && phys_h.is_finite() && phys_w >= 64.0 && phys_h >= 64.0 {
            let obs_w: u32 = phys_w.round().max(1.0) as u32;
            let obs_h: u32 = phys_h.round().max(1.0) as u32;
            let prev_phys: (u32, u32) = WEB_OBSERVED_PHYS_SIZE.with(Cell::get);
            if prev_phys != (obs_w, obs_h) {
                WEB_OBSERVED_PHYS_SIZE.with(|cell: &Cell<(u32, u32)>| cell.set((obs_w, obs_h)));
                metrics_changed = true;
            }
        }
        if css_w.is_finite() && css_h.is_finite() && css_w >= 64.0 && css_h >= 64.0 {
            let dpr_raw: f64 = win_ro.device_pixel_ratio();
            let dpr: f32 = if dpr_raw.is_finite() && dpr_raw > 0.0 {
                ViewportMetrics::clamp_scale(dpr_raw as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
            } else {
                1.0
            };
            let (left, top, prev_css_w, prev_css_h, prev_dpr): (f64, f64, f64, f64, f32) =
                WEB_CACHED_VIEWPORT.with(Cell::get);
            let css_changed: bool = (prev_css_w - css_w).abs() > 0.25
                || (prev_css_h - css_h).abs() > 0.25
                || (prev_dpr - dpr).abs() > 0.005;
            if css_changed {
                WEB_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
                    cell.set((left, top, css_w, css_h, dpr));
                });
                metrics_changed = true;
            }
            WEB_OBSERVER_HAS_RECT.with(|flag: &Cell<bool>| flag.set(true));
        }
        if metrics_changed {
            web_schedule_viewport_resize(&win_ro);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let ctor_args: Array = Array::of1(on_entries.as_ref().unchecked_ref());
    let Ok(ro_val) = Reflect::construct(&ctor_fn, &ctor_args) else {
        return;
    };
    let Ok(obs_val) = Reflect::get(&ro_val, &JsValue::from_str(WEB_METHOD_OBSERVE)) else {
        return;
    };
    let Ok(obs_fn) = obs_val.dyn_into::<Function>() else {
        return;
    };
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_PROP_BOX),
        &JsValue::from_str(WEB_BOX_DEVICE_PIXEL_CONTENT),
    );
    let attached: bool = obs_fn
        .call2(&ro_val, canvas.as_ref(), opts.as_ref())
        .is_ok()
        || obs_fn.call1(&ro_val, canvas.as_ref()).is_ok();
    if attached {
        on_entries.forget();
        WEB_RESIZE_OBSERVER.with(|slot: &RefCell<Option<JsValue>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                *guard = Some(ro_val);
            }
        });
    }
}

/// Arms an event-driven `matchMedia("(resolution: <dpr>dppx)")` listener in pure Rust without `new Function` / `eval`, re-arming cleanly on every DPR change.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_arm_dpr_media_watcher(win: &Window) {
    let raw_dpr: f64 = win.device_pixel_ratio();
    let safe_dpr: f64 = if raw_dpr.is_finite() && raw_dpr > 0.0 {
        raw_dpr
    } else {
        1.0
    };
    let query: String = format!("(resolution: {safe_dpr}dppx)");
    let Ok(Some(mql)) = win.match_media(&query) else {
        return;
    };
    let win_next: Window = win.clone();
    let on_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_OBSERVED_PHYS_SIZE.with(|cell: &Cell<(u32, u32)>| cell.set((0, 0)));
        web_schedule_viewport_resize(&win_next);
        web_arm_dpr_media_watcher(&win_next);
    }) as Box<dyn FnMut(JsValue)>);
    if mql
        .add_event_listener_with_callback(WEB_EVENT_CHANGE, on_change.as_ref().unchecked_ref())
        .is_ok()
    {
        WEB_DPR_WATCHER.with(|slot: &WebDprWatcher| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                if let Some((prev_mql, prev_cb)) = guard.take() {
                    drop(prev_mql.remove_event_listener_with_callback(
                        WEB_EVENT_CHANGE,
                        prev_cb.as_ref().unchecked_ref(),
                    ));
                }
                *guard = Some((mql, on_change));
            }
        });
    }
}

/// Attaches a one-shot `document.fonts.ready` Promise callback in pure Rust with rejection handling (zero `new Function` / `eval`, zero unhandled promise rejections).
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&Document` - Active browser `Document`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_attach_fonts_ready_listener(win: &Window, doc: &Document) {
    let Ok(fonts) = Reflect::get(doc.as_ref(), &JsValue::from_str(WEB_PROP_FONTS)) else {
        return;
    };
    if fonts.is_null() || fonts.is_undefined() {
        return;
    }
    let Ok(ready_val) = Reflect::get(&fonts, &JsValue::from_str(WEB_PROP_READY)) else {
        return;
    };
    let Ok(promise) = ready_val.dyn_into::<Promise>() else {
        return;
    };
    let win_fonts: Window = win.clone();
    let on_ready: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let mut applied: bool = false;
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            if let Ok(mut borrow) = slot.try_borrow_mut()
                && let Some((app, _)) = borrow.as_mut()
            {
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let root_id: NodeId = tree.get_root();
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(root_id, dirty_l | DIRTY_PAINT);
                    },
                    (),
                );
                applied = true;
            }
        });
        if !applied {
            web_push_deferred_event(WebDeferredEvent::FontsReady);
            return;
        }
        WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
        if web_should_pump_frames() {
            web_start_raf_pump(&win_fonts);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let chained: Promise = promise.then(&on_ready);
    on_ready.forget();
    WEB_NOOP_PROMISE_CATCH.with(|noop: &Closure<dyn FnMut(JsValue)>| {
        let _: Promise = chained.catch(noop);
    });
}

/// Dispatches a browser-originated `SystemEvent` into the active WebAssembly `App` and pauses or restarts the rAF pump accordingly, deferring safely if `WEB_SHOWCASE_RUNTIME` is already borrowed.
///
/// # Arguments
///
/// - `SystemEvent` - Cross-platform system or lifecycle event to normalize and dispatch.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_dispatch_system_event(event: SystemEvent) {
    let was_paused: bool = !WEB_SHOULD_PUMP.with(Cell::get);
    let mut should_pump: bool = false;
    let mut has_work: bool = false;
    let mut handled: bool = false;
    let mut deferred_event: Option<SystemEvent> = Some(event);
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
            && let Some(ev) = deferred_event.take()
        {
            app.dispatch_system_event(ev);
            should_pump = app.should_pump_frames();
            has_work = app.has_pending_work();
            handled = true;
        }
    });
    if !handled {
        if let Some(ev) = deferred_event {
            web_push_deferred_event(WebDeferredEvent::System(ev));
        }
        return;
    }
    WEB_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(should_pump));
    if !should_pump {
        web_stop_raf_pump();
    } else if was_paused
        || has_work
        || Context::is_frame_needed()
        || WEB_NEEDS_FRAME.with(Cell::get)
        || WEB_VIEWPORT_DIRTY.with(Cell::get)
    {
        WEB_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
        web_mark_needs_frame();
        if let Some(win) = window() {
            web_start_raf_pump(&win);
        }
    }
}

/// Invokes `preventDefault()` on an opaque browser DOM event `JsValue` without referencing external crate paths.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM event value.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_prevent_default(ui_event: &JsValue) {
    if let Ok(fn_val) = Reflect::get(ui_event, &JsValue::from_str(WEB_METHOD_PREVENT_DEFAULT))
        && let Ok(prevent_fn) = fn_val.dyn_into::<Function>()
    {
        drop(prevent_fn.call0(ui_event));
    }
}

/// Extracts plain UTF-8 text from a DOM `paste` event's `clipboardData.getData("text/plain")`.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `paste` event.
///
/// # Returns
///
/// - `Option<String>` - Plain text payload when available and non-empty.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_extract_paste_text(ui_event: &JsValue) -> Option<String> {
    let data: JsValue = Reflect::get(ui_event, &JsValue::from_str(WEB_PROP_CLIPBOARD_DATA)).ok()?;
    if data.is_null() || data.is_undefined() {
        return None;
    }
    let get_fn_val: JsValue = Reflect::get(&data, &JsValue::from_str(WEB_PROP_GET_DATA)).ok()?;
    let get_fn: Function = get_fn_val.dyn_into::<Function>().ok()?;
    let result: JsValue = get_fn
        .call1(&data, &JsValue::from_str(WEB_MIME_TEXT_PLAIN))
        .ok()?;
    result
        .as_string()
        .filter(|text_value: &String| !text_value.is_empty())
}

/// Checks whether a DOM `copy` event originated from `euv-core`'s offscreen copy proxy `<textarea>`.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `copy` event.
///
/// # Returns
///
/// - `bool` - `true` when the event target carries `data-euv-copy-proxy="1"`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_is_copy_proxy_event(ui_event: &JsValue) -> bool {
    let Ok(target) = Reflect::get(ui_event, &JsValue::from_str(WEB_PROP_TARGET)) else {
        return false;
    };
    let Ok(el) = target.dyn_into::<Element>() else {
        return false;
    };
    el.get_attribute(WEB_ATTR_COPY_PROXY).as_deref() == Some(WEB_COPY_PROXY_FLAG)
}

/// Reads the currently selected text from the active WebAssembly showcase scene, if any.
///
/// # Returns
///
/// - `Option<String>` - Non-empty selected text string, or `None` when nothing is selected.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_selected_text_snapshot() -> Option<String> {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let Ok(guard) = slot.try_borrow() else {
            return None;
        };
        let (app, _): &(App, ShowcaseState) = guard.as_ref()?;
        let selected: Option<String> = app
            .get_scene()
            .get_selected_text()
            .filter(|text_value: &String| !text_value.is_empty());
        if let Some(ref text) = selected {
            SystemCapabilities::cache_clipboard_text(text.as_str());
        }
        selected
    })
}

/// Cuts and returns the selected text from the focused editable input in the active WebAssembly showcase scene without invoking DOM `execCommand`.
///
/// # Returns
///
/// - `Option<String>` - Non-empty cut UTF-8 text, or `None` when nothing was cut.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_cut_selected_text() -> Option<String> {
    let cut_text: Option<String> =
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            let Ok(mut guard) = slot.try_borrow_mut() else {
                return None;
            };
            let (app, _): &mut (App, ShowcaseState) = guard.as_mut()?;
            app.take_cut_selection()
                .filter(|text_value: &String| !text_value.is_empty())
        });
    if cut_text.is_some() {
        WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
        if let Some(win) = window() {
            web_start_raf_pump(&win);
        }
    }
    cut_text
}

/// Writes `text` into a DOM `copy` event's `clipboardData.setData("text/plain", text)`.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `copy` event.
/// - `&str` - Plain UTF-8 text to place on the OS clipboard.
///
/// # Returns
///
/// - `bool` - `true` when `clipboardData.setData` succeeded.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_write_copy_event_text(ui_event: &JsValue, text: &str) -> bool {
    let Ok(data) = Reflect::get(ui_event, &JsValue::from_str(WEB_PROP_CLIPBOARD_DATA)) else {
        return false;
    };
    if data.is_null() || data.is_undefined() {
        return false;
    }
    let Ok(set_fn_val) = Reflect::get(&data, &JsValue::from_str(WEB_PROP_SET_DATA)) else {
        return false;
    };
    let Ok(set_fn) = set_fn_val.dyn_into::<Function>() else {
        return false;
    };
    set_fn
        .call2(
            &data,
            &JsValue::from_str(WEB_MIME_TEXT_PLAIN),
            &JsValue::from_str(text),
        )
        .is_ok()
}

/// Synchronizes showcase route state from browser `popstate` or `hashchange` without mutating the browser forward stack.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_sync_route_from_browser_history(win: &Window) {
    let raw_hash: String = win.location().hash().unwrap_or_default();
    let prev_guard: bool = WEB_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.replace(true));
    let mut updated: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: String = apply_showcase_history_route(app, state, &raw_hash);
            updated = true;
        }
    });
    WEB_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.set(prev_guard));
    if updated {
        let _: bool = web_sync_safe_area();
        web_mark_needs_frame();
        web_start_raf_pump(win);
    } else {
        web_push_deferred_event(WebDeferredEvent::HistoryRouteSync(raw_hash));
    }
    if let Ok(href) = win.location().href() {
        web_dispatch_system_event(SystemEvent::DeepLink(href));
    }
}

/// Returns `true` when the browser document currently has an active fullscreen element (standard or WebKit-prefixed).
///
/// # Arguments
///
/// - `&Document` - Active browser `Document`.
///
/// # Returns
///
/// - `bool` - `true` when browser fullscreen mode is currently active.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_doc_is_fullscreen(doc: &Document) -> bool {
    if doc.fullscreen_element().is_some() {
        return true;
    }
    Reflect::get(
        doc.as_ref(),
        &JsValue::from_str(WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT),
    )
    .ok()
    .map(|item_val: JsValue| !item_val.is_null() && !item_val.is_undefined())
    .unwrap_or(false)
}

/// Attaches a DOM event listener with `{ passive: false }` so `preventDefault()` succeeds reliably on wheel/touch listeners across modern browsers.
///
/// # Arguments
///
/// - `&EventTarget` - Target DOM event receiver.
/// - `&str` - Event name (for example `"wheel"`).
/// - `&Function` - JavaScript callback function reference.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_add_non_passive_listener(target: &EventTarget, event: &str, callback: &Function) {
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_OPT_PASSIVE),
        &JsValue::FALSE,
    );
    if let Ok(add_val) = Reflect::get(
        target.as_ref(),
        &JsValue::from_str(WEB_METHOD_ADD_EVENT_LISTENER),
    ) && let Ok(add_fn) = add_val.dyn_into::<Function>()
        && add_fn
            .call3(
                target.as_ref(),
                &JsValue::from_str(event),
                callback.as_ref(),
                opts.as_ref(),
            )
            .is_ok()
    {
        return;
    }
    drop(target.add_event_listener_with_callback(event, callback));
}

/// Wakes the WebAssembly runtime back to `Foreground` when user input arrives on a visible tab whose rAF pump was parked.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_ensure_visible_foreground() {
    if WEB_SHOULD_PUMP.with(Cell::get) {
        return;
    }
    let is_hidden: bool = window()
        .and_then(|width_val: Window| width_val.document())
        .map(|delta_val: Document| delta_val.hidden())
        .unwrap_or(false);
    if !is_hidden {
        web_dispatch_system_event(SystemEvent::Foreground);
    }
}

/// Marks viewport geometry dirty and schedules one coalesced resize update on the next `requestAnimationFrame` without synchronous DOM reflow thrashing.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_schedule_viewport_resize(win: &Window) {
    web_ensure_visible_foreground();
    WEB_PENDING_RESIZE.with(|flag: &Cell<bool>| flag.set(true));
    WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
    web_start_raf_pump(win);
}

/// Reconciles `euv` immersive fullscreen state after a browser `fullscreenchange` event (including user `Escape` exit).
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&Document` - Active browser `Document`.
/// - `&HtmlCanvasElement` - Mounted showcase canvas element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_sync_fullscreen_from_dom(win: &Window, doc: &Document, canvas: &HtmlCanvasElement) {
    web_ensure_visible_foreground();
    let dom_fs: bool = web_doc_is_fullscreen(doc);
    if !dom_fs {
        let mut reconciled: bool = false;
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            if let Ok(mut borrow) = slot.try_borrow_mut()
                && let Some((app, _)) = borrow.as_mut()
            {
                if app.is_immersive_fullscreen()
                    || EuvFullscreenContext::is_active()
                    || EuvOverlayStack::has_fullscreen()
                {
                    let _: usize = EuvFullscreenContext::sync_external_exit();
                    app.set_immersive_fullscreen(false);
                }
                reconciled = true;
            }
        });
        if !reconciled {
            web_push_deferred_event(WebDeferredEvent::FullscreenExited);
        }
    }
    let _: bool = web_refresh_cached_viewport(win, canvas);
    let _: bool = web_sync_safe_area();
    let _: bool = web_apply_cached_viewport(canvas);
    WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
    let _: u64 = web_flush_frame(0.0);
    web_mark_needs_frame();
    web_start_raf_pump(win);
}

/// Dispatches a `WindowEvent::ThemeChanged` immediately into the active WebAssembly runtime and schedules a repaint.
///
/// # Arguments
///
/// - `ThemeMode` - Newly active browser color-scheme preference.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_dispatch_theme_changed(mode: ThemeMode) {
    let mut needs_redraw: bool = false;
    let mut handled: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
        {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::ThemeChanged(wid, mode));
            needs_redraw = app.has_pending_work() || Context::is_frame_needed();
            handled = true;
        }
    });
    if !handled {
        web_push_deferred_event(WebDeferredEvent::ThemeChanged(mode));
        return;
    }
    if needs_redraw {
        web_mark_needs_frame();
    }
}

/// Refreshes viewport, DPR, safe area, and screen orientation after a browser `orientationchange` event.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&HtmlCanvasElement` - Mounted showcase canvas element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_handle_orientation_change(win: &Window, _canvas: &HtmlCanvasElement) {
    web_schedule_viewport_resize(win);
    let (css_w, css_h): (f64, f64) = web_read_window_css_viewport(win);
    let orient: ScreenOrientation = if css_w > css_h {
        ScreenOrientation::Landscape
    } else {
        ScreenOrientation::Portrait
    };
    web_dispatch_system_event(SystemEvent::OrientationChanged(orient));
    web_mark_needs_frame();
}

/// Attaches browser DOM lifecycle, focus, connectivity, color-scheme, history, fullscreen, orientation, and soft-keyboard listeners onto `win`, `doc`, and `canvas`.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&Document` - Active browser `Document`.
/// - `&HtmlCanvasElement` - Mounted showcase canvas element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_attach_system_event_listeners(win: &Window, doc: &Document, canvas: &HtmlCanvasElement) {
    let doc_vis: Document = doc.clone();
    let win_vis: Window = win.clone();
    let canvas_vis: HtmlCanvasElement = canvas.clone();
    let on_vis: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        if doc_vis.hidden() {
            web_queue_pointer_cancel(0);
            web_dispatch_system_event(SystemEvent::Background);
        } else {
            let _: bool = web_refresh_cached_viewport(&win_vis, &canvas_vis);
            let _: bool = web_sync_safe_area();
            web_dispatch_system_event(SystemEvent::Foreground);
        }
    }) as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_VISIBILITY_CHANGE,
        on_vis.as_ref().unchecked_ref(),
    ));
    on_vis.forget();
    let win_focus: Window = win.clone();
    let canvas_focus: HtmlCanvasElement = canvas.clone();
    let on_focus: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let _: bool = web_refresh_cached_viewport(&win_focus, &canvas_focus);
        let _: bool = web_sync_safe_area();
        web_dispatch_system_event(SystemEvent::Foreground);
        web_dispatch_system_event(SystemEvent::FocusChanged(true));
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_FOCUS, on_focus.as_ref().unchecked_ref()));
    on_focus.forget();
    let win_ps: Window = win.clone();
    let canvas_ps: HtmlCanvasElement = canvas.clone();
    let on_pageshow: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let _: bool = web_refresh_cached_viewport(&win_ps, &canvas_ps);
        let _: bool = web_sync_safe_area();
        web_sync_route_from_browser_history(&win_ps);
        web_dispatch_system_event(SystemEvent::Foreground);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_PAGE_SHOW,
        on_pageshow.as_ref().unchecked_ref(),
    ));
    on_pageshow.forget();
    let on_pagehide: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_queue_pointer_cancel(0);
        web_dispatch_system_event(SystemEvent::Background);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_PAGE_HIDE,
        on_pagehide.as_ref().unchecked_ref(),
    ));
    on_pagehide.forget();
    let on_unload: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_dispatch_system_event(SystemEvent::Terminate);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_BEFORE_UNLOAD,
        on_unload.as_ref().unchecked_ref(),
    ));
    on_unload.forget();
    let on_online: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Online));
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_ONLINE, on_online.as_ref().unchecked_ref()),
    );
    on_online.forget();
    let on_offline: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Offline));
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(
            WEB_EVENT_OFFLINE,
            on_offline.as_ref().unchecked_ref(),
        ),
    );
    on_offline.forget();
    if let Ok(Some(mql)) = win.match_media(WEB_MEDIA_PREFERS_DARK) {
        let mql_cb: MediaQueryList = mql.clone();
        let on_theme: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let next_theme: ThemeMode = if mql_cb.matches() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            web_dispatch_theme_changed(next_theme);
        })
            as Box<dyn FnMut(JsValue)>);
        drop(
            mql.add_event_listener_with_callback(
                WEB_EVENT_CHANGE,
                on_theme.as_ref().unchecked_ref(),
            ),
        );
        on_theme.forget();
    }
    let win_hist: Window = win.clone();
    let on_history: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_sync_route_from_browser_history(&win_hist);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_HASH_CHANGE,
        on_history.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POP_STATE,
        on_history.as_ref().unchecked_ref(),
    ));
    on_history.forget();
    let win_fs: Window = win.clone();
    let doc_fs: Document = doc.clone();
    let canvas_fs: HtmlCanvasElement = canvas.clone();
    let on_fs_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_sync_fullscreen_from_dom(&win_fs, &doc_fs, &canvas_fs);
    })
        as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_FULLSCREEN_CHANGE,
        on_fs_change.as_ref().unchecked_ref(),
    ));
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE,
        on_fs_change.as_ref().unchecked_ref(),
    ));
    on_fs_change.forget();
    let win_orient: Window = win.clone();
    let canvas_orient: HtmlCanvasElement = canvas.clone();
    let on_orient: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_handle_orientation_change(&win_orient, &canvas_orient);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_ORIENTATION_CHANGE,
        on_orient.as_ref().unchecked_ref(),
    ));
    if let Ok(screen_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN))
        && !screen_val.is_null()
        && !screen_val.is_undefined()
        && let Ok(orient_val) = Reflect::get(&screen_val, &JsValue::from_str(WEB_PROP_ORIENTATION))
        && let Ok(orient_target) = orient_val.dyn_into::<EventTarget>()
    {
        drop(orient_target.add_event_listener_with_callback(
            WEB_EVENT_CHANGE,
            on_orient.as_ref().unchecked_ref(),
        ));
    }
    on_orient.forget();
    let vv_key: JsValue = JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT);
    if let Ok(vv_val) = Reflect::get(win.as_ref(), &vv_key)
        && let Ok(vv_target) = vv_val.clone().dyn_into::<EventTarget>()
    {
        let win_vv: Window = win.clone();
        let vv_obj: JsValue = vv_val;
        let on_vv_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let inner_h: f32 = win_vv
                .inner_height()
                .ok()
                .and_then(|item_val: JsValue| item_val.as_f64())
                .unwrap_or(0.0) as f32;
            let h_key: JsValue = JsValue::from_str(WEB_PROP_HEIGHT);
            let vv_h: f32 = Reflect::get(&vv_obj, &h_key)
                .ok()
                .and_then(|tex_v: JsValue| tex_v.as_f64())
                .unwrap_or(inner_h as f64) as f32;
            let kb_delta: f32 = (inner_h - vv_h).max(0.0);
            let visible: bool = kb_delta >= WEB_KEYBOARD_MIN_DELTA_PX;
            let height: f32 = if visible { kb_delta } else { 0.0 };
            web_dispatch_system_event(SystemEvent::KeyboardVisibilityChanged { visible, height });
            if web_sync_safe_area() {
                web_mark_needs_frame();
            }
        })
            as Box<dyn FnMut(JsValue)>);
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_RESIZE,
            on_vv_resize.as_ref().unchecked_ref(),
        ));
        on_vv_resize.forget();
    }
    let on_gl_lost: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ev: JsValue| {
        web_prevent_default(&ev);
    }) as Box<dyn FnMut(JsValue)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_GL_CONTEXT_LOST,
        on_gl_lost.as_ref().unchecked_ref(),
    ));
    on_gl_lost.forget();
    let win_gl_restore: Window = win.clone();
    let on_gl_restored: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_mark_needs_frame();
        if web_should_pump_frames() {
            web_start_raf_pump(&win_gl_restore);
        }
    })
        as Box<dyn FnMut(JsValue)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_GL_CONTEXT_RESTORED,
        on_gl_restored.as_ref().unchecked_ref(),
    ));
    on_gl_restored.forget();
}

/// Maps a browser `KeyboardEvent.key` and physical `KeyboardEvent.code` into a cross-platform `KeyCode`, ensuring modifier keys and multi-character DOM names never alias printable shortcuts.
///
/// # Arguments
///
/// - `&str` - Browser DOM `KeyboardEvent.key` string.
/// - `&str` - Browser DOM physical `KeyboardEvent.code` string (IME-independent).
///
/// # Returns
///
/// - `KeyCode` - Normalized `euv` key code.
#[must_use]
pub(crate) fn map_web_dom_key(key: &str, code_str: &str) -> KeyCode {
    match code_str {
        WEB_CODE_SHIFT_LEFT
        | WEB_CODE_SHIFT_RIGHT
        | WEB_CODE_ALT_LEFT
        | WEB_CODE_ALT_RIGHT
        | WEB_CODE_CONTROL_LEFT
        | WEB_CODE_CONTROL_RIGHT
        | WEB_CODE_META_LEFT
        | WEB_CODE_META_RIGHT
        | WEB_CODE_CAPS_LOCK => return KeyCode::Unknown,
        WEB_CODE_KEY_W => return KeyCode::Character('w'),
        WEB_CODE_KEY_A => return KeyCode::Character('a'),
        WEB_CODE_KEY_S => return KeyCode::Character('s'),
        WEB_CODE_KEY_D => return KeyCode::Character('d'),
        WEB_CODE_KEY_E => return KeyCode::Character('e'),
        WEB_CODE_KEY_F => return KeyCode::Character('f'),
        WEB_CODE_KEY_Q => return KeyCode::Character('q'),
        WEB_CODE_KEY_R => return KeyCode::Character('r'),
        WEB_CODE_KEY_P => return KeyCode::Character('p'),
        WEB_CODE_KEY_J => return KeyCode::Character('j'),
        WEB_CODE_KEY_C => return KeyCode::Character('c'),
        WEB_CODE_KEY_V => return KeyCode::Character('v'),
        WEB_CODE_KEY_X => return KeyCode::Character('x'),
        WEB_CODE_KEY_Z => return KeyCode::Character('z'),
        WEB_CODE_KEY_K => return KeyCode::Character('k'),
        WEB_CODE_KEY_T => return KeyCode::Character('t'),
        WEB_CODE_KEY_Y => return KeyCode::Character('y'),
        WEB_CODE_SPACE => return KeyCode::Space,
        WEB_KEY_ARROW_LEFT => return KeyCode::ArrowLeft,
        WEB_KEY_ARROW_RIGHT => return KeyCode::ArrowRight,
        WEB_KEY_ARROW_UP => return KeyCode::ArrowUp,
        WEB_KEY_ARROW_DOWN => return KeyCode::ArrowDown,
        WEB_KEY_HOME => return KeyCode::Home,
        WEB_KEY_END => return KeyCode::End,
        WEB_KEY_PAGE_UP => return KeyCode::PageUp,
        WEB_KEY_PAGE_DOWN => return KeyCode::PageDown,
        _ => {}
    }
    match key {
        WEB_KEY_ENTER => KeyCode::Enter,
        WEB_KEY_BACKSPACE => KeyCode::Backspace,
        WEB_KEY_DELETE => KeyCode::Delete,
        WEB_KEY_ESCAPE => KeyCode::Escape,
        WEB_KEY_TAB => KeyCode::Tab,
        WEB_KEY_SPACE => KeyCode::Space,
        WEB_KEY_ARROW_LEFT => KeyCode::ArrowLeft,
        WEB_KEY_ARROW_RIGHT => KeyCode::ArrowRight,
        WEB_KEY_ARROW_UP => KeyCode::ArrowUp,
        WEB_KEY_ARROW_DOWN => KeyCode::ArrowDown,
        WEB_KEY_HOME => KeyCode::Home,
        WEB_KEY_END => KeyCode::End,
        WEB_KEY_PAGE_UP => KeyCode::PageUp,
        WEB_KEY_PAGE_DOWN => KeyCode::PageDown,
        other if other.chars().count() == 1 => other
            .chars()
            .next()
            .map(KeyCode::Character)
            .unwrap_or(KeyCode::Unknown),
        _ => KeyCode::Unknown,
    }
}

/// Delegates WebAssembly DOM keyboard events to `map_web_dom_key`.
///
/// # Arguments
///
/// - `&str` - Browser DOM `KeyboardEvent.key` string.
/// - `&str` - Browser DOM physical `KeyboardEvent.code` string (IME-independent).
///
/// # Returns
///
/// - `KeyCode` - Normalized `euv` key code.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_map_key(key: &str, code_str: &str) -> KeyCode {
    map_web_dom_key(key, code_str)
}

/// Returns `true` when the active WebAssembly app has running animations, scroll inertia, dirty scene nodes, or a pending `Idle` badge paint.
///
/// # Returns
///
/// - `bool` - Whether animation frames must continue ticking.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_has_render_work() -> bool {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        match slot.try_borrow() {
            Ok(guard) => guard
                .as_ref()
                .map(|(app, state): &(App, ShowcaseState)| {
                    app.has_active_animations()
                        || app.has_active_scroll_motion()
                        || app.has_dirty_scene()
                        || app.get_idle_badge_paint_pending()
                        || state.has_pending_async_work()
                })
                .unwrap_or(false),
            Err(_) => false,
        }
    })
}

/// Resets the consecutive Web frame error counter and retry backoff window after a successful frame or recovery wakeup.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_reset_frame_errors() {
    WEB_CONSECUTIVE_FRAME_ERRORS.with(|count: &Cell<u32>| count.set(0));
    WEB_FRAME_ERROR_NEXT_RETRY_MS.with(|ts: &Cell<f64>| ts.set(0.0));
}

/// Returns `true` when consecutive Web frame errors require deferring the current render attempt under bounded backoff.
///
/// # Arguments
///
/// - `f64` - Current monotonic browser timestamp in milliseconds.
///
/// # Returns
///
/// - `bool` - `true` while retry backoff is active or the error cap has paused automatic retries.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_frame_error_backoff_active(now_ms: f64) -> bool {
    let count: u32 = WEB_CONSECUTIVE_FRAME_ERRORS.with(Cell::get);
    if count == 0 {
        return false;
    }
    if count >= WEB_FRAME_ERROR_BACKOFF_CAP {
        return true;
    }
    let next_retry_ms: f64 = WEB_FRAME_ERROR_NEXT_RETRY_MS.with(Cell::get);
    next_retry_ms > 0.0 && now_ms < next_retry_ms
}

/// Records a Web frame step error with bounded console diagnostics and exponential retry backoff.
///
/// # Arguments
///
/// - `&str` - Static context label identifying the failing frame call site.
/// - `&PlatformError` - Error returned by `App::step_game_frame` or `App::step_frame`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_record_frame_error(context: &str, err: &PlatformError) {
    let next_count: u32 = WEB_CONSECUTIVE_FRAME_ERRORS.with(|count: &Cell<u32>| {
        let updated: u32 = count.get().saturating_add(1);
        count.set(updated);
        updated
    });
    let shift: u32 = next_count.saturating_sub(1).min(8);
    let factor: f64 = f64::from(1u32 << shift);
    let delay_ms: f64 =
        (WEB_FRAME_ERROR_BACKOFF_BASE_MS * factor).min(WEB_FRAME_ERROR_BACKOFF_MAX_MS);
    let next_retry_ms: f64 = web_now_ms(None) + delay_ms;
    WEB_FRAME_ERROR_NEXT_RETRY_MS.with(|ts: &Cell<f64>| ts.set(next_retry_ms));
    if next_count <= WEB_FRAME_ERROR_LOG_LIMIT {
        web_sys::console::error_1(&JsValue::from_str(&format!(
            "[euv-showcase] {context} failed ({next_count}/{WEB_FRAME_ERROR_BACKOFF_CAP}): {err}"
        )));
    } else if next_count == WEB_FRAME_ERROR_BACKOFF_CAP {
        web_sys::console::error_1(&JsValue::from_str(&format!(
            "[euv-showcase] {context} reached backoff cap ({WEB_FRAME_ERROR_BACKOFF_CAP}); pausing automatic retries: {err}"
        )));
    }
}

/// Marks the coalesced Web animation-frame render flag and wakes the demand-driven `requestAnimationFrame` pump if parked.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_mark_needs_frame() {
    let err_count: u32 = WEB_CONSECUTIVE_FRAME_ERRORS.with(Cell::get);
    if err_count >= WEB_FRAME_ERROR_BACKOFF_CAP {
        let next_retry_ms: f64 = WEB_FRAME_ERROR_NEXT_RETRY_MS.with(Cell::get);
        if web_now_ms(None) >= next_retry_ms {
            web_reset_frame_errors();
        }
    }
    WEB_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    let idle: bool = WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_none());
    if idle && let Some(win) = window() {
        web_start_raf_pump(&win);
    }
}

/// Normalizes a browser `PointerEvent.pointerId` into a non-zero cross-platform pointer identifier.
///
/// # Arguments
///
/// - `&web_sys::PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `u64` - Stable non-zero pointer identifier.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_pointer_id_from_dom(point_coords: &web_sys::PointerEvent) -> u64 {
    (point_coords.pointer_id() as i64)
        .unsigned_abs()
        .saturating_add(1)
}

/// Converts a browser DOM `PointerEvent` into an `euv::PointerEvent` using cached canvas coordinates without triggering DOM layout reflow.
///
/// # Arguments
///
/// - `&web_sys::PointerEvent` - Browser DOM pointer event.
/// - `Option<bool>` - Optional explicit pressed override (`Some(true)` on down, `Some(false)` on up, `None` to inspect `buttons()`).
///
/// # Returns
///
/// - `PointerEvent` - Cross-platform pointer event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_pointer_from_dom(
    point_coords: &web_sys::PointerEvent,
    force_pressed: Option<bool>,
) -> PointerEvent {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_CACHED_VIEWPORT.with(Cell::get);
    let pos_x: f32 = (point_coords.client_x() as f64 - left) as f32;
    let pos_y: f32 = (point_coords.client_y() as f64 - top) as f32;
    let pid: u64 = web_pointer_id_from_dom(point_coords);
    let ptype: String = point_coords.pointer_type();
    let device: PointerDevice = if ptype == WEB_PTR_TYPE_TOUCH {
        PointerDevice::Touch
    } else if ptype == WEB_PTR_TYPE_PEN {
        PointerDevice::Stylus
    } else {
        PointerDevice::Mouse
    };
    let is_pressed: bool = force_pressed
        .unwrap_or_else(|| point_coords.buttons() != 0 || device == PointerDevice::Touch);
    let pressure: f32 = if is_pressed { 1.0 } else { 0.0 };
    let mods: Modifiers = Modifiers::new(
        point_coords.shift_key(),
        point_coords.ctrl_key(),
        point_coords.alt_key(),
        point_coords.meta_key(),
    );
    let btn: PointerButton = match point_coords.button() {
        2 => PointerButton::Secondary,
        1 => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    };
    let mut ev: PointerEvent =
        PointerEvent::new(pid, device, Point::new(pos_x, pos_y), btn, pressure, mods);
    if device == PointerDevice::Mouse {
        ev.set_raw_delta(WebPlatform::extract_dom_pointer_raw_delta(point_coords));
    }
    ev
}

/// Returns whether any interactive game/simulation viewport is active in the WebAssembly showcase without allocating a route `String`.
///
/// # Returns
///
/// - `bool` - `true` when an unpaused game viewport requires continuous frames.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_has_active_game_viewport() -> bool {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let Ok(borrow) = slot.try_borrow() else {
            return false;
        };
        let Some((app, state)) = borrow.as_ref() else {
            return false;
        };
        WEB_GAME_BOUNDS_SCRATCH.with(|scratch_cell: &RefCell<Vec<Rect>>| {
            let Ok(mut scratch) = scratch_cell.try_borrow_mut() else {
                return false;
            };
            showcase_has_active_game_viewport(app, state, &mut scratch)
        })
    })
}

/// Flushes coalesced pointer-move, wheel scroll, and deferred DOM events into `app` once per rAF or before a discrete pointer/key event.
///
/// # Arguments
///
/// - `&mut App` - Active WebAssembly showcase application.
/// - `&ShowcaseState` - Active reactive showcase state for deferred history route reconciliation.
///
/// # Returns
///
/// - `bool` - `true` when drained inputs modified scene revision, cursor, drag state, or scroll position.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_flush_pending_inputs(app: &mut App, state: &ShowcaseState) -> bool {
    let mut needs_redraw: bool = false;
    let mut deferred_batch: Vec<WebDeferredEvent> = Vec::new();
    WEB_DEFERRED_EVENTS.with(|queue: &RefCell<WebDeferredEventQueue>| {
        if let Ok(mut q) = queue.try_borrow_mut() {
            let _: usize = q.drain_into(&mut deferred_batch);
        }
    });
    if !deferred_batch.is_empty() {
        let wid: WindowId = app.get_window_state().get_id();
        for item in deferred_batch.into_iter() {
            match item {
                WebDeferredEvent::PointerDown(ptr) => {
                    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
                }
                WebDeferredEvent::PointerUp(ptr) => {
                    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
                }
                WebDeferredEvent::PointerCancel(pid) => {
                    app.dispatch_window_event(WindowEvent::PointerCancel(wid, pid));
                }
                WebDeferredEvent::KeyDown {
                    key,
                    code,
                    mods,
                    repeat,
                    ime_active,
                } => {
                    let mapped: KeyCode = web_map_key(&key, &code);
                    app.dispatch_window_event(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(mapped, mods, repeat),
                    ));
                    if web_should_dispatch_text_input(ime_active, mods, &key) {
                        app.dispatch_window_event(WindowEvent::TextInput(wid, key));
                    }
                }
                WebDeferredEvent::KeyUp { key, code, mods } => {
                    let mapped: KeyCode = web_map_key(&key, &code);
                    app.dispatch_window_event(WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(mapped, mods, false),
                    ));
                }
                WebDeferredEvent::TextInput(text) => {
                    app.dispatch_window_event(WindowEvent::TextInput(wid, text));
                }
                WebDeferredEvent::ImePreedit(text) => {
                    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Preedit(text, None)));
                }
                WebDeferredEvent::System(sys_ev) => {
                    app.dispatch_system_event(sys_ev);
                }
                WebDeferredEvent::ThemeChanged(mode) => {
                    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, mode));
                }
                WebDeferredEvent::FullscreenExited => {
                    if app.is_immersive_fullscreen()
                        || EuvFullscreenContext::is_active()
                        || EuvOverlayStack::has_fullscreen()
                    {
                        let _: usize = EuvFullscreenContext::sync_external_exit();
                        app.set_immersive_fullscreen(false);
                    }
                }
                WebDeferredEvent::FontsReady => {
                    app.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            let root_id: NodeId = tree.get_root();
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(root_id, dirty_l | DIRTY_PAINT);
                        },
                        (),
                    );
                }
                WebDeferredEvent::HistoryRouteSync(raw_hash) => {
                    let prev_guard: bool =
                        WEB_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.replace(true));
                    let _: String = apply_showcase_history_route(app, state, &raw_hash);
                    WEB_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.set(prev_guard));
                }
            }
            needs_redraw = true;
        }
    }
    let pending_move: Option<PointerEvent> =
        WEB_PENDING_POINTER_MOVE.with(|cell: &Cell<Option<PointerEvent>>| cell.take());
    if let Some(ptr) = pending_move {
        let rev_before: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
        let cursor_before: CursorIcon = app.get_last_cursor();
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
        let rev_after: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
        let cursor_after: CursorIcon = app.get_last_cursor();
        let active_drag: bool =
            ptr.get_pressure() > 0.0 || ptr.get_device() != PointerDevice::Mouse;
        let has_anim: bool = app
            .get_scene()
            .with_read(SceneTree::has_active_transitions, false);
        needs_redraw = needs_redraw
            || rev_after != rev_before
            || cursor_after != cursor_before
            || active_drag
            || has_anim
            || Context::is_frame_needed();
    }
    let pending_scroll: Option<(f32, f32, f32, f32)> =
        WEB_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.take());
    if let Some((pos_x, pos_y, dx, dy)) = pending_scroll {
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(pos_x, pos_y),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        needs_redraw = true;
    }
    needs_redraw
}

/// Drains coalesced Web pointer-move, wheel, and deferred re-entrant events once at the start of a browser `requestAnimationFrame` tick.
///
/// # Returns
///
/// - `bool` - `true` when drained inputs require rendering a new frame.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_drain_pending_inputs_for_raf() -> bool {
    let has_deferred: bool = WEB_DEFERRED_EVENTS.with(|queue: &RefCell<WebDeferredEventQueue>| {
        queue
            .try_borrow()
            .map(|q: Ref<'_, WebDeferredEventQueue>| !q.is_empty())
            .unwrap_or(false)
    });
    let has_move: bool =
        WEB_PENDING_POINTER_MOVE.with(|cell: &Cell<Option<PointerEvent>>| cell.get().is_some());
    let has_scroll: bool =
        WEB_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.get().is_some());
    if !has_deferred && !has_move && !has_scroll {
        return false;
    }
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            web_flush_pending_inputs(app, state)
        } else {
            false
        }
    })
}

/// Coalesces a browser pointer move into a single rAF-drained pending slot without dispatching 120–1000Hz raw DOM events synchronously into `App`.
///
/// # Arguments
///
/// - `PointerEvent` - Normalized pointer move event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_pointer_move_event(mut ptr: PointerEvent) {
    WEB_PENDING_POINTER_MOVE.with(|cell: &Cell<Option<PointerEvent>>| {
        if let Some(prev) = cell.get() {
            let combined_raw: Option<Point> = match (prev.get_raw_delta(), ptr.get_raw_delta()) {
                (Some(a), Some(b)) => {
                    Some(Point::new(a.get_x() + b.get_x(), a.get_y() + b.get_y()))
                }
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            };
            ptr.set_raw_delta(combined_raw);
        }
        cell.set(Some(ptr));
    });
    let idle: bool = WEB_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_none());
    if idle && let Some(win) = window() {
        web_start_raf_pump(&win);
    }
}

/// Enqueues a browser pointer press into the active WebAssembly runtime for the next animation frame.
///
/// # Arguments
///
/// - `PointerEvent` - Normalized pointer press event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_pointer_down_event(ptr: PointerEvent) {
    web_ensure_visible_foreground();
    let mut queued: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
            queued = true;
        }
    });
    if queued {
        web_mark_needs_frame();
    } else {
        web_push_deferred_event(WebDeferredEvent::PointerDown(ptr));
    }
}

/// Enqueues a browser pointer release into the active WebAssembly runtime for the next animation frame.
///
/// # Arguments
///
/// - `PointerEvent` - Normalized pointer release event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_pointer_up_event(ptr: PointerEvent) {
    let mut queued: bool = false;
    let mut fs_exited: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_flush_pending_inputs(app, state);
            let was_fs: bool = app.is_immersive_fullscreen() || EuvFullscreenContext::is_active();
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
            let now_fs: bool = app.is_immersive_fullscreen() || EuvFullscreenContext::is_active();
            fs_exited = was_fs && !now_fs;
            queued = true;
        }
    });
    if fs_exited {
        let _: u64 = web_flush_frame(0.0);
    }
    if queued {
        web_mark_needs_frame();
    } else {
        web_push_deferred_event(WebDeferredEvent::PointerUp(ptr));
    }
}

/// Enqueues a browser pointer cancel (`0` cancels all active contacts) into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `u64` - Cancelled pointer identifier (`0` cancels all active pointers).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_pointer_cancel(pointer_id: u64) {
    let mut queued: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerCancel(wid, pointer_id));
            queued = true;
        }
    });
    if queued {
        web_mark_needs_frame();
    } else {
        web_push_deferred_event(WebDeferredEvent::PointerCancel(pointer_id));
    }
}

/// Coalesces a normalized browser wheel scroll delta at `(pos_x, pos_y)` into a single rAF-drained pending slot for VSync rendering.
///
/// # Arguments
///
/// - `f32` - Pointer X coordinate inside the canvas.
/// - `f32` - Pointer Y coordinate inside the canvas.
/// - `f32` - Horizontal scroll delta.
/// - `f32` - Vertical scroll delta.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_scroll_at(pos_x: f32, pos_y: f32, dx: f32, dy: f32) {
    web_ensure_visible_foreground();
    WEB_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| {
        let next: (f32, f32, f32, f32) = match cell.get() {
            Some((_, _, prev_dx, prev_dy)) => (pos_x, pos_y, prev_dx + dx, prev_dy + dy),
            None => (pos_x, pos_y, dx, dy),
        };
        cell.set(Some(next));
    });
    web_mark_needs_frame();
}

/// Enqueues a browser key-down and optional printable text event for the next animation frame.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `&str` - DOM physical `KeyboardEvent.code` string.
/// - `Modifiers` - Active Shift/Ctrl/Alt/Meta modifier flags from the DOM `KeyboardEvent`.
/// - `bool` - Whether the DOM `KeyboardEvent` is a key auto-repeat.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_key_down(key: &str, code_str: &str, mods: Modifiers, repeat: bool) {
    if WEB_IME_COMPOSING.with(Cell::get) {
        return;
    }
    web_ensure_visible_foreground();
    let ime_active: bool = WEB_IME_ACTIVE.with(Cell::get);
    let mut queued: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            let code: KeyCode = web_map_key(key, code_str);
            let key_ev: WindowEvent = WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, repeat));
            app.dispatch_window_event(key_ev);
            if web_should_dispatch_text_input(ime_active, mods, key) {
                app.dispatch_window_event(WindowEvent::TextInput(wid, key.to_string()));
            }
            queued = true;
        }
    });
    if queued {
        web_mark_needs_frame();
    } else {
        web_push_deferred_event(WebDeferredEvent::KeyDown {
            key: key.to_string(),
            code: code_str.to_string(),
            mods,
            repeat,
            ime_active,
        });
    }
}

/// Dispatches committed browser IME or virtual keyboard text into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `String` - Committed UTF-8 text from the hidden IME proxy input.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_text_input(text: String) {
    if text.is_empty() {
        return;
    }
    let mut queued: bool = false;
    let mut pending_text: Option<String> = Some(text);
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
            && let Some(payload) = pending_text.take()
        {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::TextInput(wid, payload));
            queued = true;
        }
    });
    if queued {
        web_mark_needs_frame();
    } else if let Some(payload) = pending_text {
        web_push_deferred_event(WebDeferredEvent::TextInput(payload));
    }
}

/// Dispatches active browser IME pre-edit composition text into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `String` - Current pre-edit UTF-8 composition string (`""` clears pre-edit).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_ime_preedit(text: String) {
    let mut queued: bool = false;
    let mut pending_text: Option<String> = Some(text);
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
            && let Some(payload) = pending_text.take()
        {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Preedit(payload, None)));
            queued = true;
        }
    });
    if queued {
        web_mark_needs_frame();
    } else if let Some(payload) = pending_text {
        web_push_deferred_event(WebDeferredEvent::ImePreedit(payload));
    }
}

/// Reads the current non-empty UTF-8 value of the hidden browser IME proxy `<input>`.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy element.
///
/// # Returns
///
/// - `Option<String>` - Current non-empty element value, if available.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_read_ime_element_value(el: &HtmlElement) -> Option<String> {
    Reflect::get(el.as_ref(), &JsValue::from_str(WEB_PROP_VALUE))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .filter(|text_value: &String| !text_value.is_empty())
}

/// Repositions the hidden browser IME proxy `<input>` from an `"x,y,w,h"` logical caret rectangle CSV relative to the canvas origin.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy element.
/// - `&str` - Logical `"x,y,w,h"` caret rectangle CSV emitted by `NATIVE_ACTION_IME`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_apply_ime_proxy_rect(el: &HtmlElement, rect_csv: &str) {
    let parts: Vec<&str> = rect_csv.split(',').collect();
    if parts.len() < 4 {
        return;
    }
    let Ok(raw_x) = parts[0].trim().parse::<f64>() else {
        return;
    };
    let Ok(raw_y) = parts[1].trim().parse::<f64>() else {
        return;
    };
    let Ok(raw_w) = parts[2].trim().parse::<f64>() else {
        return;
    };
    let Ok(raw_h) = parts[3].trim().parse::<f64>() else {
        return;
    };
    if !raw_x.is_finite() || !raw_y.is_finite() {
        return;
    }
    let (cvs_left, cvs_top, _, _, _): (f64, f64, f64, f64, f32) =
        WEB_CACHED_VIEWPORT.with(Cell::get);
    let left_px: f64 = (cvs_left + raw_x).max(0.0);
    let top_px: f64 = (cvs_top + raw_y).max(0.0);
    let width_px: f64 = if raw_w.is_finite() {
        raw_w.max(2.0)
    } else {
        2.0
    };
    let height_px: f64 = if raw_h.is_finite() {
        raw_h.max(16.0)
    } else {
        16.0
    };
    let Ok(style_val) = Reflect::get(el.as_ref(), &JsValue::from_str(WEB_PROP_STYLE)) else {
        return;
    };
    let _: Result<bool, JsValue> = Reflect::set(
        &style_val,
        &JsValue::from_str(WEB_CSS_PROP_LEFT),
        &JsValue::from_str(&format!("{left_px:.1}px")),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &style_val,
        &JsValue::from_str(WEB_CSS_PROP_TOP),
        &JsValue::from_str(&format!("{top_px:.1}px")),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &style_val,
        &JsValue::from_str(WEB_CSS_PROP_WIDTH),
        &JsValue::from_str(&format!("{width_px:.1}px")),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &style_val,
        &JsValue::from_str(WEB_CSS_PROP_HEIGHT),
        &JsValue::from_str(&format!("{height_px:.1}px")),
    );
}

/// Focuses the hidden browser IME proxy `<input>` with `{ preventScroll: true }`, falling back to plain `focus()`.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_focus_without_scroll(el: &HtmlElement) {
    if let Ok(focus_val) = Reflect::get(el.as_ref(), &JsValue::from_str(WEB_PROP_FOCUS))
        && let Ok(focus_fn) = focus_val.dyn_into::<Function>()
    {
        let opts: Object = Object::new();
        let _: Result<bool, JsValue> = Reflect::set(
            opts.as_ref(),
            &JsValue::from_str(WEB_PROP_PREVENT_SCROLL),
            &JsValue::TRUE,
        );
        if focus_fn.call1(el.as_ref(), opts.as_ref()).is_ok() {
            return;
        }
    }
    drop(el.focus());
}

/// Reads and clears the hidden browser IME proxy `<input>` value, falling back to `fallback` when empty, and dispatches any committed text into `euv`.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy element.
/// - `Option<String>` - Optional `CompositionEvent.data` fallback when the DOM element value was already cleared.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_flush_ime_element(el: &HtmlElement, fallback: Option<String>) {
    let key: JsValue = JsValue::from_str(WEB_PROP_VALUE);
    let el_text: Option<String> = web_read_ime_element_value(el);
    let _: Result<bool, JsValue> = Reflect::set(el.as_ref(), &key, &JsValue::from_str(""));
    let committed: Option<String> =
        el_text.or_else(|| fallback.filter(|label_str: &String| !label_str.is_empty()));
    if let Some(text) = committed {
        web_queue_text_input(text);
    }
}

/// Returns `true` when a DOM `InputEvent` reports `isComposing === true`.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `input` event.
///
/// # Returns
///
/// - `bool` - `true` while an OS/browser IME composition is still in progress.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_event_is_composing(ui_event: &JsValue) -> bool {
    Reflect::get(ui_event, &JsValue::from_str(WEB_PROP_IS_COMPOSING))
        .ok()
        .and_then(|val: JsValue| val.as_bool())
        .unwrap_or(false)
}

/// Extracts `CompositionEvent.data` as an optional non-empty UTF-8 string.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `compositionend` event.
///
/// # Returns
///
/// - `Option<String>` - Committed composition string if present and non-empty.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_event_data_string(ui_event: &JsValue) -> Option<String> {
    Reflect::get(ui_event, &JsValue::from_str(WEB_PROP_DATA))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .filter(|text_value: &String| !text_value.is_empty())
}

/// Attaches a visually hidden DOM `<input>` element so mobile browsers and CJK IMEs open native keyboards on input focus.
///
/// # Arguments
///
/// - `&Document` - Active browser DOM document.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_attach_ime_proxy(doc: &Document) {
    let Ok(raw_el) = doc.create_element(WEB_IME_INPUT_TAG) else {
        return;
    };
    let el: Element = raw_el;
    drop(el.set_attribute(WEB_IME_ATTR_ID, WEB_IME_INPUT_ID));
    drop(el.set_attribute(WEB_IME_ATTR_TYPE, WEB_IME_ATTR_TEXT));
    drop(el.set_attribute(WEB_IME_ATTR_AUTOCOMPLETE, WEB_IME_ATTR_OFF));
    drop(el.set_attribute(WEB_IME_ATTR_AUTOCORRECT, WEB_IME_ATTR_OFF));
    drop(el.set_attribute(WEB_IME_ATTR_AUTOCAPITALIZE, WEB_IME_ATTR_OFF));
    drop(el.set_attribute(WEB_IME_ATTR_SPELLCHECK, WEB_IME_ATTR_FALSE));
    drop(el.set_attribute(WEB_IME_ATTR_ARIA_LABEL, WEB_IME_ARIA_LABEL));
    drop(el.set_attribute(WEB_IME_ATTR_STYLE, WEB_IME_STYLE));
    let Ok(html_el) = el.dyn_into::<HtmlElement>() else {
        return;
    };
    if let Some(body) = doc.body() {
        drop(body.append_child(&html_el));
    }
    let on_ime_focus: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_IME_ACTIVE.with(|alpha_val: &Cell<bool>| alpha_val.set(true));
    })
        as Box<dyn FnMut(JsValue)>);
    drop(
        html_el.add_event_listener_with_callback(
            WEB_EVENT_FOCUS,
            on_ime_focus.as_ref().unchecked_ref(),
        ),
    );
    on_ime_focus.forget();
    let comp_start: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_IME_COMPOSING.with(|char_item: &Cell<bool>| char_item.set(true));
    }) as Box<dyn FnMut(JsValue)>);
    drop(html_el.add_event_listener_with_callback(
        WEB_EVENT_COMPOSITION_START,
        comp_start.as_ref().unchecked_ref(),
    ));
    comp_start.forget();
    let comp_upd_el: HtmlElement = html_el.clone();
    let comp_update: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(move |ui_event: JsValue| {
            WEB_IME_COMPOSING.with(|color_item: &Cell<bool>| color_item.set(true));
            let preedit: String = web_event_data_string(&ui_event)
                .or_else(|| web_read_ime_element_value(&comp_upd_el))
                .unwrap_or_default();
            web_queue_ime_preedit(preedit);
        }) as Box<dyn FnMut(JsValue)>);
    drop(html_el.add_event_listener_with_callback(
        WEB_EVENT_COMPOSITION_UPDATE,
        comp_update.as_ref().unchecked_ref(),
    ));
    comp_update.forget();
    let comp_el: HtmlElement = html_el.clone();
    let comp_end: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ui_event: JsValue| {
        WEB_IME_COMPOSING.with(|cell_item: &Cell<bool>| cell_item.set(false));
        let fallback: Option<String> = web_event_data_string(&ui_event);
        if web_read_ime_element_value(&comp_el).is_none() && fallback.is_none() {
            web_queue_ime_preedit(String::new());
        }
        web_flush_ime_element(&comp_el, fallback);
    }) as Box<dyn FnMut(JsValue)>);
    drop(html_el.add_event_listener_with_callback(
        WEB_EVENT_COMPOSITION_END,
        comp_end.as_ref().unchecked_ref(),
    ));
    comp_end.forget();
    let inp_el: HtmlElement = html_el.clone();
    let on_input: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(move |dispatched_event: JsValue| {
            if !WEB_IME_COMPOSING.with(Cell::get) && !web_event_is_composing(&dispatched_event) {
                web_flush_ime_element(&inp_el, None);
            }
        }) as Box<dyn FnMut(JsValue)>);
    drop(
        html_el
            .add_event_listener_with_callback(WEB_EVENT_INPUT, on_input.as_ref().unchecked_ref()),
    );
    on_input.forget();
    let on_ime_blur: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_IME_ACTIVE.with(|first_val: &Cell<bool>| first_val.set(false));
        WEB_IME_COMPOSING.with(|component_val: &Cell<bool>| component_val.set(false));
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            if let Ok(mut borrow) = slot.try_borrow_mut()
                && let Some((app, _)) = borrow.as_mut()
            {
                let wid: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
            }
        });
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        html_el
            .add_event_listener_with_callback(WEB_EVENT_BLUR, on_ime_blur.as_ref().unchecked_ref()),
    );
    on_ime_blur.forget();
    WEB_IME_ELEMENT.with(|slot: &RefCell<Option<HtmlElement>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(html_el);
        }
    });
}

/// Handles `euv` native action requests in the browser (fullscreen, external URL open, and hidden IME proxy focus).
///
/// # Arguments
///
/// - `&str` - Action category (e.g. `NATIVE_ACTION_FULLSCREEN`, `NATIVE_ACTION_OPEN_URL`, `NATIVE_ACTION_IME`).
/// - `&str` - Action subcommand (`"show"` / `"hide"` / `"on"` / `"off"` or external URL).
/// - `&str` - Secondary payload argument.
///
/// # Returns
///
/// - `bool` - `true` when handled by the browser bridge.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_native_action_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
    if kind == NATIVE_ACTION_FULLSCREEN {
        if arg1 == WEB_FS_ACTION_ON {
            WebPlatform::set_fullscreen(true);
            return true;
        }
        if arg1 == WEB_FS_ACTION_OFF {
            WebPlatform::set_fullscreen(false);
            return true;
        }
        return false;
    }
    if kind == NATIVE_ACTION_OPEN_URL {
        if !SystemCapabilities::is_valid_external_url(arg1) {
            return false;
        }
        let Some(win) = window() else {
            return false;
        };
        return win
            .open_with_url_and_target_and_features(
                arg1.trim(),
                WEB_OPEN_TARGET_BLANK,
                WEB_OPEN_FEATURES_SAFE,
            )
            .is_ok();
    }
    if kind != NATIVE_ACTION_IME {
        return false;
    }
    WEB_IME_ELEMENT.with(|slot: &RefCell<Option<HtmlElement>>| {
        let Ok(guard) = slot.try_borrow() else {
            return false;
        };
        let Some(el) = guard.as_ref() else {
            return false;
        };
        if arg1 == WEB_IME_ACTION_SHOW {
            WEB_IME_ACTIVE.with(|alpha_val: &Cell<bool>| alpha_val.set(true));
            web_apply_ime_proxy_rect(el, arg2);
            let already_focused: bool = window()
                .and_then(|win: Window| win.document())
                .and_then(|doc: Document| doc.active_element())
                .map(|active_el: Element| active_el.id() == WEB_IME_INPUT_ID)
                .unwrap_or(false);
            if !already_focused {
                web_focus_without_scroll(el);
            }
            true
        } else if arg1 == WEB_IME_ACTION_HIDE {
            WEB_IME_ACTIVE.with(|first_val: &Cell<bool>| first_val.set(false));
            WEB_IME_COMPOSING.with(|char_item: &Cell<bool>| char_item.set(false));
            let key: JsValue = JsValue::from_str(WEB_PROP_VALUE);
            let _: Result<bool, JsValue> = Reflect::set(el.as_ref(), &key, &JsValue::from_str(""));
            drop(el.blur());
            true
        } else {
            false
        }
    })
}

/// Enqueues a browser key-up event into the active WebAssembly runtime and game host.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `&str` - DOM physical `KeyboardEvent.code` string.
/// - `Modifiers` - Active Shift/Ctrl/Alt/Meta modifier flags from the DOM `KeyboardEvent`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_queue_key_up(key: &str, code_str: &str, mods: Modifiers) {
    let mut dispatched: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            let code: KeyCode = web_map_key(key, code_str);
            app.dispatch_window_event(WindowEvent::KeyUp(wid, KeyEvent::new(code, mods, false)));
            dispatched = true;
        }
    });
    if dispatched {
        web_mark_needs_frame();
    } else {
        web_push_deferred_event(WebDeferredEvent::KeyUp {
            key: key.to_string(),
            code: code_str.to_string(),
            mods,
        });
    }
}

/// Reads the browser's live CSS viewport `(width, height)` preferring `visualViewport` (when not pinch-zoomed) and `documentElement.clientWidth/Height` before `innerWidth/Height`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
///
/// # Returns
///
/// - `(f64, f64)` - Measured CSS viewport `(width, height)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_read_window_css_viewport(win: &Window) -> (f64, f64) {
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|item_val: JsValue| item_val.as_f64())
            .filter(|tex_v: &f64| tex_v.is_finite() && *tex_v > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let vw: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|bary_v: JsValue| bary_v.as_f64())
                .filter(|sample_val: &f64| sample_val.is_finite() && *sample_val >= 64.0);
            let vh: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|item_val_primary: JsValue| item_val_primary.as_f64())
                .filter(|item_val_secondary: &f64| {
                    item_val_secondary.is_finite() && *item_val_secondary >= 64.0
                });
            if let (Some(width_val), Some(height_val)) = (vw, vh) {
                return (width_val, height_val);
            }
        }
    }
    if let Some(root) = win
        .document()
        .and_then(|doc: Document| doc.document_element())
    {
        let cw: f64 = f64::from(root.client_width());
        let ch: f64 = f64::from(root.client_height());
        if cw >= 64.0 && ch >= 64.0 {
            return (cw, ch);
        }
    }
    let weight_val: f64 = win
        .inner_width()
        .ok()
        .and_then(|item_val_next: JsValue| item_val_next.as_f64())
        .filter(|span_width: &f64| span_width.is_finite() && *span_width >= 64.0)
        .unwrap_or(SHOWCASE_WINDOW_WIDTH as f64);
    let half_extent: f64 = win
        .inner_height()
        .ok()
        .and_then(|item_val_alt: JsValue| item_val_alt.as_f64())
        .filter(|span_height: &f64| span_height.is_finite() && *span_height >= 64.0)
        .unwrap_or(SHOWCASE_WINDOW_HEIGHT as f64);
    (weight_val, half_extent)
}

/// Queries browser `<canvas>` geometry and `devicePixelRatio` once before constructing `App` so Frame 1 renders directly at exact physical pixels.
///
/// # Returns
///
/// - `(f64, f64, f64, f64, f32)` - Measured `(left, top, css_width, css_height, dpr)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_query_initial_viewport() -> (f64, f64, f64, f64, f32) {
    let Some(win) = window() else {
        return (
            0.0,
            0.0,
            SHOWCASE_WINDOW_WIDTH as f64,
            SHOWCASE_WINDOW_HEIGHT as f64,
            1.0,
        );
    };
    let dpr_raw: f64 = win.device_pixel_ratio();
    let dpr: f32 = if dpr_raw.is_finite() && dpr_raw > 0.0 {
        (dpr_raw as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
    } else {
        1.0
    };
    let (win_w, win_h): (f64, f64) = web_read_window_css_viewport(&win);
    let mut left: f64 = 0.0;
    let mut top: f64 = 0.0;
    let mut css_w: f64 = win_w;
    let mut css_h: f64 = win_h;
    let viewport_valid: bool =
        css_w.is_finite() && css_w >= 64.0 && css_h.is_finite() && css_h >= 64.0;
    if !viewport_valid
        && let Some(doc) = win.document()
        && let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS)
        && let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>()
    {
        let rect: DomRect = canvas.get_bounding_client_rect();
        left = rect.left();
        top = rect.top();
        if rect.width().is_finite() && rect.width() >= 64.0 {
            css_w = rect.width();
        }
        if rect.height().is_finite() && rect.height() >= 64.0 {
            css_h = rect.height();
        }
    }
    (left, top, css_w, css_h, dpr)
}

/// Refreshes `WEB_CACHED_VIEWPORT` from DOM resize or DPR change events and marks the viewport dirty when metrics change.
///
/// # Arguments
///
/// - `&Window` - Browser window object.
/// - `&HtmlCanvasElement` - Target full-viewport canvas element.
///
/// # Returns
///
/// - `bool` - `true` when cached position, logical CSS dimensions, or DPR changed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_refresh_cached_viewport(win: &Window, canvas: &HtmlCanvasElement) -> bool {
    let (win_w, win_h): (f64, f64) = web_read_window_css_viewport(win);
    let (left, top, css_w, css_h): (f64, f64, f64, f64) =
        if win_w.is_finite() && win_w >= 64.0 && win_h.is_finite() && win_h >= 64.0 {
            (0.0, 0.0, win_w, win_h)
        } else {
            let rect: DomRect = canvas.get_bounding_client_rect();
            let rect_w: f64 = if rect.width().is_finite() && rect.width() >= 64.0 {
                rect.width()
            } else {
                win_w
            };
            let rect_h: f64 = if rect.height().is_finite() && rect.height() >= 64.0 {
                rect.height()
            } else {
                win_h
            };
            (rect.left(), rect.top(), rect_w, rect_h)
        };
    let dpr_raw: f64 = win.device_pixel_ratio();
    let dpr: f32 = if dpr_raw.is_finite() && dpr_raw > 0.0 {
        (dpr_raw as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
    } else {
        1.0
    };
    let prev: (f64, f64, f64, f64, f32) = WEB_CACHED_VIEWPORT.with(Cell::get);
    let changed: bool = (prev.0 - left).abs() > 0.25
        || (prev.1 - top).abs() > 0.25
        || (prev.2 - css_w).abs() > 0.25
        || (prev.3 - css_h).abs() > 0.25
        || (prev.4 - dpr).abs() > 0.005;
    if changed {
        WEB_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
            cell.set((left, top, css_w, css_h, dpr));
        });
        WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
    }
    changed
}

/// Applies the cached `(css_w, css_h, dpr)` metrics in `WEB_CACHED_VIEWPORT` to the `<canvas>` backing store and `App`.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target full-viewport canvas element.
///
/// # Returns
///
/// - `bool` - `true` when physical dimensions or DPI scale changed and the viewport was updated.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_apply_cached_viewport(canvas: &HtmlCanvasElement) -> bool {
    let (_, _, css_w, css_h, dpr): (f64, f64, f64, f64, f32) = WEB_CACHED_VIEWPORT.with(Cell::get);
    let safe_dpr: f32 = ViewportMetrics::clamp_scale(dpr).clamp(WEB_DPR_MIN, WEB_DPR_MAX);
    let est_w: u32 = ViewportMetrics::compute_lossless_physical_dim(css_w, safe_dpr);
    let est_h: u32 = ViewportMetrics::compute_lossless_physical_dim(css_h, safe_dpr);
    let (obs_w, obs_h): (u32, u32) = WEB_OBSERVED_PHYS_SIZE.with(Cell::get);
    let has_obs: bool =
        obs_w >= 64 && obs_h >= 64 && obs_w.abs_diff(est_w) <= 2 && obs_h.abs_diff(est_h) <= 2;
    let (phys_w, phys_h): (u32, u32) = if has_obs {
        (obs_w, obs_h)
    } else {
        (est_w, est_h)
    };
    let metrics: ViewportMetrics =
        ViewportMetrics::from_exact(css_w, css_h, phys_w, phys_h, safe_dpr);
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let Ok(mut borrow) = slot.try_borrow_mut() else {
            return false;
        };
        let Some((app, _)) = borrow.as_mut() else {
            return false;
        };
        let ws: WindowState = app.get_window_state();
        let prev_metrics: ViewportMetrics = ViewportMetrics::from_exact(
            f64::from(ws.get_logical_width()),
            f64::from(ws.get_logical_height()),
            ws.get_physical_width(),
            ws.get_physical_height(),
            ws.get_scale_factor(),
        );
        let size_diff: bool = metrics.has_changed(prev_metrics)
            || canvas.width() != phys_w
            || canvas.height() != phys_h;
        if !size_diff {
            let _: bool = WebPlatform::sync_canvas_viewport_css(canvas);
            return false;
        }
        if canvas.width() != phys_w {
            canvas.set_width(phys_w);
        }
        if canvas.height() != phys_h {
            canvas.set_height(phys_h);
        }
        let _: bool = WebPlatform::sync_canvas_viewport_css(canvas);
        app.set_exact_physical_viewport(phys_w, phys_h, safe_dpr);
        true
    })
}

/// Unlocks browser Web Audio synchronously inside a DOM user-gesture listener (`pointerdown`, `pointerup`, `touchstart`, `touchend`, `keydown`) instead of waiting for deferred `requestAnimationFrame` dispatch.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_unlock_game_audio_from_dom_gesture() {
    let audio_opt: Option<GameAudioSession> =
        WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
            slot.try_borrow()
                .ok()
                .and_then(|borrow: Ref<'_, Option<(App, ShowcaseState)>>| {
                    borrow
                        .as_ref()
                        .map(|(_, state): &(App, ShowcaseState)| state.get_game_audio().clone())
                })
        });
    if let Some(audio) = audio_opt {
        audio.unlock_from_user_gesture();
    }
}

/// Re-queries browser CSS `env(safe-area-inset-*)` values and dispatches `WindowEvent::SafeAreaChanged` when changed.
///
/// # Returns
///
/// - `bool` - `true` when effective safe-area insets changed and require a relayout frame.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_sync_safe_area() -> bool {
    let measured: SafeAreaInsets = WebPlatform::query_safe_area_insets();
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let Ok(mut borrow) = slot.try_borrow_mut() else {
            return false;
        };
        let Some((app, _)) = borrow.as_mut() else {
            return false;
        };
        let effective: SafeAreaInsets = if app.is_immersive_fullscreen() {
            SafeAreaInsets::default()
        } else {
            measured
        };
        let current: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
        if current == effective {
            return false;
        }
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, effective));
        true
    })
}

/// Reports measured browser `requestAnimationFrame` refresh cadence into the active `App` runtime.
///
/// # Arguments
///
/// - `f32` - Measured browser presentation cadence in Hertz.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_report_host_refresh_rate(measured_hz: f32) {
    let mut needs_redraw: bool = false;
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
        {
            let prev_fps: f32 = app.get_context().get_live_fps().get_untracked();
            app.report_host_refresh_rate(measured_hz);
            let next_fps: f32 = app.get_context().get_live_fps().get_untracked();
            if (next_fps - prev_fps).abs() >= 1.0
                || app.has_pending_work()
                || Context::is_frame_needed()
            {
                needs_redraw = true;
            }
        }
    });
    if needs_redraw {
        web_mark_needs_frame();
    }
}

/// Resolves the live Web presentation path from an actively presented frame, returning `None` on idle or `SkippedNoDamage` frames so telemetry never oscillates between `GpuDirect` and `GpuUpload`.
///
/// # Arguments
///
/// - `&FrameStats` - Frame telemetry emitted by `App::step_game_frame`.
/// - `bool` - Whether `App::is_idle()` reported an idle/no-damage tick.
///
/// # Returns
///
/// - `Option<ShowcaseWebPresentationPath>` - Updated active presentation path for rendered frames, or `None` to keep the previous path on skipped/idle ticks.
#[must_use]
pub(crate) fn resolve_web_live_presentation_path(
    stats: &FrameStats,
    is_idle: bool,
) -> Option<ShowcaseWebPresentationPath> {
    if is_idle || stats.present_outcome() == PresentOutcome::SkippedNoDamage {
        return None;
    }
    if stats.get_gpu_direct_draw() {
        Some(ShowcaseWebPresentationPath::GpuDirect)
    } else if stats.get_active_mode() == RenderMode::Software {
        Some(ShowcaseWebPresentationPath::Canvas2d)
    } else {
        Some(ShowcaseWebPresentationPath::GpuUpload)
    }
}

/// Steps one coalesced WebAssembly frame during `requestAnimationFrame` with accurate real-time `dt_secs`.
///
/// # Arguments
///
/// - `f32` - Elapsed seconds since the previous animation frame.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_flush_frame(dt_secs: f32) -> u64 {
    let now_ms: f64 = web_now_ms(None);
    if web_frame_error_backoff_active(now_ms) {
        return 0;
    }
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, state)) = borrow.as_mut() else {
            return 0;
        };
        let _: bool = state.poll_async_loads();
        if app.is_guest_hot_swap_active() {
            let swap_gen: u64 = app.guest_swap_generation();
            let sync_now: GuestUpdaterSyncState = state.build_guest_updater_sync_state();
            let should_push: bool = WEB_LAST_GUEST_UPDATER_SYNC.with(
                |cell: &RefCell<Option<(u64, GuestUpdaterSyncState)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        let same_entry: bool = guard.as_ref().is_some_and(
                            |(gen_id, prev): &(u64, GuestUpdaterSyncState)| {
                                *gen_id == swap_gen && prev == &sync_now
                            },
                        );
                        if !same_entry {
                            *guard = Some((swap_gen, sync_now.clone()));
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                },
            );
            if should_push {
                let _: bool = app.push_guest_updater_sync(&sync_now);
            }
        } else {
            WEB_LAST_GUEST_UPDATER_SYNC.with(
                |cell: &RefCell<Option<(u64, GuestUpdaterSyncState)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut()
                        && guard.is_some()
                    {
                        *guard = None;
                    }
                },
            );
        }
        let auto_switch: bool = state.get_adaptive_auto_switch().get_untracked();
        let desired_mode: AdaptiveSwitchMode = if auto_switch {
            AdaptiveSwitchMode::AutoSwitch
        } else {
            AdaptiveSwitchMode::RecommendOnly
        };
        if app.adaptive_switch_mode() != desired_mode {
            app.set_adaptive_switch_mode(desired_mode);
        }
        let step_stats: Option<FrameStats> = match app.step_game_frame(dt_secs) {
            Ok(stats) => {
                web_reset_frame_errors();
                Some(stats)
            }
            Err(err) => {
                web_record_frame_error(WEB_ERR_CTX_STEP_FRAME, &err);
                None
            }
        };
        if let Some(stats) = step_stats
            && let Some(live_path) = resolve_web_live_presentation_path(&stats, app.is_idle())
        {
            WEB_DUAL_CANVAS_COORDINATOR.with(|cell: &RefCell<ShowcaseWebDualCanvasCoordinator>| {
                if let Ok(mut coord_mut) = cell.try_borrow_mut()
                    && coord_mut.get_active().get_path() != live_path
                {
                    coord_mut.get_mut_active().set_path(live_path);
                    coord_mut
                        .get_mut_active()
                        .set_context_family(live_path.context_family());
                    coord_mut.set_cpu_mirror_active(live_path.uses_cpu_mirror());
                }
            });
        }
        let hash: u64 = step_stats
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0);
        let coord: ShowcaseWebDualCanvasCoordinator = web_dual_canvas_snapshot();
        let next_key: ShowcaseAdaptiveSyncKey =
            ShowcaseAdaptiveSyncKey::capture_web(app, auto_switch, &coord);
        let changed: bool = WEB_ADAPTIVE_SYNC_KEY
            .with(|cell: &Cell<Option<ShowcaseAdaptiveSyncKey>>| cell.get() != Some(next_key));
        if changed {
            WEB_ADAPTIVE_SYNC_KEY
                .with(|cell: &Cell<Option<ShowcaseAdaptiveSyncKey>>| cell.set(Some(next_key)));
            state.sync_adaptive_from_web_coordinator(app, &coord);
        }
        let pump: bool = app.should_pump_frames();
        WEB_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(pump));
        hash
    })
}

/// Initializes the persistent WebAssembly showcase on the browser `<canvas>` and renders the first frame.
///
/// # Returns
///
/// - `u64` - Deterministic frame hash produced by the initial render, or `0` on startup failure.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_showcase_web_start() -> u64 {
    ReactiveRuntime::reset();
    web_reset_frame_errors();
    Context::register_frame_wakeup(web_mark_needs_frame);
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) = web_query_initial_viewport();
    WEB_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((left, top, css_w, css_h, dpr));
    });
    WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
    let logical_w: u32 = css_w.round().max(64.0) as u32;
    let logical_h: u32 = css_h.round().max(64.0) as u32;
    let metrics: ViewportMetrics = ViewportMetrics::from_logical(css_w, css_h, dpr);
    let phys_w: u32 = metrics.get_physical_width();
    let phys_h: u32 = metrics.get_physical_height();
    if let Some(win) = window()
        && let Some(doc) = win.document()
        && let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS)
        && let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>()
    {
        if canvas.width() != phys_w {
            canvas.set_width(phys_w);
        }
        if canvas.height() != phys_h {
            canvas.set_height(phys_h);
        }
    }
    match create_showcase_app_with_viewport(false, RenderMode::Auto, logical_w, logical_h, dpr) {
        Ok((mut app, state)) => {
            app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            if let Some(win) = window()
                && let Ok(hash_str) = win.location().hash()
            {
                let initial: String =
                    resolve_web_hash_route(&hash_str, Some(state.get_dynamic_hub()));
                state.get_router().replace(&initial);
                let _: bool = state.get_route().set_if_changed(initial);
            }
            let route_watch: Signal<String> = state.get_route();
            let hub_watch: DynamicUpdateHub = state.get_dynamic_hub().clone();
            let (hash_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let text_value: String = route_watch.get();
                    if WEB_SYNCING_FROM_HISTORY.with(Cell::get) {
                        return;
                    }
                    if let Some(win) = window() {
                        let cur_raw: String = win.location().hash().unwrap_or_default();
                        let cur_norm: String = resolve_web_hash_route(&cur_raw, Some(&hub_watch));
                        if cur_norm != text_value {
                            let target_hash: String = format!("#{text_value}");
                            let _: Result<(), JsValue> = win.location().set_hash(&target_hash);
                        }
                    }
                })
            });
            let root_id: NodeId = app
                .get_scene()
                .with_read(SceneTree::get_root, NodeId::default());
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(root_id, hash_scope);
                },
                (),
            );
            let init_stats: Option<FrameStats> = match app.step_frame() {
                Ok(stats) => {
                    web_reset_frame_errors();
                    Some(stats)
                }
                Err(err) => {
                    web_record_frame_error(WEB_ERR_CTX_INIT_FRAME, &err);
                    None
                }
            };
            if !app.is_idle() {
                let init_ms: f64 = web_now_ms(None);
                WEB_LAST_ACTIVE_PRESENT_MS.with(|cell: &Cell<f64>| cell.set(init_ms));
            }
            if let Some(stats) = init_stats {
                let live_path: ShowcaseWebPresentationPath = if stats.get_gpu_direct_draw() {
                    ShowcaseWebPresentationPath::GpuDirect
                } else if stats.get_active_mode() == RenderMode::Software {
                    ShowcaseWebPresentationPath::Canvas2d
                } else {
                    ShowcaseWebPresentationPath::GpuUpload
                };
                WEB_DUAL_CANVAS_COORDINATOR.with(
                    |cell: &RefCell<ShowcaseWebDualCanvasCoordinator>| {
                        if let Ok(mut coord_mut) = cell.try_borrow_mut() {
                            coord_mut.get_mut_active().set_path(live_path);
                            coord_mut
                                .get_mut_active()
                                .set_context_family(live_path.context_family());
                            coord_mut.set_cpu_mirror_active(live_path.uses_cpu_mirror());
                        }
                    },
                );
            }
            let hash: u64 = init_stats
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0);
            let coord: ShowcaseWebDualCanvasCoordinator = web_dual_canvas_snapshot();
            state.sync_adaptive_from_web_coordinator(&mut app, &coord);
            let pump: bool = app.should_pump_frames();
            WEB_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(pump));
            WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
                if let Ok(mut borrow) = slot.try_borrow_mut() {
                    *borrow = Some((app, state));
                }
            });
            hash
        }
        Err(_) => 0,
    }
}

/// Switches the active route in the persistent WebAssembly showcase and renders immediately.
///
/// # Arguments
///
/// - `&str` - Route path to navigate to.
///
/// # Returns
///
/// - `u64` - Deterministic frame hash after route navigation.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_showcase_render_route(route: &str) -> u64 {
    let has_runtime: bool = WEB_SHOWCASE_RUNTIME.with(
        |slot: &RefCell<Option<(App, ShowcaseState)>>| matches!(slot.try_borrow(), Ok(guard) if guard.is_some()),
    );
    if !has_runtime {
        let _: u64 = euv_showcase_web_start();
    }
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, state)) = borrow.as_mut() else {
            return 0;
        };
        if app.is_guest_hot_swap_active() {
            let _: bool =
                app.push_guest_custom_event(GUEST_CHANNEL_NAVIGATE, route.as_bytes().to_vec());
        } else {
            let _: bool = state.get_route().set_if_changed(route.to_string());
        }
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser pointer move event into the persistent WebAssembly showcase and re-renders.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_pointer_move(pos_x: f32, pos_y: f32) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(pos_x, pos_y),
        ));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser pointer press event into the persistent WebAssembly showcase and re-renders.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_pointer_down(pos_x: f32, pos_y: f32) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(pos_x, pos_y),
        ));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser pointer release (and click) event into the persistent WebAssembly showcase and re-renders.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_pointer_up(pos_x: f32, pos_y: f32) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(pos_x, pos_y),
        ));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser wheel scroll delta into the persistent WebAssembly showcase and re-renders.
///
/// # Arguments
///
/// - `f32` - Horizontal scroll delta.
/// - `f32` - Vertical scroll delta.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_scroll(dx: f32, dy: f32) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser keyboard press and optional text input into the persistent WebAssembly showcase.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string (e.g. `"Backspace"`, `"ArrowRight"`, `"a"`).
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_key_down(key: &str) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, state)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        let code: KeyCode = match key {
            WEB_KEY_ENTER => KeyCode::Enter,
            WEB_KEY_BACKSPACE => KeyCode::Backspace,
            WEB_KEY_DELETE => KeyCode::Delete,
            WEB_KEY_ESCAPE => KeyCode::Escape,
            WEB_KEY_TAB => KeyCode::Tab,
            WEB_KEY_SPACE => KeyCode::Space,
            WEB_KEY_ARROW_LEFT => KeyCode::ArrowLeft,
            WEB_KEY_ARROW_RIGHT => KeyCode::ArrowRight,
            WEB_KEY_ARROW_UP => KeyCode::ArrowUp,
            WEB_KEY_ARROW_DOWN => KeyCode::ArrowDown,
            other => other
                .chars()
                .next()
                .map(KeyCode::Character)
                .unwrap_or(KeyCode::Unknown),
        };
        let key_ev: WindowEvent =
            WindowEvent::KeyDown(wid, KeyEvent::new(code, Modifiers::default(), false));
        state.get_game_host().ingest_event(&key_ev);
        app.dispatch_window_event(key_ev);
        if key.chars().count() == 1 {
            app.dispatch_window_event(WindowEvent::TextInput(wid, key.to_string()));
        }
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Advances the game physics clock by `dt_secs` when viewing the Game Engine route and renders a frame.
///
/// # Arguments
///
/// - `f32` - Elapsed seconds since the previous animation frame.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_tick(dt_secs: f32) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, state)) = borrow.as_mut() else {
            return 0;
        };
        if !app.should_pump_frames() {
            return app.get_renderer().get_last_stats().get_frame_hash();
        }
        let cur_route: String = state.get_route().get_untracked();
        let on_game: bool = cur_route == ROUTE_GAME
            || cur_route == ROUTE_GAME_3D
            || cur_route == ROUTE_WATER
            || cur_route == ROUTE_BLENDER;
        if on_game || app.has_active_animations() {
            let safe_dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
                dt_secs
            } else {
                0.0
            };
            return app
                .step_game_frame(safe_dt)
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0);
        }
        app.get_renderer().get_last_stats().get_frame_hash()
    })
}

/// Resizes the persistent WebAssembly showcase canvas and viewport immediately and re-renders.
///
/// # Arguments
///
/// - `u32` - New logical viewport width in CSS pixels.
/// - `u32` - New logical viewport height in CSS pixels.
/// - `f32` - Active browser `window.devicePixelRatio`.
///
/// # Returns
///
/// - `u64` - Deterministic frame hash produced by the resized render.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_resize(width: u32, height: u32, dpr: f32) -> u64 {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let width_val: u32 = width.max(64);
        let height_val: u32 = height.max(64);
        let scale: f32 = ViewportMetrics::clamp_scale(dpr).clamp(WEB_DPR_MIN, WEB_DPR_MAX);
        let metrics: ViewportMetrics =
            ViewportMetrics::from_logical(f64::from(width_val), f64::from(height_val), scale);
        let phys_w: u32 = metrics.get_physical_width();
        let phys_h: u32 = metrics.get_physical_height();
        WEB_OBSERVED_PHYS_SIZE.with(|cell: &Cell<(u32, u32)>| cell.set((0, 0)));
        let (prev_l, prev_t, _, _, _): (f64, f64, f64, f64, f32) =
            WEB_CACHED_VIEWPORT.with(Cell::get);
        WEB_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
            cell.set((
                prev_l,
                prev_t,
                f64::from(width_val),
                f64::from(height_val),
                scale,
            ));
        });
        WEB_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
        if let Some(win) = window()
            && let Some(doc) = win.document()
            && let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS)
            && let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>()
        {
            if canvas.width() != phys_w {
                canvas.set_width(phys_w);
            }
            if canvas.height() != phys_h {
                canvas.set_height(phys_h);
            }
        }
        app.set_exact_physical_viewport(phys_w, phys_h, scale);
        match app.step_frame() {
            Ok(stats) => {
                web_reset_frame_errors();
                stats.get_frame_hash()
            }
            Err(err) => {
                web_record_frame_error(WEB_ERR_CTX_STEP_FRAME, &err);
                0
            }
        }
    })
}

/// Dispatches a cross-platform `euv://automation/...` protocol URI against `app` and `state` in dev/test builds.
///
/// # Arguments
///
/// - `&mut App` - Live showcase application instance.
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `&str` - Raw `euv://automation/...` protocol URI.
///
/// # Returns
///
/// - `Option<String>` - Serialized `AiSchemaResponse` JSON if `uri` is a valid automation URI.
#[cfg(any(debug_assertions, feature = "devtools", test))]
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn dispatch_automation_uri(
    app: &mut App,
    state: &ShowcaseState,
    uri: &str,
) -> Option<String> {
    let hooks: AiAppHooks = state.build_ai_hooks();
    AiSchemaProtocol::handle_uri_with_hooks(app, uri, Some(&hooks))
}

/// Attaches `window.__euv_automation(json)` and `window.__euv_automation_uri(uri)` when `devtools` is enabled (zero-cost no-op in default production builds).
///
/// # Arguments
///
/// - `&Window` - Active browser or WebView window object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_attach_dev_automation_bridge(win: &Window) {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        let on_json: Closure<dyn FnMut(String) -> String> =
            Closure::wrap(Box::new(|req_json: String| euv_dev_ai_schema(&req_json))
                as Box<dyn FnMut(String) -> String>);
        let _: Result<bool, JsValue> = Reflect::set(
            win.as_ref(),
            &JsValue::from_str(WEB_PROP_EUV_AUTOMATION),
            on_json.as_ref(),
        );
        on_json.forget();
        let on_uri: Closure<dyn FnMut(String) -> String> =
            Closure::wrap(
                Box::new(|uri: String| euv_dev_ai_uri(&uri)) as Box<dyn FnMut(String) -> String>
            );
        let _: Result<bool, JsValue> = Reflect::set(
            win.as_ref(),
            &JsValue::from_str(WEB_PROP_EUV_AUTOMATION_URI),
            on_uri.as_ref(),
        );
        on_uri.forget();
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        let _: &Window = win;
    }
}

/// Executes an AI Schema v1/v2 JSON request against the live WebAssembly showcase when `devtools` is enabled (stripped in default production builds).
///
/// # Arguments
///
/// - `&str` - Serialized `AiSchemaRequest` JSON string.
///
/// # Returns
///
/// - `String` - Serialized `AiSchemaResponse` JSON string.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_dev_ai_schema(request_json: &str) -> String {
    let out: String = WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return String::new(),
        };
        let Some((app, state)) = borrow.as_mut() else {
            return String::new();
        };
        let hooks: AiAppHooks = state.build_ai_hooks();
        AiSchemaProtocol::handle_json_with_hooks(app, request_json, Some(&hooks))
    });
    web_mark_needs_frame();
    out
}

/// Executes a cross-platform `euv://automation/...` protocol URI against the live WebAssembly showcase when `devtools` is enabled (stripped in default production builds).
///
/// # Arguments
///
/// - `&str` - Raw `euv://automation/...` URI string.
///
/// # Returns
///
/// - `String` - Serialized `AiSchemaResponse` JSON string (or empty string if unrecognized).
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_dev_ai_uri(uri: &str) -> String {
    let out: String = WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        let mut borrow: RefMut<'_, Option<(App, ShowcaseState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return String::new(),
        };
        let Some((app, state)) = borrow.as_mut() else {
            return String::new();
        };
        let hooks: AiAppHooks = state.build_ai_hooks();
        AiSchemaProtocol::handle_uri_with_hooks(app, uri, Some(&hooks)).unwrap_or_default()
    });
    web_mark_needs_frame();
    out
}

/// Returns the active route string of the persistent WebAssembly showcase for telemetry.
///
/// # Returns
///
/// - `String` - Current active route path.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_web_current_route() -> String {
    WEB_SHOWCASE_RUNTIME.with(|slot: &RefCell<Option<(App, ShowcaseState)>>| {
        match slot.try_borrow() {
            Ok(guard) => guard
                .as_ref()
                .map(|(_, state): &(App, ShowcaseState)| state.get_route().get_untracked())
                .unwrap_or_default(),
            Err(_) => String::new(),
        }
    })
}

/// Escapes `raw` for safe inclusion inside a JSON string literal.
///
/// # Arguments
///
/// - `&str` - Arbitrary UTF-8 string to escape.
///
/// # Returns
///
/// - `String` - JSON-escaped content without surrounding quotes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn host_json_escape(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            char_item if (char_item as u32) < 0x20 => out.push(' '),
            color_item => out.push(color_item),
        }
    }
    out
}

/// Enqueues a raw JSON command object for the external MiniApp/QuickApp/Wearable JS host bridge.
///
/// # Arguments
///
/// - `String` - Serialized JSON object string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn host_push_command_json(cmd_json: String) {
    HOST_OUTBOUND_COMMANDS.with(|queue: &RefCell<Vec<String>>| {
        if let Ok(mut borrow) = queue.try_borrow_mut() {
            borrow.push(cmd_json);
        }
    });
}

/// Captures core `NATIVE_ACTION_*` bridge requests into the JSON host command queue for non-DOM JS runtimes.
///
/// # Arguments
///
/// - `&str` - Canonical `NATIVE_ACTION_*` kind.
/// - `&str` - Primary action argument.
/// - `&str` - Secondary action argument.
///
/// # Returns
///
/// - `bool` - `true` when queued for the external host bridge.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn host_native_action_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
    if kind == NATIVE_ACTION_CLIPBOARD {
        let escaped: String = host_json_escape(arg2);
        host_push_command_json(format!(
            "{{\"kind\":\"{HOST_CMD_SET_CLIPBOARD}\",\"value\":\"{escaped}\"}}"
        ));
        return true;
    }
    if kind == NATIVE_ACTION_IME {
        let enabled: bool = arg1 == WEB_IME_ACTION_SHOW;
        let rect_escaped: String = host_json_escape(arg2);
        host_push_command_json(format!(
            "{{\"kind\":\"{HOST_CMD_SHOW_KEYBOARD}\",\"enabled\":{enabled},\"rect\":\"{rect_escaped}\"}}"
        ));
        return true;
    }
    if kind == NATIVE_ACTION_HAPTIC {
        host_push_command_json(format!("{{\"kind\":\"{HOST_CMD_VIBRATE_SHORT}\"}}"));
        return true;
    }
    if kind == NATIVE_ACTION_OPEN_URL {
        if !SystemCapabilities::is_valid_external_url(arg1) {
            return false;
        }
        let escaped: String = host_json_escape(arg1.trim());
        host_push_command_json(format!(
            "{{\"kind\":\"{HOST_CMD_OPEN_URL}\",\"url\":\"{escaped}\"}}"
        ));
        return true;
    }
    if kind == NATIVE_ACTION_TOAST || kind == NATIVE_ACTION_NOTIFY {
        let msg: &str = if !arg2.is_empty() { arg2 } else { arg1 };
        let escaped: String = host_json_escape(msg);
        host_push_command_json(format!(
            "{{\"kind\":\"{HOST_CMD_SHOW_TOAST}\",\"message\":\"{escaped}\"}}"
        ));
        return true;
    }
    if kind == NATIVE_ACTION_FULLSCREEN {
        let enabled: bool = arg1 == WEB_FS_ACTION_ON;
        host_push_command_json(format!(
            "{{\"kind\":\"{HOST_CMD_SET_FULLSCREEN}\",\"enabled\":{enabled}}}"
        ));
        return true;
    }
    if kind == NATIVE_ACTION_EXIT {
        host_push_command_json(format!(
            "{{\"kind\":\"{HOST_CMD_NAVIGATE_BACK}\",\"delta\":1}}"
        ));
        return true;
    }
    let k_esc: String = host_json_escape(kind);
    let a1_esc: String = host_json_escape(arg1);
    let a2_esc: String = host_json_escape(arg2);
    host_push_command_json(format!(
        "{{\"kind\":\"{k_esc}\",\"arg1\":\"{a1_esc}\",\"arg2\":\"{a2_esc}\"}}"
    ));
    true
}

/// Marks the active zero-DOM canvas host runtime dirty so the next `euv_host_step` rasterizes an updated frame.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn host_mark_dirty() {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some(runtime_ref) = borrow.as_mut()
        {
            runtime_ref.set_dirty(true);
        }
    });
}

/// Computes and stores the tightest physical pixel bounding box from `app.last_frame_damage()` onto `rt`.
///
/// # Arguments
///
/// - `&mut HostCanvasRuntime` - Active zero-DOM host runtime.
/// - `bool` - When `true`, forces full framebuffer damage bounds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn host_sync_dirty_rect(runtime_ref: &mut HostCanvasRuntime, force_full: bool) {
    let (phys_w, phys_h): (u32, u32) = runtime_ref
        .get_app()
        .get_renderer()
        .framebuffer()
        .map(|target_framebuffer: &Framebuffer| {
            (
                target_framebuffer.get_width(),
                target_framebuffer.get_height(),
            )
        })
        .unwrap_or((0, 0));
    if phys_w == 0 || phys_h == 0 {
        runtime_ref
            .set_dirty_x(0)
            .set_dirty_y(0)
            .set_dirty_w(0)
            .set_dirty_h(0);
        return;
    }
    let damage: DamageRegion = runtime_ref.get_app().last_frame_damage();
    if force_full || runtime_ref.get_force_full_dirty() || damage.get_full_damage() {
        runtime_ref
            .set_force_full_dirty(false)
            .set_dirty_x(0)
            .set_dirty_y(0)
            .set_dirty_w(phys_w)
            .set_dirty_h(phys_h);
        return;
    }
    let rects: Vec<PixelDirtyRect> =
        NativeGpuDriver::damage_region_to_pixel_dirty_rects(damage, phys_w, phys_h);
    if rects.is_empty() {
        runtime_ref
            .set_dirty_x(0)
            .set_dirty_y(0)
            .set_dirty_w(phys_w)
            .set_dirty_h(phys_h);
        return;
    }
    let mut min_x: u32 = phys_w;
    let mut min_y: u32 = phys_h;
    let mut max_x: u32 = 0;
    let mut max_y: u32 = 0;
    for rect in rects.iter() {
        let rx: u32 = rect.get_x();
        let ry: u32 = rect.get_y();
        let rx2: u32 = rx.saturating_add(rect.get_width()).min(phys_w);
        let ry2: u32 = ry.saturating_add(rect.get_height()).min(phys_h);
        if rx < min_x {
            min_x = rx;
        }
        if ry < min_y {
            min_y = ry;
        }
        if rx2 > max_x {
            max_x = rx2;
        }
        if ry2 > max_y {
            max_y = ry2;
        }
    }
    if max_x <= min_x || max_y <= min_y {
        runtime_ref
            .set_dirty_x(0)
            .set_dirty_y(0)
            .set_dirty_w(phys_w)
            .set_dirty_h(phys_h);
    } else {
        runtime_ref
            .set_dirty_x(min_x)
            .set_dirty_y(min_y)
            .set_dirty_w(max_x - min_x)
            .set_dirty_h(max_y - min_y);
    }
}

/// Initializes the zero-DOM WebAssembly canvas host runtime for Mini-Programs, QuickApps, and WASM Wearables.
///
/// # Arguments
///
/// - `u32` - Host platform category (`1` = `MiniApp`, `2` = `QuickApp`, `3` = `Wearable`).
/// - `&str` - Canonical vendor identifier (e.g. `"wechat"`, `"alliance"`, `"vivo-watch"`).
/// - `u32` - Initial logical viewport width in dp.
/// - `u32` - Initial logical viewport height in dp.
/// - `f32` - Active display pixel ratio (`>= 0.5`).
/// - `f32` - Top safe-area / capsule inset in logical dp.
/// - `f32` - Bottom safe-area inset in logical dp.
///
/// # Returns
///
/// - `u64` - Initial deterministic rendered frame hash (`0` on failure).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_init(
    host_kind: u32,
    vendor: &str,
    logical_w: u32,
    logical_h: u32,
    dpr: f32,
    safe_top: f32,
    safe_bottom: f32,
) -> u64 {
    let platform_kind: PlatformKind = match host_kind {
        2 => PlatformKind::QuickApp,
        3 => PlatformKind::Wearable,
        _ => PlatformKind::MiniApp,
    };
    let clean_w: u32 = logical_w.max(HOST_MIN_VIEWPORT_DIM);
    let clean_h: u32 = logical_h.max(HOST_MIN_VIEWPORT_DIM);
    let clean_dpr: f32 = if dpr.is_finite() && dpr > 0.0 {
        dpr.clamp(0.5, 4.5)
    } else {
        2.0
    };
    let safe_area: SafeAreaInsets = SafeAreaInsets::new(
        if safe_top.is_finite() {
            safe_top.max(0.0)
        } else {
            0.0
        },
        0.0,
        if safe_bottom.is_finite() {
            safe_bottom.max(0.0)
        } else {
            0.0
        },
        0.0,
    );
    HOST_OUTBOUND_COMMANDS.with(|queue: &RefCell<Vec<String>>| {
        if let Ok(mut borrow) = queue.try_borrow_mut() {
            borrow.clear();
        }
    });
    SystemCapabilities::register_native_action_bridge(host_native_action_bridge);
    Context::register_frame_wakeup(host_mark_dirty);
    match create_showcase_app_for_platform_with_viewport(
        platform_kind,
        RenderMode::Software,
        clean_w,
        clean_h,
        clean_dpr,
        safe_area,
    ) {
        Ok((mut app, state)) => {
            app.get_mut_renderer()
                .get_mut_software()
                .set_font_provider(NativeSystemFont::system());
            let hash: u64 = app
                .step_frame()
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0);
            let vendor_name: String = if vendor.trim().is_empty() {
                HOST_DEFAULT_VENDOR.to_string()
            } else {
                vendor.trim().to_string()
            };
            let mut runtime: HostCanvasRuntime = HostCanvasRuntime {
                app,
                state,
                touch_tracker: TouchPointerTracker::default(),
                vendor: vendor_name,
                platform_kind,
                logical_width: clean_w,
                logical_height: clean_h,
                dpr: clean_dpr,
                paused: false,
                ambient: false,
                dirty: false,
                force_full_dirty: true,
                dirty_x: 0,
                dirty_y: 0,
                dirty_w: 0,
                dirty_h: 0,
                frame_count: 1,
                last_frame_hash: hash,
                crown_remainder: 0.0,
            };
            host_sync_dirty_rect(&mut runtime, true);
            HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
                if let Ok(mut borrow) = slot.try_borrow_mut() {
                    *borrow = Some(runtime);
                }
            });
            hash
        }
        Err(_) => 0,
    }
}

/// Advances animations and rasterizes a new software RGBA8 frame only when dirty, animating, or forced.
///
/// # Arguments
///
/// - `f32` - Elapsed seconds since the previous frame tick.
/// - `bool` - When `true`, forces a full-viewport rasterization even if idle.
///
/// # Returns
///
/// - `u32` - `1` when new pixels were rasterized into linear memory; `0` when skipped for 0% idle CPU.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_step(dt_secs: f32, force_render: bool) -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return 0;
        };
        if runtime_ref.get_paused() && !force_render {
            return 0;
        }
        let dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
            dt_secs.clamp(WEB_RAF_MIN_DT_SECS, WEB_RAF_MAX_STEP_SECS)
        } else {
            1.0 / WEB_RAF_MEASURED_HZ.with(Cell::get).max(1.0)
        };
        let async_loaded: bool = runtime_ref.get_state().poll_async_loads();
        if runtime_ref.get_app().is_guest_hot_swap_active() {
            let swap_gen: u64 = runtime_ref.get_app().guest_swap_generation();
            let sync_now: GuestUpdaterSyncState =
                runtime_ref.get_state().build_guest_updater_sync_state();
            let should_push: bool = WEB_LAST_GUEST_UPDATER_SYNC.with(
                |cell: &RefCell<Option<(u64, GuestUpdaterSyncState)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        let same_entry: bool = guard.as_ref().is_some_and(
                            |(gen_id, prev): &(u64, GuestUpdaterSyncState)| {
                                *gen_id == swap_gen && prev == &sync_now
                            },
                        );
                        if !same_entry {
                            *guard = Some((swap_gen, sync_now.clone()));
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                },
            );
            if should_push {
                let _: bool = runtime_ref.get_mut_app().push_guest_updater_sync(&sync_now);
            }
        } else {
            WEB_LAST_GUEST_UPDATER_SYNC.with(
                |cell: &RefCell<Option<(u64, GuestUpdaterSyncState)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut()
                        && guard.is_some()
                    {
                        *guard = None;
                    }
                },
            );
        }
        let cur_route: String = runtime_ref.get_state().get_route().get_untracked();
        let on_2d_or_3d_game: bool = cur_route == ROUTE_GAME || cur_route == ROUTE_GAME_3D;
        let on_game: bool =
            on_2d_or_3d_game || cur_route == ROUTE_WATER || cur_route == ROUTE_BLENDER;
        let animating: bool = runtime_ref.get_app().has_active_animations();
        let host_needs_frame: bool = force_render
            || async_loaded
            || runtime_ref.get_dirty()
            || runtime_ref.get_app().has_pending_work()
            || !runtime_ref.get_app().is_idle()
            || Context::is_frame_needed();
        let active_motion: bool = on_game || animating;
        let needs_frame: bool = host_needs_frame || active_motion;
        if !needs_frame {
            return 0;
        }
        let step_with_dt: bool = active_motion || !runtime_ref.get_app().is_idle();
        let res: Result<FrameStats, PlatformError> = if step_with_dt {
            runtime_ref.get_mut_app().step_game_frame(dt)
        } else {
            runtime_ref.get_mut_app().step_frame()
        };
        match res {
            Ok(stats) => {
                runtime_ref.set_dirty(false);
                runtime_ref.set_frame_count(runtime_ref.get_frame_count().saturating_add(1));
                runtime_ref.set_last_frame_hash(stats.get_frame_hash());
                host_sync_dirty_rect(runtime_ref, force_render);
                1
            }
            Err(_) => 0,
        }
    })
}

/// Returns the byte pointer to the current RGBA8 framebuffer inside WASM linear memory for zero-copy JS upload.
///
/// # Returns
///
/// - `u32` - Byte offset into `wasmMemory.buffer` (`0` when uninitialized).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_framebuffer_ptr() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().and_then(|runtime_ref: &HostCanvasRuntime| {
                    runtime_ref.get_app().get_renderer().framebuffer().map(
                        |target_framebuffer: &Framebuffer| {
                            target_framebuffer.get_pixels().as_ptr() as usize as u32
                        },
                    )
                })
            })
            .unwrap_or(0)
    })
}

/// Returns the byte length of the current RGBA8 framebuffer (`width * height * 4`).
///
/// # Returns
///
/// - `u32` - Buffer size in bytes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_framebuffer_len() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().and_then(|runtime_ref: &HostCanvasRuntime| {
                    runtime_ref.get_app().get_renderer().framebuffer().map(
                        |target_framebuffer: &Framebuffer| {
                            target_framebuffer.get_pixels().len() as u32
                        },
                    )
                })
            })
            .unwrap_or(0)
    })
}

/// Returns the physical pixel width of the current RGBA8 framebuffer.
///
/// # Returns
///
/// - `u32` - Physical width in pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_framebuffer_width() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().and_then(|runtime_ref: &HostCanvasRuntime| {
                    runtime_ref
                        .get_app()
                        .get_renderer()
                        .framebuffer()
                        .map(Framebuffer::get_width)
                })
            })
            .unwrap_or(0)
    })
}

/// Returns the physical pixel height of the current RGBA8 framebuffer.
///
/// # Returns
///
/// - `u32` - Physical height in pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_framebuffer_height() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().and_then(|runtime_ref: &HostCanvasRuntime| {
                    runtime_ref
                        .get_app()
                        .get_renderer()
                        .framebuffer()
                        .map(Framebuffer::get_height)
                })
            })
            .unwrap_or(0)
    })
}

/// Returns the physical pixel X origin of the latest rendered dirty rectangle.
///
/// # Returns
///
/// - `u32` - Dirty rectangle X coordinate in physical pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_dirty_x() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(HostCanvasRuntime::get_dirty_x)
            })
            .unwrap_or(0)
    })
}

/// Returns the physical pixel Y origin of the latest rendered dirty rectangle.
///
/// # Returns
///
/// - `u32` - Dirty rectangle Y coordinate in physical pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_dirty_y() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(HostCanvasRuntime::get_dirty_y)
            })
            .unwrap_or(0)
    })
}

/// Returns the physical pixel width of the latest rendered dirty rectangle.
///
/// # Returns
///
/// - `u32` - Dirty rectangle width in physical pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_dirty_w() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(HostCanvasRuntime::get_dirty_w)
            })
            .unwrap_or(0)
    })
}

/// Returns the physical pixel height of the latest rendered dirty rectangle.
///
/// # Returns
///
/// - `u32` - Dirty rectangle height in physical pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_dirty_h() -> u32 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(HostCanvasRuntime::get_dirty_h)
            })
            .unwrap_or(0)
    })
}

/// Dispatches a touch event from MiniApp, QuickApp, or Wearable JS into EUV via `TouchPointerTracker`.
///
/// # Arguments
///
/// - `i32` - Touch phase (`0` = down, `1` = move, `2` = up, `3` = cancel).
/// - `i32` - Touch contact identifier.
/// - `f32` - Logical X coordinate in dp.
/// - `f32` - Logical Y coordinate in dp.
///
/// # Returns
///
/// - `bool` - `true` when dispatched to an active runtime.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_touch(phase: i32, pointer_id: i32, logical_x: f32, logical_y: f32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        let android_action: i32 = match phase {
            0 => ANDROID_ACTION_DOWN,
            1 => ANDROID_ACTION_MOVE,
            2 => ANDROID_ACTION_UP,
            _ => ANDROID_ACTION_CANCEL,
        };
        let pos_x: f32 = if logical_x.is_finite() {
            logical_x
        } else {
            0.0
        };
        let pos_y: f32 = if logical_y.is_finite() {
            logical_y
        } else {
            0.0
        };
        let events: Vec<WindowEvent> = runtime_ref.get_mut_touch_tracker().handle_android_motion(
            wid,
            android_action,
            0,
            &[(pointer_id, pos_x, pos_y)],
        );
        for ui_event in events {
            runtime_ref.get_mut_app().dispatch_window_event(ui_event);
        }
        runtime_ref.set_dirty(true);
        true
    })
}

/// Dispatches a pointer-positioned scroll delta (wheel or gesture scroll) into the active host runtime.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate in dp.
/// - `f32` - Logical Y coordinate in dp.
/// - `f32` - Horizontal scroll delta in logical dp.
/// - `f32` - Vertical scroll delta in logical dp.
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_scroll(logical_x: f32, logical_y: f32, dx: f32, dy: f32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(logical_x, logical_y),
            ));
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        runtime_ref.set_dirty(true);
        true
    })
}

/// Resizes the zero-DOM canvas host viewport and triggers a full redraw on the next step.
///
/// # Arguments
///
/// - `u32` - Updated logical viewport width in dp.
/// - `u32` - Updated logical viewport height in dp.
/// - `f32` - Updated display pixel ratio.
///
/// # Returns
///
/// - `bool` - `true` when applied.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_resize(logical_w: u32, logical_h: u32, dpr: f32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let width_val: u32 = logical_w.max(HOST_MIN_VIEWPORT_DIM);
        let height_val: u32 = logical_h.max(HOST_MIN_VIEWPORT_DIM);
        let scale: f32 = if dpr.is_finite() && dpr > 0.0 {
            dpr.clamp(0.5, 4.5)
        } else {
            runtime_ref.get_dpr()
        };
        if width_val == runtime_ref.get_logical_width()
            && height_val == runtime_ref.get_logical_height()
            && (scale - runtime_ref.get_dpr()).abs() <= 0.005
        {
            return false;
        }
        let phys_width: u32 = ((width_val as f64) * (scale as f64)).round().max(1.0) as u32;
        let phys_height: u32 = ((height_val as f64) * (scale as f64)).round().max(1.0) as u32;
        runtime_ref
            .set_logical_width(width_val)
            .set_logical_height(height_val)
            .set_dpr(scale)
            .set_dirty(true)
            .set_force_full_dirty(true);
        runtime_ref
            .get_mut_app()
            .set_exact_physical_viewport(phys_width, phys_height, scale);
        true
    })
}

/// Updates safe-area / capsule / circular watch insets on the active zero-DOM canvas host.
///
/// # Arguments
///
/// - `f32` - Top safe inset in logical dp.
/// - `f32` - Right safe inset in logical dp.
/// - `f32` - Bottom safe inset in logical dp.
/// - `f32` - Left safe inset in logical dp.
///
/// # Returns
///
/// - `bool` - `true` when applied.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_safe_area(top: f32, right: f32, bottom: f32, left: f32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        let safe: SafeAreaInsets =
            SafeAreaInsets::new(top.max(0.0), right.max(0.0), bottom.max(0.0), left.max(0.0));
        if runtime_ref
            .get_app()
            .get_context()
            .get_safe_area()
            .get_untracked()
            == safe
        {
            return false;
        }
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(SystemEvent::SafeAreaChanged(safe)));
        runtime_ref.set_dirty(true).set_force_full_dirty(true);
        true
    })
}

/// Translates host lifecycle transitions (`onLaunch`, `onShow`, `onHide`, `onUnload`, `onBackPress`) into EUV events.
///
/// # Arguments
///
/// - `i32` - Lifecycle tag (`1` = launch, `2` = show, `3` = hide/freeze, `4` = unload/destroy, `5` = back press).
/// - `&str` - Optional deep-link URI or query payload.
///
/// # Returns
///
/// - `bool` - For `5` (`onBackPress`), `true` when EUV consumed back navigation; otherwise `true` when applied.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_lifecycle(tag: i32, payload: &str) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        match tag {
            1 => {
                runtime_ref.set_paused(false).set_dirty(true);
                if !payload.trim().is_empty() {
                    runtime_ref
                        .get_mut_app()
                        .dispatch_window_event(WindowEvent::System(SystemEvent::DeepLink(
                            payload.trim().to_string(),
                        )));
                }
                true
            }
            2 => {
                runtime_ref
                    .set_paused(false)
                    .set_dirty(true)
                    .set_force_full_dirty(true);
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Appear));
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
                if !payload.trim().is_empty() {
                    runtime_ref
                        .get_mut_app()
                        .dispatch_window_event(WindowEvent::System(SystemEvent::DeepLink(
                            payload.trim().to_string(),
                        )));
                }
                true
            }
            3 => {
                runtime_ref.set_paused(true);
                let cancels: Vec<WindowEvent> = runtime_ref
                    .get_mut_touch_tracker()
                    .cancel_all_on_focus_loss(wid);
                for ui_event in cancels {
                    runtime_ref.get_mut_app().dispatch_window_event(ui_event);
                }
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Disappear));
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Background));
                true
            }
            4 => {
                runtime_ref.set_paused(true);
                let cancels: Vec<WindowEvent> = runtime_ref
                    .get_mut_touch_tracker()
                    .cancel_all_on_focus_loss(wid);
                for dispatched_event in cancels {
                    runtime_ref
                        .get_mut_app()
                        .dispatch_window_event(dispatched_event);
                }
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Terminate));
                true
            }
            5 => {
                let dismissed_overlay: bool = EuvOverlayStack::dismiss_all() > 0;
                let exited_fs: bool = if runtime_ref.get_app().is_immersive_fullscreen()
                    || EuvFullscreenContext::is_active()
                    || EuvOverlayStack::has_fullscreen()
                {
                    let _: usize = EuvFullscreenContext::sync_external_exit();
                    runtime_ref.get_mut_app().set_immersive_fullscreen(false);
                    true
                } else {
                    false
                };
                let cur_route: String = runtime_ref.get_state().get_route().get_untracked();
                let popped_route: bool =
                    if !dismissed_overlay && !exited_fs && cur_route != ROUTE_OVERVIEW {
                        let _: bool = runtime_ref
                            .get_state()
                            .get_route()
                            .set_if_changed(ROUTE_OVERVIEW.to_string());
                        true
                    } else {
                        false
                    };
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
                    ));
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::BackPressed));
                runtime_ref.set_dirty(true);
                let closed_modal_or_fs: bool = dismissed_overlay || exited_fs;
                closed_modal_or_fs || popped_route
            }
            _ => false,
        }
    })
}

/// Dispatches UTF-8 IME text input (and optional Enter confirm) from a host `<input>` proxy.
///
/// # Arguments
///
/// - `&str` - Committed UTF-8 text chunk.
/// - `bool` - When `true`, also dispatches `KeyCode::Enter`.
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_ime(text: &str, confirmed: bool) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        if !text.is_empty() {
            runtime_ref
                .get_mut_app()
                .dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit(text.to_string())));
            runtime_ref
                .get_mut_app()
                .dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
        }
        if confirmed {
            runtime_ref
                .get_mut_app()
                .dispatch_window_event(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
                ));
        }
        runtime_ref.set_dirty(true);
        true
    })
}

/// Dispatches a logical key press (e.g. `"Enter"`, `"Backspace"`, `"Escape"`, `"Tab"`, `"ArrowDown"`) into the host runtime.
///
/// # Arguments
///
/// - `&str` - Key identifier string.
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_key(key: &str) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        let code: KeyCode = match key {
            WEB_KEY_ENTER => KeyCode::Enter,
            WEB_KEY_BACKSPACE => KeyCode::Backspace,
            WEB_KEY_DELETE => KeyCode::Delete,
            WEB_KEY_ESCAPE => KeyCode::Escape,
            WEB_KEY_TAB => KeyCode::Tab,
            WEB_KEY_SPACE => KeyCode::Space,
            WEB_KEY_ARROW_LEFT => KeyCode::ArrowLeft,
            WEB_KEY_ARROW_RIGHT => KeyCode::ArrowRight,
            WEB_KEY_ARROW_UP => KeyCode::ArrowUp,
            WEB_KEY_ARROW_DOWN => KeyCode::ArrowDown,
            other => other
                .chars()
                .next()
                .map(KeyCode::Character)
                .unwrap_or(KeyCode::Unknown),
        };
        let window_event: WindowEvent =
            WindowEvent::KeyDown(wid, KeyEvent::new(code, Modifiers::default(), false));
        runtime_ref
            .get_state()
            .get_game_host()
            .ingest_event(&window_event);
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(window_event);
        runtime_ref.set_dirty(true);
        true
    })
}

/// Switches the active host runtime Light/Dark theme mode.
///
/// # Arguments
///
/// - `bool` - `true` for Dark mode, `false` for Light mode.
///
/// # Returns
///
/// - `bool` - `true` when applied.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_theme(is_dark: bool) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        let theme: ThemeMode = if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let system_theme: ThemeMode = runtime_ref
            .get_app()
            .get_context()
            .get_theme_mode()
            .get_untracked();
        if system_theme == theme {
            return false;
        }
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::ThemeChanged(wid, theme));
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(SystemEvent::ThemeChanged(theme)));
        runtime_ref.set_dirty(true).set_force_full_dirty(true);
        true
    })
}

/// Forwards a host memory pressure level (`>= 10` critical, `> 0` warning, `0` normal) into EUV.
///
/// # Arguments
///
/// - `i32` - Vendor memory pressure level.
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_memory_warning(level: i32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let pressure: MemoryPressure = MiniAppPlatform::memory_level_to_pressure(level);
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(SystemEvent::MemoryWarning(pressure)));
        runtime_ref.set_dirty(true);
        true
    })
}

/// Forwards host soft-keyboard height changes in logical dp into EUV.
///
/// # Arguments
///
/// - `f32` - Keyboard height in logical dp (`0.0` when hidden).
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_keyboard_height(height_dp: f32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let height_val: f32 = if height_dp.is_finite() {
            height_dp.max(0.0)
        } else {
            0.0
        };
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(
                SystemEvent::KeyboardVisibilityChanged {
                    visible: height_val > 0.0,
                    height: height_val,
                },
            ));
        runtime_ref.set_dirty(true);
        true
    })
}

/// Forwards host network reachability updates (`"wifi"`, `"cellular"`, `"offline"`, `"none"`, etc.) into EUV.
///
/// # Arguments
///
/// - `&str` - Network status label from host runtime.
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_network(status: &str) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let lower: String = status.trim().to_ascii_lowercase();
        let net: NetworkStatus = if lower == HOST_NET_NONE || lower == HOST_NET_OFFLINE {
            NetworkStatus::Offline
        } else if lower == HOST_NET_WIFI {
            NetworkStatus::Wifi
        } else if lower == HOST_NET_CELLULAR || lower.ends_with('g') {
            NetworkStatus::Cellular
        } else {
            NetworkStatus::Unknown
        };
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(SystemEvent::NetworkStatusChanged(net)));
        runtime_ref.set_dirty(true);
        true
    })
}

/// Dispatches rotary crown / rotating bezel detents from smartwatch hosts (BlueOS, Vela, Zepp OS).
///
/// # Arguments
///
/// - `f32` - Signed detent delta (positive scrolls down / forward).
/// - `i32` - Crown mode (`0` = scroll, `1` = focus step, `2` = directional step).
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_crown(detents: f32, mode: i32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        if !detents.is_finite() || detents.abs() < 1e-4 {
            return false;
        }
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        let cx: f32 = (runtime_ref.get_logical_width() as f32) * 0.5;
        let cy: f32 = (runtime_ref.get_logical_height() as f32) * 0.5;
        match mode {
            1 | 2 => {
                let total: f32 = runtime_ref.get_crown_remainder() + detents;
                let steps: i32 = total.trunc() as i32;
                runtime_ref.set_crown_remainder(total - (steps as f32));
                for _ in 0..steps.unsigned_abs() {
                    let (code, shift): (KeyCode, bool) = if mode == 1 {
                        (KeyCode::Tab, steps < 0)
                    } else if steps > 0 {
                        (KeyCode::ArrowDown, false)
                    } else {
                        (KeyCode::ArrowUp, false)
                    };
                    let mods: Modifiers = Modifiers::new(shift, false, false, false);
                    runtime_ref
                        .get_mut_app()
                        .dispatch_window_event(WindowEvent::KeyDown(
                            wid,
                            KeyEvent::new(code, mods, false),
                        ));
                }
            }
            _ => {
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::PointerMove(
                        wid,
                        PointerEvent::mouse(cx, cy),
                    ));
                let dy: f32 = detents * WEARABLE_CROWN_PIXELS_PER_DETENT;
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            }
        }
        runtime_ref.set_dirty(true);
        true
    })
}

/// Switches wearable Always-On Display (1Hz ambient) mode on or off.
///
/// # Arguments
///
/// - `bool` - `true` when entering burn-in-safe 1Hz AOD ambient mode.
///
/// # Returns
///
/// - `bool` - `true` when applied.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_ambient(is_ambient: bool) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        runtime_ref.set_ambient(is_ambient).set_dirty(true);
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(SystemEvent::LowPowerModeChanged(
                is_ambient,
            )));
        true
    })
}

/// Dispatches normalized wearable wrist/button hardware gestures into EUV.
///
/// # Arguments
///
/// - `i32` - Gesture tag (`0`=WristRaise, `1`=WristLower, `2`=PalmCover, `3`=DoublePinch, `4`=SideButtonPress).
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_hardware_gesture(gesture_tag: i32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let wid: WindowId = runtime_ref.get_app().get_window_state().get_id();
        match gesture_tag {
            0 => {
                runtime_ref
                    .set_paused(false)
                    .set_ambient(false)
                    .set_dirty(true);
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
                true
            }
            1 => {
                runtime_ref.set_ambient(true).set_dirty(true);
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::LowPowerModeChanged(
                        true,
                    )));
                true
            }
            2 => {
                runtime_ref.set_paused(true).set_ambient(false);
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::Background));
                true
            }
            3 => {
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
                    ));
                runtime_ref.set_dirty(true);
                true
            }
            4 => {
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
                    ));
                runtime_ref
                    .get_mut_app()
                    .dispatch_window_event(WindowEvent::System(SystemEvent::BackPressed));
                runtime_ref.set_dirty(true);
                true
            }
            _ => false,
        }
    })
}

/// Forwards 6-DOF accelerometer/gyroscope samples from MiniApp, QuickApp, or Wearable sensor bridges into EUV.
///
/// # Arguments
///
/// - `f32` - Acceleration X (`m/s^2`).
/// - `f32` - Acceleration Y (`m/s^2`).
/// - `f32` - Acceleration Z (`m/s^2`).
/// - `f32` - Gyroscope angular rate X (`rad/s`).
/// - `f32` - Gyroscope angular rate Y (`rad/s`).
/// - `f32` - Gyroscope angular rate Z (`rad/s`).
///
/// # Returns
///
/// - `bool` - `true` when dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_device_motion(ax: f32, ay: f32, az: f32, gx: f32, gy: f32, gz: f32) -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return false;
        };
        let sample: DeviceMotionSample = DeviceMotionSample::from_vectors(
            [ax, ay, az],
            [0.0, 0.0, 0.0],
            [gx, gy, gz],
            [0.0, 0.0, 0.0],
            0,
            true,
        );
        runtime_ref
            .get_mut_app()
            .dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
        runtime_ref.set_dirty(true);
        true
    })
}

/// Navigates the zero-DOM canvas host showcase to `route` and immediately renders an updated frame.
///
/// # Arguments
///
/// - `&str` - Target showcase route path (e.g. `"/"`, `"/forms"`, `"/charts"`, `"/water"`).
///
/// # Returns
///
/// - `u64` - Deterministic rendered frame hash.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_navigate(route: &str) -> u64 {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let mut borrow: RefMut<'_, Option<HostCanvasRuntime>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some(runtime_ref) = borrow.as_mut() else {
            return 0;
        };
        let normalized: String =
            resolve_web_hash_route(route, Some(runtime_ref.get_state().get_dynamic_hub()));
        if runtime_ref.get_app().is_guest_hot_swap_active() {
            let _: bool = runtime_ref
                .get_mut_app()
                .push_guest_custom_event(GUEST_CHANNEL_NAVIGATE, normalized.as_bytes().to_vec());
        } else {
            let _: bool = runtime_ref
                .get_state()
                .get_route()
                .set_if_changed(normalized);
        }
        runtime_ref.set_force_full_dirty(true);
        match runtime_ref.get_mut_app().step_frame() {
            Ok(stats) => {
                runtime_ref.set_dirty(false);
                runtime_ref.set_frame_count(runtime_ref.get_frame_count().saturating_add(1));
                runtime_ref.set_last_frame_hash(stats.get_frame_hash());
                host_sync_dirty_rect(runtime_ref, true);
                stats.get_frame_hash()
            }
            Err(_) => 0,
        }
    })
}

/// Returns the active route path of the zero-DOM canvas host runtime.
///
/// # Returns
///
/// - `String` - Active route string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_current_route() -> String {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(|runtime_ref: &HostCanvasRuntime| {
                    runtime_ref.get_state().get_route().get_untracked()
                })
            })
            .unwrap_or_default()
    })
}

/// Drains all queued outbound host bridge commands as a JSON array string.
///
/// # Returns
///
/// - `String` - JSON array of pending host commands (e.g. `"[]"` when empty).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_drain_commands_json() -> String {
    HOST_OUTBOUND_COMMANDS.with(|queue: &RefCell<Vec<String>>| {
        let Ok(mut borrow) = queue.try_borrow_mut() else {
            return "[]".to_string();
        };
        let drained: Vec<String> = take(&mut *borrow);
        format!("[{}]", drained.join(","))
    })
}

/// Returns structured JSON runtime telemetry for MiniApp/QuickApp/Wearable diagnostics and QA.
///
/// # Returns
///
/// - `String` - JSON object describing vendor, platform, route, dimensions, frame count, and dirty rect.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_stats_json() -> String {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        let Ok(guard) = slot.try_borrow() else {
            return "{}".to_string();
        };
        let Some(runtime_ref) = guard.as_ref() else {
            return "{}".to_string();
        };
        let vendor: String = host_json_escape(runtime_ref.get_vendor());
        let route: String = host_json_escape(&runtime_ref.get_state().get_route().get_untracked());
        let (pw, ph): (u32, u32) = runtime_ref
            .get_app()
            .get_renderer()
            .framebuffer()
            .map(|target_framebuffer: &Framebuffer| (target_framebuffer.get_width(), target_framebuffer.get_height()))
            .unwrap_or((0, 0));
        format!(
            "{{\"vendor\":\"{vendor}\",\"platform\":\"{:?}\",\"route\":\"{route}\",\"logicalWidth\":{},\"logicalHeight\":{},\"physicalWidth\":{pw},\"physicalHeight\":{ph},\"dpr\":{:.2},\"frames\":{},\"paused\":{},\"ambient\":{},\"dark\":{},\"dirty\":[{},{},{},{}],\"hash\":{}}}",
            runtime_ref.get_platform_kind(),
            runtime_ref.get_logical_width(),
            runtime_ref.get_logical_height(),
            runtime_ref.get_dpr(),
            runtime_ref.get_frame_count(),
            runtime_ref.get_paused(),
            runtime_ref.get_ambient(),
            runtime_ref.get_state().get_theme().get_mode().get_untracked() == ThemeMode::Dark,
            runtime_ref.get_dirty_x(),
            runtime_ref.get_dirty_y(),
            runtime_ref.get_dirty_w(),
            runtime_ref.get_dirty_h(),
            runtime_ref.get_last_frame_hash(),
        )
    })
}

/// Returns whether the zero-DOM canvas host runtime is currently paused (background freeze / screen off).
///
/// # Returns
///
/// - `bool` - `true` when paused.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_is_paused() -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(HostCanvasRuntime::get_paused)
            })
            .unwrap_or(true)
    })
}

/// Returns whether the zero-DOM canvas host runtime currently needs another frame (dirty state, active animation, or live interactive game/water viewport).
///
/// # Returns
///
/// - `bool` - `true` when the JS host bridge should schedule another animation frame; `false` when safe to park at 0 rAF/s.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_needs_frame() -> bool {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<HostCanvasRuntime>>| {
                guard.as_ref().map(|runtime_ref: &HostCanvasRuntime| {
                    if runtime_ref.get_paused() {
                        return false;
                    }
                    let has_game: bool =
                        WEB_GAME_BOUNDS_SCRATCH.with(|scratch_cell: &RefCell<Vec<Rect>>| {
                            if let Ok(mut scratch) = scratch_cell.try_borrow_mut() {
                                showcase_has_active_game_viewport(
                                    runtime_ref.get_app(),
                                    runtime_ref.get_state(),
                                    &mut scratch,
                                )
                            } else {
                                false
                            }
                        });
                    runtime_ref.get_dirty()
                        || runtime_ref.get_app().has_pending_work()
                        || runtime_ref.get_app().has_active_animations()
                        || !runtime_ref.get_app().is_idle()
                        || Context::is_frame_needed()
                        || has_game
                })
            })
            .unwrap_or(false)
    })
}

/// Destroys the active zero-DOM canvas host runtime and releases its framebuffer and command queue.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn euv_host_destroy() {
    HOST_CANVAS_RUNTIME.with(|slot: &RefCell<Option<HostCanvasRuntime>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut() {
            *borrow = None;
        }
    });
    HOST_OUTBOUND_COMMANDS.with(|queue: &RefCell<Vec<String>>| {
        if let Ok(mut borrow) = queue.try_borrow_mut() {
            borrow.clear();
        }
    });
}
