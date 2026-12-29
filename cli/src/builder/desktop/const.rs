/// Default showcase package name built for GUI/TUI desktop clients.
pub const DESKTOP_DEFAULT_APP_PACKAGE: &str = "euv-showcase";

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
pub(crate) const DESKTOP_LINUX_ENTRY_BODY: &str = "[Desktop Entry]\nType=Application\nName=Euv Studio\nComment=Cross-platform native Rust UI showcase\nExec=euv-showcase\nIcon=euv\nTerminal=false\nCategories=Development;Graphics;\nMimeType=x-scheme-handler/euv;\nStartupWMClass=euv-showcase\n";

/// Environment variable forwarding the explicit build version into compiled Rust binaries.
pub(crate) const ENV_DESKTOP_BUILD_VERSION: &str = "EUV_BUILD_VERSION";

/// Environment variable setting the macOS minimum deployment target for Cargo and C/Obj-C toolchains.
pub(crate) const ENV_MACOSX_DEPLOYMENT_TARGET: &str = "MACOSX_DEPLOYMENT_TARGET";

/// Environment variable forwarding compiler flags to Cargo desktop builds.
pub(crate) const ENV_DESKTOP_RUSTFLAGS: &str = "RUSTFLAGS";

/// Optional environment variable specifying a target Linux glibc ceiling (e.g. `"2.28"`) built via `cargo zigbuild`.
pub(crate) const ENV_LINUX_GLIBC: &str = "EUV_LINUX_GLIBC";

/// Optional environment variable injecting extra comma-separated Debian `Depends` packages into `.deb` metadata.
pub(crate) const ENV_LINUX_DEB_EXTRA_DEPENDS: &str = "EUV_LINUX_DEB_EXTRA_DEPENDS";

/// Cargo `zigbuild` subcommand used when targeting a pinned older Linux glibc baseline.
pub(crate) const DESKTOP_ARG_ZIGBUILD: &str = "zigbuild";

/// Rustc static MSVC CRT flag eliminating external `VCRUNTIME140.dll` runtime dependencies on Windows.
pub(crate) const DESKTOP_WIN_CRT_STATIC_FLAG: &str = "-C target-feature=+crt-static";

/// Substring checked before appending `DESKTOP_WIN_CRT_STATIC_FLAG`.
pub(crate) const DESKTOP_WIN_CRT_STATIC_TOKEN: &str = "crt-static";

/// Target triple suffix identifying MSVC Windows targets.
pub(crate) const DESKTOP_TRIPLE_MSVC_SUFFIX: &str = "-msvc";

/// Target triple suffix identifying GNU Linux targets eligible for glibc version pinning.
pub(crate) const DESKTOP_TRIPLE_LINUX_GNU_SUFFIX: &str = "-unknown-linux-gnu";

/// Default Debian `Depends` baseline matching the glibc 2.28 release target.
pub(crate) const DEB_DEFAULT_DEPENDS: &str = "libc6 (>= 2.28)";

/// Minimum macOS deployment version for Intel (`x86_64`) bundles.
pub(crate) const MACOS_MIN_SYSTEM_VERSION_X86_64: &str = "10.15";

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

/// Smoke-test flag putting `euv-showcase` into headless mode.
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

/// Minimum macOS version declared inside generated Apple Silicon (`.app/Contents/Info.plist`) bundles.
pub(crate) const MACOS_MIN_SYSTEM_VERSION: &str = "11.0";

/// Maximum `hdiutil create` attempts used to ride out transient macOS `Resource busy` lockouts.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_HDIUTIL_MAX_ATTEMPTS: u32 = 5;

/// Linear per-attempt backoff base duration in seconds between `hdiutil create` retries.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_HDIUTIL_BACKOFF_SECS: u64 = 1;

/// XML property list template used to generate macOS `.app/Contents/Info.plist`.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_INFO_PLIST_TEMPLATE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>CFBundleDevelopmentRegion</key>\n\
  <string>en</string>\n\
  <key>CFBundleDisplayName</key>\n\
  <string>{{APP_NAME}}</string>\n\
  <key>CFBundleExecutable</key>\n\
  <string>{{BIN_NAME}}</string>\n\
  <key>CFBundleIconFile</key>\n\
  <string>{{ICON_FILE}}</string>\n\
  <key>CFBundleIdentifier</key>\n\
  <string>{{BUNDLE_ID}}</string>\n\
  <key>CFBundleInfoDictionaryVersion</key>\n\
  <string>6.0</string>\n\
  <key>CFBundleName</key>\n\
  <string>{{APP_NAME}}</string>\n\
  <key>CFBundlePackageType</key>\n\
  <string>APPL</string>\n\
  <key>CFBundleShortVersionString</key>\n\
  <string>{{VERSION}}</string>\n\
  <key>CFBundleVersion</key>\n\
  <string>{{VERSION}}</string>\n\
  <key>LSMinimumSystemVersion</key>\n\
  <string>{{MIN_OS}}</string>\n\
  <key>NSAppTransportSecurity</key>\n\
  <dict>\n\
    <key>NSAllowsArbitraryLoads</key>\n\
    <true/>\n\
    <key>NSAllowsLocalNetworking</key>\n\
    <true/>\n\
  </dict>\n\
  <key>NSBonjourServices</key>\n\
  <array>\n\
    <string>_http._tcp</string>\n\
    <string>_https._tcp</string>\n\
    <string>_euv._tcp</string>\n\
  </array>\n\
  <key>NSCameraUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses the camera when you enable live camera capture or scanning.</string>\n\
  <key>NSHighResolutionCapable</key>\n\
  <true/>\n\
  <key>NSMicrophoneUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses the microphone when you enable voice input or calls.</string>\n\
  <key>NSAppleEventsUsageDescription</key>\n\
  <string>{{APP_NAME}} sends Apple events when you trigger desktop automation workflows.</string>\n\
  <key>NSDesktopFolderUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses your Desktop folder when you open or save workspace files.</string>\n\
  <key>NSDocumentsFolderUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses your Documents folder when you open or save workspace files.</string>\n\
  <key>NSDownloadsFolderUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses your Downloads folder when you import or export files.</string>\n\
  <key>NSNetworkVolumesUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses network volumes when you open projects stored on remote shares.</string>\n\
  <key>NSRemovableVolumesUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses removable volumes when you open projects stored on external drives.</string>\n\
  <key>NSLocalNetworkUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses the local network to discover companion devices and servers.</string>\n\
  <key>NSBluetoothAlwaysUsageDescription</key>\n\
  <string>{{APP_NAME}} uses Bluetooth to communicate with nearby peripherals.</string>\n\
  <key>NSLocationUsageDescription</key>\n\
  <string>{{APP_NAME}} uses your location when you enable location-aware features.</string>\n\
  <key>NSContactsUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses contacts when you pick recipients or share items.</string>\n\
  <key>NSCalendarsUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses calendars when you view or schedule events.</string>\n\
  <key>NSRemindersUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses reminders when you manage tasks.</string>\n\
  <key>NSPhotoLibraryUsageDescription</key>\n\
  <string>{{APP_NAME}} accesses the photo library when you attach or save media.</string>\n\
  <key>NSSpeechRecognitionUsageDescription</key>\n\
  <string>{{APP_NAME}} uses speech recognition to transcribe spoken voice input.</string>\n\
  <key>NSSystemAdministrationUsageDescription</key>\n\
  <string>{{APP_NAME}} requests administrative access only for user-approved system operations.</string>\n\
</dict>\n\
</plist>\n";

/// Temporary entitlements filename passed to `codesign --entitlements` during macOS `.dmg` staging.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_ENTITLEMENTS_FILE: &str = "entitlements.plist";

/// Safe ad-hoc-compatible non-sandboxed macOS entitlements XML property list.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const MACOS_ENTITLEMENTS_PLIST_TEMPLATE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>com.apple.security.app-sandbox</key>\n\
  <false/>\n\
  <key>com.apple.security.cs.allow-jit</key>\n\
  <true/>\n\
  <key>com.apple.security.cs.allow-unsigned-executable-memory</key>\n\
  <true/>\n\
  <key>com.apple.security.cs.disable-library-validation</key>\n\
  <true/>\n\
  <key>com.apple.security.network.client</key>\n\
  <true/>\n\
  <key>com.apple.security.network.server</key>\n\
  <true/>\n\
  <key>com.apple.security.device.audio-input</key>\n\
  <true/>\n\
  <key>com.apple.security.device.camera</key>\n\
  <true/>\n\
  <key>com.apple.security.device.bluetooth</key>\n\
  <true/>\n\
  <key>com.apple.security.device.usb</key>\n\
  <true/>\n\
  <key>com.apple.security.device.print</key>\n\
  <true/>\n\
  <key>com.apple.security.personal-information.addressbook</key>\n\
  <true/>\n\
  <key>com.apple.security.personal-information.calendars</key>\n\
  <true/>\n\
  <key>com.apple.security.personal-information.location</key>\n\
  <true/>\n\
  <key>com.apple.security.personal-information.photos-library</key>\n\
  <true/>\n\
  <key>com.apple.security.automation.apple-events</key>\n\
  <true/>\n\
  <key>com.apple.security.files.user-selected.read-write</key>\n\
  <true/>\n\
  <key>com.apple.security.files.downloads.read-write</key>\n\
  <true/>\n\
</dict>\n\
</plist>\n";

/// Side-by-side Windows application manifest filename suffix (`<bin>.exe.manifest`).
pub(crate) const WINDOWS_MANIFEST_SUFFIX: &str = ".manifest";

/// Default Windows 4-part assembly identity version fallback.
pub(crate) const WINDOWS_DEFAULT_ASSEMBLY_VERSION: &str = "1.0.0.0";

/// Template placeholder token for the desktop application display name.
pub(crate) const DESKTOP_PLACEHOLDER_APP_NAME: &str = "{{APP_NAME}}";

/// Template placeholder token for the desktop primary executable name.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const DESKTOP_PLACEHOLDER_BIN_NAME: &str = "{{BIN_NAME}}";

/// Template placeholder token for the macOS bundle icon filename.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const DESKTOP_PLACEHOLDER_ICON_FILE: &str = "{{ICON_FILE}}";

/// Template placeholder token for the reverse-DNS bundle identifier.
pub(crate) const DESKTOP_PLACEHOLDER_BUNDLE_ID: &str = "{{BUNDLE_ID}}";

/// Template placeholder token for the semantic application version.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const DESKTOP_PLACEHOLDER_VERSION: &str = "{{VERSION}}";

/// Template placeholder token for the minimum supported macOS version.
#[cfg(any(test, target_os = "macos"))]
pub(crate) const DESKTOP_PLACEHOLDER_MIN_OS: &str = "{{MIN_OS}}";

/// Template placeholder token for the 4-part Windows assembly version.
pub(crate) const DESKTOP_PLACEHOLDER_ASSEMBLY_VER: &str = "{{ASSEMBLY_VER}}";

/// Side-by-side Windows application manifest XML declaring `asInvoker`, Win10/11 compatibility, PerMonitorV2 DPI, long paths, and UTF-8 code page.
pub(crate) const WINDOWS_APP_MANIFEST_TEMPLATE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">\n\
  <assemblyIdentity version=\"{{ASSEMBLY_VER}}\" processorArchitecture=\"*\" name=\"{{BUNDLE_ID}}\" type=\"win32\"/>\n\
  <description>{{APP_NAME}}</description>\n\
  <trustInfo xmlns=\"urn:schemas-microsoft-com:asm.v3\">\n\
    <security>\n\
      <requestedPrivileges>\n\
        <requestedExecutionLevel level=\"asInvoker\" uiAccess=\"false\"/>\n\
      </requestedPrivileges>\n\
    </security>\n\
  </trustInfo>\n\
  <compatibility xmlns=\"urn:schemas-microsoft-com:compatibility.v1\">\n\
    <application>\n\
      <supportedOS Id=\"{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}\"/>\n\
      <supportedOS Id=\"{1f676c76-80e1-4239-95bb-83d0f6d0da78}\"/>\n\
      <supportedOS Id=\"{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}\"/>\n\
      <supportedOS Id=\"{35138b9a-5d96-4fbd-8e2d-a2440225f93a}\"/>\n\
    </application>\n\
  </compatibility>\n\
  <application xmlns=\"urn:schemas-microsoft-com:asm.v3\">\n\
    <windowsSettings>\n\
      <dpiAware xmlns=\"http://schemas.microsoft.com/SMI/2005/WindowsSettings\">true/pm</dpiAware>\n\
      <dpiAwareness xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">PerMonitorV2, PerMonitor</dpiAwareness>\n\
      <longPathAware xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">true</longPathAware>\n\
      <activeCodePage xmlns=\"http://schemas.microsoft.com/SMI/2019/WindowsSettings\">UTF-8</activeCodePage>\n\
    </windowsSettings>\n\
  </application>\n\
</assembly>\n";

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
