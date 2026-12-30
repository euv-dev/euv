use super::*;

/// Installed toolchain status for a single Rust cross-compilation target.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct TargetReadiness {
    /// Target platform label.
    pub(crate) name: String,
    /// Rust compiler target triple.
    pub(crate) triple: String,
    /// Whether `rustup target list --installed` includes `triple`.
    #[get(type(copy))]
    pub(crate) installed: bool,
}

/// Complete environment readiness report produced by `euv doctor`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DoctorReport {
    /// Host `rustc --version` output.
    pub(crate) rustc_version: String,
    /// Host `cargo --version` output.
    pub(crate) cargo_version: String,
    /// Installed `wasm-pack --version` output, or `"missing"`.
    pub(crate) wasm_pack_version: String,
    /// Detected Apple SDK path via `xcrun`, or `"missing"`.
    pub(crate) apple_sdk_path: String,
    /// Detected `ANDROID_NDK_HOME` path, or `"missing"`.
    pub(crate) android_ndk_home: String,
    /// Detected HarmonyOS / OpenHarmony SDK path, or `"missing"`.
    #[new(skip)]
    pub(crate) harmony_sdk_path: String,
    /// Installed `node --version` output for MiniApp / QuickApp / Web tooling, or `"missing"`.
    #[new(skip)]
    pub(crate) node_version: String,
    /// Readiness status across all supported euv platforms.
    pub(crate) targets: Vec<TargetReadiness>,
}

/// Result summary emitted after scaffolding a new euv project via `euv new`.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct ScaffoldReport {
    /// Absolute or relative root path of the created project.
    pub(crate) project_dir: String,
    /// List of generated files.
    pub(crate) files: Vec<String>,
}

/// Verification summary returned by `euv update dynamic-wasm` after emitting a standalone `euv_render`-ABI `.wasm` artifact.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DynamicWasmArtifactReport {
    /// Output filesystem path of the written `.wasm` artifact.
    pub(crate) out_path: String,
    /// Embedded display title rendered by the dynamic `.wasm` widget.
    pub(crate) title: String,
    /// Normalized semantic release version string without leading `v`.
    pub(crate) version: String,
    /// Monotonic packed numeric version code encoded in the module.
    #[get(type(copy))]
    pub(crate) version_code: u64,
    /// Exact byte length of the generated `.wasm` binary.
    #[get(type(copy))]
    pub(crate) byte_length: usize,
    /// Lowercase SHA-256 hex digest of the generated `.wasm` bytes.
    pub(crate) sha256: String,
    /// Deterministic 64-bit FNV-1a checksum of the generated `.wasm` bytes.
    #[get(type(copy))]
    pub(crate) checksum: u64,
    /// Whether `euv_abi_version` export was verified in the emitted module.
    #[get(type(copy))]
    pub(crate) exports_abi: bool,
    /// Whether `euv_render` export was verified and emitted a native UI spec.
    #[get(type(copy))]
    pub(crate) exports_render: bool,
}

/// Configuration for compiling, optimizing, and ABI-verifying a Full-App Dynamic WASM guest module.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GuestWasmBuildConfig {
    /// Crate or workspace root directory.
    pub(crate) manifest_dir: PathBuf,
    /// Optional Cargo package name to compile.
    pub(crate) package: Option<String>,
    /// Optional explicit output `.wasm` destination path.
    pub(crate) out_path: Option<PathBuf>,
    /// Optional pre-compiled `.wasm` input path bypassing `cargo build`.
    pub(crate) input_wasm: Option<PathBuf>,
    /// Semantic application version string attached to verification metadata.
    pub(crate) version: String,
    /// Target 3-tier update scope label (`"app"` for Full-App ABI v2 bundles).
    #[serde(default)]
    pub(crate) scope: String,
    /// Extra Cargo feature names merged alongside `guest-wasm`.
    pub(crate) extra_features: Vec<String>,
    /// Whether `--no-default-features` should be passed to Cargo.
    #[get(type(copy))]
    pub(crate) no_default_features: bool,
    /// Whether `--release` should be passed to Cargo.
    #[get(type(copy))]
    pub(crate) release: bool,
    /// Whether optional binaryen `wasm-opt -Oz` optimization should be skipped.
    #[get(type(copy))]
    pub(crate) skip_wasm_opt: bool,
    /// Whether a companion `.wasm.gz` compressed artifact should be emitted.
    #[get(type(copy))]
    pub(crate) emit_gzip: bool,
}

/// Verification and artifact summary returned by `euv update build-guest`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GuestWasmBuildReport {
    /// Output filesystem path of the verified `.wasm` guest bundle.
    pub(crate) out_path: String,
    /// Optional output filesystem path of the companion `.wasm.gz` bundle.
    pub(crate) gzip_path: Option<String>,
    /// Normalized semantic version string.
    pub(crate) version: String,
    /// Target 3-tier update scope label (`"app"` for Full-App ABI v2 bundles).
    #[serde(default)]
    pub(crate) scope: String,
    /// Verified ABI version returned by `euv_app_abi_version()` (`2`).
    #[get(type(copy))]
    pub(crate) abi_version: u32,
    /// Exact byte length of the verified `.wasm` binary.
    #[get(type(copy))]
    pub(crate) byte_length: usize,
    /// Optional byte length of the companion `.wasm.gz` file.
    #[get(type(copy))]
    pub(crate) gzip_byte_length: Option<usize>,
    /// Lowercase SHA-256 hex digest of the verified `.wasm` binary.
    pub(crate) sha256: String,
    /// Optional lowercase SHA-256 hex digest of the companion `.wasm.gz` file.
    pub(crate) gzip_sha256: Option<String>,
    /// Whether binaryen `wasm-opt -Oz` optimized the `.wasm` artifact.
    #[get(type(copy))]
    pub(crate) wasm_opt_applied: bool,
    /// All mandatory ABI v2 exports verified via `euv-core`.
    pub(crate) verified_exports: Vec<String>,
    /// Exact Cargo arguments resolved for the guest WASM build.
    pub(crate) cargo_args: Vec<String>,
}

/// Effective documentation build and dev settings resolved from CLI flags, `euv.toml`, and defaults.
#[derive(Clone, Debug, Eq, Getter, PartialEq)]
pub(crate) struct ResolvedDocsSettings {
    /// Resolved source Markdown documentation directory.
    #[get(pub(crate))]
    pub(crate) src_dir: PathBuf,
    /// Resolved destination output directory.
    #[get(pub(crate))]
    pub(crate) out_dir: PathBuf,
    /// Optional effective site brand title override.
    #[get(pub(crate))]
    pub(crate) title: Option<String>,
    /// Effective URL base prefix (empty string for root hosting).
    #[get(pub(crate))]
    pub(crate) base_url: String,
    /// Whether multi-locale WASM site bundling should be used instead of static HTML.
    #[get(pub(crate), type(copy))]
    pub(crate) use_wasm_site: bool,
    /// Whether `--static-html` explicitly forced static HTML mode.
    #[get(pub(crate), type(copy))]
    pub(crate) static_html: bool,
    /// Optional single-locale filter forwarded to WASM docs builds.
    #[get(pub(crate))]
    pub(crate) locale: Option<String>,
    /// Whether WASM docs builds should compile with the release profile.
    #[get(pub(crate), type(copy))]
    pub(crate) release: bool,
}
