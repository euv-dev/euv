use super::*;

/// Cross-platform system audio output route classification shared across Desktop, Mobile, HarmonyOS, Wearables, Web, and Guest WASM.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum AudioRouteKind {
    /// OS-selected default playback destination (automatically honors active Bluetooth, USB, or wired headsets).
    #[default]
    SystemDefault,
    /// Built-in device loudspeaker.
    BuiltInSpeaker,
    /// Handheld phone receiver / earpiece.
    Earpiece,
    /// Connected Bluetooth headset, earbuds, or car audio (A2DP / HFP / BLE Audio).
    Bluetooth,
    /// Connected wired analog or Lightning headset/headphones.
    WiredHeadset,
    /// Connected USB-C / USB-A audio headset or DAC.
    UsbAudio,
}
