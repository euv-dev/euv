/// CLI flag to execute the standalone cold-start TTFF stage benchmark.
pub const BENCH_FLAG_TTFF: &str = "--ttff";
/// Hard median cold-start white-screen latency ceiling in milliseconds (t0 to first non-blank frame).
pub const TTFF_WHITE_SCREEN_BUDGET_P50_MS: f64 = 15.0;
/// Hard p95 cold-start white-screen latency ceiling in milliseconds (t0 to first non-blank frame).
pub const TTFF_WHITE_SCREEN_BUDGET_P95_MS: f64 = 30.0;

pub(crate) const TTFF_BENCH_NAME: &str = "cold_start_ttff_stages";
pub(crate) const TTFF_DEFAULT_ITERS: usize = 8;
pub(crate) const TTFF_VIEWPORT_W: u32 = 1280;
pub(crate) const TTFF_VIEWPORT_H: u32 = 720;
pub(crate) const TTFF_CARD_COUNT: usize = 6;
pub(crate) const TTFF_FONT_PROBE_CHARS: [char; 16] = [
    'E', 'u', 'v', 'R', 'e', 'n', 'd', 'r', '0', '1', '2', '4', '8', 'H', 'z', ' ',
];
pub(crate) const TTFF_HEADER_TITLE: &str = "Euv Cold-Start TTFF Harness";
pub(crate) const TTFF_HEADER_SUBTITLE: &str = "Stage-attributed boot to first presented frame";
pub(crate) const TTFF_REPORT_HEADER: &str = "euv Cold-Start TTFF Stage Breakdown\n-------------------------------------------------------------------------------\n";
