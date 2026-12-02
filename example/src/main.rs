#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::{
    env,
    thread::sleep,
    time::{Duration, Instant},
};

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
use euv_automation::{AiAppHooks, AiSchemaProtocol, DEV_AI_INSPECTOR_ADDR, DevAutomationBridge};
#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
use euv_example::{
    ENV_AI_INSPECTOR_ADDR, FLAG_AI_QUERY, FLAG_AI_SCHEMA, FLAG_AI_URI, dispatch_automation_uri,
};
#[cfg(not(target_arch = "wasm32"))]
use euv_example::{FLAG_CAPTURE_DIR, capture_showcase_screenshots};
use {
    euv::{
        AdaptiveFrameMetrics, AdaptiveRouterSnapshot, FrameStats, MIN_REFRESH_RATE_HZ, RenderMode,
    },
    euv_example::{
        FLAG_HARDWARE, FLAG_HEADLESS, FLAG_HYBRID, FLAG_INTERACTIVE, FLAG_SOFTWARE,
        create_showcase_app, run_headless_smoke,
    },
};

/// Upper display refresh-rate ceiling supported by the interactive native showcase loop (`1000 Hz`).
const MAIN_MAX_REFRESH_RATE_HZ: f32 = 1000.0;

/// Body of the `main` free function.
fn main() {
    let args: Vec<String> = env::args().collect();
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
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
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
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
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
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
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
                    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
                    let mut dev_bridge: DevAutomationBridge = {
                        let bind_addr: String = env::var(ENV_AI_INSPECTOR_ADDR)
                            .ok()
                            .filter(|text_value: &String| !text_value.trim().is_empty())
                            .unwrap_or_else(|| DEV_AI_INSPECTOR_ADDR.to_string());
                        DevAutomationBridge::start(&bind_addr).with_hooks(state.build_ai_hooks())
                    };
                    let mut last_stats: FrameStats = FrameStats::default();
                    let mut prev_tick: Instant = Instant::now();
                    let mut next_deadline: Instant = prev_tick;
                    while app.get_running() {
                        if !app.should_pump_frames() {
                            match app.wait_background_events() {
                                Ok(stats) => last_stats = stats,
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
                        let _: bool = state.poll_async_loads();
                        state.sync_adaptive_from_app(&mut app);
                        let frame_start: Instant = Instant::now();
                        let dt: f32 = frame_start
                            .duration_since(prev_tick)
                            .as_secs_f32()
                            .clamp(1.0 / MAIN_MAX_REFRESH_RATE_HZ, 0.05);
                        prev_tick = frame_start;
                        match app.step_game_frame(dt) {
                            Ok(stats) => {
                                state.sync_adaptive_from_app(&mut app);
                                last_stats = stats;
                            }
                            Err(err) => {
                                eprintln!("{err}");
                                break;
                            }
                        }
                        #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
                        {
                            let _: usize = dev_bridge.poll(&mut app);
                        }
                        let native_hz: f64 = f64::from(
                            app.display_refresh_rate_hz()
                                .clamp(MIN_REFRESH_RATE_HZ, MAIN_MAX_REFRESH_RATE_HZ),
                        );
                        let target_hz: f64 = app
                            .fps_limit()
                            .map(|fps: u32| f64::from(fps.max(1)))
                            .unwrap_or(native_hz);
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
                    }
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
