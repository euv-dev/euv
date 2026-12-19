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

/// Native macOS disk-image installer extension.
pub const DESKTOP_INSTALLER_EXT_MACOS: &str = "dmg";

/// Native Windows graphical setup installer extension.
pub const DESKTOP_INSTALLER_EXT_WINDOWS: &str = "exe";

/// Native Linux Debian package installer extension.
pub const DESKTOP_INSTALLER_EXT_LINUX: &str = "deb";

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

/// Default reverse-DNS bundle identifier prefix for desktop installers.
pub(crate) const DESKTOP_DEFAULT_BUNDLE_PREFIX: &str = "dev.euv.";

/// Debian architecture label for 64-bit x86 Linux packages.
pub(crate) const DESKTOP_DEB_ARCH_AMD64: &str = "amd64";

/// Debian architecture label for 64-bit ARM Linux packages.
pub(crate) const DESKTOP_DEB_ARCH_ARM64: &str = "arm64";

/// Windows architecture label for 64-bit ARM release installers.
pub(crate) const DESKTOP_ARCH_AARCH64: &str = "aarch64";

/// GNU `ar` archive magic header bytes required at byte 0 of `.deb` packages.
pub(crate) const DEB_AR_MAGIC: &[u8] = b"!<arch>\n";

/// Debian binary format version member name inside `.deb` archives.
pub(crate) const DEB_MEMBER_BINARY: &str = "debian-binary";

/// Debian binary format version payload bytes.
pub(crate) const DEB_FORMAT_VERSION: &[u8] = b"2.0\n";

/// Debian control archive member name inside `.deb` archives.
pub(crate) const DEB_MEMBER_CONTROL: &str = "control.tar.gz";

/// Debian data archive member name inside `.deb` archives (gzip fallback).
pub(crate) const DEB_MEMBER_DATA: &str = "data.tar.gz";

/// Debian data archive member name inside `.deb` archives (xz compressed).
pub(crate) const DEB_MEMBER_DATA_XZ: &str = "data.tar.xz";

/// macOS `hdiutil` LZFSE compressed disk image format flag (`ULFO`, macOS 10.11+).
#[cfg(target_os = "macos")]
pub(crate) const MACOS_DMG_FORMAT_ULFO: &str = "ULFO";

/// Default Debian maintainer string embedded in generated `.deb` control metadata.
pub(crate) const DEB_DEFAULT_MAINTAINER: &str = "EUV Developers <dev@devhub.vip>";

/// Post-install shell script refreshing desktop entries and icon caches after `.deb` installation.
pub(crate) const DEB_POSTINST_SCRIPT: &str = "#!/bin/sh\nset -e\nif command -v update-desktop-database >/dev/null 2>&1; then\n  update-desktop-database -q /usr/share/applications || true\nfi\nif command -v gtk-update-icon-cache >/dev/null 2>&1; then\n  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true\nfi\n";

/// Minimum macOS version declared inside generated `.app/Contents/Info.plist`.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_MIN_SYSTEM_VERSION: &str = "12.0";

/// Maximum `hdiutil create` attempts used to ride out transient macOS `Resource busy` lockouts.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_HDIUTIL_MAX_ATTEMPTS: u32 = 5;

/// Linear per-attempt backoff base duration in seconds between `hdiutil create` retries.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_HDIUTIL_BACKOFF_SECS: u64 = 1;

/// XML property list template used to generate macOS `.app/Contents/Info.plist`.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_INFO_PLIST_TEMPLATE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n  <key>CFBundleDevelopmentRegion</key>\n  <string>en</string>\n  <key>CFBundleDisplayName</key>\n  <string>{{APP_NAME}}</string>\n  <key>CFBundleExecutable</key>\n  <string>{{BIN_NAME}}</string>\n  <key>CFBundleIconFile</key>\n  <string>{{ICON_FILE}}</string>\n  <key>CFBundleIdentifier</key>\n  <string>{{BUNDLE_ID}}</string>\n  <key>CFBundleInfoDictionaryVersion</key>\n  <string>6.0</string>\n  <key>CFBundleName</key>\n  <string>{{APP_NAME}}</string>\n  <key>CFBundlePackageType</key>\n  <string>APPL</string>\n  <key>CFBundleShortVersionString</key>\n  <string>{{VERSION}}</string>\n  <key>CFBundleVersion</key>\n  <string>{{VERSION}}</string>\n  <key>LSMinimumSystemVersion</key>\n  <string>{{MIN_OS}}</string>\n  <key>NSCameraUsageDescription</key>\n  <string>{{APP_NAME}} accesses the camera when you enable live camera capture or scanning.</string>\n  <key>NSHighResolutionCapable</key>\n  <true/>\n  <key>NSMicrophoneUsageDescription</key>\n  <string>{{APP_NAME}} accesses the microphone when you enable voice input or calls.</string>\n</dict>\n</plist>\n";

/// Inno Setup architecture selector for x86_64 Windows installers.
pub(crate) const WINDOWS_INNO_ARCH_X64: &str = "x64compatible";

/// Windows installer publisher string embedded in Inno Setup and NSIS scripts.
pub(crate) const WINDOWS_INSTALLER_PUBLISHER: &str = "EUV";

/// Extended-length Windows verbatim path prefix rejected by Inno Setup and NSIS compilers.
pub(crate) const WINDOWS_VERBATIM_PREFIX: &str = r"\\?\";

/// Extended-length Windows verbatim UNC prefix normalized to standard `\\` UNC paths.
pub(crate) const WINDOWS_VERBATIM_UNC_PREFIX: &str = r"\\?\UNC\";

/// Standard Windows UNC path prefix restored when stripping verbatim UNC paths.
pub(crate) const WINDOWS_UNC_PREFIX: &str = r"\\";

/// Default Inno Setup compiler executable candidates checked on Windows hosts.
#[cfg(target_os = "windows")]
pub(crate) const WINDOWS_INNO_CANDIDATES: &[&str] = &[
    "iscc",
    "ISCC.exe",
    r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    r"C:\Program Files\Inno Setup 6\ISCC.exe",
];

/// Default NSIS compiler executable candidates checked as fallback on Windows hosts.
#[cfg(target_os = "windows")]
pub(crate) const WINDOWS_NSIS_CANDIDATES: &[&str] = &[
    "makensis",
    "makensis.exe",
    r"C:\Program Files (x86)\NSIS\makensis.exe",
    r"C:\Program Files\NSIS\makensis.exe",
];

/// Error message when no Windows installer compiler (Inno Setup or NSIS) is available.
#[cfg(target_os = "windows")]
pub(crate) const ERR_WINDOWS_INSTALLER_TOOL_MISSING: &str =
    "Windows installer compiler not found; install Inno Setup 6 (ISCC.exe) or NSIS (makensis.exe)";
