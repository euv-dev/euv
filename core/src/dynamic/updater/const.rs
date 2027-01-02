/// Default GitHub REST API base URL queried for latest release metadata.
pub const RELEASE_GITHUB_API_BASE: &str = "https://api.github.com";

/// Default dynamic WASM slot identifier receiving verified release hot-update modules.
pub const RELEASE_HOT_UPDATE_SLOT: &str = "euv_release_hot_update";

/// Canonical `SHA256SUMS.txt` filename emitted alongside GitHub release artifacts.
pub const RELEASE_CHECKSUMS_FILENAME: &str = "SHA256SUMS.txt";

/// Suffix identifying a direct `euv` ABI dynamic `.wasm` hot-update release asset.
pub const RELEASE_DYNAMIC_WASM_SUFFIX: &str = "-dynamic.wasm";

/// Suffix identifying a raw Full-App ABI v2 guest `.wasm` release asset.
pub const RELEASE_GUEST_WASM_SUFFIX: &str = "-guest.wasm";

/// Suffix identifying a gzip-compressed Full-App ABI v2 guest `.wasm.gz` release asset.
pub const RELEASE_GUEST_WASM_GZ_SUFFIX: &str = "-guest.wasm.gz";

/// Badge label shown on quarantined version history items in updater UIs.
pub const UPDATER_BADGE_QUARANTINED: &str = "Quarantined";

/// Badge label shown when a Full-App Dynamic WASM update rolled back to a warm LKG runtime.
pub const UPDATER_BADGE_LKG_FALLBACK: &str = "LKG Fallback Active";

/// Suffix identifying a WebAssembly release tarball.
pub(crate) const RELEASE_WEB_WASM_TAR_SUFFIX: &str = "-web-wasm.tar.gz";

/// GitHub REST API query path returning published releases with attached assets.
pub(crate) const RELEASE_GITHUB_RELEASES_QUERY: &str = "releases?per_page=20";

/// Fallback semantic version string formatted when a packed version code is zero.
pub(crate) const RELEASE_ZERO_VERSION: &str = "0.0.0";

/// File extension identifying raw WebAssembly binaries.
pub(crate) const RELEASE_WASM_EXT: &str = ".wasm";

/// File extension identifying partial in-flight downloads before atomic rename.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_PART_EXT: &str = ".part";

/// File extension identifying captured HTTP response headers during `curl` transfers.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const RELEASE_HDR_EXT: &str = ".headers";

/// Subdirectory under the persistent app data folder (or temp fallback) storing downloaded release packages.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_UPDATES_DIR_NAME: &str = "euv-updates";

/// File extension appended to a verified cached release artifact to store its lowercase SHA-256 digest.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_SHA256_EXT: &str = ".sha256";

/// Manifest filename recording the active persisted dynamic `.wasm` hot-update under `download_dir`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_ACTIVE_WASM_MANIFEST: &str = "active_wasm.json";

/// Temporary file suffix used during atomic write-and-rename staging operations.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_TMP_EXT: &str = ".tmp";

/// Staged dynamic `.wasm` filename written inside `RELEASE_WASM_STAGE_DIR`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_WASM_STAGED_FILENAME: &str = "app.wasm";

/// Environment variable overriding the default root directory storing cached release packages.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_EUV_UPDATES_DIR: &str = "EUV_UPDATES_DIR";

/// XDG base data directory environment variable respected on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_XDG_DATA_HOME: &str = "XDG_DATA_HOME";

/// POSIX user home directory environment variable used to build persistent app data paths.
#[cfg(all(not(target_arch = "wasm32"), not(windows)))]
pub(crate) const ENV_HOME: &str = "HOME";

/// Windows local application data environment variable used for persistent update storage.
#[cfg(windows)]
pub(crate) const ENV_LOCALAPPDATA: &str = "LOCALAPPDATA";

/// macOS persistent application support directory relative to `$HOME`.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_APP_SUPPORT_REL: &str = "Library/Application Support";

/// Unix persistent local data directory relative to `$HOME`.
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos"), not(windows)))]
pub(crate) const LINUX_LOCAL_SHARE_REL: &str = ".local/share";

/// Fallback sanitized path segment when a repo slug or asset name is empty.
pub(crate) const RELEASE_FALLBACK_SEGMENT: &str = "release";

/// Subdirectory under a version folder staging extracted `.wasm` hot-update payloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RELEASE_WASM_STAGE_DIR: &str = "wasm";

/// Minimum elapsed milliseconds between throttled non-milestone OS progress notifications.
pub(crate) const RELEASE_NOTIFY_INTERVAL_MS: u64 = 1_000;

/// Minimum percentage delta between throttled OS progress notifications.
pub(crate) const RELEASE_NOTIFY_MIN_PCT_STEP: u8 = 5;

/// JSON field name for a GitHub release tag.
pub(crate) const GH_KEY_TAG_NAME: &str = "tag_name";

/// JSON field name for a GitHub release title.
pub(crate) const GH_KEY_NAME: &str = "name";

/// JSON field name for a GitHub release body markdown.
pub(crate) const GH_KEY_BODY: &str = "body";

/// JSON field name for a GitHub release HTML URL.
pub(crate) const GH_KEY_HTML_URL: &str = "html_url";

/// JSON field name for a GitHub release publication timestamp.
pub(crate) const GH_KEY_PUBLISHED_AT: &str = "published_at";

/// JSON field name for a GitHub release draft flag.
pub(crate) const GH_KEY_DRAFT: &str = "draft";

/// JSON field name for a GitHub release prerelease flag.
pub(crate) const GH_KEY_PRERELEASE: &str = "prerelease";

/// JSON field name for a GitHub release assets array.
pub(crate) const GH_KEY_ASSETS: &str = "assets";

/// JSON field name for a GitHub release asset download URL.
pub(crate) const GH_KEY_DOWNLOAD_URL: &str = "browser_download_url";

/// JSON field name for a GitHub release asset byte size.
pub(crate) const GH_KEY_SIZE: &str = "size";

/// JSON field name for a GitHub release asset MIME content type.
pub(crate) const GH_KEY_CONTENT_TYPE: &str = "content_type";

/// Lowercase HTTP header prefix for `Content-Length`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_HDR_CONTENT_LENGTH: &str = "content-length:";

/// Lowercase HTTP header prefix for `Content-Range`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_HDR_CONTENT_RANGE: &str = "content-range:";

/// USTAR POSIX tar header block size in bytes.
pub(crate) const USTAR_BLOCK_BYTES: usize = 512;

/// Architecture label for 64-bit ARM (`aarch64`).
pub(crate) const ARCH_AARCH64: &str = "aarch64";

/// Architecture label for 64-bit ARM alias (`arm64`).
pub(crate) const ARCH_ARM64: &str = "arm64";

/// Architecture label for 64-bit x86 (`x86_64`).
pub(crate) const ARCH_X86_64: &str = "x86_64";

/// Architecture label for 64-bit x86 Debian alias (`amd64`).
pub(crate) const ARCH_AMD64: &str = "amd64";

/// Architecture label for 32-bit ARM (`arm`).
pub(crate) const ARCH_ARM: &str = "arm";

/// Architecture label for WebAssembly 32-bit (`wasm32`).
pub(crate) const ARCH_WASM32: &str = "wasm32";

/// Candidate suffixes matching macOS arm64 installers in priority order.
pub(crate) const SUFFIXES_MACOS_ARM64: [&str; 3] = [
    "-macos-arm64.dmg",
    "-macos-aarch64.dmg",
    "-macos-arm64.tar.gz",
];

/// Candidate suffixes matching macOS x86_64 installers in priority order.
pub(crate) const SUFFIXES_MACOS_X64: [&str; 2] = ["-macos-x86_64.dmg", "-macos-x86_64.tar.gz"];

/// Candidate suffixes matching Windows x86_64 installers in priority order.
pub(crate) const SUFFIXES_WIN_X64: [&str; 3] = [
    "-windows-x86_64-setup.exe",
    "-windows-x86_64.msi",
    "-windows-x86_64.zip",
];

/// Candidate suffixes matching Windows aarch64 installers in priority order.
pub(crate) const SUFFIXES_WIN_ARM64: [&str; 3] = [
    "-windows-aarch64-setup.exe",
    "-windows-aarch64.msi",
    "-windows-aarch64.zip",
];

/// Candidate suffixes matching Linux x86_64 installers in priority order.
pub(crate) const SUFFIXES_LINUX_X64: [&str; 3] = [
    "-linux-amd64.deb",
    "-linux-x86_64.appimage",
    "-linux-x86_64.tar.gz",
];

/// Candidate suffixes matching Linux aarch64 installers in priority order.
pub(crate) const SUFFIXES_LINUX_ARM64: [&str; 3] = [
    "-linux-arm64.deb",
    "-linux-aarch64.appimage",
    "-linux-aarch64.tar.gz",
];

/// Candidate suffixes matching Android arm64 installers in priority order.
pub(crate) const SUFFIXES_ANDROID_ARM64: [&str; 3] = [
    "-android-arm64.apk",
    "-android-arm64-v8a.apk",
    "-android-aarch64.apk",
];

/// Candidate suffixes matching Android armv7 installers in priority order.
pub(crate) const SUFFIXES_ANDROID_ARMV7: [&str; 1] = ["-android-armeabi-v7a.apk"];

/// Candidate suffixes matching Android x86_64 installers in priority order.
pub(crate) const SUFFIXES_ANDROID_X64: [&str; 1] = ["-android-x86_64.apk"];

/// Candidate suffixes matching iOS simulator arm64 bundles in priority order.
pub(crate) const SUFFIXES_IOS_SIM_ARM64: [&str; 1] = ["-ios-sim.tar.gz"];

/// Candidate suffixes matching iOS simulator x86_64 bundles in priority order.
pub(crate) const SUFFIXES_IOS_SIM_X64: [&str; 1] = ["-ios-sim-x86_64.tar.gz"];

/// Candidate suffixes matching iOS device packages in priority order.
pub(crate) const SUFFIXES_IOS_DEVICE: [&str; 2] = [".ipa", "-ios-arm64.tar.gz"];

/// Candidate suffixes matching WebAssembly bundles in priority order.
pub(crate) const SUFFIXES_WEB: [&str; 1] = [RELEASE_WEB_WASM_TAR_SUFFIX];

/// Error message returned when a release repository slug is invalid.
pub(crate) const UPDATER_ERR_INVALID_REPO: &str =
    "invalid GitHub repository slug (expected owner/repo)";

/// Error message returned when a download was cancelled by the user.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const UPDATER_ERR_CANCELLED: &str = "download cancelled";

/// Error message returned when no matching release asset exists for the requested kind.
pub(crate) const UPDATER_ERR_NO_ASSET: &str = "no matching release asset available for this target";

/// Error message returned when a downloaded file fails SHA-256 verification.
pub(crate) const UPDATER_ERR_SHA256_MISMATCH: &str = "SHA-256 checksum mismatch";

/// Error message returned when a native mobile host lacks a registered HTTPS transport.
#[cfg(not(any(
    target_arch = "wasm32",
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)))]
pub(crate) const UPDATER_ERR_NO_HTTP_HANDLER: &str =
    "no native HTTPS download handler registered for this platform";

/// Error message returned when launching the OS installer fails.
pub(crate) const UPDATER_ERR_INSTALL_FAILED: &str =
    "unable to launch local installer package on this platform";

/// Error message returned when GitHub release JSON is missing `tag_name`.
pub(crate) const UPDATER_ERR_MISSING_TAG: &str = "release metadata missing tag_name";

/// Error message returned when GitHub releases JSON is neither an array nor an object.
pub(crate) const UPDATER_ERR_INVALID_RELEASES: &str = "expected GitHub release object or array";

/// Error message returned when a tarball payload contains no `.wasm` entry.
pub(crate) const UPDATER_ERR_NO_WASM_IN_TAR: &str = "release archive contains no .wasm binary";

/// Error message returned when a release URL is neither `http://` nor `https://`.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const UPDATER_ERR_INVALID_URL: &str = "invalid release URL scheme";

/// Error message returned when no `WasmDynamicManager` is bound to mount a downloaded `.wasm` update.
pub(crate) const UPDATER_ERR_NO_WASM_MANAGER: &str =
    "dynamic WASM manager unavailable; unable to hot-apply .wasm update";

/// Error message returned when a downloaded `.wasm` binary does not export the `euv_render` dynamic ABI.
pub(crate) const UPDATER_ERR_INVALID_DYNAMIC_WASM: &str =
    "downloaded .wasm does not export euv_render dynamic ABI";

/// Error message returned when mounting a verified `.wasm` update into `WasmDynamicManager` fails.
pub(crate) const UPDATER_ERR_WASM_APPLY_FAILED: &str = "failed to apply dynamic .wasm update";

/// Error message returned when staging a verified `.wasm` binary onto local disk fails.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const UPDATER_ERR_WASM_STAGE_FAILED: &str =
    "failed to stage verified .wasm update to disk";

/// `curl` executable name used for streaming HTTPS transfers on desktop hosts.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CMD_CURL: &str = "curl";

/// `curl` flag batch enabling fail-on-HTTP-error, silent mode, and redirect following.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_FLAGS: &str = "-fSL";

/// `curl` unbuffered output flag ensuring `.part` file size updates smoothly during downloads.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_NO_BUFFER: &str = "-N";

/// `curl` retry flag.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_RETRY: &str = "--retry";

/// `curl` connect timeout flag.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_CONNECT_TIMEOUT: &str = "--connect-timeout";

/// `curl` total transfer timeout flag.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_MAX_TIME: &str = "--max-time";

/// `curl` low-speed transfer stall threshold flag.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_SPEED_LIMIT_FLAG: &str = "--speed-limit";

/// `curl` minimum average transfer rate in bytes per second before aborting a stalled socket.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_SPEED_LIMIT_BYTES: &str = "1024";

/// `curl` low-speed duration window flag.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_SPEED_TIME_FLAG: &str = "--speed-time";

/// `curl` stall duration in seconds before aborting a silent socket.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_CURL_SPEED_TIME_SECS: &str = "12";

/// Status summary shown while resuming an interrupted update transfer after returning to the foreground.
pub(crate) const UPDATER_DETAIL_RESUMING: &str =
    "Resuming download after returning to foreground...";

/// Silence window in milliseconds after which a foregrounded download is treated as stalled and restarted from its `.part` offset.
pub(crate) const UPDATER_FOREGROUND_STALL_MS: u64 = 1_500;

/// HTTP status code marker indicating an unsatisfiable byte-range resume request (`416`).
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_HTTP_RANGE_ERR_MARKER: &str = "416";

/// `curl` User-Agent header value required by GitHub REST API.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_USER_AGENT: &str = "euv-updater/1.0";

/// `curl` Accept header for GitHub REST API JSON.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const UPDATER_ACCEPT_HEADER: &str = "Accept: application/vnd.github+json";

/// Notification title used while downloading an update package.
pub(crate) const UPDATER_NOTIF_TITLE_DOWNLOADING: &str = "Downloading Update";

/// Notification title used when verifying a downloaded package.
pub(crate) const UPDATER_NOTIF_TITLE_VERIFYING: &str = "Verifying Update";

/// Notification title used when an update is ready or applied.
pub(crate) const UPDATER_NOTIF_TITLE_READY: &str = "Update Ready";

/// Notification title used when an update fails.
pub(crate) const UPDATER_NOTIF_TITLE_FAILED: &str = "Update Failed";

/// Notification body emitted while waiting for an indeterminate download stream.
pub(crate) const UPDATER_NOTIF_BODY_PREPARING: &str = "Preparing download...";

/// Notification body emitted while verifying SHA-256 checksum integrity.
pub(crate) const UPDATER_NOTIF_BODY_VERIFYING: &str = "Verifying SHA-256 checksum...";

/// Notification body emitted when an installer is launched.
pub(crate) const UPDATER_NOTIF_BODY_INSTALLING: &str = "Launching installer...";

/// `Promise.then` method name invoked when attaching one-shot fetch callbacks on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_METHOD_THEN: &str = "then";

/// `Response.headers` property name inspected for HTTP `Content-Length` on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_PROP_HEADERS: &str = "headers";

/// `Headers.get` method name invoked to read `content-length` on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_METHOD_GET: &str = "get";

/// Lowercase HTTP `Content-Length` header name queried on Web `Response.headers`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_HDR_CONTENT_LENGTH: &str = "content-length";

/// Lowercase HTTP `Content-Encoding` header name queried on Web `Response.headers`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_HDR_CONTENT_ENCODING: &str = "content-encoding";

/// Uncompressed `Content-Encoding` header value whose `Content-Length` matches decoded body bytes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_HDR_IDENTITY: &str = "identity";

/// `Response.body` property name inspected for `ReadableStream` chunked progress on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_PROP_BODY: &str = "body";

/// `ReadableStream.getReader` method name invoked to stream download chunks on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_METHOD_GET_READER: &str = "getReader";

/// `ReadableStreamDefaultReader.read` method name invoked per download chunk on Web.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_METHOD_READ: &str = "read";

/// Chunk iterator result `done` boolean property name on Web `ReadableStream`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_PROP_DONE: &str = "done";

/// Chunk iterator result `value` `Uint8Array` property name on Web `ReadableStream`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const UPDATER_JS_PROP_VALUE: &str = "value";

/// Error message returned when an ABI v2 full-app `.wasm` update cannot be staged into `GuestHotSwapManager`.
pub(crate) const UPDATER_ERR_GUEST_STAGE_FAILED: &str = "failed to stage full-app .wasm update";

/// Default rollback diagnostic recorded when the user triggers `ReleaseUpdateController::rollback_app_wasm`.
pub(crate) const UPDATER_ROLLBACK_REASON_USER: &str = "user requested full-app rollback";

/// Status detail shown after clearing an active full-app `.wasm` update back to the compiled-in native shell.
pub(crate) const UPDATER_DETAIL_RESTORED_BUILTIN: &str = "Restored built-in native application";
