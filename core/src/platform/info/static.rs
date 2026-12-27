use super::*;

/// Runtime guest host platform override (`0` = unset, `1..=14` = `PlatformKind` discriminant tag) set by `GuestApp::init`.
pub(crate) static GUEST_HOST_PLATFORM_OVERRIDE: AtomicU8 = AtomicU8::new(0);

/// Cached browser device form factor (`0` = unprobed, `1` = Browser, `2` = Phone, `3` = Tablet) probed from Web host navigator/pointer signals.
pub(crate) static WEB_FORM_FACTOR_CACHE: AtomicU8 = AtomicU8::new(0);

/// Optional explicit test or host override for browser device form factor (`0` = auto-detect).
pub(crate) static WEB_FORM_FACTOR_OVERRIDE: AtomicU8 = AtomicU8::new(0);
