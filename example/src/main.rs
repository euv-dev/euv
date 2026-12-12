#[cfg(test)]
#[path = "../tests/binary/mod.rs"]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::{
    env,
    thread::sleep,
    time::{Duration, Instant},
};

#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
use euv_automation::{AiAppHooks, AiSchemaProtocol};
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
use euv_example::{FLAG_AI_QUERY, FLAG_AI_SCHEMA, FLAG_AI_URI, dispatch_automation_uri};
#[cfg(not(target_arch = "wasm32"))]
use euv_example::{FLAG_CAPTURE_DIR, capture_showcase_screenshots};
use {
    euv::{
        AdaptiveFrameMetrics, AdaptiveRouterSnapshot, App, FrameStats, PlatformError, Rect,
        RenderMode, install_panic_forensics_hook,
    },
    euv_automation::{DEV_AI_INSPECTOR_ADDR, DevAutomationBridge},
    euv_example::{
        ENV_AI_INSPECTOR_ADDR, FLAG_HARDWARE, FLAG_HEADLESS, FLAG_HYBRID, FLAG_INTERACTIVE,
        FLAG_SOFTWARE, ShowcaseAdaptiveSyncKey, ShowcaseState, create_showcase_app,
        run_headless_smoke, showcase_has_active_game_viewport, sync_showcase_adaptive_if_changed,
    },
};

/// Minimum non-zero frame delta in seconds preventing division-by-zero without capping uncapped hardware FPS.
const MAIN_MIN_FRAME_DT_SECS: f32 = 1.0e-6;

/// Runs the interactive native showcase event loop with framework-native synchronous live resize, zero-wakeup event-driven idle sleep, and zero-allocation steady-state telemetry synchronization.
///
/// # Arguments
///
/// - `&mut App` - Live native showcase application.
/// - `&ShowcaseState` - Shared reactive showcase state.
///
/// # Returns
///
/// - `FrameStats` - Telemetry from the final rendered frame.
fn run_interactive_showcase(app: &mut App, state: &ShowcaseState) -> FrameStats {
    let explicit_bridge_env: bool = env::var(ENV_AI_INSPECTOR_ADDR)
        .ok()
        .is_some_and(|text_value: String| !text_value.trim().is_empty());
    let bind_addr: String = env::var(ENV_AI_INSPECTOR_ADDR)
        .ok()
        .filter(|text_value: &String| !text_value.trim().is_empty())
        .unwrap_or_else(|| DEV_AI_INSPECTOR_ADDR.to_string());
    let mut dev_bridge: DevAutomationBridge =
        DevAutomationBridge::start(&bind_addr).with_hooks_builder(|| state.build_ai_hooks());
    let mut last_stats: FrameStats = FrameStats::default();
    let mut last_sync_key: Option<ShowcaseAdaptiveSyncKey> = None;
    let mut active_game_bounds: Vec<Rect> = Vec::new();
    let mut prev_tick: Instant = Instant::now();
    let mut next_deadline: Instant = prev_tick;
    let mut rendered_initial_frame: bool = false;
    while app.get_running() {
        let async_loaded: bool = state.poll_async_loads();
        let async_busy: bool = state.has_pending_async_work();
        let has_game: bool = showcase_has_active_game_viewport(app, state, &mut active_game_bounds);
        let bridge_requires_poll: bool = DevAutomationBridge::is_enabled() && explicit_bridge_env;
        if !app.should_pump_frames() {
            let wait_result: Result<FrameStats, PlatformError> = app.wait_background_events();
            match wait_result {
                Ok(stats) => {
                    let _: bool = sync_showcase_adaptive_if_changed(state, app, &mut last_sync_key);
                    last_stats = stats;
                }
                Err(err) => {
                    eprintln!("{err}");
                    break;
                }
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
                    let _: bool = sync_showcase_adaptive_if_changed(state, app, &mut last_sync_key);
                }
                Err(err) => {
                    eprintln!("{err}");
                    break;
                }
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
                rendered_initial_frame = true;
                let _: bool = sync_showcase_adaptive_if_changed(state, app, &mut last_sync_key);
                last_stats = stats;
            }
            Err(err) => {
                eprintln!("{err}");
                break;
            }
        }
        let _: usize = dev_bridge.poll(app);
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
    last_stats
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

/// Body of the `main` free function.
fn main() {
    install_panic_forensics_hook();
    let args: Vec<String> = env::args().collect();
    if let Some(version) = binary_version(&args) {
        println!("{version}");
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pos) = args.iter().position(|arg: &String| arg == FLAG_CAPTURE_DIR)
        && let Some(dir) = args.get(pos + 1)
    {
        match capture_showcase_screenshots(Path::new(dir)) {
            Ok(item_count) => println!("captured={item_count} dir={dir}"),
            Err(err) => eprintln!("{err}"),
        }
        return;
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    #[cfg(not(target_arch = "wasm32"))]
    if args.iter().any(|arg: &String| arg == FLAG_AI_SCHEMA) {
        if let Ok((mut app, state)) = create_showcase_app(true, RenderMode::Software) {
            drop(app.step_frame());
            let hooks: AiAppHooks = state.build_ai_hooks();
            println!(
                "{}",
                AiSchemaProtocol::snapshot_pretty_json_with_hooks(&app, Some(&hooks))
            );
        }
        return;
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pos) = args.iter().position(|arg: &String| arg == FLAG_AI_QUERY)
        && let Some(query_json) = args.get(pos + 1)
    {
        if let Ok((mut app, state)) = create_showcase_app(true, RenderMode::Software) {
            drop(app.step_frame());
            let hooks: AiAppHooks = state.build_ai_hooks();
            println!(
                "{}",
                AiSchemaProtocol::handle_json_with_hooks(&mut app, query_json, Some(&hooks))
            );
        }
        return;
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pos) = args.iter().position(|arg: &String| arg == FLAG_AI_URI)
        && let Some(uri) = args.get(pos + 1)
    {
        if let Ok((mut app, state)) = create_showcase_app(true, RenderMode::Software) {
            drop(app.step_frame());
            if let Some(out) = dispatch_automation_uri(&mut app, &state, uri) {
                println!("{out}");
            }
        }
        return;
    }
    let headless: bool = args.iter().any(|arg: &String| arg == FLAG_HEADLESS);
    let interactive: bool = args.iter().any(|arg: &String| arg == FLAG_INTERACTIVE);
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
        match run_headless_smoke(mode) {
            Ok(stats) => {
                print_stats(&stats);
            }
            Err(err) => {
                eprintln!("{err}");
            }
        }
    } else {
        match create_showcase_app(false, mode) {
            Ok((mut app, state)) => {
                if interactive {
                    let last_stats: FrameStats = run_interactive_showcase(&mut app, &state);
                    print_stats(&last_stats);
                } else if let Ok(stats) = app.run_frames(Some(1)) {
                    state.sync_adaptive_from_app(&mut app);
                    let snap: AdaptiveRouterSnapshot = app.adaptive_router_snapshot();
                    let metrics: AdaptiveFrameMetrics = app.adaptive_frame_metrics();
                    println!(
                        "backend={:?} adaptive_candidate={:?} cpu_mirror={} upload={:?} draw_commands={} draw_batches={} layout_nodes={} frame_hash={:#018x}",
                        stats.get_active_backend(),
                        snap.get_active_candidate(),
                        metrics.get_cpu_mirror_active(),
                        metrics.get_upload_strategy(),
                        stats.get_draw_commands(),
                        stats.get_draw_batches(),
                        stats.get_layout_nodes(),
                        stats.get_frame_hash()
                    );
                }
            }
            Err(err) => {
                eprintln!("{err}");
            }
        }
    }
}

/// Body of the `print_stats` free function.
///
/// # Arguments
///
/// - `&FrameStats` - Shared reference to a `FrameStats`.
fn print_stats(stats: &FrameStats) {
    println!(
        "backend={:?} draw_commands={} draw_batches={} layout_nodes={} frame_hash={:#018x}",
        stats.get_active_backend(),
        stats.get_draw_commands(),
        stats.get_draw_batches(),
        stats.get_layout_nodes(),
        stats.get_frame_hash()
    );
}
