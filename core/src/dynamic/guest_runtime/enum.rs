use super::*;

/// Runtime, verification, sandboxing, and lifecycle errors emitted by `GuestAppRuntime` and `GuestHotSwapManager`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuestRuntimeError {
    /// Guest dynamic WASM execution is not supported on this build target (e.g. `feature = "guest-wasm"`).
    UnsupportedPlatform,
    /// Candidate guest WASM binary exceeded `GuestRuntimeConfig::max_wasm_bytes`.
    BinaryTooLarge {
        /// Actual binary length in bytes.
        actual: usize,
        /// Configured maximum length in bytes.
        limit: usize,
    },
    /// Candidate guest WASM binary SHA-256 digest did not match the expected digest.
    ChecksumMismatch {
        /// Expected lowercase hex SHA-256 digest.
        expected: String,
        /// Computed lowercase hex SHA-256 digest.
        actual: String,
    },
    /// Candidate guest WASM binary failed release HMAC-SHA256 signature verification.
    InvalidSignature,
    /// Candidate guest WASM SHA-256 digest is permanently quarantined due to prior crash/trap.
    QuarantinedHash(String),
    /// WebAssembly module validation or eager compilation failed.
    CompileFailed(String),
    /// Guest module omitted a mandatory ABI v2 export or exported an incompatible signature.
    MissingExport(&'static str),
    /// Guest module reported an unsupported ABI version from `euv_app_abi_version`.
    InvalidAbiVersion {
        /// Expected ABI version (`GUEST_APP_ABI_VERSION`).
        expected: u32,
        /// Actual ABI version returned by the guest.
        actual: u32,
    },
    /// WebAssembly module instantiation failed (linker mismatch, memory limit, or start trap).
    InstantiationFailed(String),
    /// Guest WebAssembly function trapped during execution.
    Trap {
        /// Exported guest function name that trapped.
        function: &'static str,
        /// Diagnostic trap description.
        message: String,
    },
    /// Guest WebAssembly function exhausted its per-call instruction fuel budget.
    OutOfFuel {
        /// Exported guest function name that exhausted fuel.
        function: &'static str,
    },
    /// Guest WebAssembly function returned a non-zero error status code.
    GuestErrorCode {
        /// Exported guest function name that returned an error code.
        function: &'static str,
        /// Non-zero status code returned by the guest.
        code: u32,
    },
    /// Guest returned or passed a linear-memory `(ptr, len)` range outside allocated memory bounds.
    MemoryOutOfBounds {
        /// Byte offset in guest linear memory.
        ptr: u32,
        /// Byte length requested.
        len: u32,
    },
    /// Binary wire codec error while encoding host inputs or decoding guest outputs.
    Abi(GuestAbiError),
    /// Filesystem persistence or atomic rename error.
    Io(String),
    /// Operation required an active guest runtime instance, but none is currently loaded.
    NoActiveGuest,
    /// Rollback requested when no warm last-known-good guest runtime is available.
    NoLkgAvailable,
    /// Commit requested when no verified staged guest module is ready.
    NoStagedModule,
    /// Async staging requested while another background compile job is already in flight.
    AlreadyStaging,
}

/// High-level lifecycle state reported by `GuestHotSwapManager`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum GuestHotSwapState {
    /// No guest module is loaded and no swap is pending.
    #[default]
    Idle,
    /// A candidate WASM bundle is currently being verified and eagerly compiled off-thread.
    Staging,
    /// A verified candidate WASM module is compiled and awaiting frame-boundary atomic commit.
    ReadyToCommit {
        /// Candidate application version string.
        version: String,
        /// Verified SHA-256 digest of the candidate module.
        sha256: String,
    },
    /// A guest module is actively running frames.
    Active {
        /// Active application version string.
        version: String,
        /// Active module SHA-256 digest.
        sha256: String,
        /// Consecutive healthy rendered frames observed since swap/boot.
        healthy_frames: u32,
    },
    /// A faulty guest module was rolled back to a warm LKG instance and quarantined.
    RolledBack {
        /// Restored LKG application version string.
        version: String,
        /// Restored LKG module SHA-256 digest.
        sha256: String,
        /// Diagnostic reason for the rollback.
        reason: String,
    },
}

/// Cold-start boot decision computed by `GuestPersistenceStore::prepare_cold_start`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuestBootDecision {
    /// No valid persisted hot-app exists or built-in binary is newer/equal; run built-in app.
    UseBuiltin,
    /// Load and execute the persisted `active-app.wasm` bundle.
    LoadActive {
        /// Persisted active version string.
        version: String,
        /// Verified SHA-256 digest.
        sha256: String,
        /// Optional verified release HMAC-SHA256 signature.
        signature: String,
        /// Raw WebAssembly binary bytes.
        wasm_bytes: Vec<u8>,
    },
    /// Active bundle exceeded `GUEST_MAX_BOOT_ATTEMPTS` or was corrupted; load `lkg-app.wasm`.
    LoadLkg {
        /// Persisted LKG version string.
        version: String,
        /// Verified LKG SHA-256 digest.
        sha256: String,
        /// Optional verified release HMAC-SHA256 signature.
        signature: String,
        /// Raw LKG WebAssembly binary bytes.
        wasm_bytes: Vec<u8>,
        /// Quarantined active SHA-256 digest, if an active module was retired on crash loop.
        quarantined_sha256: Option<String>,
    },
}
