/// Default Android SDK API level used for compilation and manifest targetSdkVersion.
pub(crate) const ANDROID_DEFAULT_API_LEVEL: &str = "35";
/// Default Android SDK build-tools version directory.
pub(crate) const ANDROID_DEFAULT_BUILD_TOOLS: &str = "35.0.0";
/// Minimum Android API level for DEX compilation, NDK native linking, and AndroidManifest minSdkVersion (Android 7.0 Nougat).
pub(crate) const ANDROID_MIN_SDK_LEVEL: &str = "24";
/// Default Android application package identifier.
pub(crate) const ANDROID_DEFAULT_PACKAGE_ID: &str = "dev.euv.showcase";
/// Package declaration replaced when specializing the Java host templates.
pub(crate) const ANDROID_TEMPLATE_PACKAGE_DECL: &str = "package dev.euv.showcase;";
/// Default Android launcher activity component suffix.
pub(crate) const ANDROID_ACTIVITY_COMPONENT: &str = ".EuvActivity";
/// Default Android phone application display label.
pub(crate) const ANDROID_PHONE_APP_LABEL: &str = "Euv Studio";
/// Default Wear OS smartwatch application display label.
pub(crate) const ANDROID_WEAROS_APP_LABEL: &str = "Euv Watch";
/// Default Android phone APK output filename.
pub(crate) const ANDROID_PHONE_APK_NAME: &str = "EuvShowcase.apk";
/// Default Wear OS APK output filename.
pub(crate) const ANDROID_WEAROS_APK_NAME: &str = "EuvShowcaseWearOS.apk";
/// Default Android phone AVD name.
pub(crate) const ANDROID_DEFAULT_PHONE_AVD: &str = "euv_android_phone";
/// Default Wear OS AVD name.
pub(crate) const ANDROID_DEFAULT_WEAROS_AVD: &str = "euv_wearos_watch";
/// Default fallback semantic version when workspace manifest parsing fails.
pub(crate) const MOBILE_FALLBACK_VERSION: &str = "0.1.0";
/// Target kind label for Android smartphones and tablets.
pub(crate) const ANDROID_KIND_PHONE: &str = "phone";
/// Target kind label for Android Wear OS smartwatches.
pub(crate) const ANDROID_KIND_WEAROS: &str = "wearos";
/// Subdirectory under `dist/` for Android phone artifacts.
pub(crate) const ANDROID_OUT_SUBDIR_PHONE: &str = "android";
/// Subdirectory under `dist/` for Wear OS artifacts.
pub(crate) const ANDROID_OUT_SUBDIR_WEAROS: &str = "wearos";
/// Host build directory name under `target/mobile-hosts/` for Android phones.
pub(crate) const ANDROID_HOST_DIR_PHONE: &str = "android-host";
/// Host build directory name under `target/mobile-hosts/` for Wear OS watches.
pub(crate) const ANDROID_HOST_DIR_WEAROS: &str = "wearos-host";
/// Rust `PlatformKind` constant expression for Android phones.
pub(crate) const ANDROID_PLATFORM_EXPR_PHONE: &str = "PlatformKind::Android";
/// Rust `PlatformKind` constant expression for Wear OS watches.
pub(crate) const ANDROID_PLATFORM_EXPR_WEAROS: &str = "PlatformKind::Wearable";
/// Rust `RenderMode` expression for automatic renderer selection.
pub(crate) const HOST_RENDER_EXPR_AUTO: &str = "RenderMode::Auto";
/// Rust `RenderMode` expression for hardware GPU rendering.
pub(crate) const HOST_RENDER_EXPR_HARDWARE: &str = "RenderMode::Hardware";
/// Rust `RenderMode` expression for hybrid rendering.
pub(crate) const HOST_RENDER_EXPR_HYBRID: &str = "RenderMode::Hybrid";
/// Rust `RenderMode` expression for software CPU rendering.
pub(crate) const HOST_RENDER_EXPR_SOFTWARE: &str = "RenderMode::Software";
/// Android ABI directory name for 64-bit ARM.
pub(crate) const ANDROID_ABI_ARM64: &str = "arm64-v8a";
/// Android ABI directory name for 32-bit ARM.
pub(crate) const ANDROID_ABI_ARMV7: &str = "armeabi-v7a";
/// Android ABI directory name for 64-bit x86.
pub(crate) const ANDROID_ABI_X86_64: &str = "x86_64";
/// Rust target triple for 64-bit ARM Android.
pub(crate) const ANDROID_TRIPLE_ARM64: &str = "aarch64-linux-android";
/// Rust target triple for 32-bit ARM Android.
pub(crate) const ANDROID_TRIPLE_ARMV7: &str = "armv7-linux-androideabi";
/// Rust target triple for 64-bit x86 Android.
pub(crate) const ANDROID_TRIPLE_X86_64: &str = "x86_64-linux-android";
/// NDK clang executable prefix for 64-bit ARM Android.
pub(crate) const ANDROID_CLANG_PREFIX_ARM64: &str = "aarch64-linux-android";
/// NDK clang executable prefix for 32-bit ARM Android.
pub(crate) const ANDROID_CLANG_PREFIX_ARMV7: &str = "armv7a-linux-androideabi";
/// NDK clang executable prefix for 64-bit x86 Android.
pub(crate) const ANDROID_CLANG_PREFIX_X86_64: &str = "x86_64-linux-android";
/// Cargo environment variable triple suffix for 64-bit ARM Android.
pub(crate) const ANDROID_ENV_TRIPLE_ARM64: &str = "aarch64_linux_android";
/// Cargo environment variable triple suffix for 32-bit ARM Android.
pub(crate) const ANDROID_ENV_TRIPLE_ARMV7: &str = "armv7_linux_androideabi";
/// Cargo environment variable triple suffix for 64-bit x86 Android.
pub(crate) const ANDROID_ENV_TRIPLE_X86_64: &str = "x86_64_linux_android";
/// Cargo linker environment variable name for 64-bit ARM Android.
pub(crate) const ANDROID_LINKER_ENV_ARM64: &str = "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER";
/// Cargo linker environment variable name for 32-bit ARM Android.
pub(crate) const ANDROID_LINKER_ENV_ARMV7: &str = "CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER";
/// Cargo linker environment variable name for 64-bit x86 Android.
pub(crate) const ANDROID_LINKER_ENV_X86_64: &str = "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER";
/// NDK prebuilt LLVM host tag on macOS (Apple Silicon and Intel both ship under `darwin-x86_64`).
pub(crate) const ANDROID_NDK_HOST_TAG_MACOS: &str = "darwin-x86_64";
/// NDK prebuilt LLVM host tag on Linux x86_64.
pub(crate) const ANDROID_NDK_HOST_TAG_LINUX: &str = "linux-x86_64";
/// NDK prebuilt LLVM host tag on Windows x86_64.
pub(crate) const ANDROID_NDK_HOST_TAG_WINDOWS: &str = "windows-x86_64";
/// Environment variable forwarding the explicit build version into compiled Rust binaries.
pub(crate) const ENV_EUV_BUILD_VERSION: &str = "EUV_BUILD_VERSION";
/// Environment variable naming the Android NDK root directory.
pub(crate) const ENV_ANDROID_NDK_HOME: &str = "ANDROID_NDK_HOME";
/// GitHub Actions environment variable naming the latest preinstalled Android NDK directory.
pub(crate) const ENV_ANDROID_NDK_LATEST_HOME: &str = "ANDROID_NDK_LATEST_HOME";
/// Environment variable specifying preferred Android NDK version.
pub(crate) const ENV_EUV_ANDROID_NDK_VERSION: &str = "EUV_ANDROID_NDK_VERSION";
/// Environment variable specifying Android API level override.
pub(crate) const ENV_ANDROID_API_LEVEL: &str = "ANDROID_API_LEVEL";
/// Environment variable specifying Android build-tools override.
pub(crate) const ENV_ANDROID_BUILD_TOOLS: &str = "ANDROID_BUILD_TOOLS";
/// Environment variable specifying Android phone AVD name.
pub(crate) const ENV_ANDROID_AVD_NAME: &str = "ANDROID_AVD_NAME";
/// Environment variable specifying Wear OS AVD name.
pub(crate) const ENV_ANDROID_WEAR_AVD_NAME: &str = "ANDROID_WEAR_AVD_NAME";
/// Environment variable specifying custom Android signing keystore path.
pub(crate) const ENV_EUV_ANDROID_KEYSTORE: &str = "EUV_ANDROID_KEYSTORE";
/// Environment variable specifying base64-encoded Android signing keystore bytes.
pub(crate) const ENV_EUV_ANDROID_KEYSTORE_BASE64: &str = "EUV_ANDROID_KEYSTORE_BASE64";
/// Environment variable requiring a persistent release keystore instead of falling back to debug signing.
pub(crate) const ENV_EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE: &str =
    "EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE";
/// Environment variable specifying custom Android keystore password.
pub(crate) const ENV_EUV_ANDROID_KEYSTORE_PASS: &str = "EUV_ANDROID_KEYSTORE_PASS";
/// Environment variable specifying custom Android key password.
pub(crate) const ENV_EUV_ANDROID_KEY_PASS: &str = "EUV_ANDROID_KEY_PASS";
/// Environment variable specifying custom Android signing key alias.
pub(crate) const ENV_EUV_ANDROID_KEY_ALIAS: &str = "EUV_ANDROID_KEY_ALIAS";
/// Environment variable pointing to the user home directory on Unix.
pub(crate) const MOBILE_ENV_HOME: &str = "HOME";
/// Environment variable pointing to the user home directory on Windows.
pub(crate) const MOBILE_ENV_USERPROFILE: &str = "USERPROFILE";
/// Default Android debug keystore password.
pub(crate) const ANDROID_DEFAULT_KEYSTORE_PASS: &str = "android";
/// Default Android debug signing key alias.
pub(crate) const ANDROID_DEFAULT_KEY_ALIAS: &str = "androiddebugkey";
/// Default Android debug keystore distinguished name.
pub(crate) const ANDROID_DEBUG_DNAME: &str = "CN=Android Debug,O=Android,C=US";
/// Default Android SDK location on GitHub Actions Ubuntu runners.
pub(crate) const ANDROID_CI_LINUX_SDK_FALLBACK: &str = "/usr/local/lib/android/sdk";
/// Relative Android SDK directory under `$HOME` on macOS.
pub(crate) const ANDROID_MACOS_HOME_SDK_REL: &str = "Library/Android/sdk";
/// Relative Android SDK directory under `$HOME` on Linux.
pub(crate) const ANDROID_LINUX_HOME_SDK_REL: &str = "Android/Sdk";
/// Relative Android SDK directory under `%USERPROFILE%` on Windows.
pub(crate) const ANDROID_WINDOWS_HOME_SDK_REL: &str = "AppData/Local/Android/Sdk";
/// Relative directory for Android host staging under `target/`.
pub(crate) const MOBILE_HOSTS_SUBDIR: &str = "target/mobile-hosts";
/// Relative directory for built distribution outputs.
pub(crate) const MOBILE_DIST_DIR_NAME: &str = "dist";
/// Compiled Rust Android native host shared library filename.
pub(crate) const ANDROID_HOST_SO_NAME: &str = "libeuv_android_host.so";
/// Compiled Android DEX filename packed at the APK root.
pub(crate) const ANDROID_CLASSES_DEX_NAME: &str = "classes.dex";
/// Java source package relative directory path.
pub(crate) const ANDROID_JAVA_PKG_REL: &str = "java/dev/euv/showcase";
/// Java JNI native bridge source filename.
pub(crate) const ANDROID_JAVA_BRIDGE_FILE: &str = "EuvNativeBridge.java";
/// Java Activity host source filename.
pub(crate) const ANDROID_JAVA_ACTIVITY_FILE: &str = "EuvActivity.java";
/// Android manifest filename.
pub(crate) const ANDROID_MANIFEST_FILE: &str = "AndroidManifest.xml";
/// Android launcher icon resource filename.
pub(crate) const ANDROID_LAUNCHER_ICON_FILE: &str = "ic_launcher.png";
/// Android round launcher icon resource filename.
pub(crate) const ANDROID_LAUNCHER_ROUND_ICON_FILE: &str = "ic_launcher_round.png";
/// Android API 26+ adaptive icon foreground PNG filename.
pub(crate) const ANDROID_LAUNCHER_FOREGROUND_FILE: &str = "ic_launcher_foreground.png";
/// Android API 26+ adaptive icon XML resource subdirectory.
pub(crate) const DIR_MIPMAP_ANYDPI_V26: &str = "mipmap-anydpi-v26";
/// Android API 26+ adaptive launcher XML resource filename.
pub(crate) const FILE_IC_LAUNCHER_XML: &str = "ic_launcher.xml";
/// Android API 26+ adaptive round launcher XML resource filename.
pub(crate) const FILE_IC_LAUNCHER_ROUND_XML: &str = "ic_launcher_round.xml";
/// Android adaptive icon background color XML resource filename.
pub(crate) const FILE_IC_LAUNCHER_BG_XML: &str = "ic_launcher_background.xml";
/// Android XML rules resource subdirectory (`res/xml/`).
pub(crate) const DIR_XML: &str = "xml";
/// Android Auto Backup rules XML resource filename (`res/xml/backup_rules.xml`).
pub(crate) const FILE_BACKUP_RULES_XML: &str = "backup_rules.xml";
/// Android 12+ data extraction rules XML resource filename (`res/xml/data_extraction_rules.xml`).
pub(crate) const FILE_DATA_EXTRACTION_RULES_XML: &str = "data_extraction_rules.xml";
/// Android network security configuration XML resource filename (`res/xml/network_security_config.xml`).
pub(crate) const FILE_NETWORK_SECURITY_CONFIG_XML: &str = "network_security_config.xml";
/// Android network security XML trusting both system and user-installed CAs with cleartext permitted.
pub(crate) const ANDROID_NETWORK_SECURITY_CONFIG_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<network-security-config>
    <base-config cleartextTrafficPermitted="true">
        <trust-anchors>
            <certificates src="system" />
            <certificates src="user" />
        </trust-anchors>
    </base-config>
</network-security-config>
"#;
/// Comprehensive Android API-35 `<uses-permission>` and optional `<uses-feature android:required="false" />` superset.
pub(crate) const ANDROID_PERMISSIONS_XML: &str = "\
    <uses-permission android:name=\"android.permission.INTERNET\" />\n\
    <uses-permission android:name=\"android.permission.ACCESS_NETWORK_STATE\" />\n\
    <uses-permission android:name=\"android.permission.ACCESS_WIFI_STATE\" />\n\
    <uses-permission android:name=\"android.permission.CHANGE_WIFI_STATE\" />\n\
    <uses-permission android:name=\"android.permission.CHANGE_NETWORK_STATE\" />\n\
    <uses-permission android:name=\"android.permission.NEARBY_WIFI_DEVICES\" />\n\
    <uses-permission android:name=\"android.permission.NFC\" />\n\
    <uses-permission android:name=\"android.permission.VIBRATE\" />\n\
    <uses-permission android:name=\"android.permission.WAKE_LOCK\" />\n\
    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />\n\
    <uses-permission android:name=\"android.permission.RECEIVE_BOOT_COMPLETED\" />\n\
    <uses-permission android:name=\"android.permission.FOREGROUND_SERVICE\" />\n\
    <uses-permission android:name=\"android.permission.FOREGROUND_SERVICE_DATA_SYNC\" />\n\
    <uses-permission android:name=\"android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK\" />\n\
    <uses-permission android:name=\"android.permission.FOREGROUND_SERVICE_MICROPHONE\" />\n\
    <uses-permission android:name=\"android.permission.FOREGROUND_SERVICE_CAMERA\" />\n\
    <uses-permission android:name=\"android.permission.FOREGROUND_SERVICE_LOCATION\" />\n\
    <uses-permission android:name=\"android.permission.REQUEST_INSTALL_PACKAGES\" />\n\
    <uses-permission android:name=\"android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS\" />\n\
    <uses-permission android:name=\"android.permission.SYSTEM_ALERT_WINDOW\" />\n\
    <uses-permission android:name=\"android.permission.SCHEDULE_EXACT_ALARM\" />\n\
    <uses-permission android:name=\"android.permission.QUERY_ALL_PACKAGES\" />\n\
    <uses-permission android:name=\"android.permission.CAMERA\" />\n\
    <uses-permission android:name=\"android.permission.RECORD_AUDIO\" />\n\
    <uses-permission android:name=\"android.permission.MODIFY_AUDIO_SETTINGS\" />\n\
    <uses-permission android:name=\"android.permission.ACCESS_FINE_LOCATION\" />\n\
    <uses-permission android:name=\"android.permission.ACCESS_COARSE_LOCATION\" />\n\
    <uses-permission android:name=\"android.permission.ACCESS_BACKGROUND_LOCATION\" />\n\
    <uses-permission android:name=\"android.permission.READ_CONTACTS\" />\n\
    <uses-permission android:name=\"android.permission.WRITE_CONTACTS\" />\n\
    <uses-permission android:name=\"android.permission.READ_CALENDAR\" />\n\
    <uses-permission android:name=\"android.permission.WRITE_CALENDAR\" />\n\
    <uses-permission android:name=\"android.permission.READ_MEDIA_IMAGES\" />\n\
    <uses-permission android:name=\"android.permission.READ_MEDIA_VIDEO\" />\n\
    <uses-permission android:name=\"android.permission.READ_MEDIA_AUDIO\" />\n\
    <uses-permission android:name=\"android.permission.READ_MEDIA_VISUAL_USER_SELECTED\" />\n\
    <uses-permission android:name=\"android.permission.READ_EXTERNAL_STORAGE\" />\n\
    <uses-permission android:name=\"android.permission.WRITE_EXTERNAL_STORAGE\" android:maxSdkVersion=\"32\" />\n\
    <uses-permission android:name=\"android.permission.MANAGE_EXTERNAL_STORAGE\" />\n\
    <uses-permission android:name=\"android.permission.BLUETOOTH\" />\n\
    <uses-permission android:name=\"android.permission.BLUETOOTH_ADMIN\" />\n\
    <uses-permission android:name=\"android.permission.BLUETOOTH_SCAN\" />\n\
    <uses-permission android:name=\"android.permission.BLUETOOTH_CONNECT\" />\n\
    <uses-permission android:name=\"android.permission.BLUETOOTH_ADVERTISE\" />\n\
    <uses-permission android:name=\"android.permission.USE_BIOMETRIC\" />\n\
    <uses-permission android:name=\"android.permission.BODY_SENSORS\" />\n\
    <uses-permission android:name=\"android.permission.BODY_SENSORS_BACKGROUND\" />\n\
    <uses-permission android:name=\"android.permission.ACTIVITY_RECOGNITION\" />\n\
    <uses-permission android:name=\"android.permission.HIGH_SAMPLING_RATE_SENSORS\" />\n\
    <uses-feature android:name=\"android.hardware.camera\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.camera.autofocus\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.microphone\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.location\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.location.gps\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.bluetooth\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.bluetooth_le\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.nfc\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.wifi\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.sensor.accelerometer\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.sensor.gyroscope\" android:required=\"false\" />\n\
    <uses-feature android:name=\"android.hardware.touchscreen\" android:required=\"false\" />\n";
/// Android `<application>` attributes enabling native uninstall data retention and Auto Backup.
pub(crate) const ANDROID_RETENTION_ENABLED_ATTRS: &str = "\
        android:allowBackup=\"true\"\n\
        android:hasFragileUserData=\"true\"\n\
        android:fullBackupContent=\"@xml/backup_rules\"\n\
        android:dataExtractionRules=\"@xml/data_extraction_rules\"\n";
/// Android `<application>` attributes disabling uninstall data retention and Auto Backup.
pub(crate) const ANDROID_RETENTION_DISABLED_ATTRS: &str = "\
        android:allowBackup=\"false\"\n\
        android:hasFragileUserData=\"false\"\n";
/// Android Auto Backup XML rules preserving `sharedpref` and `euv_prefs/` across reinstalls.
pub(crate) const ANDROID_BACKUP_RULES_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<full-backup-content>
    <include domain="sharedpref" path="." />
    <include domain="file" path="euv_prefs/" />
</full-backup-content>
"#;
/// Android 12+ data extraction rules XML preserving `sharedpref` and `euv_prefs/` across cloud backup and device transfer.
pub(crate) const ANDROID_DATA_EXTRACTION_RULES_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<data-extraction-rules>
    <cloud-backup>
        <include domain="sharedpref" path="." />
        <include domain="file" path="euv_prefs/" />
    </cloud-backup>
    <device-transfer>
        <include domain="sharedpref" path="." />
        <include domain="file" path="euv_prefs/" />
    </device-transfer>
</data-extraction-rules>
"#;
/// Android mipmap density directories paired with exact legacy square pixel sizes.
pub(crate) const ANDROID_MIPMAP_DENSITIES: &[(&str, u32)] = &[
    ("mipmap-mdpi", 48),
    ("mipmap-hdpi", 72),
    ("mipmap-xhdpi", 96),
    ("mipmap-xxhdpi", 144),
    ("mipmap-xxxhdpi", 192),
];
/// Android API 26+ adaptive icon `108dp` foreground densities paired with exact pixel sizes.
pub(crate) const ANDROID_MIPMAP_ADAPTIVE_DENSITIES: &[(&str, u32)] = &[
    ("mipmap-mdpi", 108),
    ("mipmap-hdpi", 162),
    ("mipmap-xhdpi", 216),
    ("mipmap-xxhdpi", 324),
    ("mipmap-xxxhdpi", 432),
];
/// Dev-only AI Schema v1 marker bytes prohibited in release binaries.
pub(crate) const MOBILE_AI_SCHEMA_V1_MARKER: &[u8] = b"euv.ai.schema.v1";
/// Dev-only AI Schema v2 marker bytes prohibited in release binaries.
pub(crate) const MOBILE_AI_SCHEMA_V2_MARKER: &[u8] = b"euv.ai.schema.v2";
/// Additional `devtools`-only protocol and bridge markers prohibited in mobile release binaries.
pub(crate) const MOBILE_DEVTOOLS_EXTRA_MARKERS: [&[u8]; 6] = [
    b"euv-verify-protocol",
    b"euv-display-snapshot",
    b"euv-event-trace",
    b"euv-runtime-telemetry",
    b"__euvAiProtocol",
    b"euv_ai_protocol_dispatch",
];
/// Minimal valid 1x1 transparent RGBA PNG used as fallback when no icon callback is supplied.
pub(crate) const MOBILE_FALLBACK_ICON_PNG_BYTES: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x60, 0x60, 0x60, 0x60,
    0x00, 0x00, 0x00, 0x05, 0x00, 0x01, 0xA5, 0xF6, 0x45, 0x40, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];
/// Embedded Android Rust JNI host crate source template.
pub(crate) const ANDROID_HOST_LIB_RS_TEMPLATE: &str = include_str!("host_lib.rs.tmpl");
/// Embedded Android Java JNI bridge source template.
pub(crate) const ANDROID_JAVA_BRIDGE_TEMPLATE: &str = include_str!("euv_native_bridge.java.tmpl");
/// Embedded Android Java Activity host source template.
pub(crate) const ANDROID_JAVA_ACTIVITY_TEMPLATE: &str = include_str!("euv_activity.java.tmpl");
/// Android base light launch theme resource XML (API 24+ safe; API 29 contrast attributes live in `values-v29`).
pub(crate) const ANDROID_STYLES_LIGHT_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_launch_bg">#FAFAFA</color>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
    </style>
</resources>
"#;
/// Android base dark launch theme resource XML (API 24+ safe; API 29 contrast attributes live in `values-night-v29`).
pub(crate) const ANDROID_STYLES_NIGHT_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_launch_bg">#09090B</color>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
    </style>
</resources>
"#;
/// Android API 29+ light launch theme disabling automatic bar contrast scrims.
pub(crate) const ANDROID_STYLES_V29_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"#;
/// Android API 29+ dark launch theme disabling automatic bar contrast scrims.
pub(crate) const ANDROID_STYLES_NIGHT_V29_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"#;
/// Android API 31+ light splash launch theme resource XML.
pub(crate) const ANDROID_STYLES_V31_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:windowSplashScreenBackground">@color/euv_launch_bg</item>
        <item name="android:windowSplashScreenAnimationDuration">0</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"#;
/// Android API 31+ dark splash launch theme resource XML.
pub(crate) const ANDROID_STYLES_NIGHT_V31_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:windowSplashScreenBackground">@color/euv_launch_bg</item>
        <item name="android:windowSplashScreenAnimationDuration">0</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
"#;
/// Wear OS hardware feature XML stanza inserted into `AndroidManifest.xml`.
pub(crate) const ANDROID_WEAROS_FEATURE_XML: &str =
    "    <uses-feature android:name=\"android.hardware.type.watch\" />\n";
/// Wear OS standalone metadata XML stanza inserted into `AndroidManifest.xml`.
pub(crate) const ANDROID_WEAROS_META_XML: &str = "        <meta-data android:name=\"com.google.android.wearable.standalone\" android:value=\"true\" />\n";
/// ZIP local file header signature (`PK\x03\x04`).
pub(crate) const ZIP_LOCAL_FILE_SIG: u32 = 0x0403_4B50;
/// ZIP central directory header signature (`PK\x01\x02`).
pub(crate) const ZIP_CENTRAL_DIR_SIG: u32 = 0x0201_4B50;
/// Minimum ZIP end of central directory record length in bytes.
pub(crate) const ZIP_EOCD_MIN_LEN: usize = 22;
/// Maximum ZIP comment length searched when locating EOCD.
pub(crate) const ZIP_MAX_COMMENT_LEN: usize = 65_535;
/// Standard IEEE 802.3 CRC-32 reflected polynomial.
pub(crate) const CRC32_POLY_REFLECTED: u32 = 0xEDB8_8320;
/// Command names and reusable flags for Android toolchain invocations.
pub(crate) const MOBILE_CMD_CARGO: &str = "cargo";
/// Java compiler binary name.
pub(crate) const CMD_JAVAC: &str = "javac";
/// JDK keytool binary name.
pub(crate) const CMD_KEYTOOL: &str = "keytool";
/// Android `aapt2` tool stem.
pub(crate) const TOOL_AAPT2: &str = "aapt2";
/// Android `d8` tool stem.
pub(crate) const TOOL_D8: &str = "d8";
/// Android `zipalign` tool stem.
pub(crate) const TOOL_ZIPALIGN: &str = "zipalign";
/// Android `apksigner` tool stem.
pub(crate) const TOOL_APKSIGNER: &str = "apksigner";
/// Android `adb` tool stem.
pub(crate) const TOOL_ADB: &str = "adb";
/// Android `emulator` tool stem.
pub(crate) const TOOL_EMULATOR: &str = "emulator";
/// LLVM archiver binary stem inside Android NDK.
pub(crate) const TOOL_LLVM_AR: &str = "llvm-ar";
/// Subdirectory names inside generated Android host projects and SDKs.
pub(crate) const MOBILE_DIR_RUST: &str = "rust";
/// Rust source subdirectory name.
pub(crate) const MOBILE_DIR_SRC: &str = "src";
/// Java compiled classes directory name.
pub(crate) const DIR_CLASSES: &str = "classes";
/// Compiled DEX directory name.
pub(crate) const DIR_DEX: &str = "dex";
/// Android resources directory name.
pub(crate) const DIR_RES: &str = "res";
/// Android compiled resources zip filename.
pub(crate) const FILE_RES_ZIP: &str = "res.zip";
/// Unaligned intermediate APK filename.
pub(crate) const FILE_UNALIGNED_APK: &str = "unaligned.apk";
/// Aligned intermediate APK filename.
pub(crate) const FILE_ALIGNED_APK: &str = "aligned.apk";
/// Workspace Cargo manifest filename.
pub(crate) const MOBILE_FILE_CARGO_TOML: &str = "Cargo.toml";
/// Rust library entry filename.
pub(crate) const MOBILE_FILE_LIB_RS: &str = "lib.rs";
/// Generated host configuration Rust file.
pub(crate) const MOBILE_FILE_HOST_CONFIG_RS: &str = "host_config.rs";
/// Android values resource subdirectory.
pub(crate) const DIR_VALUES: &str = "values";
/// Android night values resource subdirectory.
pub(crate) const DIR_VALUES_NIGHT: &str = "values-night";
/// Android API 29 values resource subdirectory.
pub(crate) const DIR_VALUES_V29: &str = "values-v29";
/// Android API 29 night values resource subdirectory.
pub(crate) const DIR_VALUES_NIGHT_V29: &str = "values-night-v29";
/// Android API 31 values resource subdirectory.
pub(crate) const DIR_VALUES_V31: &str = "values-v31";
/// Android API 31 night values resource subdirectory.
pub(crate) const DIR_VALUES_NIGHT_V31: &str = "values-night-v31";
/// Android styles XML filename.
pub(crate) const FILE_STYLES_XML: &str = "styles.xml";
/// Host operating system label for macOS.
pub(crate) const MOBILE_HOST_OS_MACOS: &str = "macos";
/// Host operating system label for Windows.
pub(crate) const MOBILE_HOST_OS_WINDOWS: &str = "windows";
/// Relative path under Android NDK root to prebuilt LLVM toolchains.
pub(crate) const ANDROID_NDK_PREBUILT_REL: &str = "toolchains/llvm/prebuilt";
/// Relative directory inside Android SDK holding platform jars.
pub(crate) const ANDROID_PLATFORMS_DIR: &str = "platforms";
/// Relative directory inside Android SDK holding build-tools versions.
pub(crate) const ANDROID_BUILD_TOOLS_DIR: &str = "build-tools";
/// Relative directory inside Android SDK holding platform-tools (`adb`).
pub(crate) const ANDROID_PLATFORM_TOOLS_DIR: &str = "platform-tools";
/// Relative directory inside Android SDK holding emulator binary.
pub(crate) const ANDROID_EMULATOR_DIR: &str = "emulator";
/// Relative directory inside Android SDK holding NDK versions.
pub(crate) const ANDROID_NDK_DIR: &str = "ndk";
/// Subdirectory holding executables inside prebuilt toolchains.
pub(crate) const MOBILE_DIR_BIN: &str = "bin";
/// Android platform jar filename.
pub(crate) const FILE_ANDROID_JAR: &str = "android.jar";
/// Relative debug keystore path under user home.
pub(crate) const ANDROID_DEBUG_KEYSTORE_REL: &str = ".android/debug.keystore";
/// Relative persistent release keystore path under user home.
pub(crate) const ANDROID_RELEASE_KEYSTORE_REL: &str = ".android/euv-showcase-release.keystore";
/// Relative companion credential env file for the persistent release keystore under user home.
pub(crate) const ANDROID_RELEASE_KEYSTORE_ENV_REL: &str = ".android/euv-showcase-release.env";
/// Temporary filename used when materializing `EUV_ANDROID_KEYSTORE_BASE64` during APK signing.
pub(crate) const ANDROID_TEMP_KEYSTORE_FILE: &str = "euv-signing.keystore";
/// Showcase crate subdirectory name.
pub(crate) const MOBILE_DIR_SHOWCASE: &str = "showcase";
/// Cargo release profile subdirectory name.
pub(crate) const MOBILE_DIR_RELEASE: &str = "release";
/// Cargo debug profile subdirectory name.
pub(crate) const MOBILE_DIR_DEBUG: &str = "debug";
/// Target directory name inside generated host crate.
pub(crate) const MOBILE_DIR_TARGET: &str = "target";
/// Cargo `build` subcommand argument.
pub(crate) const MOBILE_ARG_BUILD: &str = "build";
/// Cargo `--release` flag.
pub(crate) const MOBILE_ARG_RELEASE: &str = "--release";
/// Cargo `--target` flag.
pub(crate) const MOBILE_ARG_TARGET: &str = "--target";
/// Java `--source` / `-source` flag.
pub(crate) const ARG_SOURCE: &str = "-source";
/// Java `-target` flag.
pub(crate) const ARG_JAVA_TARGET: &str = "-target";
/// Java target bytecode level.
pub(crate) const JAVA_BYTECODE_LEVEL: &str = "11";
/// Java `-classpath` flag.
pub(crate) const ARG_CLASSPATH: &str = "-classpath";
/// `d8` `--min-api` flag.
pub(crate) const ARG_MIN_API: &str = "--min-api";
/// `d8` `--lib` flag.
pub(crate) const MOBILE_ARG_LIB: &str = "--lib";
/// `d8` `--output` flag.
pub(crate) const ARG_OUTPUT: &str = "--output";
/// `aapt2` `compile` subcommand.
pub(crate) const ARG_COMPILE: &str = "compile";
/// `aapt2` `--dir` flag.
pub(crate) const ARG_DIR: &str = "--dir";
/// `aapt2` `link` subcommand.
pub(crate) const ARG_LINK: &str = "link";
/// `aapt2` `--manifest` flag.
pub(crate) const ARG_MANIFEST: &str = "--manifest";
/// `aapt2` `--auto-add-overlay` flag.
pub(crate) const ARG_AUTO_ADD_OVERLAY: &str = "--auto-add-overlay";
/// `zipalign` 16 KiB page alignment value.
pub(crate) const ARG_ALIGN_PAGE_16: &str = "16";
/// `zipalign` 4-byte alignment value.
pub(crate) const ARG_ALIGN_BYTES_4: &str = "4";
/// `apksigner` `sign` subcommand.
pub(crate) const ARG_SIGN: &str = "sign";
/// `apksigner` `verify` subcommand.
pub(crate) const ARG_VERIFY: &str = "verify";
/// `apksigner` `--ks` flag.
pub(crate) const ARG_KS: &str = "--ks";
/// `apksigner` `--ks-pass` flag.
pub(crate) const ARG_KS_PASS: &str = "--ks-pass";
/// `apksigner` `--key-pass` flag.
pub(crate) const ARG_KEY_PASS: &str = "--key-pass";
/// `apksigner` `--ks-key-alias` flag.
pub(crate) const ARG_KS_KEY_ALIAS: &str = "--ks-key-alias";
/// `apksigner` `--out` flag.
pub(crate) const ARG_OUT: &str = "--out";
/// `apksigner` `--v1-signing-enabled` flag.
pub(crate) const ARG_V1_SIGNING_ENABLED: &str = "--v1-signing-enabled";
/// `apksigner` `--v2-signing-enabled` flag.
pub(crate) const ARG_V2_SIGNING_ENABLED: &str = "--v2-signing-enabled";
/// `apksigner` `--v3-signing-enabled` flag.
pub(crate) const ARG_V3_SIGNING_ENABLED: &str = "--v3-signing-enabled";
/// `apksigner` `--print-certs` flag.
pub(crate) const ARG_PRINT_CERTS: &str = "--print-certs";
/// Boolean literal `"true"` passed to CLI tool flags.
pub(crate) const ARG_BOOL_TRUE: &str = "true";
/// `keytool` `-genkeypair` flag.
pub(crate) const ARG_GENKEYPAIR: &str = "-genkeypair";
/// `keytool` `-keystore` flag.
pub(crate) const ARG_KEYSTORE: &str = "-keystore";
/// `keytool` `-storepass` flag.
pub(crate) const ARG_STOREPASS: &str = "-storepass";
/// `keytool` `-alias` flag.
pub(crate) const ARG_ALIAS: &str = "-alias";
/// `keytool` `-keypass` flag.
pub(crate) const ARG_KEYTOOL_KEYPASS: &str = "-keypass";
/// `keytool` `-keyalg` flag.
pub(crate) const ARG_KEYALG: &str = "-keyalg";
/// `keytool` RSA algorithm name.
pub(crate) const ARG_KEYALG_RSA: &str = "RSA";
/// `keytool` `-keysize` flag.
pub(crate) const ARG_KEYSIZE: &str = "-keysize";
/// `keytool` 2048-bit key size.
pub(crate) const ARG_KEYSIZE_2048: &str = "2048";
/// `keytool` `-validity` flag.
pub(crate) const ARG_VALIDITY: &str = "-validity";
/// `keytool` validity duration in days.
pub(crate) const ARG_VALIDITY_10000: &str = "10000";
/// `keytool` `-dname` flag.
pub(crate) const ARG_DNAME: &str = "-dname";
/// `adb` `start-server` subcommand.
pub(crate) const ARG_ADB_START_SERVER: &str = "start-server";
/// `adb` `devices` subcommand.
pub(crate) const ARG_ADB_DEVICES: &str = "devices";
/// `adb` `wait-for-device` subcommand.
pub(crate) const ARG_ADB_WAIT_FOR_DEVICE: &str = "wait-for-device";
/// `adb` `shell` subcommand.
pub(crate) const ARG_ADB_SHELL: &str = "shell";
/// `adb` `getprop` command.
pub(crate) const ARG_ADB_GETPROP: &str = "getprop";
/// Android boot completion system property.
pub(crate) const ANDROID_PROP_BOOT_COMPLETED: &str = "sys.boot_completed";
/// `adb` `install` subcommand.
pub(crate) const ARG_ADB_INSTALL: &str = "install";
/// `adb` `start` subcommand for activity manager.
pub(crate) const ARG_ADB_START: &str = "start";
/// `adb` `device` status token.
pub(crate) const ANDROID_ADB_STATUS_DEVICE: &str = "device";
/// `emulator` `-avd` flag.
pub(crate) const ARG_EMULATOR_AVD: &str = "-avd";
/// `emulator` `-no-boot-anim` flag.
pub(crate) const ARG_EMULATOR_NO_BOOT_ANIM: &str = "-no-boot-anim";
/// `emulator` `-gpu` flag.
pub(crate) const ARG_EMULATOR_GPU: &str = "-gpu";
/// `emulator` `auto` GPU mode.
pub(crate) const ARG_EMULATOR_GPU_AUTO: &str = "auto";
/// Windows `.exe` executable extension.
pub(crate) const MOBILE_WIN_EXE_EXT: &str = ".exe";
/// Windows `.cmd` batch extension.
pub(crate) const MOBILE_WIN_CMD_EXT: &str = ".cmd";
/// Windows `.bat` batch extension.
pub(crate) const MOBILE_WIN_BAT_EXT: &str = ".bat";
/// Java compiled class file extension.
pub(crate) const EXT_CLASS: &str = "class";
/// Android clang executable suffix.
pub(crate) const CLANG_SUFFIX: &str = "-clang";
/// Maximum boot wait iterations (90 * 2s = 180s) for Android emulator startup.
pub(crate) const ANDROID_AVD_BOOT_POLL_ATTEMPTS: usize = 90;
/// Boot wait sleep duration in seconds between `sys.boot_completed` checks.
pub(crate) const ANDROID_AVD_BOOT_POLL_SECS: u64 = 2;
/// Settle delay in seconds after Android emulator reports boot complete.
pub(crate) const ANDROID_AVD_BOOT_SETTLE_SECS: u64 = 3;
/// Short ABI alias for 64-bit ARM.
pub(crate) const ANDROID_ABI_ALIAS_ARM64: &str = "arm64";
/// Short ABI alias for 64-bit ARM (`aarch64`).
pub(crate) const ANDROID_ABI_ALIAS_AARCH64: &str = "aarch64";
/// Short ABI alias for 32-bit ARM (`armv7`).
pub(crate) const ANDROID_ABI_ALIAS_ARMV7: &str = "armv7";
/// Short ABI alias for 64-bit x86 (`amd64`).
pub(crate) const ANDROID_ABI_ALIAS_AMD64: &str = "amd64";
/// Error when an APK exceeds the 32-bit ZIP offset limit.
pub(crate) const ERR_ZIP_4GIB_LIMIT: &str = "APK exceeds 4 GiB ZIP limit";
/// Error when a single ZIP entry exceeds 4 GiB.
pub(crate) const ERR_ZIP_ENTRY_4GIB: &str = "ZIP entry exceeds 4 GiB";
/// Error when a ZIP entry name exceeds `u16::MAX` bytes.
pub(crate) const ERR_ZIP_NAME_TOO_LONG: &str = "ZIP entry name too long";
/// Error when the ZIP central directory offset overflows `u32`.
pub(crate) const ERR_ZIP_CD_OVERFLOW: &str = "APK central directory overflow";
/// Error when the ZIP central directory size overflows `u32`.
pub(crate) const ERR_ZIP_CD_TOO_LARGE: &str = "APK central directory too large";
/// Error when the ZIP entry count overflows `u16`.
pub(crate) const ERR_ZIP_ENTRY_COUNT_OVERFLOW: &str = "APK entry count overflow";
/// Error when a ZIP file is shorter than the 22-byte minimum EOCD record.
pub(crate) const ERR_ZIP_SHORT_EOCD: &str = "ZIP archive is shorter than minimum EOCD header";
/// Error when the ZIP end-of-central-directory signature cannot be found.
pub(crate) const ERR_ZIP_NO_EOCD: &str = "ZIP end-of-central-directory signature not found";
/// Error when Android SDK root cannot be located on the host.
pub(crate) const ERR_ANDROID_SDK_MISSING: &str =
    "Android SDK root not found (set ANDROID_HOME or ANDROID_SDK_ROOT)";
/// Error when the user HOME directory cannot be resolved for the Android debug keystore.
pub(crate) const ERR_ANDROID_HOME_MISSING: &str =
    "unable to resolve HOME directory for Android debug keystore";
/// Error when a persistent release keystore is required by environment policy but missing.
pub(crate) const ERR_ANDROID_RELEASE_KEYSTORE_REQUIRED: &str = "release Android signing keystore is required (set EUV_ANDROID_KEYSTORE or EUV_ANDROID_KEYSTORE_BASE64)";
/// Error when `EUV_ANDROID_KEYSTORE_BASE64` contains malformed base64 data.
pub(crate) const ERR_ANDROID_KEYSTORE_BASE64_INVALID: &str =
    "invalid base64 payload in EUV_ANDROID_KEYSTORE_BASE64";
/// Error when `EUV_ANDROID_KEYSTORE_BASE64` decodes to zero bytes.
pub(crate) const ERR_ANDROID_KEYSTORE_BASE64_EMPTY: &str =
    "EUV_ANDROID_KEYSTORE_BASE64 decoded to empty keystore bytes";
/// Truthy string value `"true"` for boolean environment flags.
pub(crate) const ENV_TRUTHY_TRUE: &str = "true";
/// Prefix used by `apksigner` for inline password arguments.
pub(crate) const APKSIGNER_PASS_PREFIX: &str = "pass:";
/// Unix file mode `0o600` restricting temporary signing keystore files to owner read/write.
#[cfg(unix)]
pub(crate) const ANDROID_KEYSTORE_FILE_MODE: u32 = 0o600;
