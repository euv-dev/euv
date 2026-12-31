/// Default voice-optimized microphone capture sample rate in Hertz (`16 kHz`).
pub const AUDIO_DEFAULT_SAMPLE_RATE_HZ: u32 = 16_000;

/// Default microphone capture channel count (`1` = mono).
pub const AUDIO_DEFAULT_CHANNELS: u16 = 1;

/// Default PCM capture frame duration in milliseconds (`20 ms`).
pub const AUDIO_DEFAULT_FRAME_MS: u32 = 20;

/// Minimum supported PCM capture sample rate in Hertz (`8 kHz`).
pub const AUDIO_MIN_SAMPLE_RATE_HZ: u32 = 8_000;

/// Maximum supported PCM capture sample rate in Hertz (`192 kHz`).
pub const AUDIO_MAX_SAMPLE_RATE_HZ: u32 = 192_000;

/// Minimum supported PCM capture frame duration in milliseconds (`5 ms`).
pub const AUDIO_MIN_FRAME_MS: u32 = 5;

/// Maximum supported PCM capture frame duration in milliseconds (`200 ms`).
pub const AUDIO_MAX_FRAME_MS: u32 = 200;

/// Maximum supported PCM capture channel count (`2` = stereo).
pub const AUDIO_MAX_CHANNELS: u16 = 2;

/// Canonical identifier for the OS-managed default audio output route.
pub const AUDIO_ROUTE_NAME_SYSTEM_DEFAULT: &str = "system_default";

/// Canonical identifier for the built-in device loudspeaker route.
pub const AUDIO_ROUTE_NAME_SPEAKER: &str = "built_in_speaker";

/// Canonical identifier for the handheld receiver/earpiece route.
pub const AUDIO_ROUTE_NAME_EARPIECE: &str = "earpiece";

/// Canonical identifier for Bluetooth HFP/SCO/A2DP/LE Audio headsets.
pub const AUDIO_ROUTE_NAME_BLUETOOTH: &str = "bluetooth";

/// Canonical identifier for wired 3.5mm/Lightning headsets.
pub const AUDIO_ROUTE_NAME_WIRED_HEADSET: &str = "wired_headset";

/// Canonical identifier for USB-C/USB-A audio interfaces and headsets.
pub const AUDIO_ROUTE_NAME_USB_AUDIO: &str = "usb_audio";

/// Maximum number of buffered fallback capture frames retained in memory.
pub(crate) const AUDIO_FALLBACK_QUEUE_CAP: usize = 64;

/// Short alias recognized for `AudioRouteKind::SystemDefault`.
pub(crate) const AUDIO_ROUTE_ALIAS_DEFAULT: &str = "default";

/// Short alias recognized for `AudioRouteKind::BuiltInSpeaker`.
pub(crate) const AUDIO_ROUTE_ALIAS_SPEAKER: &str = "speaker";

/// Short alias recognized for `AudioRouteKind::Bluetooth`.
pub(crate) const AUDIO_ROUTE_ALIAS_BT: &str = "bt";

/// Short alias recognized for `AudioRouteKind::WiredHeadset`.
pub(crate) const AUDIO_ROUTE_ALIAS_WIRED: &str = "wired";

/// Short alias recognized for `AudioRouteKind::UsbAudio`.
pub(crate) const AUDIO_ROUTE_ALIAS_USB: &str = "usb";

/// Diagnostic message emitted when `audio_capture_read_pcm` is called before capture is started.
pub(crate) const AUDIO_CAPTURE_ERR_NOT_STARTED: &str = "audio capture session is not started";

/// Diagnostic message emitted when the active OS microphone stream disconnects or reaches EOF.
pub(crate) const AUDIO_CAPTURE_ERR_DISCONNECTED: &str = "audio capture stream disconnected";
