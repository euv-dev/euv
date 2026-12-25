use super::*;

/// Optional process-wide native OS permission status probe registered by host platform shells.
pub(crate) static EXTERNAL_PERMISSION_PROBE_BRIDGE: AtomicPtr<()> = AtomicPtr::new(null_mut());
