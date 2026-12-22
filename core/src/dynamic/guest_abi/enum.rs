use super::*;

/// Validation and binary codec errors produced while encoding or decoding Guest ABI v2 payloads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuestAbiError {
    /// Input buffer did not begin with the expected 4-byte wire magic.
    InvalidMagic,
    /// Input buffer declared an unsupported wire format version.
    UnsupportedVersion(u16),
    /// Input buffer ended before the expected fixed-width or length-prefixed field completed.
    UnexpectedEof,
    /// Input buffer contained unconsumed trailing bytes after the payload ended.
    TrailingBytes(usize),
    /// Decoded string slice was not valid UTF-8.
    InvalidUtf8,
    /// Decoded enum discriminant did not match any known variant.
    InvalidTag {
        /// Logical field or enum category name.
        kind: &'static str,
        /// Unrecognized numeric tag value.
        tag: u32,
    },
    /// Decoded floating-point field was `NaN`, infinite, or outside a valid domain.
    NonFiniteFloat(&'static str),
    /// Decoded collection or payload length exceeded the configured safety cap.
    LimitExceeded {
        /// Logical field or container name.
        kind: &'static str,
        /// Observed size or count.
        actual: usize,
        /// Maximum permitted size or count.
        limit: usize,
    },
    /// Clip push/pop stack underflowed (`< 0`) or remained unclosed (`> 0`) at end of frame.
    UnbalancedClipStack(i32),
    /// Image byte count did not match `width * height * 4`.
    ImageDimensionMismatch {
        /// Declared image width in pixels.
        width: u32,
        /// Declared image height in pixels.
        height: u32,
        /// Declared RGBA8 payload byte length.
        byte_len: usize,
    },
    /// Wire image command referenced a host image handle that could not be resolved.
    UnresolvedImageHandle(u64),
    /// JSON serialization or deserialization failed for an ABI metadata object.
    InvalidJson(String),
}

/// Complete host-to-guest event envelope covering window input, system transitions, and async completions.
#[derive(Clone, Debug, PartialEq)]
pub enum GuestHostEvent {
    /// Platform window input, resize, IME, or redraw event.
    Window(WindowEvent),
    /// Normalized cross-platform lifecycle, sensor, or OS state change event.
    System(SystemEvent),
    /// Incremental or final chunk delivered for a host-managed HTTP request.
    HttpChunk {
        /// Request handle returned by `euv_host::http_start`.
        request_id: u64,
        /// HTTP response status code.
        status: u16,
        /// JSON-encoded response header map.
        headers_json: String,
        /// Body bytes delivered in this chunk.
        chunk: Vec<u8>,
        /// True when this chunk terminates the response stream.
        done: bool,
    },
    /// Terminal transport or protocol error for a host-managed HTTP request.
    HttpError {
        /// Request handle returned by `euv_host::http_start`.
        request_id: u64,
        /// Human-readable diagnostic error message.
        message: String,
    },
    /// Incremental stdout or stderr bytes emitted by a host-managed subprocess.
    ExecOutput {
        /// Process handle returned by `euv_host::exec_start`.
        proc_id: u64,
        /// True for stderr output, false for stdout output.
        is_stderr: bool,
        /// Raw output bytes.
        data: Vec<u8>,
    },
    /// Exit notification for a host-managed subprocess.
    ExecExit {
        /// Process handle returned by `euv_host::exec_start`.
        proc_id: u64,
        /// Process exit status code.
        exit_code: i32,
    },
    /// Completion payload for a host-managed persistent storage operation.
    StorageResult {
        /// Operation handle returned by `euv_host::storage_op`.
        op_id: u64,
        /// True when the operation succeeded.
        ok: bool,
        /// Encoded result or error bytes.
        payload: Vec<u8>,
    },
    /// Completion payload for a host-managed sandboxed filesystem operation.
    FsResult {
        /// Operation handle returned by `euv_host::fs_op`.
        op_id: u64,
        /// True when the operation succeeded.
        ok: bool,
        /// Encoded result or error bytes.
        payload: Vec<u8>,
    },
    /// Playback state or position update from the host audio engine.
    AudioEvent {
        /// Audio handle returned by `euv_host::audio_op`.
        handle: u64,
        /// Host audio event classification code.
        kind: u32,
        /// Current playback position in milliseconds.
        position_ms: u64,
    },
    /// Asynchronous response for a `euv_host::clipboard_read` request.
    ClipboardData {
        /// Request handle returned by `euv_host::clipboard_read`.
        request_id: u64,
        /// Clipboard UTF-8 text content.
        text: String,
    },
    /// Application-defined custom host-to-guest message channel payload.
    Custom {
        /// Logical channel name.
        channel: String,
        /// Raw binary message payload.
        payload: Vec<u8>,
    },
}

/// Guest-to-host updater and proxy control command forwarded over `euv_host::push_window_command`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum GuestUpdaterCommand {
    /// Checks GitHub Releases for a newer published version.
    CheckRelease,
    /// Downloads the matched GitHub release artifact of `kind`.
    DownloadRelease {
        /// Artifact kind to download (`Installer` or `WasmDynamic`).
        kind: ReleaseUpdateKind,
    },
    /// Cancels an active GitHub release check or download.
    CancelReleaseDownload,
    /// Launches the OS installer for a verified `ReadyToInstall` package.
    InstallReadyRelease,
    /// Switches the active Full-App WASM runtime to an installed historical version by SHA-256.
    SwitchVersion {
        /// Lowercase SHA-256 hex digest of the target installed version.
        sha256: String,
    },
    /// Rolls back to the previous warm LKG Full-App WASM version (or built-in when none exists).
    RollbackWasm,
    /// Restores the compiled-in built-in application shell and clears the active dynamic WASM pin.
    RestoreBuiltin,
    /// Connects the unified update hub to a hot-update server and optional HTTP forward proxy.
    ConnectProxy {
        /// Hot-update server base URL.
        server_url: String,
        /// Optional HTTP forward proxy URL (empty for direct connection).
        proxy_url: String,
        /// Target release channel name.
        channel: String,
    },
    /// Disconnects the live hot-update server / proxy session.
    DisconnectProxy,
    /// Requests an immediate manifest reconciliation pull from the connected hot-update server.
    PullProxy,
}
