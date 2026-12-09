use super::*;

/// Global iOS flag controlling whether persistent preferences mirror into the OS Keychain across uninstall/reinstall.
pub(crate) static IOS_RETAIN_DATA_ON_UNINSTALL: AtomicBool = AtomicBool::new(true);
