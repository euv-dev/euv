/// Canonical vendor identifier for QuickApp Alliance (`@system.*` standard).
pub const QUICKAPP_VENDOR_ALLIANCE: &str = "quickapp-alliance";

/// Canonical vendor identifier for Huawei QuickApp (`@system.*` + `@service.*`).
pub const QUICKAPP_VENDOR_HUAWEI: &str = "quickapp-huawei";

/// Standard QuickApp Alliance design width in virtual pixels (`750px`).
pub const QUICKAPP_DESIGN_WIDTH_PX: f32 = 750.0;

/// QuickApp `@system.router` feature module identifier.
pub const QUICKAPP_FEATURE_ROUTER: &str = "system.router";

/// QuickApp `@system.storage` feature module identifier.
pub const QUICKAPP_FEATURE_STORAGE: &str = "system.storage";

/// QuickApp `@system.clipboard` feature module identifier.
pub const QUICKAPP_FEATURE_CLIPBOARD: &str = "system.clipboard";

/// QuickApp `@system.device` feature module identifier.
pub const QUICKAPP_FEATURE_DEVICE: &str = "system.device";

/// QuickApp `@system.network` feature module identifier.
pub const QUICKAPP_FEATURE_NETWORK: &str = "system.network";

/// QuickApp `@system.vibrator` feature module identifier.
pub const QUICKAPP_FEATURE_VIBRATOR: &str = "system.vibrator";

/// QuickApp `@system.prompt` feature module identifier.
pub const QUICKAPP_FEATURE_PROMPT: &str = "system.prompt";

/// QuickApp `@system.share` feature module identifier.
pub const QUICKAPP_FEATURE_SHARE: &str = "system.share";

/// QuickApp `@system.sensor` feature module identifier for 6-DOF accelerometer/gyroscope input.
pub const QUICKAPP_FEATURE_SENSOR: &str = "system.sensor";

/// Default QuickApp physical screen width in pixels.
pub(crate) const QUICKAPP_DEFAULT_SCREEN_W_PX: u32 = 1080;

/// Default QuickApp physical screen height in pixels.
pub(crate) const QUICKAPP_DEFAULT_SCREEN_H_PX: u32 = 2400;

/// Default QuickApp display density scale factor.
pub(crate) const QUICKAPP_DEFAULT_DENSITY: f32 = 3.0;

/// Default QuickApp status bar height in physical pixels.
pub(crate) const QUICKAPP_DEFAULT_STATUS_BAR_PX: u32 = 108;

/// Default QuickApp bottom navigation indicator height in physical pixels.
pub(crate) const QUICKAPP_DEFAULT_NAV_BAR_PX: u32 = 72;

/// Default QuickApp initial page route path.
pub(crate) const QUICKAPP_DEFAULT_ROUTE: &str = "/Index";

/// Vendor alias accepted by `QuickAppVendor::from_str_id` for QuickApp Alliance.
pub(crate) const QUICKAPP_ALIAS_ALLIANCE: &str = "alliance";
pub(crate) const QUICKAPP_ALIAS_XIAOMI: &str = "xiaomi";
pub(crate) const QUICKAPP_ALIAS_OPPO: &str = "oppo";
pub(crate) const QUICKAPP_ALIAS_VIVO: &str = "vivo";
pub(crate) const QUICKAPP_ALIAS_HONOR: &str = "honor";
pub(crate) const QUICKAPP_ALIAS_HUAWEI: &str = "huawei";
