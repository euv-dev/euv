/// Canonical project manifest filename discovered by `euv` commands.
pub const EUV_TOML_NAME: &str = "euv.toml";
/// Cargo lockfile name inspected for locked dependency versions such as `wasm-bindgen`.
pub const CARGO_LOCK_NAME: &str = "Cargo.lock";
/// Default fallback crate name when discovering the `wasm-bindgen` runtime version in `Cargo.lock`.
pub const CRATE_WASM_BINDGEN: &str = "wasm-bindgen";

pub(crate) const FALLBACK_CLI_VERSION: &str = env!("CARGO_PKG_VERSION");
pub(crate) const SECTION_APP: &str = "app";
pub(crate) const SECTION_BUILD: &str = "build";
pub(crate) const SECTION_OTA: &str = "ota";
pub(crate) const SECTION_DOCS: &str = "docs";
pub(crate) const SECTION_WORKSPACE: &str = "workspace";
pub(crate) const SECTION_WORKSPACE_PACKAGE: &str = "workspace.package";
pub(crate) const SECTION_PACKAGE: &str = "package";
pub(crate) const SECTION_LIB: &str = "lib";
pub(crate) const SECTION_BIN_ARRAY: &str = "[bin]";
pub(crate) const TOML_PACKAGE_TABLE_HEADER: &str = "[[package]]";
pub(crate) const TOML_WORKSPACE_HEADER: &str = "[workspace]";
pub(crate) const KEY_NAME: &str = "name";
pub(crate) const KEY_VERSION: &str = "version";
pub(crate) const KEY_VERSION_WORKSPACE: &str = "version.workspace";
pub(crate) const KEY_MANIFEST_PATH: &str = "manifest_path";
pub(crate) const ERR_MISSING_RELEASE_VERSION: &str = "Release package has no declared version";
pub(crate) const KEY_BUNDLE_ID: &str = "bundle_id";
pub(crate) const KEY_PACKAGE_ID: &str = "package_id";
pub(crate) const KEY_ID: &str = "id";
pub(crate) const KEY_PACKAGE: &str = "package";
pub(crate) const KEY_ICON: &str = "icon";
pub(crate) const KEY_DEFAULT_TARGETS: &str = "default_targets";
pub(crate) const KEY_RENDER: &str = "render";
pub(crate) const KEY_OUT_DIR: &str = "out_dir";
pub(crate) const KEY_BASE: &str = "base";
pub(crate) const KEY_RAW_WASM: &str = "raw_wasm";
pub(crate) const KEY_SKIP_WASM_OPT: &str = "skip_wasm_opt";
pub(crate) const KEY_INCLUDE_CLI: &str = "include_cli";
pub(crate) const KEY_PARALLEL: &str = "parallel";
pub(crate) const KEY_ANDROID_API_LEVEL: &str = "android_api_level";
pub(crate) const KEY_ANDROID_BUILD_TOOLS: &str = "android_build_tools";
pub(crate) const KEY_IOS_TEAM_ID: &str = "ios_team_id";
pub(crate) const KEY_PROJECT: &str = "project";
pub(crate) const KEY_CHANNEL: &str = "channel";
pub(crate) const KEY_STORE: &str = "store";
pub(crate) const KEY_SERVER_URL: &str = "server_url";
pub(crate) const KEY_PROXY_BASE: &str = "proxy_base";
pub(crate) const KEY_SRC: &str = "src";
pub(crate) const KEY_OUT: &str = "out";
pub(crate) const KEY_TITLE: &str = "title";
pub(crate) const KEY_WASM: &str = "wasm";
pub(crate) const KEY_MEMBERS: &str = "members";
pub(crate) const KEY_CRATE_TYPE: &str = "crate-type";
pub(crate) const TOKEN_CDYLIB: &str = "cdylib";
pub(crate) const TOKEN_TRUE: &str = "true";
pub(crate) const TOKEN_FALSE: &str = "false";
pub(crate) const SHOWCASE_PKG_HINT: &str = "euv-showcase";
pub(crate) const ERR_INVALID_EUV_TOML: &str = "invalid euv.toml syntax";
pub(crate) const ERR_CARGO_MANIFEST_NOT_FOUND: &str =
    "could not locate Cargo.toml in current or ancestor directories";
