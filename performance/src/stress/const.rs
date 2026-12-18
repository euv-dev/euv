/// CLI flag to execute the §03/§08 stress-test verification matrix.
pub const BENCH_FLAG_STRESS_MATRIX: &str = "--stress-matrix";
/// Frame-interval budget for sustained 480Hz presentation in microseconds (`1_000_000 / 480`).
pub const BUDGET_480HZ_US: f64 = 2_083.333_333_333_333_5;
/// Frame-interval budget for sustained 360Hz presentation in microseconds (`1_000_000 / 360`).
pub const BUDGET_360HZ_US: f64 = 2_777.777_777_777_778;
/// Frame-interval budget for sustained 240Hz presentation in microseconds (`1_000_000 / 240`).
pub const BUDGET_240HZ_US: f64 = 4_166.666_666_666_667;
/// Reference target frame interval in milliseconds for 144Hz presentation (`1_000 / 144 ~= 6.94 ms`).
pub const BUDGET_144HZ_MS: f64 = 1_000.0 / 144.0;

pub(crate) const STRESS_PARTIAL_ROW_AB_NAME: &str = "stress_partial_single_row_update_ab";
pub(crate) const STRESS_VIRTUAL_LIST_TAIL_NAME: &str = "stress_virtual_list_scroll_tail";
pub(crate) const STRESS_WINDOW_RESIZE_NAME: &str = "stress_window_resize_reflow";
pub(crate) const STRESS_TERMINAL_TUI_DIFF_NAME: &str = "stress_terminal_tui_diff";
pub(crate) const STRESS_SCROLL_240HZ_NAME: &str = "stress_scroll_240hz_stability";
pub(crate) const STRESS_IDLE_ANIM_480HZ_NAME: &str = "stress_idle_anim_480hz_stability";
pub(crate) const STRESS_POINTER_MOVE_480HZ_NAME: &str = "stress_pointer_move_480hz_stability";
pub(crate) const STRESS_GAME2D_240HZ_NAME: &str = "stress_game2d_240hz_stability";
pub(crate) const STRESS_GAME2D_480HZ_PACING_NAME: &str = "stress_game2d_480hz_pacing";
pub(crate) const STRESS_GAME3D_240HZ_CPU_NAME: &str = "stress_game3d_240hz_stability";
pub(crate) const STRESS_GAME3D_240HZ_GPU_NAME: &str = "stress_game3d_240hz_stability_gpu";
pub(crate) const STRESS_GAME3D_480HZ_CITY_HUD_NAME: &str = "stress_game3d_480hz_city_hud_pacing";
pub(crate) const STRESS_GAME3D_UE5_DENSE_HIZ_NAME: &str = "stress_game3d_ue5_dense_city_240hz";
pub(crate) const STRESS_COLD_START_TTFF_NAME: &str = "stress_cold_start_ttff";
pub(crate) const STRESS_FLOATING_PORTAL_240HZ_NAME: &str = "stress_floating_portal_overlay_240hz";
pub(crate) const STRESS_ECHART_CLIPPED_240HZ_NAME: &str = "stress_echart_clipped_card_240hz";
pub(crate) const STRESS_INPUT_THEME_SWITCH_240HZ_NAME: &str =
    "stress_input_trailing_and_theme_switch_240hz";
pub(crate) const STRESS_CHAT_STREAM_240HZ_NAME: &str = "stress_chat_stream_markdown_240hz";
pub(crate) const STRESS_RESOURCE_POOL_240HZ_NAME: &str = "stress_resource_pool_ui_isolation_240hz";
pub(crate) const BUDGET_144HZ_US: f64 = 6_944.444_444_444_444;
pub(crate) const BUDGET_60HZ_US: f64 = 16_666.666_666_666_668;
pub(crate) const STRESS_PERIOD_480HZ_NS: u64 = 2_083_333;
pub(crate) const STRESS_PARTIAL_DEFAULT_ITERS: usize = 60;
pub(crate) const STRESS_VLIST_TAIL_DEFAULT_ITERS: usize = 120;
pub(crate) const STRESS_RESIZE_DEFAULT_ITERS: usize = 60;
pub(crate) const STRESS_TERMINAL_DEFAULT_ITERS: usize = 200;
pub(crate) const STRESS_SCROLL_240HZ_DEFAULT_ITERS: usize = 240;
pub(crate) const STRESS_IDLE_ANIM_480HZ_DEFAULT_ITERS: usize = 240;
pub(crate) const STRESS_POINTER_MOVE_480HZ_DEFAULT_ITERS: usize = 240;
pub(crate) const STRESS_GAME2D_240HZ_DEFAULT_ITERS: usize = 240;
pub(crate) const STRESS_GAME2D_480HZ_PACING_DEFAULT_ITERS: usize = 240;
pub(crate) const STRESS_GAME3D_240HZ_CPU_DEFAULT_ITERS: usize = 120;
pub(crate) const STRESS_GAME3D_240HZ_GPU_DEFAULT_ITERS: usize = 240;
pub(crate) const STRESS_GAME3D_480HZ_CITY_HUD_DEFAULT_ITERS: usize = 120;
pub(crate) const STRESS_GAME3D_UE5_DENSE_DEFAULT_ITERS: usize = 96;
pub(crate) const STRESS_GAME3D_WARMUP_MIN_FRAMES: u64 = 6;
pub(crate) const STRESS_GAME3D_WARMUP_MAX_FRAMES: u64 = 200;
pub(crate) const STRESS_GAME3D_WARMUP_MAX_MS: u64 = 400;
pub(crate) const STRESS_TTFF_DEFAULT_ITERS: usize = 8;
pub(crate) const STRESS_FLOATING_PORTAL_DEFAULT_ITERS: usize = 120;
pub(crate) const STRESS_ECHART_CLIPPED_DEFAULT_ITERS: usize = 96;
pub(crate) const STRESS_INPUT_THEME_SWITCH_DEFAULT_ITERS: usize = 96;
pub(crate) const STRESS_CHAT_STREAM_DEFAULT_ITERS: usize = 96;
pub(crate) const STRESS_RESOURCE_POOL_DEFAULT_ITERS: usize = 120;
pub(crate) const STRESS_PORTAL_TITLE: &str = "240Hz Floating Portal Overlay Matrix";
pub(crate) const STRESS_PORTAL_OPT_A: &str = "Shadcn";
pub(crate) const STRESS_PORTAL_OPT_B: &str = "Cupertino";
pub(crate) const STRESS_PORTAL_OPT_C: &str = "Material";
pub(crate) const STRESS_PORTAL_NAV_A: &str = "Runtime";
pub(crate) const STRESS_PORTAL_NAV_A_DESC: &str = "Retained scene graph and parallel layout.";
pub(crate) const STRESS_PORTAL_NAV_B: &str = "Overlays";
pub(crate) const STRESS_PORTAL_NAV_B_DESC: &str = "Zero-reflow floating top-layer portals.";
pub(crate) const STRESS_PORTAL_SIBLING_LABEL: &str = "Anchored Sibling Row";
pub(crate) const STRESS_SCROLL_CARD_TITLE: &str = "High-Refresh Telemetry Card";
pub(crate) const STRESS_SCROLL_CARD_COPY: &str =
    "Retained fragment cache and monotonic 240Hz/360Hz/480Hz smooth scroll interpolation.";
pub(crate) const STRESS_IDLE_ANIM_TITLE: &str = "480Hz Idle Overlay Animation";
pub(crate) const STRESS_POINTER_CARD_TITLE: &str = "480Hz Pointer Hit-Test Card";
pub(crate) const STRESS_GAME2D_HUD_PREFIX: &str = "240Hz/480Hz 2D Arena";
pub(crate) const STRESS_GAME3D_HUD_PREFIX: &str = "240Hz/480Hz 3D PBR + BVH RT";
pub(crate) const STRESS_INIT_FAILED: &str = "init_failed";
pub(crate) const STRESS_ECHART_CARD_TITLE: &str = "240Hz Clipped Card Telemetry";
pub(crate) const STRESS_ECHART_SERIES_LABEL: &str = "Throughput";
pub(crate) const STRESS_INPUT_SEED_URL: &str = "https://devhub.vip";
pub(crate) const STRESS_INPUT_SEND_LABEL: &str = "Send";
pub(crate) const STRESS_INPUT_PLACEHOLDER: &str = "Enter endpoint";
pub(crate) const STRESS_CHAT_INITIAL_BODY: &str = "Starting analysis...";
pub(crate) const STRESS_CHAT_USER_PROMPT: &str = "Summarize layout budget compliance.";
pub(crate) const STRESS_CHAT_USER_AUTHOR: &str = "User";
pub(crate) const STRESS_CHAT_ASSISTANT_AUTHOR: &str = "Assistant";
pub(crate) const STRESS_CHAT_STREAM_HEADER: &str = "Streaming telemetry:\n";
pub(crate) const STRESS_RESOURCE_IDLE_LABEL: &str = "idle";
pub(crate) const STRESS_TUI_HEADER: &str = "euv Terminal TUI Telemetry — 120x40";
pub(crate) const STRESS_TUI_TICK_ZERO: &str = "tick=0";
pub(crate) const STRESS_REPORT_HEADER: &str = "euv Stress-Test Verification Matrix (headless_simulation / submission_proxy; 144Hz ref=6.94ms, 240/360/480Hz budgets; aims to saturate device-permitted refresh, not a zero-drop guarantee under all loads/faults)\n-------------------------------------------------------------------------------\n";
