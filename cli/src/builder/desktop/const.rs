/// Default showcase package name built for GUI/TUI desktop clients.
pub const DESKTOP_DEFAULT_APP_PACKAGE: &str = "euv-example";

/// CLI package name bundled alongside the desktop showcase when `include_cli` is enabled.
pub const DESKTOP_CLI_PACKAGE: &str = "euv-cli";

/// Default CLI binary stem (`euv` / `euv.exe`).
pub const DESKTOP_CLI_BIN_NAME: &str = "euv";

/// macOS icon filename placed into staged desktop output directories.
pub const DESKTOP_ICON_MACOS: &str = "euv.icns";

/// Windows icon filename placed into staged desktop output directories.
pub const DESKTOP_ICON_WINDOWS: &str = "euv.ico";

/// Linux 512px PNG icon filename placed into staged desktop output directories.
pub const DESKTOP_ICON_LINUX: &str = "euv.png";

/// Linux desktop icon pixel dimension.
pub const DESKTOP_ICON_LINUX_SIZE: u32 = 512;

/// Linux FreeDesktop entry filename staged alongside hicolor PNG icons.
pub(crate) const DESKTOP_LINUX_ENTRY_FILE: &str = "euv.desktop";

/// Linux FreeDesktop `.desktop` entry referencing the hicolor `euv` application icon theme.
pub(crate) const DESKTOP_LINUX_ENTRY_BODY: &str = "[Desktop Entry]\nType=Application\nName=Euv Studio\nComment=Cross-platform native Rust UI showcase\nExec=euv-example\nIcon=euv\nTerminal=false\nCategories=Development;Graphics;\n";

/// Platform label for macOS desktop bundles.
pub(crate) const DESKTOP_LABEL_MACOS: &str = "macos";

/// Platform label for Windows desktop bundles.
pub(crate) const DESKTOP_LABEL_WINDOWS: &str = "windows";

/// Platform label for Linux desktop bundles.
pub(crate) const DESKTOP_LABEL_LINUX: &str = "linux";

/// Platform label for interactive TUI terminal bundles.
pub(crate) const DESKTOP_LABEL_TUI: &str = "tui";

/// Platform label for static CLI terminal bundles.
pub(crate) const DESKTOP_LABEL_CLI: &str = "cli";

/// Architecture label for 64-bit ARM desktop release assets.
pub(crate) const DESKTOP_ARCH_ARM64: &str = "arm64";

/// Architecture label for 64-bit x86 desktop release assets.
pub(crate) const DESKTOP_ARCH_X86_64: &str = "x86_64";

/// Windows executable filename suffix.
pub(crate) const DESKTOP_EXE_SUFFIX_WINDOWS: &str = ".exe";

/// Default archive extension for Unix desktop release assets.
pub(crate) const DESKTOP_ARCHIVE_EXT_TAR_GZ: &str = "tar.gz";

/// Default archive extension for Windows desktop release assets.
pub(crate) const DESKTOP_ARCHIVE_EXT_ZIP: &str = "zip";

/// Output directory prefix used for staged desktop clients (`dist/client-<platform>`).
pub(crate) const DESKTOP_OUT_DIR_PREFIX: &str = "dist/client-";

/// Cargo executable binary name.
pub(crate) const DESKTOP_BIN_CARGO: &str = "cargo";

/// Cargo `build` subcommand.
pub(crate) const DESKTOP_ARG_BUILD: &str = "build";

/// Cargo `metadata` subcommand.
pub(crate) const DESKTOP_ARG_METADATA: &str = "metadata";

/// Cargo `--no-deps` flag.
pub(crate) const DESKTOP_ARG_NO_DEPS: &str = "--no-deps";

/// Cargo `--format-version` flag.
pub(crate) const DESKTOP_ARG_FORMAT_VERSION: &str = "--format-version";

/// Cargo `--release` flag.
pub(crate) const DESKTOP_ARG_RELEASE: &str = "--release";

/// Cargo `--package` flag.
pub(crate) const DESKTOP_ARG_PACKAGE: &str = "--package";

/// Cargo `--target` flag.
pub(crate) const DESKTOP_ARG_TARGET: &str = "--target";

/// Cargo `--features` flag.
pub(crate) const DESKTOP_ARG_FEATURES: &str = "--features";

/// Smoke-test flag putting `euv-example` into headless mode.
pub(crate) const DESKTOP_SMOKE_HEADLESS: &str = "--headless";

/// Smoke-test flag selecting deterministic software rasterization.
pub(crate) const DESKTOP_SMOKE_SOFTWARE: &str = "--software";

/// Smoke-test subcommand run against the staged `euv` CLI binary.
pub(crate) const DESKTOP_SMOKE_DOCTOR: &str = "doctor";

/// Cargo release profile output folder name.
pub(crate) const DESKTOP_PROFILE_RELEASE: &str = "release";

/// Cargo debug profile output folder name.
pub(crate) const DESKTOP_PROFILE_DEBUG: &str = "debug";

/// Default Cargo target folder name.
pub(crate) const DESKTOP_TARGET_DIR_NAME: &str = "target";

/// Environment variable overriding Cargo target directory.
pub(crate) const DESKTOP_ENV_TARGET_DIR: &str = "CARGO_TARGET_DIR";

/// JSON key for packages array in `cargo metadata`.
pub(crate) const DESKTOP_META_PACKAGES: &str = "packages";

/// JSON key for package name in `cargo metadata`.
pub(crate) const DESKTOP_META_NAME: &str = "name";

/// JSON key for package version in `cargo metadata`.
pub(crate) const DESKTOP_META_VERSION: &str = "version";

/// JSON key for package targets array in `cargo metadata`.
pub(crate) const DESKTOP_META_TARGETS: &str = "targets";

/// JSON key for target kind array in `cargo metadata`.
pub(crate) const DESKTOP_META_KIND: &str = "kind";

/// JSON key for workspace target directory in `cargo metadata`.
pub(crate) const DESKTOP_META_TARGET_DIR: &str = "target_directory";

/// Fallback version string when metadata omits a version field.
pub(crate) const DESKTOP_FALLBACK_VERSION: &str = "0.0.0";

/// Error message when `cargo metadata` cannot resolve the desktop package.
pub(crate) const ERR_DESKTOP_METADATA: &str = "Failed to resolve desktop package metadata";

/// Error message when a compiled desktop binary cannot be located after `cargo build`.
pub(crate) const ERR_DESKTOP_BINARY_MISSING: &str = "Compiled desktop executable not found";

/// Error message when a desktop build or smoke command exits non-zero.
pub(crate) const ERR_DESKTOP_CMD_FAILED: &str =
    "Desktop build or smoke command exited with non-zero status";
