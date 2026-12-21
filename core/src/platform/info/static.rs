use super::*;

/// Runtime guest host platform override (`0` = unset, `1..=14` = `PlatformKind` discriminant tag) set by `GuestApp::init`.
pub(crate) static GUEST_HOST_PLATFORM_OVERRIDE: AtomicU8 = AtomicU8::new(0);
