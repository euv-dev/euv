use super::*;

/// Resolves the Java source package directory under `build_dir/java` for `package_id`.
///
/// # Arguments
///
/// - `&Path` - Host staging directory.
/// - `&str` - Android package identifier.
///
/// # Returns
///
/// - `PathBuf` - Directory for generated Java sources.
#[must_use]
fn resolve_android_java_pkg_dir(build_dir: &Path, package_id: &str) -> PathBuf {
    let mut pkg_dir: PathBuf = build_dir.join("java");
    let mut has_segment: bool = false;
    for segment in package_id.split('.').filter(|seg: &&str| !seg.is_empty()) {
        pkg_dir.push(segment);
        has_segment = true;
    }
    if has_segment {
        pkg_dir
    } else {
        build_dir.join(ANDROID_JAVA_PKG_REL)
    }
}

/// Parses a user-supplied Android ABI string into an `AndroidAbi` discriminant.
///
/// # Arguments
///
/// - `&str` - Raw ABI label such as `arm64-v8a`, `arm64`, `armeabi-v7a`, or `x86_64`.
///
/// # Returns
///
/// - `io::Result<AndroidAbi>` - Parsed ABI or an `InvalidInput` error.
pub(crate) fn parse_android_abi(raw: &str) -> io::Result<AndroidAbi> {
    let normalized: String = raw.trim().to_ascii_lowercase();
    if normalized == ANDROID_ABI_ARM64
        || normalized == ANDROID_ABI_ALIAS_ARM64
        || normalized == ANDROID_ABI_ALIAS_AARCH64
        || normalized == ANDROID_TRIPLE_ARM64
    {
        return Ok(AndroidAbi::Arm64V8a);
    }
    if normalized == ANDROID_ABI_ARMV7
        || normalized == ANDROID_ABI_ALIAS_ARMV7
        || normalized == ANDROID_TRIPLE_ARMV7
    {
        return Ok(AndroidAbi::ArmeabiV7a);
    }
    if normalized == ANDROID_ABI_X86_64
        || normalized == ANDROID_ABI_ALIAS_AMD64
        || normalized == ANDROID_TRIPLE_X86_64
    {
        return Ok(AndroidAbi::X86_64);
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!("unsupported Android ABI '{raw}'"),
    ))
}

/// Resolves the dynamic workspace semver from the workspace manifest.
///
/// # Arguments
///
/// - `&Path` - Root directory of the `euv` workspace or package.
///
/// # Returns
///
/// - `String` - Parsed semantic version string, falling back to `0.1.0` when unavailable.
#[must_use]
pub(crate) fn resolve_workspace_semver(workspace_root: &Path) -> String {
    resolve_workspace_metadata(workspace_root)
        .map(|metadata: WorkspaceMetadata| metadata.get_version().clone())
        .unwrap_or_else(|_| MOBILE_FALLBACK_VERSION.to_string())
}

/// Computes a deterministic monotonic numeric version code (`major * 10000 + minor * 100 + patch`).
///
/// # Arguments
///
/// - `&str` - Semantic version string such as `"0.49.4"`.
///
/// # Returns
///
/// - `u32` - Positive version code (`>= 1`).
#[must_use]
pub(crate) fn compute_semver_version_code(version: &str) -> u32 {
    let core_part: &str = version.split('-').next().unwrap_or(version);
    let mut segments: Vec<u32> = Vec::new();
    for token in core_part.split('.') {
        let parsed: u32 = token.trim().parse::<u32>().unwrap_or(0);
        segments.push(parsed);
    }
    let major: u32 = segments.first().copied().unwrap_or(0);
    let minor: u32 = segments.get(1).copied().unwrap_or(0);
    let patch: u32 = segments.get(2).copied().unwrap_or(0);
    let computed: u32 = major
        .saturating_mul(10_000)
        .saturating_add(minor.saturating_mul(100))
        .saturating_add(patch);
    computed.max(1)
}

/// Maps a CLI `RenderArg` variant to its generated Rust `RenderMode` expression.
///
/// # Arguments
///
/// - `RenderArg` - CLI render mode selector.
///
/// # Returns
///
/// - `&'static str` - Rust expression string written into `host_config.rs`.
#[must_use]
pub(crate) fn render_mode_const_expr(render_mode: RenderArg) -> &'static str {
    match render_mode {
        RenderArg::Hardware => HOST_RENDER_EXPR_HARDWARE,
        RenderArg::Hybrid => HOST_RENDER_EXPR_HYBRID,
        RenderArg::Software => HOST_RENDER_EXPR_SOFTWARE,
        RenderArg::Auto => HOST_RENDER_EXPR_AUTO,
    }
}

/// Counts occurrences of `devtools`-only AI schema and verification protocol markers in binary bytes.
///
/// # Arguments
///
/// - `&[u8]` - Raw compiled binary or library byte slice.
///
/// # Returns
///
/// - `usize` - Total number of matching `devtools`-only byte sequences.
#[must_use]
pub(crate) fn count_ai_schema_markers(bytes: &[u8]) -> usize {
    let mut hits: usize = count_subslice_occurrences(bytes, MOBILE_AI_SCHEMA_V1_MARKER)
        + count_subslice_occurrences(bytes, MOBILE_AI_SCHEMA_V2_MARKER);
    for marker in MOBILE_DEVTOOLS_EXTRA_MARKERS.iter() {
        hits += count_subslice_occurrences(bytes, marker);
    }
    hits
}

/// Counts non-overlapping occurrences of `needle` inside `haystack`.
///
/// # Arguments
///
/// - `&[u8]` - Input byte buffer to search.
/// - `&[u8]` - Target byte pattern.
///
/// # Returns
///
/// - `usize` - Number of occurrences found.
fn count_subslice_occurrences(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || haystack.len() < needle.len() {
        return 0;
    }
    let mut matches: usize = 0;
    let mut offset: usize = 0;
    let limit: usize = haystack.len() - needle.len();
    while offset <= limit {
        if &haystack[offset..offset + needle.len()] == needle {
            matches += 1;
            offset += needle.len();
        } else {
            offset += 1;
        }
    }
    matches
}

/// Verifies that a compiled release binary contains zero dev-only AI schema markers.
///
/// # Arguments
///
/// - `&Path` - Path to the compiled release `.so`, `.wasm`, or executable binary.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when clean, or an error describing the leak count.
pub(crate) fn assert_release_binary_ai_schema_clean(binary_path: &Path) -> io::Result<()> {
    let raw_bytes: Vec<u8> = fs::read(binary_path)?;
    let leak_count: usize = count_ai_schema_markers(&raw_bytes);
    if leak_count != 0 {
        return Err(Error::other(format!(
            "release binary {} leaked {leak_count} dev-only AI schema marker(s)",
            binary_path.display()
        )));
    }
    Ok(())
}

/// Writes an icon PNG via the supplied callback or emits the embedded 1x1 transparent PNG fallback.
///
/// # Arguments
///
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
/// - `&Path` - Destination PNG file path.
/// - `u32` - Requested square pixel dimension.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
pub(crate) fn write_icon_or_fallback(
    icon_writer: Option<&MobileIconWriter<'_>>,
    output_path: &Path,
    size_px: u32,
) -> io::Result<()> {
    if let Some(parent_dir) = output_path.parent() {
        fs::create_dir_all(parent_dir)?;
    }
    if let Some(writer) = icon_writer {
        return writer(output_path, size_px);
    }
    fs::write(output_path, MOBILE_FALLBACK_ICON_PNG_BYTES)
}

/// Resolves the Android NDK prebuilt LLVM host directory tag for a given host OS name.
///
/// # Arguments
///
/// - `&str` - Host operating system identifier (`consts::OS`, e.g. `"macos"`, `"linux"`, `"windows"`).
///
/// # Returns
///
/// - `&'static str` - Prebuilt LLVM host tag (`darwin-x86_64`, `linux-x86_64`, or `windows-x86_64`).
#[must_use]
pub(crate) fn resolve_android_ndk_host_tag(host_os: &str) -> &'static str {
    if host_os == MOBILE_HOST_OS_MACOS {
        return ANDROID_NDK_HOST_TAG_MACOS;
    }
    if host_os == MOBILE_HOST_OS_WINDOWS {
        return ANDROID_NDK_HOST_TAG_WINDOWS;
    }
    ANDROID_NDK_HOST_TAG_LINUX
}

/// Resolves the exact Android NDK clang linker executable for `abi` and `api_level`.
///
/// # Arguments
///
/// - `&Path` - Path to `<ndk>/toolchains/llvm/prebuilt/<host_tag>/bin`.
/// - `AndroidAbi` - Target Android CPU ABI.
/// - `&str` - Preferred Android API level string such as `"35"`.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Resolved executable path or `NotFound` error.
pub(crate) fn resolve_android_ndk_linker(
    ndk_llvm_bin: &Path,
    abi: AndroidAbi,
    api_level: &str,
) -> io::Result<PathBuf> {
    let prefix: &str = abi.clang_prefix();
    let exact_base: String = format!("{prefix}{api_level}{CLANG_SUFFIX}");
    if let Some(found) = find_executable_in_dir(ndk_llvm_bin, &exact_base) {
        return Ok(found);
    }
    let mut candidates: Vec<(Vec<u64>, String, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(ndk_llvm_bin) {
        for entry_res in entries {
            let Ok(entry) = entry_res else {
                continue;
            };
            let entry_path: PathBuf = entry.path();
            if !entry_path.is_file() {
                continue;
            }
            let Some(file_name) = entry_path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            let stripped: &str = strip_windows_script_ext(file_name);
            if !stripped.starts_with(prefix) || !stripped.ends_with(CLANG_SUFFIX) {
                continue;
            }
            let api_slice: &str =
                &stripped[prefix.len()..stripped.len().saturating_sub(CLANG_SUFFIX.len())];
            if api_slice.is_empty()
                || !api_slice
                    .chars()
                    .all(|digit_char: char| digit_char.is_ascii_digit())
            {
                continue;
            }
            let version_key: Vec<u64> = parse_version_sort_key(api_slice);
            candidates.push((version_key, file_name.to_string(), entry_path));
        }
    }
    candidates.sort_by(
        |left: &(Vec<u64>, String, PathBuf), right: &(Vec<u64>, String, PathBuf)| {
            left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1))
        },
    );
    if let Some((_, best_name, best_path)) = candidates.pop() {
        let stripped: &str = strip_windows_script_ext(&best_name);
        if let Some(preferred) = find_executable_in_dir(ndk_llvm_bin, stripped) {
            return Ok(preferred);
        }
        return Ok(best_path);
    }
    Err(Error::new(
        ErrorKind::NotFound,
        format!(
            "Android NDK clang linker for {} not found in {}",
            abi.rust_triple(),
            ndk_llvm_bin.display()
        ),
    ))
}

/// Detects the Android SDK, NDK, and build-tools executables from environment variables and standard paths.
///
/// # Arguments
///
/// - `Option<&str>` - Optional Android API level override (defaults to `ANDROID_API_LEVEL` or `"35"`).
/// - `Option<&str>` - Optional build-tools version override (defaults to `ANDROID_BUILD_TOOLS` or `"35.0.0"`).
///
/// # Returns
///
/// - `io::Result<AndroidToolchain>` - Populated toolchain paths or a diagnostic `NotFound` error.
pub(crate) fn detect_android_toolchain(
    api_level: Option<&str>,
    build_tools: Option<&str>,
) -> io::Result<AndroidToolchain> {
    let sdk_root: PathBuf = resolve_android_sdk_root()?;
    let resolved_api: String = api_level
        .map(str::to_string)
        .or_else(|| env::var(ENV_ANDROID_API_LEVEL).ok())
        .filter(|val: &String| !val.trim().is_empty())
        .unwrap_or_else(|| ANDROID_DEFAULT_API_LEVEL.to_string());
    let resolved_bt: String = build_tools
        .map(str::to_string)
        .or_else(|| env::var(ENV_ANDROID_BUILD_TOOLS).ok())
        .filter(|val: &String| !val.trim().is_empty())
        .unwrap_or_else(|| ANDROID_DEFAULT_BUILD_TOOLS.to_string());
    let ndk_root: PathBuf = resolve_android_ndk_root(&sdk_root)?;
    let host_tag: String = resolve_android_ndk_host_tag(consts::OS).to_string();
    let ndk_llvm_bin: PathBuf = ndk_root
        .join(ANDROID_NDK_PREBUILT_REL)
        .join(&host_tag)
        .join(MOBILE_DIR_BIN);
    if !ndk_llvm_bin.is_dir() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!(
                "Android NDK LLVM bin directory not found at {}",
                ndk_llvm_bin.display()
            ),
        ));
    }
    let android_jar: PathBuf = sdk_root
        .join(ANDROID_PLATFORMS_DIR)
        .join(format!("android-{resolved_api}"))
        .join(FILE_ANDROID_JAR);
    if !android_jar.is_file() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("Android platform jar missing: {}", android_jar.display()),
        ));
    }
    let bt_dir: PathBuf = sdk_root.join(ANDROID_BUILD_TOOLS_DIR).join(&resolved_bt);
    let aapt2_bin: PathBuf = require_host_executable(&bt_dir, TOOL_AAPT2)?;
    let d8_bin: PathBuf = require_host_executable(&bt_dir, TOOL_D8)?;
    let zipalign_bin: PathBuf = require_host_executable(&bt_dir, TOOL_ZIPALIGN)?;
    let apksigner_bin: PathBuf = require_host_executable(&bt_dir, TOOL_APKSIGNER)?;
    let adb_dir: PathBuf = sdk_root.join(ANDROID_PLATFORM_TOOLS_DIR);
    let adb_bin: PathBuf =
        find_executable_in_dir(&adb_dir, TOOL_ADB).unwrap_or_else(|| adb_dir.join(TOOL_ADB));
    let emu_dir: PathBuf = sdk_root.join(ANDROID_EMULATOR_DIR);
    let emulator_bin: PathBuf = find_executable_in_dir(&emu_dir, TOOL_EMULATOR)
        .unwrap_or_else(|| emu_dir.join(TOOL_EMULATOR));
    Ok(AndroidToolchain {
        sdk_root,
        ndk_root,
        api_level: resolved_api,
        build_tools: resolved_bt,
        host_tag,
        ndk_llvm_bin,
        android_jar,
        aapt2_bin,
        d8_bin,
        zipalign_bin,
        apksigner_bin,
        adb_bin,
        emulator_bin,
    })
}

/// Serde default returning `true` for `AndroidBuildConfig::retain_data_on_uninstall`.
///
/// # Returns
///
/// - `bool` - Always `true` so Android builds preserve user preferences across uninstall by default.
#[must_use]
pub(crate) fn android_default_retain_data() -> bool {
    true
}

/// Renders the complete `AndroidManifest.xml` for an Android phone or Wear OS build.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration specifying package, label, and target kind.
/// - `&str` - Resolved semantic version name.
/// - `u32` - Resolved numeric version code.
///
/// # Returns
///
/// - `String` - Complete UTF-8 `AndroidManifest.xml` text.
#[must_use]
pub(crate) fn render_android_manifest_xml(
    config: &AndroidBuildConfig,
    version: &str,
    version_code: u32,
) -> String {
    let target_kind: AndroidTargetKind = config.get_target_kind();
    let app_label: &str = config
        .try_get_app_label()
        .as_deref()
        .unwrap_or_else(|| target_kind.default_app_label());
    let package_id: &str = config.get_package_id();
    let target_sdk: &str = config
        .try_get_api_level()
        .as_deref()
        .unwrap_or(ANDROID_DEFAULT_API_LEVEL);
    let wearos_feature: &str = if target_kind.is_wearos() {
        ANDROID_WEAROS_FEATURE_XML
    } else {
        ""
    };
    let wearos_meta: &str = if target_kind.is_wearos() {
        ANDROID_WEAROS_META_XML
    } else {
        ""
    };
    let retention_attrs: &str = if config.get_retain_data_on_uninstall() {
        ANDROID_RETENTION_ENABLED_ATTRS
    } else {
        ANDROID_RETENTION_DISABLED_ATTRS
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"\n\
    package=\"{package_id}\"\n\
    android:versionCode=\"{version_code}\"\n\
    android:versionName=\"{version}\">\n\
    <uses-sdk android:minSdkVersion=\"{ANDROID_MIN_SDK_LEVEL}\" android:targetSdkVersion=\"{target_sdk}\" />\n\
{wearos_feature}\
    <uses-permission android:name=\"android.permission.VIBRATE\" />\n\
    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />\n\
    <uses-permission android:name=\"android.permission.REQUEST_INSTALL_PACKAGES\" />\n\
    <uses-permission android:name=\"android.permission.INTERNET\" />\n\
    <uses-permission android:name=\"android.permission.CAMERA\" />\n\
    <uses-permission android:name=\"android.permission.RECORD_AUDIO\" />\n\
    <uses-permission android:name=\"android.permission.ACCESS_FINE_LOCATION\" />\n\
    <uses-permission android:name=\"android.permission.READ_CONTACTS\" />\n\
    <uses-permission android:name=\"android.permission.READ_CALENDAR\" />\n\
    <uses-permission android:name=\"android.permission.READ_MEDIA_IMAGES\" />\n\
    <uses-permission android:name=\"android.permission.BLUETOOTH_CONNECT\" />\n\
    <uses-permission android:name=\"android.permission.USE_BIOMETRIC\" />\n\
    <uses-permission android:name=\"android.permission.BODY_SENSORS\" />\n\
    <uses-permission android:name=\"android.permission.NEARBY_WIFI_DEVICES\" />\n\
    <application\n\
        android:label=\"{app_label}\"\n\
        android:usesCleartextTraffic=\"true\"\n\
{retention_attrs}\
        android:icon=\"@mipmap/ic_launcher\"\n\
        android:roundIcon=\"@mipmap/ic_launcher_round\"\n\
        android:theme=\"@style/EuvLaunchTheme\"\n\
        android:hardwareAccelerated=\"true\">\n\
{wearos_meta}\
        <activity\n\
            android:name=\".EuvActivity\"\n\
            android:launchMode=\"singleTop\"\n\
            android:exported=\"true\"\n\
            android:windowSoftInputMode=\"adjustResize|stateHidden\"\n\
            android:configChanges=\"orientation|screenSize|screenLayout|smallestScreenSize|density|fontScale|uiMode|locale|keyboard|keyboardHidden|navigation\">\n\
            <intent-filter>\n\
                <action android:name=\"android.intent.action.MAIN\" />\n\
                <category android:name=\"android.intent.category.LAUNCHER\" />\n\
            </intent-filter>\n\
            <intent-filter>\n\
                <action android:name=\"android.intent.action.VIEW\" />\n\
                <category android:name=\"android.intent.category.DEFAULT\" />\n\
                <category android:name=\"android.intent.category.BROWSABLE\" />\n\
                <data android:scheme=\"euv\" />\n\
            </intent-filter>\n\
        </activity>\n\
    </application>\n\
</manifest>\n"
    )
}

/// Generates the complete standalone Android or Wear OS host project (Rust crate, JNI Java bridge, manifest, styles, icons).
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Build configuration specifying workspace root, target kind, ABIs, and output paths.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing mipmap PNG icons at requested sizes.
///
/// # Returns
///
/// - `io::Result<AndroidBuildReport>` - Summary of generated paths and resolved metadata.
pub(crate) fn generate_android_host_project(
    config: &AndroidBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<AndroidBuildReport> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let target_kind: AndroidTargetKind = config.get_target_kind();
    let package_id: &str = config.get_package_id();
    let version: String = config
        .try_get_app_version()
        .clone()
        .unwrap_or_else(|| resolve_workspace_semver(&workspace_root));
    let version_code: u32 = config
        .try_get_version_code()
        .unwrap_or_else(|| compute_semver_version_code(&version));
    let build_dir: PathBuf = config.try_get_build_dir().clone().unwrap_or_else(|| {
        workspace_root
            .join(MOBILE_HOSTS_SUBDIR)
            .join(target_kind.host_dir_name())
    });
    let apk_path: PathBuf = config.try_get_out_file().clone().unwrap_or_else(|| {
        workspace_root
            .join(MOBILE_DIST_DIR_NAME)
            .join(target_kind.default_out_subdir())
            .join(target_kind.default_apk_name())
    });
    let rust_src_dir: PathBuf = build_dir.join(MOBILE_DIR_RUST).join(MOBILE_DIR_SRC);
    let java_pkg_dir: PathBuf = resolve_android_java_pkg_dir(&build_dir, package_id);
    let res_dir: PathBuf = build_dir.join(DIR_RES);
    fs::create_dir_all(&rust_src_dir)?;
    fs::create_dir_all(&java_pkg_dir)?;
    if let Some(apk_parent) = apk_path.parent() {
        fs::create_dir_all(apk_parent)?;
    }
    let host_config_src: String = render_android_host_config(target_kind, config.get_render_mode());
    let cargo_toml_src: String = render_android_host_cargo_toml(&workspace_root, &version);
    let jni_pkg: String = package_id.replace('_', "_1").replace('.', "_");
    let lib_rs_src: String = ANDROID_HOST_LIB_RS_TEMPLATE.replace(
        "Java_dev_euv_showcase_EuvNativeBridge_",
        &format!("Java_{jni_pkg}_EuvNativeBridge_"),
    );
    let java_pkg_decl: String = format!("package {package_id};");
    let bridge_java_src: String =
        ANDROID_JAVA_BRIDGE_TEMPLATE.replace(ANDROID_TEMPLATE_PACKAGE_DECL, &java_pkg_decl);
    let activity_java_src: String =
        ANDROID_JAVA_ACTIVITY_TEMPLATE.replace(ANDROID_TEMPLATE_PACKAGE_DECL, &java_pkg_decl);
    fs::write(
        rust_src_dir.join(MOBILE_FILE_HOST_CONFIG_RS),
        host_config_src,
    )?;
    fs::write(
        build_dir.join(MOBILE_DIR_RUST).join(MOBILE_FILE_CARGO_TOML),
        cargo_toml_src,
    )?;
    fs::write(rust_src_dir.join(MOBILE_FILE_LIB_RS), lib_rs_src)?;
    fs::write(java_pkg_dir.join(ANDROID_JAVA_BRIDGE_FILE), bridge_java_src)?;
    fs::write(
        java_pkg_dir.join(ANDROID_JAVA_ACTIVITY_FILE),
        activity_java_src,
    )?;
    let manifest_xml: String = render_android_manifest_xml(config, &version, version_code);
    fs::write(build_dir.join(ANDROID_MANIFEST_FILE), manifest_xml)?;
    write_android_resources(&res_dir, icon_writer, config.get_retain_data_on_uninstall())?;
    let abis: Vec<String> = resolved_android_abis(config)
        .iter()
        .map(|abi_item: &AndroidAbi| abi_item.as_abi_dir().to_string())
        .collect();
    Ok(AndroidBuildReport {
        target_kind: target_kind.as_label().to_string(),
        version,
        version_code,
        abis,
        build_dir,
        apk_path,
        apk_bytes: 0,
        ai_schema_clean: true,
        installed: false,
    })
}

/// Builds, aligns, signs, verifies, and optionally installs an Android or Wear OS APK in pure Rust.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Full Android build, signing, and deployment configuration.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing mipmap PNG icons at requested sizes.
///
/// # Returns
///
/// - `io::Result<AndroidBuildReport>` - Detailed build report including final APK path and byte length.
pub(crate) fn build_android_apk(
    config: &AndroidBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<AndroidBuildReport> {
    let generated: AndroidBuildReport = generate_android_host_project(config, icon_writer)?;
    if config.get_shell_only() {
        return Ok(generated);
    }
    let toolchain: AndroidToolchain = detect_android_toolchain(
        config.try_get_api_level().as_deref(),
        config.try_get_build_tools().as_deref(),
    )?;
    let build_dir: &Path = generated.get_build_dir();
    let rust_dir: PathBuf = build_dir.join(MOBILE_DIR_RUST);
    let abis: Vec<AndroidAbi> = resolved_android_abis(config);
    let mut staged_so_files: Vec<(String, Vec<u8>)> = Vec::new();
    for abi_item in abis.iter().copied() {
        let so_bytes: Vec<u8> =
            compile_android_rust_abi(&rust_dir, &toolchain, abi_item, config.get_release())?;
        let entry_name: String = format!("lib/{}/{}", abi_item.as_abi_dir(), ANDROID_HOST_SO_NAME);
        staged_so_files.push((entry_name, so_bytes));
    }
    let dex_bytes: Vec<u8> =
        compile_android_java_dex(build_dir, config.get_package_id(), &toolchain)?;
    let res_dir: PathBuf = build_dir.join(DIR_RES);
    let res_zip: PathBuf = build_dir.join(FILE_RES_ZIP);
    let unaligned_apk: PathBuf = build_dir.join(FILE_UNALIGNED_APK);
    let aligned_apk: PathBuf = build_dir.join(FILE_ALIGNED_APK);
    let apk_out: &Path = generated.get_apk_path();
    remove_file_if_exists(&res_zip)?;
    remove_file_if_exists(&unaligned_apk)?;
    remove_file_if_exists(&aligned_apk)?;
    remove_file_if_exists(apk_out)?;
    run_checked_command(
        toolchain.get_aapt2_bin(),
        &[
            OsStr::new(ARG_COMPILE),
            OsStr::new(ARG_DIR),
            res_dir.as_os_str(),
            OsStr::new("-o"),
            res_zip.as_os_str(),
        ],
        None,
        &[],
    )?;
    let manifest_path: PathBuf = build_dir.join(ANDROID_MANIFEST_FILE);
    run_checked_command(
        toolchain.get_aapt2_bin(),
        &[
            OsStr::new(ARG_LINK),
            OsStr::new("-I"),
            toolchain.get_android_jar().as_os_str(),
            OsStr::new(ARG_MANIFEST),
            manifest_path.as_os_str(),
            OsStr::new(ARG_AUTO_ADD_OVERLAY),
            OsStr::new("-R"),
            res_zip.as_os_str(),
            OsStr::new("-o"),
            unaligned_apk.as_os_str(),
        ],
        None,
        &[],
    )?;
    let mut zip_entries: Vec<(&str, &[u8])> = Vec::with_capacity(1 + staged_so_files.len());
    zip_entries.push((ANDROID_CLASSES_DEX_NAME, dex_bytes.as_slice()));
    for (entry_path, so_bytes) in staged_so_files.iter() {
        zip_entries.push((entry_path.as_str(), so_bytes.as_slice()));
    }
    append_stored_entries_to_zip(&unaligned_apk, &zip_entries)?;
    run_checked_command(
        toolchain.get_zipalign_bin(),
        &[
            OsStr::new("-f"),
            OsStr::new("-P"),
            OsStr::new(ARG_ALIGN_PAGE_16),
            OsStr::new(ARG_ALIGN_BYTES_4),
            unaligned_apk.as_os_str(),
            aligned_apk.as_os_str(),
        ],
        None,
        &[],
    )?;
    sign_and_verify_apk(config, &toolchain, &aligned_apk, apk_out)?;
    let apk_bytes: u64 = fs::metadata(apk_out)?.len();
    let installed: bool = if config.get_install() {
        install_and_launch_apk(config, &toolchain, apk_out)?;
        true
    } else {
        false
    };
    Ok(AndroidBuildReport {
        target_kind: generated.get_target_kind().clone(),
        version: generated.get_version().clone(),
        version_code: generated.get_version_code(),
        abis: generated.get_abis().clone(),
        build_dir: generated.get_build_dir().clone(),
        apk_path: apk_out.to_path_buf(),
        apk_bytes,
        ai_schema_clean: true,
        installed,
    })
}

/// Appends uncompressed (`STORED`, method 0) entries to an existing ZIP archive in pure Rust.
///
/// # Arguments
///
/// - `&Path` - Path to the existing ZIP or unaligned APK file modified in place.
/// - `&[(&str, &[u8])]` - Ordered `(entry_path, raw_bytes)` pairs appended uncompressed.
///
/// # Returns
///
/// - `io::Result<()>` - Success or I/O / malformed-ZIP error.
pub(crate) fn append_stored_entries_to_zip(
    zip_path: &Path,
    entries: &[(&str, &[u8])],
) -> io::Result<()> {
    let existing: Vec<u8> = fs::read(zip_path)?;
    let eocd_pos: usize = locate_zip_eocd(&existing)?;
    let existing_count: usize =
        u16::from_le_bytes([existing[eocd_pos + 10], existing[eocd_pos + 11]]) as usize;
    let existing_cd_size: usize = u32::from_le_bytes([
        existing[eocd_pos + 12],
        existing[eocd_pos + 13],
        existing[eocd_pos + 14],
        existing[eocd_pos + 15],
    ]) as usize;
    let existing_cd_offset: usize = u32::from_le_bytes([
        existing[eocd_pos + 16],
        existing[eocd_pos + 17],
        existing[eocd_pos + 18],
        existing[eocd_pos + 19],
    ]) as usize;
    let cd_end: usize = existing_cd_offset.saturating_add(existing_cd_size);
    if cd_end > eocd_pos {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!(
                "corrupt ZIP central directory bounds in {}",
                zip_path.display()
            ),
        ));
    }
    let mut output_buf: Vec<u8> = Vec::with_capacity(existing.len());
    output_buf.extend_from_slice(&existing[..existing_cd_offset]);
    let mut central_dir: Vec<u8> = Vec::with_capacity(existing_cd_size);
    central_dir.extend_from_slice(&existing[existing_cd_offset..cd_end]);
    for (entry_name, entry_bytes) in entries.iter().copied() {
        let local_offset: u32 = u32::try_from(output_buf.len())
            .map_err(|_err: TryFromIntError| Error::other(ERR_ZIP_4GIB_LIMIT))?;
        let entry_size: u32 = u32::try_from(entry_bytes.len())
            .map_err(|_err: TryFromIntError| Error::other(ERR_ZIP_ENTRY_4GIB))?;
        let name_bytes: &[u8] = entry_name.as_bytes();
        let name_len: u16 = u16::try_from(name_bytes.len())
            .map_err(|_err: TryFromIntError| Error::other(ERR_ZIP_NAME_TOO_LONG))?;
        let crc: u32 = compute_ieee_crc32(entry_bytes);
        write_zip_local_header(&mut output_buf, name_bytes, name_len, crc, entry_size);
        output_buf.extend_from_slice(entry_bytes);
        write_zip_central_header(
            &mut central_dir,
            name_bytes,
            name_len,
            crc,
            entry_size,
            local_offset,
        );
    }
    let new_cd_offset: u32 = u32::try_from(output_buf.len())
        .map_err(|_err: TryFromIntError| Error::other(ERR_ZIP_CD_OVERFLOW))?;
    let new_cd_size: u32 = u32::try_from(central_dir.len())
        .map_err(|_err: TryFromIntError| Error::other(ERR_ZIP_CD_TOO_LARGE))?;
    let total_entries: u16 = u16::try_from(existing_count + entries.len())
        .map_err(|_err: TryFromIntError| Error::other(ERR_ZIP_ENTRY_COUNT_OVERFLOW))?;
    output_buf.extend_from_slice(&central_dir);
    write_zip_eocd(&mut output_buf, total_entries, new_cd_size, new_cd_offset);
    fs::write(zip_path, output_buf)
}

/// Computes the standard IEEE 802.3 CRC-32 checksum for `data`.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
///
/// # Returns
///
/// - `u32` - CRC-32 checksum.
#[must_use]
pub(crate) fn compute_ieee_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for byte_val in data.iter().copied() {
        crc ^= u32::from(byte_val);
        for _bit in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ CRC32_POLY_REFLECTED;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// Locates the byte offset of the End-of-Central-Directory record in a ZIP archive.
///
/// # Arguments
///
/// - `&[u8]` - Raw ZIP archive bytes.
///
/// # Returns
///
/// - `io::Result<usize>` - Byte offset of the EOCD signature or `InvalidData` error.
fn locate_zip_eocd(data: &[u8]) -> io::Result<usize> {
    if data.len() < ZIP_EOCD_MIN_LEN {
        return Err(Error::new(ErrorKind::InvalidData, ERR_ZIP_SHORT_EOCD));
    }
    let min_pos: usize = data
        .len()
        .saturating_sub(ZIP_EOCD_MIN_LEN + ZIP_MAX_COMMENT_LEN);
    let mut cursor: usize = data.len() - ZIP_EOCD_MIN_LEN;
    loop {
        let sig: u32 = u32::from_le_bytes([
            data[cursor],
            data[cursor + 1],
            data[cursor + 2],
            data[cursor + 3],
        ]);
        if sig == ZIP_EOCD_SIG {
            let comment_len: usize =
                u16::from_le_bytes([data[cursor + 20], data[cursor + 21]]) as usize;
            if cursor + ZIP_EOCD_MIN_LEN + comment_len == data.len() {
                return Ok(cursor);
            }
        }
        if cursor == min_pos {
            break;
        }
        cursor -= 1;
    }
    Err(Error::new(ErrorKind::InvalidData, ERR_ZIP_NO_EOCD))
}

/// Appends a 30-byte ZIP Local File Header (method 0 / STORED) to `buf`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Target archive byte buffer.
/// - `&[u8]` - UTF-8 entry name bytes.
/// - `u16` - Byte length of `name_bytes`.
/// - `u32` - IEEE CRC-32 checksum.
/// - `u32` - Uncompressed and stored byte length.
fn write_zip_local_header(
    buf: &mut Vec<u8>,
    name_bytes: &[u8],
    name_len: u16,
    crc: u32,
    entry_size: u32,
) {
    buf.extend_from_slice(&ZIP_LOCAL_FILE_SIG.to_le_bytes());
    buf.extend_from_slice(&20u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&crc.to_le_bytes());
    buf.extend_from_slice(&entry_size.to_le_bytes());
    buf.extend_from_slice(&entry_size.to_le_bytes());
    buf.extend_from_slice(&name_len.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(name_bytes);
}

/// Appends a 46-byte ZIP Central Directory Header (method 0 / STORED) to `buf`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Target central directory byte buffer.
/// - `&[u8]` - UTF-8 entry name bytes.
/// - `u16` - Byte length of `name_bytes`.
/// - `u32` - IEEE CRC-32 checksum.
/// - `u32` - Uncompressed and stored byte length.
/// - `u32` - Local file header byte offset inside the archive.
fn write_zip_central_header(
    buf: &mut Vec<u8>,
    name_bytes: &[u8],
    name_len: u16,
    crc: u32,
    entry_size: u32,
    local_offset: u32,
) {
    buf.extend_from_slice(&ZIP_CENTRAL_DIR_SIG.to_le_bytes());
    buf.extend_from_slice(&20u16.to_le_bytes());
    buf.extend_from_slice(&20u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&crc.to_le_bytes());
    buf.extend_from_slice(&entry_size.to_le_bytes());
    buf.extend_from_slice(&entry_size.to_le_bytes());
    buf.extend_from_slice(&name_len.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&local_offset.to_le_bytes());
    buf.extend_from_slice(name_bytes);
}

/// Appends a 22-byte ZIP End-of-Central-Directory record to `buf`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Target archive byte buffer.
/// - `u16` - Total entry count in the archive.
/// - `u32` - Total byte length of the central directory.
/// - `u32` - Byte offset of the central directory start.
fn write_zip_eocd(buf: &mut Vec<u8>, total_entries: u16, cd_size: u32, cd_offset: u32) {
    buf.extend_from_slice(&ZIP_EOCD_SIG.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&total_entries.to_le_bytes());
    buf.extend_from_slice(&total_entries.to_le_bytes());
    buf.extend_from_slice(&cd_size.to_le_bytes());
    buf.extend_from_slice(&cd_offset.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
}

/// Renders the Android host `host_config.rs` source file.
///
/// # Arguments
///
/// - `AndroidTargetKind` - Selected Android device form factor.
/// - `RenderArg` - Selected render pipeline mode.
///
/// # Returns
///
/// - `String` - Generated `host_config.rs` file contents.
fn render_android_host_config(target_kind: AndroidTargetKind, render_mode: RenderArg) -> String {
    let platform_expr: &str = target_kind.platform_kind_expr();
    let render_expr: &str = render_mode_const_expr(render_mode);
    let is_wearos: bool = target_kind.is_wearos();
    format!(
        "use euv::{{PlatformKind, RenderMode}};\n\n\
pub const HOST_PLATFORM_KIND: PlatformKind = {platform_expr};\n\
pub const HOST_RENDER_MODE: RenderMode = {render_expr};\n\
pub const HOST_IS_WEAROS: bool = {is_wearos};\n"
    )
}

/// Renders the standalone Android host crate `Cargo.toml` referencing the active workspace.
///
/// # Arguments
///
/// - `&Path` - Absolute path to the `euv` workspace root.
/// - `&str` - Dynamic semantic version string.
///
/// # Returns
///
/// - `String` - Generated `Cargo.toml` contents.
fn render_android_host_cargo_toml(workspace_root: &Path, version: &str) -> String {
    let root_escaped: String = escape_toml_path(workspace_root);
    let example_escaped: String = escape_toml_path(&workspace_root.join(MOBILE_DIR_EXAMPLE));
    format!(
        "[workspace]\n\n\
[package]\n\
name = \"euv-android-host\"\n\
version = \"{version}\"\n\
edition = \"2024\"\n\n\
[lib]\n\
crate-type = [\"cdylib\"]\n\n\
[dependencies]\n\
euv = {{ path = \"{root_escaped}\" }}\n\
euv-example = {{ path = \"{example_escaped}\" }}\n\n\
[profile.dev]\n\
incremental = false\n\n\
[profile.release]\n\
opt-level = 3\n\
lto = \"thin\"\n\
codegen-units = 1\n\
incremental = false\n\
panic = \"unwind\"\n\
strip = \"symbols\"\n"
    )
}

/// Writes Android theme XML resources and all five mipmap launcher icon densities.
///
/// # Arguments
///
/// - `&Path` - Target Android `res/` staging directory.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
/// - `bool` - Whether to generate `res/xml/backup_rules.xml` and `res/xml/data_extraction_rules.xml`.
///
/// # Returns
///
/// - `io::Result<()>` - Resource staging outcome.
fn write_android_resources(
    res_dir: &Path,
    icon_writer: Option<&MobileIconWriter<'_>>,
    retain_data_on_uninstall: bool,
) -> io::Result<()> {
    if res_dir.exists() {
        fs::remove_dir_all(res_dir)?;
    }
    let style_dirs: [(&str, &str); 4] = [
        (DIR_VALUES, ANDROID_STYLES_LIGHT_XML),
        (DIR_VALUES_NIGHT, ANDROID_STYLES_NIGHT_XML),
        (DIR_VALUES_V31, ANDROID_STYLES_V31_XML),
        (DIR_VALUES_NIGHT_V31, ANDROID_STYLES_NIGHT_V31_XML),
    ];
    for (dir_name, xml_body) in style_dirs.iter().copied() {
        let style_dir: PathBuf = res_dir.join(dir_name);
        fs::create_dir_all(&style_dir)?;
        fs::write(style_dir.join(FILE_STYLES_XML), xml_body)?;
    }
    fs::write(
        res_dir.join(DIR_VALUES).join(FILE_IC_LAUNCHER_BG_XML),
        ANDROID_ADAPTIVE_BG_XML_BODY,
    )?;
    let anydpi_dir: PathBuf = res_dir.join(DIR_MIPMAP_ANYDPI_V26);
    fs::create_dir_all(&anydpi_dir)?;
    fs::write(
        anydpi_dir.join(FILE_IC_LAUNCHER_XML),
        ANDROID_ADAPTIVE_ICON_XML_BODY,
    )?;
    fs::write(
        anydpi_dir.join(FILE_IC_LAUNCHER_ROUND_XML),
        ANDROID_ADAPTIVE_ICON_XML_BODY,
    )?;
    for (density_dir, size_px) in ANDROID_MIPMAP_DENSITIES.iter().copied() {
        let icon_path: PathBuf = res_dir.join(density_dir).join(ANDROID_LAUNCHER_ICON_FILE);
        write_icon_or_fallback(icon_writer, &icon_path, size_px)?;
        convert_png_file_to_android_legacy_icon(&icon_path, size_px)?;
        let round_path: PathBuf = res_dir
            .join(density_dir)
            .join(ANDROID_LAUNCHER_ROUND_ICON_FILE);
        write_icon_or_fallback(icon_writer, &round_path, size_px)?;
        convert_png_file_to_android_round_icon(&round_path, size_px)?;
    }
    for (density_dir, layer_px) in ANDROID_MIPMAP_ADAPTIVE_DENSITIES.iter().copied() {
        let fg_path: PathBuf = res_dir
            .join(density_dir)
            .join(ANDROID_LAUNCHER_FOREGROUND_FILE);
        write_icon_or_fallback(icon_writer, &fg_path, layer_px)?;
        convert_png_file_to_android_adaptive_foreground(&fg_path, layer_px)?;
    }
    if retain_data_on_uninstall {
        let xml_dir: PathBuf = res_dir.join(DIR_XML);
        fs::create_dir_all(&xml_dir)?;
        fs::write(
            xml_dir.join(FILE_BACKUP_RULES_XML),
            ANDROID_BACKUP_RULES_XML,
        )?;
        fs::write(
            xml_dir.join(FILE_DATA_EXTRACTION_RULES_XML),
            ANDROID_DATA_EXTRACTION_RULES_XML,
        )?;
    }
    Ok(())
}

/// Compiles the Android Rust host shared library for a single ABI and verifies release AI-schema stripping.
///
/// # Arguments
///
/// - `&Path` - Directory containing the generated `euv-android-host` `Cargo.toml`.
/// - `&AndroidToolchain` - Resolved Android SDK/NDK toolchain paths.
/// - `AndroidAbi` - Target CPU ABI to compile.
/// - `bool` - Whether to compile with `--release` and enforce zero AI-schema markers.
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Compiled `libeuv_android_host.so` bytes.
fn compile_android_rust_abi(
    rust_dir: &Path,
    toolchain: &AndroidToolchain,
    abi: AndroidAbi,
    release: bool,
) -> io::Result<Vec<u8>> {
    let linker: PathBuf =
        resolve_android_ndk_linker(toolchain.get_ndk_llvm_bin(), abi, toolchain.get_api_level())?;
    let llvm_ar: PathBuf = find_executable_in_dir(toolchain.get_ndk_llvm_bin(), TOOL_LLVM_AR)
        .unwrap_or_else(|| toolchain.get_ndk_llvm_bin().join(TOOL_LLVM_AR));
    let cc_key: String = format!("CC_{}", abi.cargo_env_triple());
    let ar_key: String = format!("AR_{}", abi.cargo_env_triple());
    let mut args: Vec<&OsStr> = Vec::new();
    args.push(OsStr::new(MOBILE_ARG_BUILD));
    if release {
        args.push(OsStr::new(MOBILE_ARG_RELEASE));
    }
    args.push(OsStr::new(MOBILE_ARG_TARGET));
    args.push(OsStr::new(abi.rust_triple()));
    let envs: [(&str, &OsStr); 3] = [
        (abi.cargo_linker_env(), linker.as_os_str()),
        (cc_key.as_str(), linker.as_os_str()),
        (ar_key.as_str(), llvm_ar.as_os_str()),
    ];
    run_checked_command(Path::new(MOBILE_CMD_CARGO), &args, Some(rust_dir), &envs)?;
    let profile_dir: &str = if release {
        MOBILE_DIR_RELEASE
    } else {
        MOBILE_DIR_DEBUG
    };
    let so_path: PathBuf = rust_dir
        .join(MOBILE_DIR_TARGET)
        .join(abi.rust_triple())
        .join(profile_dir)
        .join(ANDROID_HOST_SO_NAME);
    if release {
        assert_release_binary_ai_schema_clean(&so_path)?;
    }
    fs::read(&so_path)
}

/// Compiles the Android Java bridge sources into bytecode and packages `classes.dex` via `d8`.
///
/// # Arguments
///
/// - `&Path` - Android host build staging directory.
/// - `&str` - Application package identifier.
/// - `&AndroidToolchain` - Resolved Android SDK toolchain paths.
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Compiled `classes.dex` bytes.
fn compile_android_java_dex(
    build_dir: &Path,
    package_id: &str,
    toolchain: &AndroidToolchain,
) -> io::Result<Vec<u8>> {
    let classes_dir: PathBuf = build_dir.join(DIR_CLASSES);
    let dex_dir: PathBuf = build_dir.join(DIR_DEX);
    if classes_dir.exists() {
        fs::remove_dir_all(&classes_dir)?;
    }
    if dex_dir.exists() {
        fs::remove_dir_all(&dex_dir)?;
    }
    fs::create_dir_all(&classes_dir)?;
    fs::create_dir_all(&dex_dir)?;
    let java_pkg_dir: PathBuf = resolve_android_java_pkg_dir(build_dir, package_id);
    let bridge_java: PathBuf = java_pkg_dir.join(ANDROID_JAVA_BRIDGE_FILE);
    let activity_java: PathBuf = java_pkg_dir.join(ANDROID_JAVA_ACTIVITY_FILE);
    run_checked_command(
        Path::new(CMD_JAVAC),
        &[
            OsStr::new(ARG_SOURCE),
            OsStr::new(JAVA_BYTECODE_LEVEL),
            OsStr::new(ARG_JAVA_TARGET),
            OsStr::new(JAVA_BYTECODE_LEVEL),
            OsStr::new(ARG_CLASSPATH),
            toolchain.get_android_jar().as_os_str(),
            OsStr::new("-d"),
            classes_dir.as_os_str(),
            bridge_java.as_os_str(),
            activity_java.as_os_str(),
        ],
        None,
        &[],
    )?;
    let mut class_files: Vec<PathBuf> = Vec::new();
    collect_files_with_extension(&classes_dir, EXT_CLASS, &mut class_files)?;
    class_files.sort();
    let mut d8_args: Vec<&OsStr> = vec![
        OsStr::new(ARG_MIN_API),
        OsStr::new(ANDROID_MIN_SDK_LEVEL),
        OsStr::new(MOBILE_ARG_LIB),
        toolchain.get_android_jar().as_os_str(),
        OsStr::new(ARG_OUTPUT),
        dex_dir.as_os_str(),
    ];
    for class_file in class_files.iter() {
        d8_args.push(class_file.as_os_str());
    }
    run_checked_command(toolchain.get_d8_bin(), &d8_args, None, &[])?;
    fs::read(dex_dir.join(ANDROID_CLASSES_DEX_NAME))
}

/// Decodes a standard RFC 4648 base64 string (ignoring ASCII whitespace) into raw bytes.
///
/// # Arguments
///
/// - `&str` - Base64-encoded input text.
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Decoded raw byte payload or `InvalidData` on malformed input.
pub(crate) fn decode_signing_base64(input: &str) -> io::Result<Vec<u8>> {
    let mut cleaned: Vec<u8> = Vec::with_capacity(input.len());
    for byte in input.bytes() {
        if !byte.is_ascii_whitespace() {
            cleaned.push(byte);
        }
    }
    if cleaned.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            ERR_ANDROID_KEYSTORE_BASE64_EMPTY,
        ));
    }
    if !cleaned.len().is_multiple_of(4) {
        return Err(Error::new(
            ErrorKind::InvalidData,
            ERR_ANDROID_KEYSTORE_BASE64_INVALID,
        ));
    }
    let decode_sextet: fn(u8) -> Option<u8> = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out: Vec<u8> = Vec::with_capacity((cleaned.len() / 4) * 3);
    let total_chunks: usize = cleaned.len() / 4;
    for (chunk_idx, chunk) in cleaned.as_chunks::<4>().0.iter().enumerate() {
        let is_last: bool = chunk_idx + 1 == total_chunks;
        let pad_third: bool = chunk[2] == b'=';
        let pad_fourth: bool = chunk[3] == b'=';
        if (pad_third || pad_fourth) && !is_last {
            return Err(Error::new(
                ErrorKind::InvalidData,
                ERR_ANDROID_KEYSTORE_BASE64_INVALID,
            ));
        }
        if pad_third && !pad_fourth {
            return Err(Error::new(
                ErrorKind::InvalidData,
                ERR_ANDROID_KEYSTORE_BASE64_INVALID,
            ));
        }
        let Some(v0) = decode_sextet(chunk[0]) else {
            return Err(Error::new(
                ErrorKind::InvalidData,
                ERR_ANDROID_KEYSTORE_BASE64_INVALID,
            ));
        };
        let Some(v1) = decode_sextet(chunk[1]) else {
            return Err(Error::new(
                ErrorKind::InvalidData,
                ERR_ANDROID_KEYSTORE_BASE64_INVALID,
            ));
        };
        let v2: u8 = if pad_third {
            0
        } else {
            let Some(val) = decode_sextet(chunk[2]) else {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    ERR_ANDROID_KEYSTORE_BASE64_INVALID,
                ));
            };
            val
        };
        let v3: u8 = if pad_fourth {
            0
        } else {
            let Some(val) = decode_sextet(chunk[3]) else {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    ERR_ANDROID_KEYSTORE_BASE64_INVALID,
                ));
            };
            val
        };
        out.push((v0 << 2) | (v1 >> 4));
        if !pad_third {
            out.push((v1 << 4) | (v2 >> 2));
        }
        if !pad_fourth {
            out.push((v2 << 6) | v3);
        }
    }
    Ok(out)
}

/// Parses `KEY=VALUE` pairs from a local Android signing credential env file.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 contents of the `.env` file.
///
/// # Returns
///
/// - `BTreeMap<String, String>` - Parsed key-value map ignoring blank lines and `#` comments.
#[must_use]
pub(crate) fn parse_signing_env_file(contents: &str) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for raw_line in contents.lines() {
        let trimmed: &str = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((raw_key, raw_val)) = trimmed.split_once('=') else {
            continue;
        };
        let key: &str = raw_key.trim();
        let val_trimmed: &str = raw_val.trim();
        let unquoted: &str = if (val_trimmed.starts_with('"') && val_trimmed.ends_with('"'))
            || (val_trimmed.starts_with('\'') && val_trimmed.ends_with('\''))
        {
            if val_trimmed.len() >= 2 {
                &val_trimmed[1..val_trimmed.len() - 1]
            } else {
                val_trimmed
            }
        } else {
            val_trimmed
        };
        if !key.is_empty() && !unquoted.is_empty() {
            let _: Option<String> = map.insert(key.to_string(), unquoted.to_string());
        }
    }
    map
}

/// Checks whether a boolean flag string value is enabled (`"1"`, `"true"`, or `"yes"`).
///
/// # Arguments
///
/// - `Option<String>` - Optional environment variable value.
///
/// # Returns
///
/// - `bool` - `true` when the value is a truthy flag string.
fn is_signing_flag_value_enabled(raw: Option<String>) -> bool {
    let Some(val) = raw else {
        return false;
    };
    let lower: String = val.trim().to_ascii_lowercase();
    lower == "1" || lower == ENV_TRUTHY_TRUE || lower == "yes"
}

/// Reads a trimmed non-empty value from an environment lookup closure.
///
/// # Arguments
///
/// - `&F` - Environment variable lookup function.
/// - `&str` - Environment variable name.
///
/// # Returns
///
/// - `Option<String>` - Trimmed non-empty string value when set.
fn lookup_non_empty_env<F>(env_lookup: &F, env_key: &str) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    let raw: String = env_lookup(env_key)?;
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Resolves signing keystore path, credentials, and optional temporary file path using injectable env and home lookups.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration with optional keystore overrides.
/// - `&Path` - Staging directory used if `EUV_ANDROID_KEYSTORE_BASE64` must be materialized.
/// - `F` - Environment variable lookup closure.
/// - `Option<PathBuf>` - Resolved user home directory when available.
///
/// # Returns
///
/// - `io::Result<(PathBuf, String, String, String, Option<PathBuf>)>` - Tuple of `(keystore_path, store_pass, key_pass, key_alias, temp_file_to_cleanup)`.
pub(crate) fn resolve_android_signing_spec_with_env<F>(
    config: &AndroidBuildConfig,
    temp_dir: &Path,
    env_lookup: F,
    home_dir_opt: Option<PathBuf>,
) -> io::Result<(PathBuf, String, String, String, Option<PathBuf>)>
where
    F: Fn(&str) -> Option<String>,
{
    let require_release: bool = is_signing_flag_value_enabled(lookup_non_empty_env(
        &env_lookup,
        ENV_EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE,
    ));
    let mut local_env_map: BTreeMap<String, String> = BTreeMap::new();
    let mut temp_ks_file: Option<PathBuf> = None;
    let ks_path: PathBuf = if let Some(custom) = config.try_get_keystore_path() {
        custom.clone()
    } else if let Some(env_ks) = lookup_non_empty_env(&env_lookup, ENV_EUV_ANDROID_KEYSTORE) {
        PathBuf::from(env_ks)
    } else if let Some(env_b64) = lookup_non_empty_env(&env_lookup, ENV_EUV_ANDROID_KEYSTORE_BASE64)
    {
        let decoded: Vec<u8> = decode_signing_base64(&env_b64)?;
        fs::create_dir_all(temp_dir)?;
        let materialized: PathBuf = temp_dir.join(ANDROID_TEMP_KEYSTORE_FILE);
        fs::write(&materialized, decoded)?;
        #[cfg(unix)]
        {
            let _: io::Result<()> = fs::set_permissions(
                &materialized,
                Permissions::from_mode(ANDROID_KEYSTORE_FILE_MODE),
            );
        }
        temp_ks_file = Some(materialized.clone());
        materialized
    } else {
        let home_dir: PathBuf = home_dir_opt
            .ok_or_else(|| Error::new(ErrorKind::NotFound, ERR_ANDROID_HOME_MISSING))?;
        let release_ks: PathBuf = home_dir.join(ANDROID_RELEASE_KEYSTORE_REL);
        if release_ks.is_file() {
            let release_env: PathBuf = home_dir.join(ANDROID_RELEASE_KEYSTORE_ENV_REL);
            if let Ok(env_text) = fs::read_to_string(&release_env) {
                local_env_map = parse_signing_env_file(&env_text);
            }
            release_ks
        } else if require_release {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                ERR_ANDROID_RELEASE_KEYSTORE_REQUIRED,
            ));
        } else {
            home_dir.join(ANDROID_DEBUG_KEYSTORE_REL)
        }
    };
    let ks_pass: String = config
        .try_get_keystore_pass()
        .clone()
        .or_else(|| lookup_non_empty_env(&env_lookup, ENV_EUV_ANDROID_KEYSTORE_PASS))
        .or_else(|| local_env_map.get(ENV_EUV_ANDROID_KEYSTORE_PASS).cloned())
        .unwrap_or_else(|| ANDROID_DEFAULT_KEYSTORE_PASS.to_string());
    let key_pass: String = config
        .try_get_key_pass()
        .clone()
        .or_else(|| lookup_non_empty_env(&env_lookup, ENV_EUV_ANDROID_KEY_PASS))
        .or_else(|| local_env_map.get(ENV_EUV_ANDROID_KEY_PASS).cloned())
        .unwrap_or_else(|| ks_pass.clone());
    let key_alias: String = config
        .try_get_key_alias()
        .clone()
        .or_else(|| lookup_non_empty_env(&env_lookup, ENV_EUV_ANDROID_KEY_ALIAS))
        .or_else(|| local_env_map.get(ENV_EUV_ANDROID_KEY_ALIAS).cloned())
        .unwrap_or_else(|| ANDROID_DEFAULT_KEY_ALIAS.to_string());
    Ok((ks_path, ks_pass, key_pass, key_alias, temp_ks_file))
}

/// Resolves signing keystore path, credentials, and optional temporary file path for APK signing.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration with optional keystore overrides.
/// - `&Path` - Staging directory used if `EUV_ANDROID_KEYSTORE_BASE64` must be materialized.
///
/// # Returns
///
/// - `io::Result<(PathBuf, String, String, String, Option<PathBuf>)>` - Tuple of `(keystore_path, store_pass, key_pass, key_alias, temp_file_to_cleanup)`.
fn resolve_android_signing_spec(
    config: &AndroidBuildConfig,
    temp_dir: &Path,
) -> io::Result<(PathBuf, String, String, String, Option<PathBuf>)> {
    resolve_android_signing_spec_with_env(
        config,
        temp_dir,
        |key: &str| env::var(key).ok(),
        resolve_user_home_dir(),
    )
}

/// Signs and verifies the aligned APK using a persistent release keystore, explicit override, or auto-created debug keystore.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration with optional keystore overrides.
/// - `&AndroidToolchain` - Resolved Android SDK toolchain paths.
/// - `&Path` - Aligned input APK path.
/// - `&Path` - Signed final APK output path.
///
/// # Returns
///
/// - `io::Result<()>` - Signing and verification outcome.
pub(crate) fn sign_and_verify_apk(
    config: &AndroidBuildConfig,
    toolchain: &AndroidToolchain,
    aligned_apk: &Path,
    apk_out: &Path,
) -> io::Result<()> {
    let staging_dir: &Path = aligned_apk.parent().unwrap_or_else(|| Path::new("."));
    let (ks_path, ks_pass, key_pass, key_alias, temp_ks_file): (
        PathBuf,
        String,
        String,
        String,
        Option<PathBuf>,
    ) = resolve_android_signing_spec(config, staging_dir)?;
    if !ks_path.is_file() {
        if let Some(ks_parent) = ks_path.parent() {
            fs::create_dir_all(ks_parent)?;
        }
        run_checked_command(
            Path::new(CMD_KEYTOOL),
            &[
                OsStr::new(ARG_GENKEYPAIR),
                OsStr::new("-v"),
                OsStr::new(ARG_KEYSTORE),
                ks_path.as_os_str(),
                OsStr::new(ARG_STOREPASS),
                OsStr::new(&ks_pass),
                OsStr::new(ARG_ALIAS),
                OsStr::new(&key_alias),
                OsStr::new(ARG_KEYTOOL_KEYPASS),
                OsStr::new(&key_pass),
                OsStr::new(ARG_KEYALG),
                OsStr::new(ARG_KEYALG_RSA),
                OsStr::new(ARG_KEYSIZE),
                OsStr::new(ARG_KEYSIZE_2048),
                OsStr::new(ARG_VALIDITY),
                OsStr::new(ARG_VALIDITY_10000),
                OsStr::new(ARG_DNAME),
                OsStr::new(ANDROID_DEBUG_DNAME),
            ],
            None,
            &[],
        )?;
    }
    let ks_pass_arg: String = format!("{APKSIGNER_PASS_PREFIX}{ks_pass}");
    let key_pass_arg: String = format!("{APKSIGNER_PASS_PREFIX}{key_pass}");
    let sign_outcome: io::Result<Output> = run_checked_command(
        toolchain.get_apksigner_bin(),
        &[
            OsStr::new(ARG_SIGN),
            OsStr::new(ARG_V1_SIGNING_ENABLED),
            OsStr::new(ARG_BOOL_TRUE),
            OsStr::new(ARG_V2_SIGNING_ENABLED),
            OsStr::new(ARG_BOOL_TRUE),
            OsStr::new(ARG_V3_SIGNING_ENABLED),
            OsStr::new(ARG_BOOL_TRUE),
            OsStr::new(ARG_KS),
            ks_path.as_os_str(),
            OsStr::new(ARG_KS_PASS),
            OsStr::new(&ks_pass_arg),
            OsStr::new(ARG_KEY_PASS),
            OsStr::new(&key_pass_arg),
            OsStr::new(ARG_KS_KEY_ALIAS),
            OsStr::new(&key_alias),
            OsStr::new(ARG_OUT),
            apk_out.as_os_str(),
            aligned_apk.as_os_str(),
        ],
        None,
        &[],
    );
    if let Some(temp_path) = temp_ks_file {
        let _: io::Result<()> = fs::remove_file(temp_path);
    }
    let _: Output = sign_outcome?;
    let _: Output = run_checked_command(
        toolchain.get_apksigner_bin(),
        &[
            OsStr::new(ARG_VERIFY),
            OsStr::new(ARG_PRINT_CERTS),
            apk_out.as_os_str(),
        ],
        None,
        &[],
    )?;
    Ok(())
}

/// Installs and launches the signed APK across all online ADB devices, booting an AVD if none are online.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration with package ID and optional AVD name.
/// - `&AndroidToolchain` - Resolved Android SDK toolchain paths.
/// - `&Path` - Signed APK path to deploy.
///
/// # Returns
///
/// - `io::Result<()>` - Installation and launch outcome.
fn install_and_launch_apk(
    config: &AndroidBuildConfig,
    toolchain: &AndroidToolchain,
    apk_out: &Path,
) -> io::Result<()> {
    let adb_bin: &Path = toolchain.get_adb_bin();
    let _: io::Result<Output> = Command::new(adb_bin).arg(ARG_ADB_START_SERVER).output();
    let mut serials: Vec<String> = list_online_adb_serials(adb_bin)?;
    if serials.is_empty() {
        let avd_name: String = resolve_android_avd_name(config);
        let mut emulator_cmd: Command = Command::new(toolchain.get_emulator_bin());
        let _: &mut Command = emulator_cmd
            .arg(ARG_EMULATOR_AVD)
            .arg(&avd_name)
            .arg(ARG_EMULATOR_NO_BOOT_ANIM)
            .arg(ARG_EMULATOR_GPU)
            .arg(ARG_EMULATOR_GPU_AUTO)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let _: Child = emulator_cmd.spawn()?;
        run_checked_command(adb_bin, &[OsStr::new(ARG_ADB_WAIT_FOR_DEVICE)], None, &[])?;
        for _attempt in 0..ANDROID_AVD_BOOT_POLL_ATTEMPTS {
            let boot_out: Output = Command::new(adb_bin)
                .args([ARG_ADB_SHELL, ARG_ADB_GETPROP, ANDROID_PROP_BOOT_COMPLETED])
                .output()?;
            let prop_val: String = String::from_utf8_lossy(&boot_out.stdout).trim().to_string();
            if prop_val == "1" {
                break;
            }
            thread::sleep(Duration::from_secs(ANDROID_AVD_BOOT_POLL_SECS));
        }
        thread::sleep(Duration::from_secs(ANDROID_AVD_BOOT_SETTLE_SECS));
        serials = list_online_adb_serials(adb_bin)?;
    }
    let activity_component: String =
        format!("{}/{}", config.get_package_id(), ANDROID_ACTIVITY_COMPONENT);
    for serial in serials.iter() {
        run_checked_command(
            adb_bin,
            &[
                OsStr::new("-s"),
                OsStr::new(serial),
                OsStr::new(ARG_ADB_INSTALL),
                OsStr::new("-r"),
                apk_out.as_os_str(),
            ],
            None,
            &[],
        )?;
        run_checked_command(
            adb_bin,
            &[
                OsStr::new("-s"),
                OsStr::new(serial),
                OsStr::new(ARG_ADB_SHELL),
                OsStr::new("am"),
                OsStr::new(ARG_ADB_START),
                OsStr::new("-n"),
                OsStr::new(&activity_component),
            ],
            None,
            &[],
        )?;
    }
    Ok(())
}

/// Lists all currently online `adb` device serials in `device` state.
///
/// # Arguments
///
/// - `&Path` - Path to the `adb` executable.
///
/// # Returns
///
/// - `io::Result<Vec<String>>` - Online device serial numbers.
fn list_online_adb_serials(adb_bin: &Path) -> io::Result<Vec<String>> {
    let output: Output = Command::new(adb_bin).arg(ARG_ADB_DEVICES).output()?;
    let stdout_str: Cow<'_, str> = String::from_utf8_lossy(&output.stdout);
    let mut serials: Vec<String> = Vec::new();
    for raw_line in stdout_str.lines().skip(1) {
        let mut parts: SplitWhitespace<'_> = raw_line.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state) = parts.next() else {
            continue;
        };
        if state == ANDROID_ADB_STATUS_DEVICE {
            serials.push(serial.to_string());
        }
    }
    Ok(serials)
}

/// Resolves the active Android ABI list, defaulting to `Arm64V8a` when empty.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration.
///
/// # Returns
///
/// - `Vec<AndroidAbi>` - Non-empty ABI list.
fn resolved_android_abis(config: &AndroidBuildConfig) -> Vec<AndroidAbi> {
    if config.get_abis().is_empty() {
        return vec![AndroidAbi::Arm64V8a];
    }
    config.get_abis().clone()
}

/// Resolves the Android SDK root directory from environment variables or OS defaults.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Existing Android SDK root path or `NotFound` error.
fn resolve_android_sdk_root() -> io::Result<PathBuf> {
    for env_key in [ENV_ANDROID_HOME, ENV_ANDROID_SDK_ROOT] {
        if let Ok(raw_val) = env::var(env_key) {
            let trimmed: &str = raw_val.trim();
            if !trimmed.is_empty() {
                let candidate: PathBuf = PathBuf::from(trimmed);
                if candidate.is_dir() {
                    return Ok(candidate);
                }
            }
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(home_dir) = resolve_user_home_dir() {
        if consts::OS == MOBILE_HOST_OS_MACOS {
            candidates.push(home_dir.join(ANDROID_MACOS_HOME_SDK_REL));
        } else if consts::OS == MOBILE_HOST_OS_WINDOWS {
            candidates.push(home_dir.join(ANDROID_WINDOWS_HOME_SDK_REL));
        } else {
            candidates.push(home_dir.join(ANDROID_LINUX_HOME_SDK_REL));
        }
    }
    candidates.push(PathBuf::from(ANDROID_CI_LINUX_SDK_FALLBACK));
    for candidate in candidates.into_iter() {
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(Error::new(ErrorKind::NotFound, ERR_ANDROID_SDK_MISSING))
}

/// Resolves the Android NDK root directory from env vars or highest installed `<sdk>/ndk/<version>`.
///
/// # Arguments
///
/// - `&Path` - Resolved Android SDK root directory.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Existing Android NDK root directory or `NotFound` error.
fn resolve_android_ndk_root(sdk_root: &Path) -> io::Result<PathBuf> {
    for env_key in [ENV_ANDROID_NDK_LATEST_HOME, ENV_ANDROID_NDK_HOME] {
        if let Ok(raw_val) = env::var(env_key) {
            let trimmed: &str = raw_val.trim();
            if !trimmed.is_empty() {
                let candidate: PathBuf = PathBuf::from(trimmed);
                if candidate.is_dir() {
                    return Ok(candidate);
                }
            }
        }
    }
    if let Ok(preferred) = env::var(ENV_EUV_ANDROID_NDK_VERSION) {
        let trimmed: &str = preferred.trim();
        if !trimmed.is_empty() {
            let preferred_dir: PathBuf = sdk_root.join(ANDROID_NDK_DIR).join(trimmed);
            if preferred_dir.is_dir() {
                return Ok(preferred_dir);
            }
        }
    }
    let ndk_parent: PathBuf = sdk_root.join(ANDROID_NDK_DIR);
    let mut versions: Vec<(Vec<u64>, String, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(&ndk_parent) {
        for entry_res in entries {
            let Ok(entry) = entry_res else {
                continue;
            };
            let entry_path: PathBuf = entry.path();
            if !entry_path.is_dir() {
                continue;
            }
            let Some(name_str) = entry_path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            versions.push((
                parse_version_sort_key(name_str),
                name_str.to_string(),
                entry_path,
            ));
        }
    }
    versions.sort_by(
        |left: &(Vec<u64>, String, PathBuf), right: &(Vec<u64>, String, PathBuf)| {
            left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1))
        },
    );
    if let Some((_, _, latest_dir)) = versions.pop() {
        return Ok(latest_dir);
    }
    Err(Error::new(
        ErrorKind::NotFound,
        format!(
            "Android NDK not found under {} (set ANDROID_NDK_HOME)",
            ndk_parent.display()
        ),
    ))
}

/// Resolves the target Android AVD name from config, environment variables, or target kind defaults.
///
/// # Arguments
///
/// - `&AndroidBuildConfig` - Android build configuration.
///
/// # Returns
///
/// - `String` - Resolved AVD name.
fn resolve_android_avd_name(config: &AndroidBuildConfig) -> String {
    if let Some(custom) = config.try_get_avd_name() {
        return custom.clone();
    }
    let env_key: &str = if config.get_target_kind().is_wearos() {
        ENV_ANDROID_WEAR_AVD_NAME
    } else {
        ENV_ANDROID_AVD_NAME
    };
    if let Ok(val) = env::var(env_key) {
        let trimmed: &str = val.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    config.get_target_kind().default_avd_name().to_string()
}

/// Resolves the current user home directory across Unix (`HOME`) and Windows (`USERPROFILE`).
///
/// # Returns
///
/// - `Option<PathBuf>` - User home directory path when set.
pub(crate) fn resolve_user_home_dir() -> Option<PathBuf> {
    for env_key in [MOBILE_ENV_HOME, MOBILE_ENV_USERPROFILE] {
        if let Ok(raw_val) = env::var(env_key) {
            let trimmed: &str = raw_val.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        }
    }
    None
}

/// Resolves a path to an absolute canonical path where possible.
///
/// # Arguments
///
/// - `&Path` - Input relative or absolute path.
///
/// # Returns
///
/// - `PathBuf` - Absolute path suitable for generated host `Cargo.toml` dependencies.
pub(crate) fn resolve_absolute_path(path: &Path) -> PathBuf {
    if let Ok(canonical) = fs::canonicalize(path) {
        return canonical;
    }
    if path.is_absolute() {
        return path.to_path_buf();
    }
    env::current_dir()
        .map(|cwd: PathBuf| cwd.join(path))
        .unwrap_or_else(|_err: Error| path.to_path_buf())
}

/// Formats a filesystem path as a TOML string literal with forward slashes for cross-OS portability.
///
/// # Arguments
///
/// - `&Path` - Path to encode inside a double-quoted TOML string.
///
/// # Returns
///
/// - `String` - Escaped path string.
pub(crate) fn escape_toml_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('"', "\\\"")
}

/// Executes an external command and returns a detailed error containing stderr/stdout on failure.
///
/// # Arguments
///
/// - `&Path` - Executable program name or absolute path.
/// - `&[&OsStr]` - Command-line arguments.
/// - `Option<&Path>` - Optional working directory.
/// - `&[(&str, &OsStr)]` - Additional environment variable pairs.
///
/// # Returns
///
/// - `io::Result<Output>` - Captured command output on zero exit status.
pub(crate) fn run_checked_command(
    program: &Path,
    args: &[&OsStr],
    cwd: Option<&Path>,
    envs: &[(&str, &OsStr)],
) -> io::Result<Output> {
    let mut cmd: Command = Command::new(program);
    let _: &mut Command = cmd.args(args);
    if let Some(dir) = cwd {
        let _: &mut Command = cmd.current_dir(dir);
    }
    for (env_key, env_val) in envs.iter().copied() {
        let _: &mut Command = cmd.env(env_key, env_val);
    }
    let output: Output = cmd.output().map_err(|err: Error| {
        Error::new(
            err.kind(),
            format!("failed to execute {}: {err}", program.display()),
        )
    })?;
    if !output.status.success() {
        let stderr_text: Cow<'_, str> = String::from_utf8_lossy(&output.stderr);
        let stdout_text: Cow<'_, str> = String::from_utf8_lossy(&output.stdout);
        return Err(Error::other(format!(
            "command {} failed (status={}): {}{}",
            program.display(),
            output.status,
            stderr_text.trim(),
            if stderr_text.trim().is_empty() {
                stdout_text.trim()
            } else {
                ""
            }
        )));
    }
    Ok(output)
}

/// Requires an executable to exist in `dir`, returning a `NotFound` error otherwise.
///
/// # Arguments
///
/// - `&Path` - Directory expected to contain the tool.
/// - `&str` - Executable stem name.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Existing executable path.
fn require_host_executable(dir: &Path, tool_name: &str) -> io::Result<PathBuf> {
    find_executable_in_dir(dir, tool_name).ok_or_else(|| {
        Error::new(
            ErrorKind::NotFound,
            format!(
                "required Android tool '{tool_name}' not found in {}",
                dir.display()
            ),
        )
    })
}

/// Strips Windows `.exe`/`.cmd`/`.bat` suffixes from a filename for matching.
///
/// # Arguments
///
/// - `&str` - Filename string.
///
/// # Returns
///
/// - `&str` - Filename without Windows executable suffix.
fn strip_windows_script_ext(file_name: &str) -> &str {
    for suffix in [MOBILE_WIN_EXE_EXT, MOBILE_WIN_CMD_EXT, MOBILE_WIN_BAT_EXT] {
        if let Some(prefix) = file_name.strip_suffix(suffix) {
            return prefix;
        }
    }
    file_name
}

/// Parses dot-delimited numeric segments of a version label for natural version sorting.
///
/// # Arguments
///
/// - `&str` - Version label such as `"27.2.12479018"` or `"35"`.
///
/// # Returns
///
/// - `Vec<u64>` - Parsed numeric segments.
fn parse_version_sort_key(raw: &str) -> Vec<u64> {
    raw.split('.')
        .map(|part: &str| {
            let digits: String = part
                .chars()
                .take_while(|ch: &char| ch.is_ascii_digit())
                .collect();
            digits.parse::<u64>().unwrap_or(0)
        })
        .collect()
}

/// Recursively collects regular files matching `extension` under `root_dir`.
///
/// # Arguments
///
/// - `&Path` - Root directory to traverse.
/// - `&str` - Expected file extension without leading dot.
/// - `&mut Vec<PathBuf>` - Destination list of discovered file paths.
///
/// # Returns
///
/// - `io::Result<()>` - Directory traversal outcome.
fn collect_files_with_extension(
    root_dir: &Path,
    extension: &str,
    out: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry_res in fs::read_dir(root_dir)? {
        let entry: DirEntry = entry_res?;
        let entry_path: PathBuf = entry.path();
        if entry_path.is_dir() {
            collect_files_with_extension(&entry_path, extension, out)?;
        } else if entry_path.extension().and_then(OsStr::to_str) == Some(extension) {
            out.push(entry_path);
        }
    }
    Ok(())
}

/// Removes a regular file if it currently exists on disk.
///
/// # Arguments
///
/// - `&Path` - File path to remove when present.
///
/// # Returns
///
/// - `io::Result<()>` - Removal outcome.
pub(crate) fn remove_file_if_exists(path: &Path) -> io::Result<()> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}
