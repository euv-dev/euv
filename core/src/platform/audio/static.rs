use super::*;

/// Process-wide thread-safe state store backing `PlatformAudioBridge` across all targets.
pub(crate) static PLATFORM_AUDIO_BRIDGE_STATE: OnceLock<RwLock<PlatformAudioBridgeState>> =
    OnceLock::new();
