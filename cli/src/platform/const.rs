/// Rust target triple for WebAssembly browser, Mini-Program, and QuickApp builds.
pub const TRIPLE_WEB: &str = "wasm32-unknown-unknown";
/// Rust target triple for Android ARM64 NDK and Wear OS builds.
pub const TRIPLE_ANDROID: &str = "aarch64-linux-android";
/// Rust target triple for iOS and iPadOS ARM64 device builds.
pub const TRIPLE_IOS: &str = "aarch64-apple-ios";
/// Rust target triple for iOS and iPadOS ARM64 Simulator builds.
pub const TRIPLE_IOS_SIM: &str = "aarch64-apple-ios-sim";
/// Rust target triple for Apple watchOS ARM64 device builds.
pub const TRIPLE_WATCHOS: &str = "aarch64-apple-watchos";
/// Rust target triple for HarmonyOS / OpenHarmony ARM64 native builds.
pub const TRIPLE_HARMONY: &str = "aarch64-unknown-linux-ohos";
/// Rust target triple for macOS Apple Silicon native builds.
pub const TRIPLE_MACOS: &str = "aarch64-apple-darwin";
/// Rust target triple for macOS Intel x86_64 native builds.
pub const TRIPLE_MACOS_X64: &str = "x86_64-apple-darwin";
/// Rust target triple for Windows x86_64 MSVC native builds.
pub const TRIPLE_WINDOWS: &str = "x86_64-pc-windows-msvc";
/// Rust target triple for Windows ARM64 MSVC native builds.
pub const TRIPLE_WINDOWS_ARM64: &str = "aarch64-pc-windows-msvc";
/// Rust target triple for Linux x86_64 GNU native builds.
pub const TRIPLE_LINUX: &str = "x86_64-unknown-linux-gnu";
/// Rust target triple for Linux ARM64 GNU native builds.
pub const TRIPLE_LINUX_ARM64: &str = "aarch64-unknown-linux-gnu";
/// Rust target triple for Xiaomi Vela / embedded Linux ARM wearable builds.
pub const TRIPLE_VELA: &str = "aarch64-unknown-linux-musl";

#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub(crate) const HOST_MACOS_TRIPLE: &str = TRIPLE_MACOS_X64;
#[cfg(not(all(target_os = "macos", target_arch = "x86_64")))]
pub(crate) const HOST_MACOS_TRIPLE: &str = TRIPLE_MACOS;
#[cfg(all(target_os = "windows", target_arch = "aarch64"))]
pub(crate) const HOST_WINDOWS_TRIPLE: &str = TRIPLE_WINDOWS_ARM64;
#[cfg(not(all(target_os = "windows", target_arch = "aarch64")))]
pub(crate) const HOST_WINDOWS_TRIPLE: &str = TRIPLE_WINDOWS;
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub(crate) const HOST_LINUX_TRIPLE: &str = TRIPLE_LINUX_ARM64;
#[cfg(not(all(target_os = "linux", target_arch = "aarch64")))]
pub(crate) const HOST_LINUX_TRIPLE: &str = TRIPLE_LINUX;

pub(crate) const HOST_OS_MACOS: &str = "macos";
pub(crate) const HOST_OS_WINDOWS: &str = "windows";
pub(crate) const HOST_OS_LINUX: &str = "linux";

pub(crate) const NAME_WEB: &str = "web";
pub(crate) const NAME_ANDROID: &str = "android";
pub(crate) const NAME_IOS: &str = "ios";
pub(crate) const NAME_IOS_SIM: &str = "ios-sim";
pub(crate) const NAME_IPAD: &str = "ipad";
pub(crate) const NAME_IPAD_SIM: &str = "ipad-sim";
pub(crate) const NAME_MACOS: &str = "macos";
pub(crate) const NAME_WINDOWS: &str = "windows";
pub(crate) const NAME_LINUX: &str = "linux";
pub(crate) const NAME_TUI: &str = "tui";
pub(crate) const NAME_CLI: &str = "cli";
pub(crate) const NAME_WEAROS: &str = "wearos";
pub(crate) const NAME_WATCHOS: &str = "watchos";
pub(crate) const NAME_HARMONY_WEARABLE: &str = "harmony-wearable";
pub(crate) const NAME_VELA: &str = "vela";
pub(crate) const NAME_VIVO_WATCH: &str = "vivo-watch";
pub(crate) const NAME_OPPO_WATCH: &str = "oppo-watch";
pub(crate) const NAME_GARMIN: &str = "garmin";
pub(crate) const NAME_ZEPPOS: &str = "zeppos";
pub(crate) const NAME_WEARABLE: &str = "wearable";
pub(crate) const NAME_HARMONY: &str = "harmony";
pub(crate) const NAME_HARMONY_PC: &str = "harmony-pc";
pub(crate) const NAME_WECHAT: &str = "wechat";
pub(crate) const NAME_ALIPAY: &str = "alipay";
pub(crate) const NAME_DOUYIN: &str = "douyin";
pub(crate) const NAME_BAIDU: &str = "baidu";
pub(crate) const NAME_QQ: &str = "qq";
pub(crate) const NAME_KUAISHOU: &str = "kuaishou";
pub(crate) const NAME_JD: &str = "jd";
pub(crate) const NAME_XHS: &str = "xhs";
pub(crate) const NAME_DINGTALK: &str = "dingtalk";
pub(crate) const NAME_FEISHU: &str = "feishu";
pub(crate) const NAME_TAOBAO: &str = "taobao";
pub(crate) const NAME_MEITUAN: &str = "meituan";
pub(crate) const NAME_HARMONY_ATOMIC: &str = "harmony-atomic";
pub(crate) const NAME_QUICKAPP: &str = "quickapp";
pub(crate) const NAME_QUICKAPP_ALLIANCE: &str = "quickapp-alliance";
pub(crate) const NAME_QUICKAPP_HUAWEI: &str = "quickapp-huawei";

pub(crate) const API_WEB: &str = "DOM Canvas / WebGPU / WebGL2";
pub(crate) const API_ANDROID: &str = "NDK ANativeWindow / Vulkan / GLES";
pub(crate) const API_IOS: &str = "UIKit / CoreGraphics / Metal";
pub(crate) const API_IOS_SIM: &str = "UIKit Simulator / CoreGraphics / Metal";
pub(crate) const API_IPAD: &str = "UIKit / Stage Manager / Pencil / Metal";
pub(crate) const API_IPAD_SIM: &str = "UIKit Simulator / Stage Manager / Metal";
pub(crate) const API_MACOS: &str = "AppKit / CoreGraphics / Metal";
pub(crate) const API_WINDOWS: &str = "Win32 / GDI / Direct3D 12";
pub(crate) const API_LINUX: &str = "dlopen Wayland & X11 / Vulkan";
pub(crate) const API_TUI: &str = "PTY Termios / Windows VT / Double-Buffered ANSI Cells";
pub(crate) const API_CLI: &str = "Non-Interactive Pipe / Stdout-Stderr Structured Terminal";
pub(crate) const API_WEAROS: &str = "Wear OS NDK / Rotary Crown / Ambient AOD / GLES3";
pub(crate) const API_WATCHOS: &str = "watchOS / Digital Crown / Metal / Always-On Display";
pub(crate) const API_HARMONY_WEARABLE: &str =
    "HarmonyOS Watch XComponent / OHNativeWindow / Rotary Crown";
pub(crate) const API_VELA: &str = "Xiaomi HyperOS Vela / Native Framebuffer / Rotary Bezel";
pub(crate) const API_VIVO_WATCH: &str =
    "vivo BlueOS / Rust-WASM / QuickApp .ux / Rotary Crown / AOD";
pub(crate) const API_OPPO_WATCH: &str =
    "OPPO ColorOS Watch / Wear OS Hybrid / Rotary Crown / GLES3";
pub(crate) const API_GARMIN: &str = "Garmin Connect IQ / Monkey C / 30Hz Low-Power Display";
pub(crate) const API_ZEPPOS: &str = "Amazfit Zepp OS / Mini Program Canvas / Spin Crown";
pub(crate) const API_WEARABLE: &str = "Generic Smart Wearable / Round Safe-Area / Ambient AOD";
pub(crate) const API_HARMONY: &str =
    "HarmonyOS ArkUI XComponent / OHNativeWindow / NAPI / GLES3-Vulkan";
pub(crate) const API_HARMONY_PC: &str =
    "HarmonyOS PC 2-in-1 XComponent / Multi-Window / Mouse+Keyboard / NAPI / GLES3";
pub(crate) const API_WECHAT: &str = "WeChat Mini-Program wx Canvas 2D & WebGL + WASM";
pub(crate) const API_ALIPAY: &str = "Alipay Mini-Program my Canvas 2D & WebGL + WASM";
pub(crate) const API_DOUYIN: &str = "Douyin Mini-Program tt Canvas 2D & WebGL + WASM";
pub(crate) const API_BAIDU: &str = "Baidu Smart Mini-Program swan Canvas 2D & WebGL + WASM";
pub(crate) const API_QQ: &str = "QQ Mini-Program qq Canvas 2D & WebGL + WASM";
pub(crate) const API_KUAISHOU: &str = "Kuaishou Mini-Program ks Canvas 2D & WebGL + WASM";
pub(crate) const API_JD: &str = "JD Mini-Program jd Canvas 2D & WebGL + WASM";
pub(crate) const API_XHS: &str = "Xiaohongshu Mini-Program xhs Canvas 2D & WebGL + WASM";
pub(crate) const API_DINGTALK: &str = "DingTalk Mini-Program dd Canvas 2D & WebGL + WASM";
pub(crate) const API_FEISHU: &str = "Feishu / Lark Mini-Program tt Canvas 2D & WebGL + WASM";
pub(crate) const API_TAOBAO: &str = "Taobao Mini-Program my Canvas 2D & WebGL + WASM";
pub(crate) const API_MEITUAN: &str = "Meituan Mini-Program mt Canvas 2D & WebGL + WASM";
pub(crate) const API_HARMONY_ATOMIC: &str = "HarmonyOS Atomic Service ArkUI XComponent + NAPI";
pub(crate) const API_QUICKAPP: &str = "QuickApp Alliance @system.* / Huawei QuickApp Canvas + WASM";
pub(crate) const API_QUICKAPP_ALLIANCE: &str = "QuickApp Alliance @system.* 750px Canvas + WASM";
pub(crate) const API_QUICKAPP_HUAWEI: &str = "Huawei QuickApp @system.* + @service.* Canvas + WASM";

pub(crate) const ARTIFACT_WEB: &str = "dist/web/euv_app.wasm";
pub(crate) const ARTIFACT_ANDROID: &str = "dist/android/EuvShowcase.apk";
pub(crate) const ARTIFACT_IOS: &str = "dist/ios/EuvApp.app";
pub(crate) const ARTIFACT_IOS_SIM: &str = "dist/ios/EuvShowcase.app";
pub(crate) const ARTIFACT_IPAD: &str = "dist/ipad/EuvApp.app";
pub(crate) const ARTIFACT_IPAD_SIM: &str = "dist/ipad/EuvShowcase.app";
pub(crate) const ARTIFACT_MACOS: &str = "dist/macos/EuvApp.app";
pub(crate) const ARTIFACT_WINDOWS: &str = "dist/windows/euv_app.exe";
pub(crate) const ARTIFACT_LINUX: &str = "dist/linux/euv_app";
pub(crate) const ARTIFACT_TUI: &str = "dist/tui/euv_app";
pub(crate) const ARTIFACT_CLI: &str = "dist/cli/euv_app";
pub(crate) const ARTIFACT_WEAROS: &str = "dist/wearable/wearos/euv-wearos.apk";
pub(crate) const ARTIFACT_WATCHOS: &str = "dist/wearable/watchos/EuvWatch.app";
pub(crate) const ARTIFACT_HARMONY_WEARABLE: &str = "dist/wearable/harmony-wearable/euv-watch.hap";
pub(crate) const ARTIFACT_VELA: &str = "dist/wearable/vela/euv-vela.rpk";
pub(crate) const ARTIFACT_VIVO_WATCH: &str = "dist/wearable/vivo-watch/src/manifest.json";
pub(crate) const ARTIFACT_OPPO_WATCH: &str = "dist/wearable/oppo-watch/AndroidManifest.xml";
pub(crate) const ARTIFACT_GARMIN: &str = "dist/wearable/garmin/manifest.xml";
pub(crate) const ARTIFACT_ZEPPOS: &str = "dist/wearable/zeppos/app.json";
pub(crate) const ARTIFACT_WEARABLE: &str = "dist/wearable/generic/euv-wearable.bundle";
pub(crate) const ARTIFACT_HARMONY: &str = "dist/harmony/euv-harmony.hap";
pub(crate) const ARTIFACT_HARMONY_PC: &str =
    "dist/harmony/2in1/entry/libs/arm64-v8a/libeuv_harmony_host.so";
pub(crate) const ARTIFACT_WECHAT: &str = "dist/miniapp/wechat/app.json";
pub(crate) const ARTIFACT_ALIPAY: &str = "dist/miniapp/alipay/app.json";
pub(crate) const ARTIFACT_DOUYIN: &str = "dist/miniapp/douyin/app.json";
pub(crate) const ARTIFACT_BAIDU: &str = "dist/miniapp/baidu/app.json";
pub(crate) const ARTIFACT_QQ: &str = "dist/miniapp/qq/app.json";
pub(crate) const ARTIFACT_KUAISHOU: &str = "dist/miniapp/kuaishou/app.json";
pub(crate) const ARTIFACT_JD: &str = "dist/miniapp/jd/app.json";
pub(crate) const ARTIFACT_XHS: &str = "dist/miniapp/xhs/app.json";
pub(crate) const ARTIFACT_DINGTALK: &str = "dist/miniapp/dingtalk/app.json";
pub(crate) const ARTIFACT_FEISHU: &str = "dist/miniapp/feishu/app.json";
pub(crate) const ARTIFACT_TAOBAO: &str = "dist/miniapp/taobao/app.json";
pub(crate) const ARTIFACT_MEITUAN: &str = "dist/miniapp/meituan/app.json";
pub(crate) const ARTIFACT_HARMONY_ATOMIC: &str =
    "dist/miniapp/harmony-atomic/entry/src/main/module.json5";
pub(crate) const ARTIFACT_QUICKAPP: &str = "dist/quickapp/alliance/src/manifest.json";
pub(crate) const ARTIFACT_QUICKAPP_ALLIANCE: &str = "dist/quickapp/alliance/src/manifest.json";
pub(crate) const ARTIFACT_QUICKAPP_HUAWEI: &str = "dist/quickapp/huawei/src/manifest.json";

pub(crate) const KIND_IOS_SIM: &str = "IosSimulator";
pub(crate) const KIND_IPAD_SIM: &str = "IpadSimulator";
pub(crate) const KIND_TUI: &str = "TerminalTui";
pub(crate) const KIND_CLI: &str = "TerminalCli";
pub(crate) const KIND_WEAROS: &str = "WearOs";
pub(crate) const KIND_WATCHOS: &str = "WatchOs";
pub(crate) const KIND_HARMONY_WEARABLE: &str = "HarmonyWearable";
pub(crate) const KIND_VELA: &str = "VelaWearable";
pub(crate) const KIND_VIVO_WATCH: &str = "VivoBlueOsWatch";
pub(crate) const KIND_OPPO_WATCH: &str = "OppoColorOsWatch";
pub(crate) const KIND_GARMIN: &str = "GarminConnectIq";
pub(crate) const KIND_ZEPPOS: &str = "AmazfitZeppOs";
pub(crate) const KIND_WEARABLE: &str = "GenericWearable";
pub(crate) const KIND_HARMONY: &str = "HarmonyOs";
pub(crate) const KIND_HARMONY_PC: &str = "HarmonyOsPc";
pub(crate) const KIND_MINIAPP: &str = "MiniApp";
pub(crate) const KIND_QUICKAPP: &str = "QuickApp";

pub(crate) const GPU_TERMINAL: &str = "TerminalCells";
pub(crate) const GPU_GLES3: &str = "OpenGLES3";
pub(crate) const GPU_METAL: &str = "Metal";
pub(crate) const GPU_SOFTWARE: &str = "SoftwareCpu";
pub(crate) const GPU_WEBGL2: &str = "WebGL2";

pub(crate) const CATEGORY_WEB: &str = "web";
pub(crate) const CATEGORY_DESKTOP: &str = "desktop";
pub(crate) const CATEGORY_MOBILE: &str = "mobile";
pub(crate) const CATEGORY_TERMINAL: &str = "terminal";
pub(crate) const CATEGORY_HARMONY: &str = "harmony";
pub(crate) const CATEGORY_WEARABLE: &str = "wearable";
pub(crate) const CATEGORY_MINIAPP: &str = "miniapp";
pub(crate) const CATEGORY_QUICKAPP: &str = "quickapp";

pub(crate) const BIN_CARGO: &str = "cargo";
pub(crate) const BIN_EUV: &str = "euv";
pub(crate) const BIN_WASM_PACK: &str = "wasm-pack";
pub(crate) const BIN_WASM_BINDGEN: &str = "wasm-bindgen";
pub(crate) const BIN_WASM_OPT: &str = "wasm-opt";
pub(crate) const BIN_CARGO_NDK: &str = "cargo-ndk";
pub(crate) const BIN_ADB: &str = "adb";
pub(crate) const BIN_JAVA: &str = "java";
pub(crate) const BIN_JAVAC: &str = "javac";
pub(crate) const BIN_AAPT2: &str = "aapt2";
pub(crate) const BIN_D8: &str = "d8";
pub(crate) const BIN_ZIPALIGN: &str = "zipalign";
pub(crate) const BIN_APKSIGNER: &str = "apksigner";
pub(crate) const BIN_XCODEBUILD: &str = "xcodebuild";
pub(crate) const BIN_CODESIGN: &str = "codesign";
pub(crate) const BIN_HVIGORW: &str = "hvigorw";
pub(crate) const BIN_HDC: &str = "hdc";
pub(crate) const BIN_CRATE_CLI: &str = "crate";
pub(crate) const TOOL_KEY_SIMCTL: &str = "simctl";
pub(crate) const ENV_ANDROID_HOME: &str = "ANDROID_HOME";
pub(crate) const ENV_ANDROID_SDK_ROOT: &str = "ANDROID_SDK_ROOT";
pub(crate) const DIR_BUILD_TOOLS: &str = "build-tools";
pub(crate) const DIR_PLATFORM_TOOLS: &str = "platform-tools";
pub(crate) const DIR_NDK_SUBDIR: &str = "ndk";

pub(crate) const ARG_BUILD: &str = "build";
pub(crate) const ARG_TARGET: &str = "--target";
pub(crate) const ARG_RELEASE: &str = "--release";
pub(crate) const ARG_VENDOR: &str = "--vendor";
pub(crate) const ARG_FORM_FACTOR: &str = "--form-factor";
pub(crate) const ARG_VALUE_PC: &str = "pc";
pub(crate) const ARG_VALUE_ALLIANCE: &str = "alliance";
pub(crate) const ARG_VALUE_HUAWEI: &str = "huawei";
pub(crate) const ARG_TUI_FLAG: &str = "--tui";
pub(crate) const ARG_CLI_FLAG: &str = "--cli";
pub(crate) const ARG_TARGET_WEB: &str = "web";
pub(crate) const ARG_OUT_DIR: &str = "--out-dir";
pub(crate) const ARG_SIMCTL: &str = "simctl";
pub(crate) const ARG_HELP: &str = "help";
pub(crate) const ARG_SHORT_VERSION: &str = "-version";

pub(crate) const STEP_COMPILE_DESC: &str = "Compile native Rust binary via Cargo";
pub(crate) const STEP_PACKAGE_DESC: &str =
    "Build and package zero-JS WebAssembly bundle via native euv builder";
pub(crate) const STEP_PACKAGE_ANDROID_DESC: &str =
    "Build and sign Android native APK via native euv builder";
pub(crate) const STEP_PACKAGE_APPLE_DESC: &str =
    "Build and sign Apple UIKit/Metal bundle via native euv builder";
pub(crate) const STEP_PACKAGE_HARMONY_DESC: &str =
    "Native euv HarmonyOS / OpenHarmony HAP builder (replaces scripts/build/build-harmony.sh)";
pub(crate) const STEP_PACKAGE_WEARABLE_DESC: &str =
    "Native euv smart wearable vendor builder (replaces scripts/build/build-wearable.sh)";
pub(crate) const STEP_PACKAGE_MINIAPP_DESC: &str =
    "Native euv Mini-Program WASM host builder (replaces scripts/build/build-miniapp.sh)";
pub(crate) const STEP_PACKAGE_QUICKAPP_DESC: &str =
    "Native euv QuickApp host builder (replaces scripts/build/build-quickapp.sh)";

pub(crate) const OUT_DIR_WEB: &str = "dist/web";
pub(crate) const OUT_DIR_MINIAPP: &str = "dist/miniapp";
pub(crate) const OUT_DIR_QUICKAPP: &str = "dist/quickapp";
pub(crate) const OUT_DIR_HARMONY: &str = "dist/harmony";
pub(crate) const OUT_DIR_WEARABLE: &str = "dist/wearable";

pub(crate) const HINT_MACOS_HOST_ONLY: &str =
    "Requires a macOS host with Xcode Command Line Tools installed";
pub(crate) const HINT_WINDOWS_HOST_ONLY: &str =
    "Requires a Windows host (or MSVC cross-linker) to build native Windows binaries";
pub(crate) const HINT_LINUX_HOST_ONLY: &str =
    "Requires a Linux host (or GNU cross-linker) to build native Linux binaries";
pub(crate) const HINT_INSTALL_WASM_BINDGEN: &str = "cargo install --locked wasm-bindgen-cli";
pub(crate) const HINT_INSTALL_ANDROID_NDK: &str =
    "Install Android SDK & NDK and export ANDROID_HOME and ANDROID_NDK_HOME";
pub(crate) const HINT_INSTALL_ANDROID_BUILD_TOOLS: &str =
    "Install Android Build-Tools (aapt2/d8/zipalign/apksigner) and JDK 17+";
pub(crate) const HINT_INSTALL_XCODE: &str = "xcode-select --install";
pub(crate) const HINT_INSTALL_OHOS_SDK: &str =
    "Install HarmonyOS / OpenHarmony SDK and export OHOS_SDK_HOME or DEVECO_SDK_HOME";
