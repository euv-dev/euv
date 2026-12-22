use super::*;

/// Kind of release artifact targeted by a download or update action.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum ReleaseUpdateKind {
    /// Platform-native installer or package (`.dmg`, `.exe`, `.deb`, `.apk`, etc.).
    #[default]
    Installer,
    /// Dynamic WebAssembly module (`.wasm` or extracted from `-web-wasm.tar.gz`).
    WasmDynamic,
}

/// Lifecycle phase of `ReleaseUpdateController`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum ReleaseUpdatePhase {
    /// No check or transfer is currently active.
    #[default]
    Idle,
    /// Querying GitHub Releases for the latest version metadata.
    Checking,
    /// Running version is already up to date with the latest release.
    UpToDate,
    /// A newer release is available with matched assets.
    Available,
    /// Actively streaming a release asset in the background.
    Downloading,
    /// Computing and validating the SHA-256 digest of the downloaded payload.
    Verifying,
    /// Installer package downloaded and verified; ready to install.
    ReadyToInstall,
    /// WASM dynamic update verified and applied/staged.
    AppliedWasm,
    /// Native OS installer has been launched.
    Installing,
    /// Check, download, verification, or install failed with an error message.
    Failed,
}

/// Background worker message drained synchronously on the UI thread.
#[derive(Clone, Debug)]
pub(crate) enum ReleaseUpdateEvent {
    /// Latest release metadata resolved cleanly.
    Checked(Box<ReleaseInfo>),
    /// Streaming byte progress sample.
    #[cfg(not(target_arch = "wasm32"))]
    Progress {
        /// Artifact kind currently downloading.
        kind: ReleaseUpdateKind,
        /// Target asset filename.
        asset_name: String,
        /// Bytes received so far.
        downloaded_bytes: u64,
        /// Total expected bytes (`0` when unknown).
        total_bytes: u64,
    },
    /// Download finished and SHA-256 verification started.
    #[cfg(not(target_arch = "wasm32"))]
    Verifying {
        /// Artifact kind under verification.
        kind: ReleaseUpdateKind,
        /// Target asset filename.
        asset_name: String,
    },
    /// Installer asset downloaded and verified on disk.
    InstallerReady {
        /// Release semantic version string.
        version: String,
        /// Target asset filename.
        asset_name: String,
        /// Saved local filesystem path.
        local_path: String,
        /// Whether `SHA256SUMS.txt` matched the downloaded file.
        sha256_verified: bool,
    },
    /// WASM payload downloaded, verified, and extracted.
    WasmReady {
        /// Release semantic version string.
        version: String,
        /// Target asset filename.
        asset_name: String,
        /// Optional staged local `.wasm` file path.
        local_path: String,
        /// Verified raw `.wasm` binary bytes.
        wasm_bytes: Vec<u8>,
        /// Whether `SHA256SUMS.txt` matched the downloaded archive/file.
        sha256_verified: bool,
    },
    /// Transfer cancelled by the caller.
    #[cfg(not(target_arch = "wasm32"))]
    Cancelled,
    /// Check or transfer failed.
    Failed(String),
}
