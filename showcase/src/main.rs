#[cfg(test)]
#[path = "../tests/binary/mod.rs"]
mod tests;

#[cfg(all(test, unix))]
use std::os::unix::ffi::OsStringExt;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
#[cfg(test)]
use std::{
    cell::{Cell, RefCell},
    fs,
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{self, Command, Output},
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};
use std::{
    env,
    error::Error,
    ffi::OsString,
    io::{self, Write, stdout},
    thread::sleep,
    time::{Duration, Instant},
};

#[cfg(test)]
use euv::{
    AppConfig, Framebuffer, HeadlessPlatform, NodeId, PlatformBackend, PlatformCapabilities,
    PlatformKind, RawWindowHandle, ReactiveRuntime, RenderConfig, SystemEvent, ThemeMode,
    WindowCommand, WindowConfig, WindowController, WindowEvent, WindowId, WindowState,
};
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
use euv_automation::{AiAppHooks, AiSchemaProtocol};
#[cfg(not(target_arch = "wasm32"))]
use euv_showcase::FLAG_CAPTURE_DIR;
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
use euv_showcase::{FLAG_AI_QUERY, FLAG_AI_SCHEMA, FLAG_AI_URI};
use {
    euv::{
        AdaptiveFrameMetrics, AdaptiveRouterSnapshot, App, Context, FrameStats, FrameSubmitOutcome,
        GuestUpdaterSyncState, PanicForensicsRecord, PlatformError, Rect, RenderMode,
    },
    euv_automation::{DEV_AI_INSPECTOR_ADDR, DevAutomationBridge},
    euv_showcase::{
        ENV_AI_INSPECTOR_ADDR, FLAG_HARDWARE, FLAG_HEADLESS, FLAG_HYBRID, FLAG_INTERACTIVE,
        FLAG_SOFTWARE, ShowcaseAdaptiveSyncKey, ShowcaseState,
    },
};

/// Minimum non-zero frame delta in seconds preventing division-by-zero without capping uncapped hardware FPS.
const MAIN_MIN_FRAME_DT_SECS: f32 = 1.0e-6;

/// Diagnostic for an OS argument that cannot be represented exactly as UTF-8.
const MAIN_INVALID_ARGUMENT: &str = "showcase argument is not valid UTF-8";

/// Explicit one-frame native diagnostic mode; normal desktop launches are interactive.
const MAIN_FLAG_SINGLE_FRAME: &str = "--single-frame";

/// Consecutive surface failures tolerated across presentation and recovery waits before returning the backend error.
const MAIN_SURFACE_FAILURE_LIMIT: u32 = 16;

/// Bounded OS-event wait between surface rebuild attempts, in milliseconds.
const MAIN_SURFACE_WAIT_MS: u32 = 16;

#[cfg(test)]
type LaunchAppFactory = Box<dyn FnOnce(RenderMode) -> Result<(App, ShowcaseState), PlatformError>>;

#[cfg(test)]
thread_local! {
    static LAUNCH_ARGUMENTS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static LAUNCH_APP_FACTORY: RefCell<Option<LaunchAppFactory>> = const { RefCell::new(None) };
}

/// Creates a native launch application or uses an explicitly injected deterministic backend.
///
/// # Arguments
///
/// - `RenderMode` - Requested rendering pipeline mode.
///
/// # Returns
///
/// - `Result<(App, ShowcaseState), PlatformError>` - Initialized showcase app and state.
fn create_launch_app(mode: RenderMode) -> Result<(App, ShowcaseState), PlatformError> {
    #[cfg(test)]
    {
        if let Some(factory) = LAUNCH_APP_FACTORY
            .with(|slot: &RefCell<Option<LaunchAppFactory>>| slot.borrow_mut().take())
        {
            return factory(mode);
        }
        ShowcaseState::create_app(true, mode)
    }
    #[cfg(not(test))]
    ShowcaseState::create_app(false, mode)
}

/// Keeps a lost presentation surface from ending the application during resize or foreground restoration.
///
/// # Arguments
///
/// - `&mut App` - Window and event queue to keep responsive while the surface is rebuilt.
/// - `&mut u32` - Consecutive failures since the last successful frame.
/// - `PlatformError` - Failure returned by the platform.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Recovery status or the persistent or non-surface error.
fn recover_showcase_surface(
    app: &mut App,
    failures: &mut u32,
    error: PlatformError,
) -> Result<(), PlatformError> {
    let mut current_error: PlatformError = error;
    loop {
        if !matches!(current_error, PlatformError::SurfaceError(_)) {
            return Err(current_error);
        }
        *failures = failures.saturating_add(1);
        if *failures >= MAIN_SURFACE_FAILURE_LIMIT {
            return Err(current_error);
        }
        if !app.should_pump_frames() {
            return Ok(());
        }
        Context::notify_frame_needed();
        match app.wait_idle_events_timeout(MAIN_SURFACE_WAIT_MS) {
            Ok(_) => return Ok(()),
            Err(wait_error) => current_error = wait_error,
        }
    }
}

/// Runs the interactive native showcase event loop with framework-native synchronous live resize, zero-wakeup event-driven idle sleep, and zero-allocation steady-state telemetry synchronization.
///
/// # Arguments
///
/// - `&mut App` - Live native showcase application.
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `Option<DevAutomationBridge>` - Explicitly requested developer tools, if any.
/// - `bool` - Whether a live bridge requires regular polling instead of sleeping indefinitely.
///
/// # Returns
///
/// - `Result<FrameStats, PlatformError>` - Final statistics on normal close, or an unrecoverable platform error.
fn run_interactive_showcase(
    app: &mut App,
    state: &ShowcaseState,
    mut dev_bridge: Option<DevAutomationBridge>,
    bridge_requires_poll: bool,
) -> Result<FrameStats, PlatformError> {
    let mut failures: u32 = 0;
    let mut last_stats: FrameStats = FrameStats::default();
    let mut last_sync_key: Option<ShowcaseAdaptiveSyncKey> = None;
    let mut active_game_bounds: Vec<Rect> = Vec::new();
    let mut prev_tick: Instant = Instant::now();
    let mut next_deadline: Instant = prev_tick;
    let mut rendered_initial_frame: bool = false;
    let mut last_guest_sync: Option<(u64, GuestUpdaterSyncState)> = None;
    while app.get_running() {
        let async_loaded: bool = state.poll_async_loads();
        let async_busy: bool = state.has_pending_async_work();
        let guest_active: bool = app.is_guest_hot_swap_active();
        if guest_active {
            let swap_gen: u64 = app.guest_swap_generation();
            let sync_now: GuestUpdaterSyncState = state.build_guest_updater_sync_state();
            let needs_push: bool = match last_guest_sync.as_ref() {
                Some((prev_gen, prev_sync)) => *prev_gen != swap_gen || prev_sync != &sync_now,
                None => true,
            };
            if needs_push {
                let _: bool = app.push_guest_updater_sync(&sync_now);
                last_guest_sync = Some((swap_gen, sync_now));
            }
        } else if last_guest_sync.is_some() {
            last_guest_sync = None;
        }
        let has_game: bool = if guest_active {
            false
        } else {
            ShowcaseState::has_active_game_viewport(app, state, &mut active_game_bounds)
        };
        if !app.should_pump_frames() {
            let wait_result: Result<FrameStats, PlatformError> = app.wait_background_events();
            match wait_result {
                Ok(stats) => {
                    if stats.get_submit_outcome() == FrameSubmitOutcome::Submitted {
                        failures = 0;
                    }
                    let _: bool =
                        ShowcaseState::sync_adaptive_if_changed(state, app, &mut last_sync_key);
                    last_stats = stats;
                }
                Err(err) => recover_showcase_surface(app, &mut failures, err)?,
            }
            let resume_now: Instant = Instant::now();
            prev_tick = resume_now;
            next_deadline = resume_now;
            continue;
        }
        let idle_sleep: bool = rendered_initial_frame
            && !app.has_pending_work()
            && !async_loaded
            && !has_game
            && !bridge_requires_poll;
        if idle_sleep {
            let settle_delay: Option<u64> = app.idle_settle_delay_ms();
            if settle_delay.is_some()
                && !async_busy
                && app.has_idle_settle_elapsed()
                && app.transition_to_idle_if_settled()
            {
                let resume_now: Instant = Instant::now();
                prev_tick = resume_now;
                next_deadline = resume_now;
                continue;
            }
            let wait_result: Result<bool, PlatformError> = if async_busy {
                app.wait_idle_events_timeout(16)
            } else {
                match settle_delay {
                    Some(delay_ms) => {
                        app.wait_idle_events_timeout(delay_ms.min(u32::MAX as u64) as u32)
                    }
                    None => app.wait_idle_events(),
                }
            };
            match wait_result {
                Ok(received) => {
                    if settle_delay.is_some()
                        && !app.has_pending_work()
                        && (!received || app.has_idle_settle_elapsed())
                    {
                        let _: bool = app.transition_to_idle_if_settled();
                    }
                    let _: bool =
                        ShowcaseState::sync_adaptive_if_changed(state, app, &mut last_sync_key);
                }
                Err(err) => recover_showcase_surface(app, &mut failures, err)?,
            }
            let resume_now: Instant = Instant::now();
            prev_tick = resume_now;
            next_deadline = resume_now;
            continue;
        }
        let frame_start: Instant = Instant::now();
        let dt: f32 = frame_start
            .duration_since(prev_tick)
            .as_secs_f32()
            .clamp(MAIN_MIN_FRAME_DT_SECS, 0.05);
        prev_tick = frame_start;
        let step_result: Result<FrameStats, PlatformError> = app.step_game_frame(dt);
        match step_result {
            Ok(stats) => {
                if stats.get_submit_outcome() == FrameSubmitOutcome::Submitted {
                    failures = 0;
                }
                rendered_initial_frame = true;
                if !app.is_guest_hot_swap_active() {
                    let _: bool =
                        ShowcaseState::sync_adaptive_if_changed(state, app, &mut last_sync_key);
                }
                last_stats = stats;
            }
            Err(err) => {
                recover_showcase_surface(app, &mut failures, err)?;
                prev_tick = Instant::now();
                next_deadline = prev_tick;
                continue;
            }
        }
        if let Some(bridge) = dev_bridge.as_mut() {
            let _: usize = bridge.poll(app);
        }
        if let Some(fps_cap) = app.fps_limit() {
            let target_hz: f64 = f64::from(fps_cap.max(1));
            let target: Duration = Duration::from_secs_f64(1.0 / target_hz);
            next_deadline = next_deadline.checked_add(target).unwrap_or(frame_start);
            let now: Instant = Instant::now();
            if now >= next_deadline {
                if now.duration_since(next_deadline) > target {
                    next_deadline = now;
                }
            } else {
                let remaining: Duration = next_deadline.duration_since(now);
                sleep(remaining);
            }
        } else {
            next_deadline = frame_start;
        }
    }
    Ok(last_stats)
}

/// Resolves a standalone version query without opening a window or a workspace.
///
/// # Arguments
///
/// - `&[String]` - Process arguments, including the executable path.
///
/// # Returns
///
/// - `Option<&'static str>` - Cargo binary name and package version for an explicit query.
fn binary_version(args: &[String]) -> Option<&'static str> {
    match args {
        [_, flag] if flag == "--version" => Some(concat!(
            env!("CARGO_BIN_NAME"),
            " ",
            env!("CARGO_PKG_VERSION")
        )),
        _ => None,
    }
}

/// Determines whether the native client should keep servicing window events.
///
/// # Arguments
///
/// - `&[String]` - Process arguments, including the executable name.
///
/// # Returns
///
/// - `bool` - Whether to run the interactive desktop loop.
fn interactive_launch(args: &[String]) -> bool {
    !args
        .iter()
        .skip(1)
        .any(|arg: &String| arg == MAIN_FLAG_SINGLE_FRAME || arg == FLAG_HEADLESS)
}

/// Decodes a native argument without panicking or silently changing file paths.
///
/// # Arguments
///
/// - `OsString` - OS argument from the desktop launcher.
///
/// # Returns
///
/// - `io::Result<String>` - Exact UTF-8 value or a non-sensitive input error.
fn decode_launch_argument(argument: OsString) -> io::Result<String> {
    argument
        .into_string()
        .map_err(|_: OsString| io::Error::new(io::ErrorKind::InvalidInput, MAIN_INVALID_ARGUMENT))
}

/// Rejects unsupported arguments and missing values before selecting a launch mode.
///
/// # Arguments
///
/// - `&[String]` - Process arguments including the executable name.
///
/// # Returns
///
/// - `io::Result<()>` - Invalid input for an unknown option or a missing value.
#[cfg(not(target_arch = "wasm32"))]
fn validate_launch_arguments(args: &[String]) -> io::Result<()> {
    let mut index: usize = 1;
    while let Some(argument) = args.get(index) {
        index += 1;
        match argument.as_str() {
            FLAG_SOFTWARE
            | FLAG_HARDWARE
            | FLAG_HYBRID
            | FLAG_HEADLESS
            | FLAG_INTERACTIVE
            | MAIN_FLAG_SINGLE_FRAME => continue,
            #[cfg(any(debug_assertions, feature = "devtools"))]
            FLAG_AI_SCHEMA => continue,
            #[cfg(any(debug_assertions, feature = "devtools"))]
            FLAG_AI_QUERY | FLAG_AI_URI => {}
            FLAG_CAPTURE_DIR => {}
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unsupported showcase argument: {argument}"),
                ));
            }
        }
        if args
            .get(index)
            .is_none_or(|value: &String| value.trim().is_empty() || value.starts_with("--"))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{argument} requires a non-empty value"),
            ));
        }
        index += 1;
    }
    Ok(())
}

/// Starts the showcase with panic diagnostics enabled before processing native arguments.
///
/// # Returns
///
/// - `Result<(), Box<dyn Error>>` - Launch status, including argument and platform errors.
fn main() -> Result<(), Box<dyn Error>> {
    PanicForensicsRecord::install_hook();
    #[cfg(test)]
    let injected_args: Option<Vec<String>> =
        LAUNCH_ARGUMENTS.with(|slot: &RefCell<Option<Vec<String>>>| slot.borrow_mut().take());
    #[cfg(test)]
    let args: Vec<String> = match injected_args {
        Some(args) => args,
        None => env::args_os()
            .map(decode_launch_argument)
            .collect::<io::Result<Vec<String>>>()?,
    };
    #[cfg(not(test))]
    let args: Vec<String> = env::args_os()
        .map(decode_launch_argument)
        .collect::<io::Result<Vec<String>>>()?;
    run_client(&args, &mut stdout())
}

/// Runs a desktop session or the requested non-interactive operation.
///
/// # Arguments
///
/// - `&[String]` - Process arguments including the executable name.
/// - `&mut dyn Write` - Output sink for diagnostics and telemetry.
///
/// # Returns
///
/// - `Result<(), Box<dyn Error>>` - Success on normal completion or an explicit platform or output failure.
fn run_client(args: &[String], output: &mut dyn Write) -> Result<(), Box<dyn Error>> {
    if let Some(version) = binary_version(args) {
        writeln!(output, "{version}")?;
        return Ok(());
    }
    #[cfg(not(target_arch = "wasm32"))]
    validate_launch_arguments(args)?;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pos) = args.iter().position(|arg: &String| arg == FLAG_CAPTURE_DIR)
        && let Some(dir) = args.get(pos + 1)
    {
        let item_count: usize = ShowcaseState::capture_screenshots(Path::new(dir))?;
        writeln!(output, "captured={item_count} dir={dir}")?;
        return Ok(());
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    #[cfg(not(target_arch = "wasm32"))]
    if args.iter().any(|arg: &String| arg == FLAG_AI_SCHEMA) {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app(true, RenderMode::Software)?;
        let _: FrameStats = app.step_frame()?;
        let hooks: AiAppHooks = state.build_ai_hooks();
        writeln!(
            output,
            "{}",
            AiSchemaProtocol::snapshot_pretty_json_with_hooks(&app, Some(&hooks))
        )?;
        return Ok(());
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pos) = args.iter().position(|arg: &String| arg == FLAG_AI_QUERY)
        && let Some(query_json) = args.get(pos + 1)
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app(true, RenderMode::Software)?;
        let _: FrameStats = app.step_frame()?;
        let hooks: AiAppHooks = state.build_ai_hooks();
        writeln!(
            output,
            "{}",
            AiSchemaProtocol::handle_json_with_hooks(&mut app, query_json, Some(&hooks))
        )?;
        return Ok(());
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pos) = args.iter().position(|arg: &String| arg == FLAG_AI_URI)
        && let Some(uri) = args.get(pos + 1)
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app(true, RenderMode::Software)?;
        let _: FrameStats = app.step_frame()?;
        if let Some(out) = ShowcaseState::dispatch_automation_uri(&mut app, &state, uri) {
            writeln!(output, "{out}")?;
        }
        return Ok(());
    }
    let headless: bool = args.iter().any(|arg: &String| arg == FLAG_HEADLESS);
    let interactive: bool = interactive_launch(args);
    let mode: RenderMode = if args.iter().any(|arg: &String| arg == FLAG_SOFTWARE) {
        RenderMode::Software
    } else if args.iter().any(|arg: &String| arg == FLAG_HARDWARE) {
        RenderMode::Hardware
    } else if args.iter().any(|arg: &String| arg == FLAG_HYBRID) {
        RenderMode::Hybrid
    } else {
        RenderMode::Auto
    };
    if headless {
        print_stats(&ShowcaseState::run_headless_smoke(mode)?, output)?;
        return Ok(());
    }
    let (mut app, state): (App, ShowcaseState) = create_launch_app(mode)?;
    if interactive {
        let address: Option<String> = env::var(ENV_AI_INSPECTOR_ADDR)
            .ok()
            .filter(|value: &String| !value.trim().is_empty());
        let poll_bridge: bool = DevAutomationBridge::is_enabled() && address.is_some();
        let bridge: Option<DevAutomationBridge> = address
            .as_deref()
            .or_else(|| {
                args.iter()
                    .any(|arg: &String| arg == FLAG_INTERACTIVE)
                    .then_some(DEV_AI_INSPECTOR_ADDR)
            })
            .map(|addr: &str| {
                #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
                {
                    let mut bridge: DevAutomationBridge = DevAutomationBridge::start(addr);
                    let _: &mut DevAutomationBridge =
                        bridge.set_hooks_builder(|| state.build_ai_hooks());
                    bridge
                }
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    DevAutomationBridge::start(addr)
                }
            });
        let last_stats: FrameStats =
            run_interactive_showcase(&mut app, &state, bridge, poll_bridge)?;
        print_stats(&last_stats, output)?;
    } else {
        let stats: FrameStats = app.step_frame()?;
        state.sync_adaptive_from_app(&mut app);
        let snap: AdaptiveRouterSnapshot = app.adaptive_router_snapshot();
        let metrics: AdaptiveFrameMetrics = app.adaptive_frame_metrics();
        writeln!(
            output,
            "backend={:?} adaptive_candidate={:?} cpu_mirror={} upload={:?} draw_commands={} draw_batches={} layout_nodes={} frame_hash={:#018x}",
            stats.get_active_backend(),
            snap.get_active_candidate(),
            metrics.get_cpu_mirror_active(),
            metrics.get_upload_strategy(),
            stats.get_draw_commands(),
            stats.get_draw_batches(),
            stats.get_layout_nodes(),
            stats.get_frame_hash()
        )?;
    }
    Ok(())
}

/// Emits one statistics line without panicking if the consumer disconnects.
///
/// # Arguments
///
/// - `&FrameStats` - Shared reference to a `FrameStats`.
/// - `&mut dyn Write` - Output sink.
///
/// # Returns
///
/// - `io::Result<()>` - The result of writing the complete line.
fn print_stats(stats: &FrameStats, output: &mut dyn Write) -> io::Result<()> {
    writeln!(
        output,
        "backend={:?} draw_commands={} draw_batches={} layout_nodes={} frame_hash={:#018x}",
        stats.get_active_backend(),
        stats.get_draw_commands(),
        stats.get_draw_batches(),
        stats.get_layout_nodes(),
        stats.get_frame_hash()
    )
}
