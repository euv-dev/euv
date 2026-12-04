/// Canonical status label for a target build that completed successfully.
pub const PIPELINE_STATUS_PASSED: &str = "PASS";
/// Canonical status label for a target skipped because host OS or SDK prerequisites are missing.
pub const PIPELINE_STATUS_SKIPPED: &str = "SKIP";
/// Canonical status label for a target build that exited with an error.
pub const PIPELINE_STATUS_FAILED: &str = "FAIL";

pub(crate) const PIPELINE_DEFAULT_PACKAGE: &str = "euv-example";
pub(crate) const PIPELINE_DEFAULT_BASE_URL: &str = "./";
pub(crate) const PIPELINE_DEFAULT_WEB_TITLE: &str = "Euv Showcase";
pub(crate) const PIPELINE_ANDROID_DEFAULT_APK: &str = "EuvShowcase.apk";
pub(crate) const PIPELINE_WEAROS_DEFAULT_APK: &str = "EuvShowcaseWearOS.apk";
pub(crate) const PIPELINE_HEADER_TARGET: &str = "TARGET";
pub(crate) const PIPELINE_HEADER_STATUS: &str = "STATUS";
pub(crate) const PIPELINE_HEADER_TIME: &str = "TIME";
pub(crate) const PIPELINE_HEADER_DETAIL: &str = "ARTIFACT / DETAIL";
pub(crate) const PIPELINE_ABI_ARM64: &str = "arm64-v8a";
pub(crate) const PIPELINE_ABI_ARM64_ALT: &str = "arm64";
pub(crate) const PIPELINE_ABI_X86_64: &str = "x86_64";
pub(crate) const PIPELINE_ABI_X64: &str = "x64";
pub(crate) const PIPELINE_ERR_UNSUPPORTED_HARMONY_ABI: &str =
    "unsupported HarmonyOS ABI (expected arm64-v8a or x86_64)";
pub(crate) const PIPELINE_ERR_WORKER_PANIC: &str = "build pipeline worker thread panicked";
pub(crate) const PIPELINE_ERR_LOCK_POISONED: &str = "build pipeline state mutex poisoned";
pub(crate) const PIPELINE_DETAIL_MISSING_PREFIX: &str = "missing: ";
pub(crate) const PIPELINE_DETAIL_SKIPPED_DEFAULT: &str = "unavailable on current host";
pub(crate) const PIPELINE_HINT_WASM32_TARGET: &str = "rustup target add wasm32-unknown-unknown";
pub(crate) const PIPELINE_DEV_REBUILT_WEB: &str = "web bundle rebuilt via builder::web";
pub(crate) const PIPELINE_DEV_REBUILT_HARMONY: &str =
    "harmony bundle rebuilt via builder::ecosystem";
pub(crate) const PIPELINE_DEV_REBUILT_WEARABLE: &str =
    "wearable bundle rebuilt via builder::ecosystem";
pub(crate) const PIPELINE_DEV_REBUILT_MINIAPP: &str =
    "miniapp bundle rebuilt via builder::ecosystem";
pub(crate) const PIPELINE_DEV_REBUILT_QUICKAPP: &str =
    "quickapp bundle rebuilt via builder::ecosystem";
pub(crate) const PIPELINE_DEV_REBUILT_NOOP: &str = "no-op rebuild hook";
