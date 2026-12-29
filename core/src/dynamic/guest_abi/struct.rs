use super::*;

/// Initial host environment descriptor passed into `euv_app_init` on guest startup.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct GuestHostInit {
    /// Initial logical viewport width in device-independent pixels.
    #[get(type(copy))]
    pub(crate) viewport_width: f32,
    /// Initial logical viewport height in device-independent pixels.
    #[get(type(copy))]
    pub(crate) viewport_height: f32,
    /// Display DPI scale factor.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Safe-area insets `[top, right, bottom, left]` in logical pixels.
    #[get(type(copy))]
    pub(crate) safe_area: [f32; 4],
    /// Whether host dark mode is initially active.
    #[get(type(copy))]
    pub(crate) dark_mode: bool,
    /// Normalized host platform identifier (e.g. `"macos"`, `"ios"`, `"android"`, `"web"`).
    pub(crate) platform_name: String,
    /// Normalized host CPU architecture string (e.g. `"aarch64"`, `"x86_64"`, `"wasm32"`).
    #[serde(default)]
    pub(crate) host_arch: String,
    /// Whether the real host is running inside an iOS/iPadOS simulator.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) host_is_simulator: bool,
    /// Whether the host soft keyboard is currently visible during guest initialization.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) keyboard_visible: bool,
    /// Current host soft-keyboard height in logical pixels during guest initialization.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) keyboard_height: f32,
    /// Preferred BCP-47 locale tag (e.g. `"en-US"`).
    pub(crate) locale: String,
    /// Logical guest application version string.
    pub(crate) app_version: String,
    /// Host shell runtime version string.
    pub(crate) host_version: String,
    /// Host wall-clock Unix epoch timestamp in milliseconds at init time.
    #[get(type(copy))]
    pub(crate) unix_time_ms: u64,
    /// Enabled host capability identifiers available through `"euv_host"` imports.
    pub(crate) capabilities: Vec<String>,
}

/// Unpacked scheduling outcome returned by `euv_app_tick(now_ns, dt_ns) -> u64`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct GuestTickOutcome {
    /// Milliseconds until the next desired tick (`u32::MAX` sleeps indefinitely until next event).
    #[get(type(copy))]
    pub(crate) next_wakeup_ms: u32,
    /// Bitmask of `GUEST_TICK_FLAG_*` flags.
    #[get(type(copy))]
    pub(crate) flags: u32,
}

/// Active host stream descriptor preserved across an atomic guest WASM hot-swap.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, Hash, New, PartialEq, Serialize)]
pub struct GuestStreamHandle {
    /// Host-owned stream or request handle identifier.
    #[get(type(copy))]
    pub(crate) stream_id: u64,
    /// Stream category identifier (e.g. `"http"`, `"exec"`, `"audio"`).
    pub(crate) kind: String,
    /// Optional opaque resume cursor or sequence marker.
    pub(crate) resume_cursor: String,
}

/// Versioned state handoff envelope transferred from an old guest instance to a new one during hot-swap.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct GuestSwapEnvelope {
    /// Application-defined state schema version.
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Guest application version string that emitted this snapshot.
    pub(crate) app_version: String,
    /// Opaque serialized guest application state bytes.
    pub(crate) state_bytes: Vec<u8>,
    /// Active host stream handles to preserve across the module swap.
    pub(crate) active_streams: Vec<GuestStreamHandle>,
}

/// Compact little-endian binary encoder and validator for full `DisplayList` frames across Guest ABI v2.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct DisplayListWireCodec;

/// Compact little-endian binary encoder and decoder for `GuestHostEvent` envelopes across Guest ABI v2.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct GuestHostEventCodec;

/// Bounds-checked zero-panic binary cursor used internally by Guest ABI v2 wire decoders.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WireCursor<'a> {
    /// Source wire byte slice.
    pub(crate) bytes: &'a [u8],
    /// Current read byte offset within `bytes`.
    pub(crate) pos: usize,
}

/// Host-to-guest synchronized updater snapshot bundling both GitHub Releases and Proxy hot-update state.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct GuestUpdaterSyncState {
    /// Current GitHub Releases + unified version-history snapshot owned by the host controller.
    pub(crate) release_snapshot: ReleaseUpdateSnapshot,
    /// Current live hot-update server / proxy connection status owned by the host `DynamicUpdateHub`.
    pub(crate) hot_update_status: HotUpdateLiveStatus,
}
