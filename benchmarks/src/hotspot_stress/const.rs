/// CLI flag to execute the 5-subsystem deterministic hotspot stress benchmark suite.
pub const BENCH_FLAG_HOTSPOT_STRESS: &str = "--hotspot-stress";
/// Canonical identifier for layout 10k-node single-leaf dirty-subtree relayout stress benchmark.
pub const HOTSPOT_LAYOUT_DIRTY_10K: &str = "layout_dirty_subtree_10k_nodes";
/// Canonical identifier for deeply nested 20-level branching flex tree layout stress benchmark.
pub const HOTSPOT_LAYOUT_DEEP_FLEX: &str = "layout_deep_flex_tree_20";
/// Canonical identifier for 10k-node responsive parallel SoA vs serial layout reflow benchmark.
pub const HOTSPOT_LAYOUT_PARALLEL_SOA_10K: &str = "layout_parallel_soa_10k_reflow";
/// Canonical identifier for repeated mixed ASCII+CJK text wrapping and measurement cache burst.
pub const HOTSPOT_LAYOUT_TEXT_MEASURE_CACHE: &str = "layout_text_measure_cache_burst";
/// Canonical identifier for 10k-row ScrollView top-of-viewport hit-testing benchmark.
pub const HOTSPOT_SCENE_HITTEST_10K_TOP: &str = "scene_hittest_10k_scroll_top";
/// Canonical identifier for 5k-row interactive pointer-move event routing and hover diff benchmark.
pub const HOTSPOT_SCENE_POINTER_ROUTE_5K: &str = "scene_pointer_move_5k_routing";
/// Canonical identifier for 10k-row ScrollView wheel scroll dispatch and composite step benchmark.
pub const HOTSPOT_SCENE_SCROLL_DISPATCH_10K: &str = "scene_scroll_dispatch_10k_rows";
/// Canonical identifier for 10k-node scene dirty-flag propagation benchmark.
pub const HOTSPOT_SCENE_DIRTY_PROP_10K: &str = "scene_dirty_flag_propagation_10k";
/// Canonical identifier for 10k-row ScrollView display-list paint build benchmark.
pub const HOTSPOT_RENDER_DL_10K_SCROLL: &str = "render_display_list_10k_scroll_build";
/// Canonical identifier for 1920x1080 software multi-rect dirty damage vs full redraw benchmark.
pub const HOTSPOT_RENDER_SW_1080P_MULTI_RECT: &str = "render_software_1080p_multi_rect_damage";
/// Canonical identifier for 5k-primitive HardwareRenderer culling and per-glyph text batching benchmark.
pub const HOTSPOT_RENDER_HW_5K_CULL_TEXT: &str = "render_hardware_gpu_batching_5k_cull";
/// Canonical identifier for 500-glyph mixed ASCII+CJK atlas rasterization, packing, and shaping benchmark.
pub const HOTSPOT_RENDER_GLYPH_SHAPING_500: &str = "render_glyph_atlas_shaping_500_mixed";
/// Canonical identifier for 1-to-1000 reactive signal fan-out propagation and flush benchmark.
pub const HOTSPOT_REACTIVE_FANOUT_1K: &str = "reactive_fanout_1000_subscribers";
/// Canonical identifier for 32-level reactive diamond DAG glitch-free propagation benchmark.
pub const HOTSPOT_REACTIVE_DIAMOND_32: &str = "reactive_deep_diamond_chain_32";
/// Canonical identifier for HiDPI 1x/2x visual quality (sharpness, AA, SSIM, PSNR) benchmark.
pub const HOTSPOT_VISUAL_HIDPI_QUALITY: &str = "visual_hidpi_quality_ssim_psnr";
/// Canonical identifier for cross-platform backend dispatch overhead (Software vs Hardware vs Terminal).
pub const HOTSPOT_VISUAL_BACKEND_OVERHEAD: &str = "visual_backend_dispatch_overhead";
/// Canonical identifier for 3D `/water` ocean rendering performance and far-horizon edge-aliasing quality probe.
pub const HOTSPOT_VISUAL_WATER3D_HORIZON: &str = "visual_water3d_horizon_quality_perf";

pub(crate) const HOTSPOT_SUBSYSTEM_LAYOUT: &str = "layout";
pub(crate) const HOTSPOT_SUBSYSTEM_SCENE: &str = "scene";
pub(crate) const HOTSPOT_SUBSYSTEM_RENDER: &str = "render";
pub(crate) const HOTSPOT_SUBSYSTEM_REACTIVE: &str = "reactive";
pub(crate) const HOTSPOT_SUBSYSTEM_VISUAL: &str = "visual";
pub(crate) const HOTSPOT_REPORT_HEADER: &str = "euv 5-Subsystem Deterministic Hotspot Stress Suite (Release Baseline / Before-After >=100x Harness)\n====================================================================================================\n";
pub(crate) const HOTSPOT_ROW_PREFIX: &str = "Row Telemetry Item";
pub(crate) const HOTSPOT_CARD_TITLE: &str = "Adaptive Card Surface";
pub(crate) const HOTSPOT_CARD_BODY: &str = "High-density cross-platform UI surface 跨端渲染压力测试 with crisp rounded borders, shadows, and deterministic wrapping.";
pub(crate) const HOTSPOT_MIXED_PARA_1: &str = "Deterministic layout and glyph shaping 跨端原生排版与字体缓存 across desktop, mobile, web, and terminal targets at 240Hz.";
pub(crate) const HOTSPOT_MIXED_PARA_2: &str = "Zero-allocation steady-state frame stepping 零分配稳态渲染 with surgical damage culling and linear-light alpha blending.";
pub(crate) const HOTSPOT_GLYPH_CORPUS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+[]{}|;:,.<>?/跨端原生高性能渲染引擎界面布局响应式数据流测试字形图集缓存抗锯齿阴影模糊圆角裁剪滚动列表命中测试事件分发";
pub(crate) const HOTSPOT_TUI_PREFIX: &str = "TUI Telemetry Row";
pub(crate) const HOTSPOT_LOCALE_ZH: &str = "zh-CN";
pub(crate) const HOTSPOT_INIT_FAILED: &str = "init_failed";
pub(crate) const HOTSPOT_DEFAULT_ITERS_LAYOUT_10K: usize = 40;
pub(crate) const HOTSPOT_DEFAULT_ITERS_DEEP_FLEX: usize = 30;
pub(crate) const HOTSPOT_DEFAULT_ITERS_SOA_10K: usize = 8;
pub(crate) const HOTSPOT_DEFAULT_ITERS_TEXT_CACHE: usize = 30;
pub(crate) const HOTSPOT_DEFAULT_ITERS_HITTEST_10K: usize = 60;
pub(crate) const HOTSPOT_DEFAULT_ITERS_POINTER_5K: usize = 60;
pub(crate) const HOTSPOT_DEFAULT_ITERS_SCROLL_10K: usize = 40;
pub(crate) const HOTSPOT_DEFAULT_ITERS_DIRTY_10K: usize = 200;
pub(crate) const HOTSPOT_DEFAULT_ITERS_DL_10K: usize = 40;
pub(crate) const HOTSPOT_DEFAULT_ITERS_SW_1080P: usize = 16;
pub(crate) const HOTSPOT_DEFAULT_ITERS_HW_5K: usize = 30;
pub(crate) const HOTSPOT_DEFAULT_ITERS_GLYPH_500: usize = 40;
pub(crate) const HOTSPOT_DEFAULT_ITERS_FANOUT_1K: usize = 200;
pub(crate) const HOTSPOT_DEFAULT_ITERS_DIAMOND_32: usize = 500;
pub(crate) const HOTSPOT_DEFAULT_ITERS_VISUAL_QA: usize = 8;
pub(crate) const HOTSPOT_DEFAULT_ITERS_BACKEND_OVH: usize = 30;
pub(crate) const HOTSPOT_DEFAULT_ITERS_WATER3D: usize = 18;
pub(crate) const WATER3D_TILE_COLS: usize = 8;
pub(crate) const WATER3D_TILE_ROWS: usize = 6;
pub(crate) const WATER3D_FLICKER_SPIKE_LUMA: f64 = 24.0;
