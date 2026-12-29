use super::*;

/// Default configuration matching `scripts/build/build-web.sh` (`euv-showcase`, `dist/web`, `./`, release).
impl Default for WebBuildConfig {
    /// Constructs a release zero-JS WebAssembly build configuration for `euv-showcase`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `WebBuildConfig`.
    fn default() -> Self {
        Self {
            repo_root: PathBuf::from("."),
            package: WEB_DEFAULT_PACKAGE.to_string(),
            out_dir: PathBuf::from(WEB_DEFAULT_OUT_DIR),
            base_url: WEB_DEFAULT_ASSET_BASE.to_string(),
            title: WEB_DEFAULT_TITLE.to_string(),
            version: None,
            icon_path: None,
            archive_path: None,
            features: Vec::new(),
            no_default_features: false,
            release: true,
            skip_wasm_opt: false,
            simd128: false,
            raw_wasm: false,
            verify: true,
            theme_variants: false,
        }
    }
}
