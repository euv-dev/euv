use super::*;

/// Apple mobile and wearable targets supported by the pure-Rust Apple bundle builder.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum AppleTargetKind {
    /// iOS Simulator (`aarch64-apple-ios-sim` / `iphonesimulator`).
    #[default]
    IosSim,
    /// iPadOS Simulator (`aarch64-apple-ios-sim` / `iphonesimulator`).
    IpadSim,
    /// Physical iOS device (`aarch64-apple-ios` / `iphoneos`).
    IosDevice,
    /// Physical iPadOS device (`aarch64-apple-ios` / `iphoneos`).
    IpadDevice,
    /// Apple watchOS Simulator (`aarch64-apple-watchos-sim` / `watchsimulator`).
    WatchOsSim,
    /// Physical Apple Watch device (`aarch64-apple-watchos` / `watchos`).
    WatchOsDevice,
}
