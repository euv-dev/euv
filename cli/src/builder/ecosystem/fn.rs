use super::*;

/// Parses a HarmonyOS device form factor label or alias into a `HarmonyDeviceKind`.
///
/// # Arguments
///
/// - `&str` - Raw device form factor string (`phone`, `tablet`, `2in1`, `pc`, `universal`, `foldable`, `wearable`, `tv`, `car`).
///
/// # Returns
///
/// - `io::Result<HarmonyDeviceKind>` - Parsed form factor or `InvalidInput` error.
pub(crate) fn parse_harmony_device_kind(raw: &str) -> io::Result<HarmonyDeviceKind> {
    let lower: String = raw.trim().to_ascii_lowercase();
    if lower == HARMONY_DEVICE_PHONE {
        return Ok(HarmonyDeviceKind::Phone);
    }
    if lower == HARMONY_DEVICE_TABLET {
        return Ok(HarmonyDeviceKind::Tablet);
    }
    if lower == HARMONY_DEVICE_2IN1
        || lower == "pc"
        || lower == ALIAS_HARMONY_PC
        || lower == ALIAS_DESKTOP
    {
        return Ok(HarmonyDeviceKind::Pc2In1);
    }
    if lower == HARMONY_DEVICE_UNIVERSAL {
        return Ok(HarmonyDeviceKind::Universal);
    }
    if lower == HARMONY_DEVICE_FOLDABLE {
        return Ok(HarmonyDeviceKind::Foldable);
    }
    if lower == HARMONY_DEVICE_WEARABLE || lower == ALIAS_WATCH {
        return Ok(HarmonyDeviceKind::Wearable);
    }
    if lower == HARMONY_DEVICE_TV || lower == ALIAS_VISION {
        return Ok(HarmonyDeviceKind::Tv);
    }
    if lower == HARMONY_DEVICE_CAR || lower == ALIAS_AUTOMOTIVE {
        return Ok(HarmonyDeviceKind::Car);
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!("unsupported HarmonyOS device type '{raw}'"),
    ))
}

/// Parses a MiniApp vendor selector (or `"all"`) into a list of `MiniAppVendor` values.
///
/// # Arguments
///
/// - `&str` - Raw vendor name or alias (`wechat`, `wx`, `alipay`, `my`, `harmony-atomic`, `all`, etc.).
///
/// # Returns
///
/// - `io::Result<Vec<MiniAppVendor>>` - Resolved vendor list or `InvalidInput` error.
pub(crate) fn parse_miniapp_vendors(raw: &str) -> io::Result<Vec<MiniAppVendor>> {
    let lower: String = raw.trim().to_ascii_lowercase();
    if lower == LABEL_ALL {
        return Ok(ALL_MINIAPP_VENDORS.to_vec());
    }
    if lower == VENDOR_WECHAT || lower == "wx" {
        return Ok(vec![MiniAppVendor::Wechat]);
    }
    if lower == VENDOR_ALIPAY || lower == "my" {
        return Ok(vec![MiniAppVendor::Alipay]);
    }
    if lower == VENDOR_DOUYIN || lower == "tt" || lower == ALIAS_BYTEDANCE {
        return Ok(vec![MiniAppVendor::Douyin]);
    }
    if lower == VENDOR_BAIDU || lower == NS_SWAN {
        return Ok(vec![MiniAppVendor::Baidu]);
    }
    if lower == VENDOR_QQ {
        return Ok(vec![MiniAppVendor::Qq]);
    }
    if lower == VENDOR_KUAISHOU || lower == "ks" {
        return Ok(vec![MiniAppVendor::Kuaishou]);
    }
    if lower == VENDOR_JD || lower == ALIAS_JINGDONG {
        return Ok(vec![MiniAppVendor::Jd]);
    }
    if lower == VENDOR_XHS || lower == ALIAS_XIAOHONGSHU || lower == "red" {
        return Ok(vec![MiniAppVendor::Xhs]);
    }
    if lower == VENDOR_DINGTALK || lower == "dd" {
        return Ok(vec![MiniAppVendor::Dingtalk]);
    }
    if lower == VENDOR_FEISHU || lower == ALIAS_LARK {
        return Ok(vec![MiniAppVendor::Feishu]);
    }
    if lower == VENDOR_TAOBAO || lower == "tb" {
        return Ok(vec![MiniAppVendor::Taobao]);
    }
    if lower == VENDOR_MEITUAN || lower == "mt" {
        return Ok(vec![MiniAppVendor::Meituan]);
    }
    if lower == VENDOR_HARMONY_ATOMIC || lower == ALIAS_ATOMIC {
        return Ok(vec![MiniAppVendor::HarmonyAtomic]);
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!("unsupported MiniApp vendor '{raw}'"),
    ))
}

/// Parses a QuickApp vendor selector (`all`, `quickapp`, `alliance`, `huawei`) into `QuickAppVendor` entries.
///
/// # Arguments
///
/// - `&str` - Raw QuickApp vendor label or OEM alias.
///
/// # Returns
///
/// - `io::Result<Vec<QuickAppVendor>>` - Resolved QuickApp vendor list.
pub(crate) fn parse_quickapp_vendors(raw: &str) -> io::Result<Vec<QuickAppVendor>> {
    let lower: String = raw.trim().to_ascii_lowercase();
    if lower == LABEL_ALL || lower == ALIAS_QUICKAPP {
        return Ok(ALL_QUICKAPP_VENDORS.to_vec());
    }
    if lower == VENDOR_ALLIANCE
        || lower == ALIAS_QUICKAPP_ALLIANCE
        || lower == ALIAS_XIAOMI
        || lower == ALIAS_OPPO
        || lower == ALIAS_VIVO
        || lower == ALIAS_HONOR
    {
        return Ok(vec![QuickAppVendor::Alliance]);
    }
    if lower == VENDOR_HUAWEI || lower == ALIAS_QUICKAPP_HUAWEI {
        return Ok(vec![QuickAppVendor::Huawei]);
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!("unsupported QuickApp vendor '{raw}'"),
    ))
}

/// Parses a wearable vendor selector (or `"all"`) into a list of `WearableVendor` values.
///
/// # Arguments
///
/// - `&str` - Raw wearable vendor label or ecosystem alias.
///
/// # Returns
///
/// - `io::Result<Vec<WearableVendor>>` - Resolved wearable vendor list.
pub(crate) fn parse_wearable_vendors(raw: &str) -> io::Result<Vec<WearableVendor>> {
    let lower: String = raw.trim().to_ascii_lowercase();
    if lower == LABEL_ALL
        || lower == HARMONY_DEVICE_WEARABLE
        || lower == ALIAS_GENERIC
        || lower == ALIAS_GENERIC_WEARABLE
    {
        return Ok(ALL_WEARABLE_VENDORS.to_vec());
    }
    if lower == VENDOR_WEAROS
        || lower == ALIAS_SAMSUNG_WATCH
        || lower == ALIAS_GALAXY_WATCH
        || lower == ALIAS_PIXEL_WATCH
    {
        return Ok(vec![WearableVendor::WearOs]);
    }
    if lower == VENDOR_WATCHOS || lower == ALIAS_APPLE_WATCH {
        return Ok(vec![WearableVendor::WatchOs]);
    }
    if lower == VENDOR_HARMONY_WATCH
        || lower == ALIAS_HARMONY_WEARABLE
        || lower == ALIAS_HUAWEI_WATCH
    {
        return Ok(vec![WearableVendor::HarmonyWatch]);
    }
    if lower == VENDOR_VELA || lower == WEARABLE_ID_HYPEROS_VELA || lower == ALIAS_MI_WATCH {
        return Ok(vec![WearableVendor::Vela]);
    }
    if lower == VENDOR_VIVO_WATCH
        || lower == ALIAS_VIVO
        || lower == ALIAS_BLUEOS
        || lower == ALIAS_BLUEOS_WATCH
        || lower == ALIAS_VIVO_BLUEOS
    {
        return Ok(vec![WearableVendor::VivoWatch]);
    }
    if lower == VENDOR_OPPO_WATCH || lower == ALIAS_OPPO || lower == ALIAS_COLOROS_WATCH {
        return Ok(vec![WearableVendor::OppoWatch]);
    }
    if lower == VENDOR_GARMIN {
        return Ok(vec![WearableVendor::Garmin]);
    }
    if lower == VENDOR_ZEPPOS || lower == ALIAS_AMAZFIT {
        return Ok(vec![WearableVendor::ZeppOs]);
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!("unsupported Wearable vendor '{raw}'"),
    ))
}

/// Patches `wasm-bindgen --target no-modules` JS glue with TextDecoder/TextEncoder and vendor WASM polyfills.
///
/// # Arguments
///
/// - `&str` - Raw `euv_showcase.js` text emitted by `wasm-bindgen --target no-modules`.
///
/// # Returns
///
/// - `(String, String)` - Pair of `(cjs_glue, esm_glue)` strings ready for MiniApp, QuickApp, and Wearable hosts.
#[must_use]
pub(crate) fn patch_wasm_host_glue(raw_no_modules_js: &str) -> (String, String) {
    let mut patched: String = if raw_no_modules_js.contains(WASM_OLD_INIT_FETCH) {
        raw_no_modules_js.replacen(WASM_OLD_INIT_FETCH, WASM_VENDOR_INIT_GUARD, 1)
    } else {
        raw_no_modules_js.to_string()
    };
    if let Some(header_idx) = patched.find(WASM_WBG_LOAD_HEADER) {
        let insert_pos: usize = header_idx + WASM_WBG_LOAD_HEADER.len();
        patched.insert_str(insert_pos, WASM_WBG_LOAD_VENDOR_BRANCH);
    }
    let mut cjs_out: String = String::with_capacity(
        WASM_HOST_PRELUDE_JS.len()
            + patched.len()
            + WASM_HOST_HELPER_TAIL.len()
            + WASM_HOST_CJS_FOOTER.len(),
    );
    cjs_out.push_str(WASM_HOST_PRELUDE_JS);
    cjs_out.push_str(&patched);
    cjs_out.push_str(WASM_HOST_HELPER_TAIL);
    cjs_out.push_str(WASM_HOST_CJS_FOOTER);
    let mut esm_out: String = String::with_capacity(
        WASM_HOST_PRELUDE_JS.len()
            + patched.len()
            + WASM_HOST_HELPER_TAIL.len()
            + WASM_HOST_ESM_FOOTER.len(),
    );
    esm_out.push_str(WASM_HOST_PRELUDE_JS);
    esm_out.push_str(&patched);
    esm_out.push_str(WASM_HOST_HELPER_TAIL);
    esm_out.push_str(WASM_HOST_ESM_FOOTER);
    (cjs_out, esm_out)
}

/// Resolves the showcase source directory, compiled WASM input, `wasm-bindgen` output paths, and CLI argument list for the shared WASM host core.
///
/// # Arguments
///
/// - `&Path` - Absolute workspace root path.
/// - `&Path` - Staging output directory for `wasm-bindgen` artifacts.
/// - `Option<&str>` - Optional explicit `CARGO_TARGET_DIR` override string.
/// - `bool` - Whether the release Cargo profile is selected.
///
/// # Returns
///
/// - `(PathBuf, PathBuf, PathBuf, Vec<OsString>)` - Tuple of `(showcase_dir, raw_wasm, raw_js, bindgen_args)`.
#[must_use]
pub(crate) fn resolve_shared_wasm_host_plan(
    workspace_root: &Path,
    stage_dir: &Path,
    target_dir_override: Option<&str>,
    release: bool,
) -> (PathBuf, PathBuf, PathBuf, Vec<OsString>) {
    let showcase_dir: PathBuf = workspace_root.join(MOBILE_DIR_SHOWCASE);
    let target_dir: PathBuf = match target_dir_override {
        Some(raw) if !raw.trim().is_empty() => PathBuf::from(raw),
        _ => workspace_root.join(MOBILE_DIR_TARGET),
    };
    let profile_dir: &str = if release {
        MOBILE_DIR_RELEASE
    } else {
        MOBILE_DIR_DEBUG
    };
    let wasm_input: PathBuf = target_dir
        .join(ECO_WASM32_TRIPLE)
        .join(profile_dir)
        .join(SHOWCASE_WASM_FILE);
    let raw_wasm: PathBuf = stage_dir.join(SHOWCASE_BG_WASM_FILE);
    let raw_js: PathBuf = stage_dir.join(SHOWCASE_JS_FILE);
    let bindgen_args: Vec<OsString> = vec![
        OsString::from(MOBILE_ARG_TARGET),
        OsString::from(ARG_NO_MODULES),
        OsString::from(ECO_ARG_NO_TYPESCRIPT),
        OsString::from(ECO_ARG_OUT_DIR),
        stage_dir.as_os_str().to_os_string(),
        OsString::from(ECO_ARG_OUT_NAME),
        OsString::from(ARG_OUT_NAME_SHOWCASE),
        wasm_input.into_os_string(),
    ];
    (showcase_dir, raw_wasm, raw_js, bindgen_args)
}

/// Compiles the shared zero-SIMD WebAssembly host core (`euv_app.wasm` + CJS/ESM glue) in pure Rust.
///
/// # Arguments
///
/// - `&SharedWasmHostConfig` - Workspace root, staging directory, release flag, and optimization options.
///
/// # Returns
///
/// - `io::Result<SharedWasmHostArtifacts>` - Paths and byte size of the built host WASM core.
pub(crate) fn build_shared_wasm_host(
    config: &SharedWasmHostConfig,
) -> io::Result<SharedWasmHostArtifacts> {
    build_shared_wasm_host_with_runner(config, run_checked_command)
}

/// Compiles the shared zero-SIMD WebAssembly host core using an injected command runner.
///
/// # Arguments
///
/// - `&SharedWasmHostConfig` - Workspace root, staging directory, release flag, and optimization options.
/// - `F` - Command execution callback invoked for `cargo`, `wasm-bindgen`, and optional `wasm-opt`.
///
/// # Returns
///
/// - `io::Result<SharedWasmHostArtifacts>` - Paths and byte size of the built host WASM core.
pub(crate) fn build_shared_wasm_host_with_runner<T, F>(
    config: &SharedWasmHostConfig,
    mut runner: F,
) -> io::Result<SharedWasmHostArtifacts>
where
    F: FnMut(&Path, &[&OsStr], Option<&Path>, &[(&str, &OsStr)]) -> io::Result<T>,
{
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let stage_dir: PathBuf = config
        .try_get_stage_dir()
        .clone()
        .unwrap_or_else(|| workspace_root.join(WASM_HOST_STAGE_REL));
    let wasm_out: PathBuf = stage_dir.join(WASM_HOST_BIN_FILE);
    let glue_cjs: PathBuf = stage_dir.join(WASM_HOST_GLUE_CJS_FILE);
    let glue_esm: PathBuf = stage_dir.join(WASM_HOST_GLUE_ESM_FILE);
    let reuse_env: bool = env::var(ENV_EUV_REUSE_WASM)
        .map(|val: String| val.trim() == "1")
        .unwrap_or(false);
    if (config.get_reuse_existing() || reuse_env)
        && wasm_out.is_file()
        && glue_cjs.is_file()
        && glue_esm.is_file()
    {
        let wasm_bytes: u64 = fs::metadata(&wasm_out)?.len();
        return Ok(SharedWasmHostArtifacts::new(
            wasm_out, glue_cjs, glue_esm, wasm_bytes,
        ));
    }
    fs::create_dir_all(&stage_dir)?;
    let target_override: Option<String> = env::var(ECO_ENV_CARGO_TARGET_DIR).ok();
    let (showcase_dir, raw_wasm, raw_js, bindgen_owned): (
        PathBuf,
        PathBuf,
        PathBuf,
        Vec<OsString>,
    ) = resolve_shared_wasm_host_plan(
        &workspace_root,
        &stage_dir,
        target_override.as_deref(),
        config.get_release(),
    );
    let mut cargo_args: Vec<&OsStr> = vec![OsStr::new(MOBILE_ARG_BUILD)];
    if config.get_release() {
        cargo_args.push(OsStr::new(MOBILE_ARG_RELEASE));
    }
    cargo_args.push(OsStr::new(MOBILE_ARG_TARGET));
    cargo_args.push(OsStr::new(ECO_WASM32_TRIPLE));
    cargo_args.push(OsStr::new(MOBILE_ARG_LIB));
    let release_envs: [(&str, &OsStr); 1] = [(
        ECO_ENV_CARGO_PROFILE_RELEASE_PANIC,
        OsStr::new(ECO_PANIC_ABORT),
    )];
    let cargo_envs: &[(&str, &OsStr)] = if config.get_release() {
        &release_envs
    } else {
        &[]
    };
    let _: T = runner(
        Path::new(MOBILE_CMD_CARGO),
        &cargo_args,
        Some(&showcase_dir),
        cargo_envs,
    )?;
    let bindgen_refs: Vec<&OsStr> = bindgen_owned.iter().map(OsString::as_os_str).collect();
    let _: T = runner(Path::new(ECO_CMD_WASM_BINDGEN), &bindgen_refs, None, &[])?;
    if !raw_wasm.is_file() || !raw_js.is_file() {
        return Err(Error::new(
            ErrorKind::NotFound,
            ERR_WASM_BINDGEN_OUTPUTS_MISSING,
        ));
    }
    let skip_opt_env: bool = env::var(ECO_ENV_EUV_SKIP_WASM_OPT)
        .map(|val: String| val.trim() == "1")
        .unwrap_or(false);
    let mut optimized: bool = false;
    if config.get_release() && !config.get_skip_wasm_opt() && !skip_opt_env {
        let tmp_opt: PathBuf = stage_dir.join(format!("{WASM_HOST_BIN_FILE}.tmp"));
        let mut opt_args: Vec<&OsStr> = WASM_HOST_OPT_FLAGS
            .iter()
            .map(|flag: &&str| OsStr::new(*flag))
            .collect();
        opt_args.push(raw_wasm.as_os_str());
        opt_args.push(OsStr::new("-o"));
        opt_args.push(tmp_opt.as_os_str());
        if runner(Path::new(ECO_CMD_WASM_OPT), &opt_args, None, &[]).is_ok() {
            fs::rename(&tmp_opt, &wasm_out)?;
            optimized = true;
        } else {
            remove_file_if_exists(&tmp_opt)?;
        }
    }
    if !optimized {
        let _: u64 = fs::copy(&raw_wasm, &wasm_out)?;
    }
    if config.get_release() {
        assert_release_binary_ai_schema_clean(&wasm_out)?;
    }
    let raw_js_src: String = fs::read_to_string(&raw_js)?;
    let (cjs_src, esm_src): (String, String) = patch_wasm_host_glue(&raw_js_src);
    fs::write(&glue_cjs, cjs_src)?;
    fs::write(&glue_esm, esm_src)?;
    let wasm_bytes: u64 = fs::metadata(&wasm_out)?.len();
    Ok(SharedWasmHostArtifacts::new(
        wasm_out, glue_cjs, glue_esm, wasm_bytes,
    ))
}

/// Generates a complete HarmonyOS / OpenHarmony Stage-Model + N-API + XComponent + EGL project tree.
///
/// # Arguments
///
/// - `&HarmonyBuildConfig` - HarmonyOS form factor, version, and output path configuration.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing the 192px `app_icon.png`.
///
/// # Returns
///
/// - `io::Result<HarmonyBuildReport>` - Summary of generated HarmonyOS directories and metadata.
pub(crate) fn generate_harmony_project(
    config: &HarmonyBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<HarmonyBuildReport> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let device_kind: HarmonyDeviceKind = config.get_device_kind();
    let device_label: &str = device_kind.as_label();
    let version: String = config
        .try_get_app_version()
        .clone()
        .unwrap_or_else(|| resolve_workspace_semver(&workspace_root));
    let version_code: u32 = compute_semver_version_code(&version).saturating_mul(10);
    let out_dir: PathBuf = config
        .try_get_out_dir()
        .clone()
        .unwrap_or_else(|| workspace_root.join(DIST_HARMONY_SUBDIR).join(device_label));
    let build_dir: PathBuf = config.try_get_build_dir().clone().unwrap_or_else(|| {
        workspace_root
            .join(MOBILE_HOSTS_SUBDIR)
            .join(format!("harmony-{device_label}"))
    });
    for rel_dir in [
        REL_HVIGOR,
        REL_APPSCOPE_ELEMENT,
        REL_APPSCOPE_MEDIA,
        REL_HARMONY_ENTRYABILITY,
        REL_HARMONY_PAGES,
        REL_HARMONY_PROFILE,
        REL_HARMONY_CPP_TYPES,
    ] {
        fs::create_dir_all(out_dir.join(rel_dir))?;
    }
    fs::create_dir_all(out_dir.join(REL_HARMONY_LIBS).join(HARMONY_ABI_ARM64))?;
    fs::create_dir_all(build_dir.join(MOBILE_DIR_RUST).join(MOBILE_DIR_SRC))?;
    write_harmony_stage_model_files(
        &workspace_root,
        &out_dir,
        &build_dir,
        config,
        &version,
        version_code,
        icon_writer,
    )?;
    Ok(HarmonyBuildReport {
        device_kind: device_label.to_string(),
        version,
        version_code,
        out_dir,
        build_dir,
        compiled_so_paths: Vec::new(),
        hap_path: None,
        installed: false,
    })
}

/// Generates and optionally compiles/packages/installs a HarmonyOS / OpenHarmony Stage-Model app.
///
/// # Arguments
///
/// - `&HarmonyBuildConfig` - HarmonyOS build configuration.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing `app_icon.png`.
///
/// # Returns
///
/// - `io::Result<HarmonyBuildReport>` - Build report with compiled `.so` paths and optional `.hap`.
pub(crate) fn build_harmony_app(
    config: &HarmonyBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<HarmonyBuildReport> {
    let generated: HarmonyBuildReport = generate_harmony_project(config, icon_writer)?;
    if config.get_shell_only() {
        return Ok(generated);
    }
    let abis: Vec<HarmonyAbi> = if config.get_abis().is_empty() {
        config.get_device_kind().default_abis()
    } else {
        config.get_abis().clone()
    };
    let mut compiled_so: Vec<PathBuf> = Vec::new();
    if let Some((clang_bin, clangxx_bin, sysroot_dir)) =
        detect_ohos_ndk_tools(config.try_get_ohos_sdk_root().as_deref())
    {
        for abi_item in abis.iter().copied() {
            if !is_rustup_target_installed(abi_item.rust_triple()) {
                continue;
            }
            let so_path: PathBuf = compile_harmony_abi_so(
                generated.get_build_dir(),
                generated.get_out_dir(),
                abi_item,
                &clang_bin,
                &clangxx_bin,
                &sysroot_dir,
            )?;
            compiled_so.push(so_path);
        }
    }
    let mut hap_path: Option<PathBuf> = None;
    let mut installed: bool = false;
    if command_is_available(CMD_HVIGORW) {
        let _: Output = run_checked_command(
            Path::new(CMD_HVIGORW),
            &[
                OsStr::new(ARG_ASSEMBLE_HAP),
                OsStr::new(ARG_MODE),
                OsStr::new(ARG_MODULE),
                OsStr::new("-p"),
                OsStr::new(ARG_BUILD_MODE_RELEASE),
            ],
            Some(generated.get_out_dir()),
            &[],
        )?;
        let build_out: PathBuf = generated.get_out_dir().join(REL_HARMONY_ENTRY_BUILD);
        if build_out.is_dir() {
            hap_path = find_first_file_with_ext(&build_out, EXT_HAP);
        }
        if config.get_install_hap()
            && command_is_available(CMD_HDC)
            && let Some(hap_file) = hap_path.as_deref()
        {
            let _: Output = run_checked_command(
                Path::new(CMD_HDC),
                &[
                    OsStr::new(ARG_INSTALL_SUBCMD),
                    OsStr::new("-r"),
                    hap_file.as_os_str(),
                ],
                None,
                &[],
            )?;
            installed = true;
        }
    }
    Ok(HarmonyBuildReport {
        device_kind: generated.get_device_kind().clone(),
        version: generated.get_version().clone(),
        version_code: generated.get_version_code(),
        out_dir: generated.get_out_dir().clone(),
        build_dir: generated.get_build_dir().clone(),
        compiled_so_paths: compiled_so,
        hap_path,
        installed,
    })
}

/// Generates a HarmonyOS Atomic Service (`bundleType=atomicService`, `installationFree=true`, `AtomicAbility`).
///
/// # Arguments
///
/// - `&HarmonyBuildConfig` - HarmonyOS configuration used for the underlying phone Stage-Model project.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing `app_icon.png`.
///
/// # Returns
///
/// - `io::Result<HarmonyBuildReport>` - Build report for the patched Atomic Service project.
pub(crate) fn generate_harmony_atomic_project(
    config: &HarmonyBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<HarmonyBuildReport> {
    let mut base_cfg: HarmonyBuildConfig = config.clone();
    let _: &mut HarmonyBuildConfig = base_cfg.set_device_kind(HarmonyDeviceKind::Phone);
    let report: HarmonyBuildReport = build_harmony_app(&base_cfg, icon_writer)?;
    let out_dir: &Path = report.get_out_dir();
    let version: &str = report.get_version();
    let atomic_code: u32 = compute_semver_version_code(version);
    let app_json5: String = format!(
        "{{\n\
  \"app\": {{\n\
    \"bundleName\": \"{HARMONY_ATOMIC_BUNDLE_NAME}\",\n\
    \"bundleType\": \"{HARMONY_ATOMIC_BUNDLE_TYPE}\",\n\
    \"vendor\": \"euv.dev\",\n\
    \"versionCode\": {atomic_code},\n\
    \"versionName\": \"{version}\",\n\
    \"icon\": \"$media:app_icon\",\n\
    \"label\": \"$string:app_name\"\n\
  }}\n\
}}\n"
    );
    fs::write(out_dir.join(REL_APPSCOPE_APP_JSON5), app_json5)?;
    let entry_ability_path: PathBuf = out_dir
        .join(REL_HARMONY_ENTRYABILITY)
        .join(FILE_ENTRY_ABILITY_ETS);
    let atomic_ability_path: PathBuf = out_dir
        .join(REL_HARMONY_ENTRYABILITY)
        .join(FILE_ATOMIC_ABILITY_ETS);
    let entry_src: String = fs::read_to_string(&entry_ability_path)?;
    let atomic_src: String = entry_src.replace(HARMONY_ENTRY_CLASS_DECL, HARMONY_ATOMIC_CLASS_DECL);
    fs::write(&atomic_ability_path, atomic_src)?;
    let module_json_path: PathBuf = out_dir.join(REL_HARMONY_MODULE_JSON5);
    let module_raw: String = fs::read_to_string(&module_json_path)?;
    let mut module_val: Value = from_str(&module_raw)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    patch_harmony_atomic_module_json(&mut module_val)?;
    let formatted_module: String = to_string_pretty(&module_val)
        .map_err(|err: serde_json::Error| Error::other(err.to_string()))?;
    fs::write(&module_json_path, format!("{formatted_module}\n"))?;
    Ok(HarmonyBuildReport {
        device_kind: VENDOR_HARMONY_ATOMIC.to_string(),
        version: report.get_version().clone(),
        version_code: atomic_code,
        out_dir: out_dir.to_path_buf(),
        build_dir: report.get_build_dir().clone(),
        compiled_so_paths: report.get_compiled_so_paths().clone(),
        hap_path: report.try_get_hap_path().clone(),
        installed: report.get_installed(),
    })
}

/// Generates a single MiniApp vendor host project (`wechat`, `alipay`, ..., or `harmony-atomic`).
///
/// # Arguments
///
/// - `&MiniAppBuildConfig` - MiniApp workspace and output configuration.
/// - `MiniAppVendor` - Selected MiniApp vendor ecosystem.
/// - `Option<&SharedWasmHostArtifacts>` - Optional precompiled zero-DOM WASM core artifacts.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing 192px `logo.png`.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated vendor output directory path.
pub(crate) fn generate_miniapp_project(
    config: &MiniAppBuildConfig,
    vendor: MiniAppVendor,
    wasm_artifacts: Option<&SharedWasmHostArtifacts>,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let out_base: PathBuf = config
        .try_get_out_base()
        .clone()
        .unwrap_or_else(|| workspace_root.join(DIST_MINIAPP_SUBDIR));
    let out_dir: PathBuf = out_base.join(vendor.as_label());
    if vendor == MiniAppVendor::HarmonyAtomic {
        let mut harmony_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
        let _: &mut HarmonyBuildConfig = harmony_cfg
            .set_workspace_root(workspace_root)
            .set_device_kind(HarmonyDeviceKind::Phone)
            .set_app_version(config.try_get_app_version().clone())
            .set_out_dir(Some(out_dir.clone()))
            .set_shell_only(config.get_shell_only());
        let _: HarmonyBuildReport = generate_harmony_atomic_project(&harmony_cfg, icon_writer)?;
        return Ok(out_dir);
    }
    let page_dir: PathBuf = out_dir.join(REL_MINIAPP_PAGE_INDEX);
    let runtime_dir: PathBuf = out_dir.join(DIR_RUNTIME);
    let assets_dir: PathBuf = out_dir.join(DIR_ASSETS);
    fs::create_dir_all(&page_dir)?;
    fs::create_dir_all(&runtime_dir)?;
    fs::create_dir_all(&assets_dir)?;
    let alipay: bool = vendor.uses_alipay_syntax();
    let app_json: &str = if alipay {
        MINIAPP_ALIPAY_APP_JSON
    } else {
        MINIAPP_STANDARD_APP_JSON
    };
    let page_markup: &str = if alipay {
        MINIAPP_ALIPAY_PAGE_MARKUP
    } else {
        MINIAPP_STANDARD_PAGE_MARKUP
    };
    let page_json: &str = if alipay {
        MINIAPP_ALIPAY_PAGE_JSON
    } else {
        MINIAPP_STANDARD_PAGE_JSON
    };
    fs::write(out_dir.join(FILE_APP_JSON), app_json)?;
    fs::write(out_dir.join(FILE_APP_JS), MINIAPP_APP_JS)?;
    fs::write(
        out_dir.join(format!("app.{}", vendor.style_ext())),
        MINIAPP_APP_STYLE,
    )?;
    fs::write(
        page_dir.join(format!("index.{}", vendor.markup_ext())),
        page_markup,
    )?;
    fs::write(
        page_dir.join(format!("index.{}", vendor.style_ext())),
        MINIAPP_PAGE_STYLE,
    )?;
    fs::write(page_dir.join(FILE_INDEX_JSON), page_json)?;
    fs::write(page_dir.join(FILE_INDEX_JS), MINIAPP_PAGE_JS)?;
    let alipay_flag: &str = if alipay { "1" } else { "0" };
    let bridge_js: String = MINIAPP_BRIDGE_JS_TEMPLATE
        .replace(PLACEHOLDER_VENDOR, vendor.as_label())
        .replace(PLACEHOLDER_API_NS, vendor.api_namespace())
        .replace(PLACEHOLDER_ALIPAY_SYNTAX, alipay_flag)
        .replace(PLACEHOLDER_WASM_GLOBAL, vendor.wasm_global());
    fs::write(runtime_dir.join(FILE_EUV_BRIDGE_JS), bridge_js)?;
    let cfg_file: &str = vendor.config_file();
    if !cfg_file.is_empty() {
        let cfg_json: String = render_miniapp_project_config(vendor);
        fs::write(out_dir.join(cfg_file), cfg_json)?;
    }
    let miniapp_logo_path: PathBuf = assets_dir.join(FILE_LOGO_PNG);
    write_icon_or_fallback(icon_writer, &miniapp_logo_path, ECOSYSTEM_ICON_SIZE_256)?;
    convert_png_file_to_studio_card_icon(&miniapp_logo_path, ECOSYSTEM_ICON_SIZE_256)?;
    if let Some(artifacts) = wasm_artifacts {
        let _: u64 = fs::copy(
            artifacts.get_wasm_path(),
            runtime_dir.join(WASM_HOST_BIN_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_cjs_path(),
            runtime_dir.join(WASM_HOST_GLUE_JS_FILE),
        )?;
    }
    Ok(out_dir)
}

/// Builds one or all 13 MiniApp vendor targets, sharing a single zero-DOM WASM core build across JS ecosystems.
///
/// # Arguments
///
/// - `&MiniAppBuildConfig` - MiniApp build configuration.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing PNG icons.
///
/// # Returns
///
/// - `io::Result<MiniAppBuildReport>` - Summary of generated MiniApp vendor directories.
pub(crate) fn build_miniapp_targets(
    config: &MiniAppBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<MiniAppBuildReport> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let version: String = config
        .try_get_app_version()
        .clone()
        .unwrap_or_else(|| resolve_workspace_semver(&workspace_root));
    let vendors: Vec<MiniAppVendor> = if config.get_vendors().is_empty() {
        ALL_MINIAPP_VENDORS.to_vec()
    } else {
        config.get_vendors().clone()
    };
    let needs_wasm: bool = vendors
        .iter()
        .any(|vendor_item: &MiniAppVendor| *vendor_item != MiniAppVendor::HarmonyAtomic);
    let wasm_artifacts: Option<SharedWasmHostArtifacts> = if !config.get_shell_only() && needs_wasm
    {
        let mut wasm_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
        let _: &mut SharedWasmHostConfig = wasm_cfg
            .set_workspace_root(workspace_root)
            .set_release(config.get_release())
            .set_skip_wasm_opt(config.get_skip_wasm_opt());
        Some(build_shared_wasm_host(&wasm_cfg)?)
    } else {
        None
    };
    let mut generated_dirs: Vec<PathBuf> = Vec::with_capacity(vendors.len());
    for vendor_item in vendors.into_iter() {
        let dir_path: PathBuf =
            generate_miniapp_project(config, vendor_item, wasm_artifacts.as_ref(), icon_writer)?;
        generated_dirs.push(dir_path);
    }
    Ok(MiniAppBuildReport::new(
        version,
        generated_dirs,
        wasm_artifacts.is_some(),
    ))
}

/// Generates a single QuickApp vendor project (`alliance` or `huawei`) with dynamic version and bridge JS.
///
/// # Arguments
///
/// - `&QuickAppBuildConfig` - QuickApp build configuration.
/// - `QuickAppVendor` - QuickApp distribution target.
/// - `Option<&SharedWasmHostArtifacts>` - Optional precompiled zero-DOM WASM core artifacts.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing 192px `logo.png`.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated QuickApp project directory.
pub(crate) fn generate_quickapp_project(
    config: &QuickAppBuildConfig,
    vendor: QuickAppVendor,
    wasm_artifacts: Option<&SharedWasmHostArtifacts>,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let version: String = config
        .try_get_app_version()
        .clone()
        .unwrap_or_else(|| resolve_workspace_semver(&workspace_root));
    let version_code: u32 = compute_semver_version_code(&version);
    let out_base: PathBuf = config
        .try_get_out_base()
        .clone()
        .unwrap_or_else(|| workspace_root.join(DIST_QUICKAPP_SUBDIR));
    let out_dir: PathBuf = out_base.join(vendor.as_label());
    let index_dir: PathBuf = out_dir.join(REL_QUICKAPP_INDEX_DIR);
    let common_dir: PathBuf = out_dir.join(REL_QUICKAPP_COMMON_DIR);
    fs::create_dir_all(&index_dir)?;
    fs::create_dir_all(&common_dir)?;
    let vendor_label: &str = vendor.as_label();
    let package_json: String = format!(
        "{{\n\
  \"name\": \"euv-quickapp-{vendor_label}\",\n\
  \"version\": \"{version}\",\n\
  \"description\": \"Euv Native Rust UI QuickApp Host ({vendor_label})\",\n\
  \"scripts\": {{\n\
    \"build\": \"hap build\",\n\
    \"release\": \"hap release\"\n\
  }}\n\
}}\n"
    );
    let pkg_id: &str = vendor.package_id();
    let min_ver: u32 = vendor.min_platform_version();
    let manifest_json: String = format!(
        "{{\n\
  \"package\": \"{pkg_id}\",\n\
  \"name\": \"Euv Studio\",\n\
  \"versionName\": \"{version}\",\n\
  \"versionCode\": {version_code},\n\
  \"minPlatformVersion\": {min_ver},\n\
  \"icon\": \"/Common/logo.png\",\n\
  \"features\": [\n\
    {{ \"name\": \"system.router\" }},\n\
    {{ \"name\": \"system.storage\" }},\n\
    {{ \"name\": \"system.clipboard\" }},\n\
    {{ \"name\": \"system.device\" }},\n\
    {{ \"name\": \"system.network\" }},\n\
    {{ \"name\": \"system.vibrator\" }},\n\
    {{ \"name\": \"system.prompt\" }},\n\
    {{ \"name\": \"system.share\" }},\n\
    {{ \"name\": \"system.sensor\" }}\n\
  ],\n\
  \"config\": {{\n\
    \"logLevel\": \"off\",\n\
    \"designWidth\": 750\n\
  }},\n\
  \"router\": {{\n\
    \"entry\": \"Index\",\n\
    \"pages\": {{\n\
      \"Index\": {{\n\
        \"component\": \"index\"\n\
      }}\n\
    }}\n\
  }},\n\
  \"display\": {{\n\
    \"titleBar\": false,\n\
    \"fullScreen\": true,\n\
    \"statusBarImmersive\": true,\n\
    \"statusBarTextStyle\": \"light\",\n\
    \"backgroundColor\": \"#09090B\"\n\
  }}\n\
}}\n"
    );
    let bridge_js: String = QUICKAPP_BRIDGE_JS_TEMPLATE.replace(PLACEHOLDER_VENDOR, vendor_label);
    fs::write(out_dir.join(FILE_PACKAGE_JSON), package_json)?;
    fs::write(out_dir.join(REL_SRC_MANIFEST_JSON), manifest_json)?;
    fs::write(common_dir.join(FILE_EUV_BRIDGE_JS), bridge_js)?;
    fs::write(out_dir.join(REL_SRC_APP_UX), QUICKAPP_APP_UX_TEMPLATE)?;
    fs::write(index_dir.join(FILE_INDEX_UX), QUICKAPP_INDEX_UX_TEMPLATE)?;
    let quickapp_logo_path: PathBuf = common_dir.join(FILE_LOGO_PNG);
    write_icon_or_fallback(icon_writer, &quickapp_logo_path, ECOSYSTEM_ICON_SIZE_256)?;
    convert_png_file_to_studio_card_icon(&quickapp_logo_path, ECOSYSTEM_ICON_SIZE_256)?;
    if let Some(artifacts) = wasm_artifacts {
        let _: u64 = fs::copy(
            artifacts.get_wasm_path(),
            common_dir.join(WASM_HOST_BIN_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_esm_path(),
            common_dir.join(WASM_HOST_GLUE_JS_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_cjs_path(),
            common_dir.join(WASM_HOST_GLUE_CJS_FILE),
        )?;
    }
    if !config.get_shell_only() && command_is_available(CMD_HAP) {
        let _: io::Result<Output> = run_checked_command(
            Path::new(CMD_HAP),
            &[OsStr::new(ARG_HAP_RELEASE)],
            Some(&out_dir),
            &[],
        );
    }
    Ok(out_dir)
}

/// Builds one or both QuickApp vendor targets (`alliance`, `huawei`) in pure Rust.
///
/// # Arguments
///
/// - `&QuickAppBuildConfig` - QuickApp build configuration.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing PNG icons.
///
/// # Returns
///
/// - `io::Result<QuickAppBuildReport>` - Summary of generated QuickApp project directories.
pub(crate) fn build_quickapp_targets(
    config: &QuickAppBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<QuickAppBuildReport> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let version: String = config
        .try_get_app_version()
        .clone()
        .unwrap_or_else(|| resolve_workspace_semver(&workspace_root));
    let version_code: u32 = compute_semver_version_code(&version);
    let vendors: Vec<QuickAppVendor> = if config.get_vendors().is_empty() {
        ALL_QUICKAPP_VENDORS.to_vec()
    } else {
        config.get_vendors().clone()
    };
    let wasm_artifacts: Option<SharedWasmHostArtifacts> = if !config.get_shell_only() {
        let mut wasm_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
        let _: &mut SharedWasmHostConfig = wasm_cfg
            .set_workspace_root(workspace_root)
            .set_release(config.get_release())
            .set_skip_wasm_opt(config.get_skip_wasm_opt());
        Some(build_shared_wasm_host(&wasm_cfg)?)
    } else {
        None
    };
    let mut generated_dirs: Vec<PathBuf> = Vec::with_capacity(vendors.len());
    for vendor_item in vendors.into_iter() {
        let dir_path: PathBuf =
            generate_quickapp_project(config, vendor_item, wasm_artifacts.as_ref(), icon_writer)?;
        generated_dirs.push(dir_path);
    }
    Ok(QuickAppBuildReport::new(
        version,
        version_code,
        generated_dirs,
        wasm_artifacts.is_some(),
    ))
}

/// Builds one or all 8 smartwatch wearable ecosystems, routing native targets to Android/Apple/Harmony builders.
///
/// # Arguments
///
/// - `&WearableBuildConfig` - Wearable vendor selection, version, and output configuration.
/// - `Option<&MobileIconWriter<'_>>` - Optional callback writing PNG icons.
///
/// # Returns
///
/// - `io::Result<WearableBuildReport>` - Summary of generated wearable project directories and artifacts.
pub(crate) fn build_wearable_targets(
    config: &WearableBuildConfig,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<WearableBuildReport> {
    let workspace_root: PathBuf = resolve_absolute_path(config.get_workspace_root());
    let version: String = config
        .try_get_app_version()
        .clone()
        .unwrap_or_else(|| resolve_workspace_semver(&workspace_root));
    let version_code: u32 = compute_semver_version_code(&version);
    let out_base: PathBuf = config
        .try_get_out_base()
        .clone()
        .unwrap_or_else(|| workspace_root.join(DIST_WEARABLE_SUBDIR));
    let vendors: Vec<WearableVendor> = if config.get_vendors().is_empty() {
        ALL_WEARABLE_VENDORS.to_vec()
    } else {
        config.get_vendors().clone()
    };
    let needs_wasm: bool = vendors
        .iter()
        .any(|vendor_item: &WearableVendor| vendor_item.uses_shared_wasm_core());
    let wasm_artifacts: Option<SharedWasmHostArtifacts> = if !config.get_shell_only() && needs_wasm
    {
        let mut wasm_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
        let _: &mut SharedWasmHostConfig = wasm_cfg
            .set_workspace_root(workspace_root.clone())
            .set_release(config.get_release())
            .set_skip_wasm_opt(config.get_skip_wasm_opt());
        Some(build_shared_wasm_host(&wasm_cfg)?)
    } else {
        None
    };
    let mut generated_paths: Vec<PathBuf> = Vec::with_capacity(vendors.len());
    for vendor_item in vendors.into_iter() {
        let produced: PathBuf = match vendor_item {
            WearableVendor::WearOs => {
                build_wearos_wearable_target(config, &workspace_root, &out_base, icon_writer)?
            }
            WearableVendor::WatchOs => {
                build_watchos_wearable_target(config, &workspace_root, &out_base, icon_writer)?
            }
            WearableVendor::HarmonyWatch => {
                build_harmony_wearable_target(config, &workspace_root, &out_base, icon_writer)?
            }
            WearableVendor::Vela => generate_vela_watch_project(
                &out_base,
                &version,
                version_code,
                wasm_artifacts.as_ref(),
                icon_writer,
            )?,
            WearableVendor::VivoWatch => generate_vivo_blueos_project(
                &out_base,
                &version,
                version_code,
                wasm_artifacts.as_ref(),
                icon_writer,
            )?,
            WearableVendor::OppoWatch => {
                generate_oppo_watch_project(&out_base, &version, version_code, icon_writer)?
            }
            WearableVendor::Garmin => {
                generate_garmin_watch_project(&out_base, &version, icon_writer)?
            }
            WearableVendor::ZeppOs => generate_zeppos_watch_project(
                &out_base,
                &version,
                version_code,
                wasm_artifacts.as_ref(),
                icon_writer,
            )?,
        };
        generated_paths.push(produced);
    }
    Ok(WearableBuildReport::new(
        version,
        version_code,
        generated_paths,
        wasm_artifacts.is_some(),
    ))
}

/// Serde default returning `true` for `HarmonyBuildConfig::retain_data_on_uninstall`.
///
/// # Returns
///
/// - `bool` - Always `true` so HarmonyOS builds enable `allowBackup` metadata by default.
#[must_use]
pub(crate) fn harmony_default_retain_data() -> bool {
    true
}

/// Writes all HarmonyOS Stage-Model manifests, ArkTS sources, C++ N-API bridge, and Rust staticlib host files.
///
/// # Arguments
///
/// - `&Path` - Absolute workspace root path.
/// - `&Path` - Destination HarmonyOS project output directory.
/// - `&Path` - Rust host crate staging directory.
/// - `&HarmonyBuildConfig` - HarmonyOS build configuration supplying form factor and retention policy.
/// - `&str` - Resolved semantic version string.
/// - `u32` - Computed HarmonyOS numeric `versionCode`.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<()>` - Project generation outcome.
fn write_harmony_stage_model_files(
    workspace_root: &Path,
    out_dir: &Path,
    build_dir: &Path,
    config: &HarmonyBuildConfig,
    version: &str,
    version_code: u32,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<()> {
    let device_kind: HarmonyDeviceKind = config.get_device_kind();
    let retain_data_on_uninstall: bool = config.get_retain_data_on_uninstall();
    let root_oh_pkg: String = format!(
        "{{\n\
  \"modelVersion\": \"5.0.0\",\n\
  \"name\": \"euv-harmony-showcase\",\n\
  \"version\": \"{version}\",\n\
  \"description\": \"Euv Native Rust UI HarmonyOS / OpenHarmony Stage-Model App & PC Host\",\n\
  \"dependencies\": {{}}\n\
}}\n"
    );
    let entry_oh_pkg: String = format!(
        "{{\n\
  \"name\": \"entry\",\n\
  \"version\": \"{version}\",\n\
  \"description\": \"Euv Native Rust ArkUI XComponent Entry Module\",\n\
  \"main\": \"\",\n\
  \"dependencies\": {{\n\
    \"libeuv_harmony_host.so\": \"file:./src/main/cpp/types/libeuv_harmony_host\"\n\
  }}\n\
}}\n"
    );
    let types_oh_pkg: String = format!(
        "{{\n\
  \"name\": \"libeuv_harmony_host.so\",\n\
  \"types\": \"./index.d.ts\",\n\
  \"version\": \"{version}\",\n\
  \"description\": \"Euv Native Rust XComponent & N-API Host Bridge\"\n\
}}\n"
    );
    let allow_backup_val: &str = if retain_data_on_uninstall {
        HARMONY_ALLOW_BACKUP_TRUE
    } else {
        HARMONY_ALLOW_BACKUP_FALSE
    };
    let app_json5: String = format!(
        "{{\n\
  \"app\": {{\n\
    \"bundleName\": \"{HARMONY_DEFAULT_BUNDLE_NAME}\",\n\
    \"vendor\": \"euv.dev\",\n\
    \"versionCode\": {version_code},\n\
    \"versionName\": \"{version}\",\n\
    \"icon\": \"$media:app_icon\",\n\
    \"label\": \"$string:app_name\",\n\
    \"allowBackup\": {allow_backup_val}\n\
  }}\n\
}}\n"
    );
    let dev_types: &str = device_kind.module_device_types_json();
    let win_modes: &str = device_kind.support_window_modes_json();
    let win_limits: &str = device_kind.window_limits_json();
    let module_json5: String = format!(
        "{{\n\
  \"module\": {{\n\
    \"name\": \"entry\",\n\
    \"type\": \"entry\",\n\
    \"description\": \"Euv Native Rust XComponent Entry Module\",\n\
    \"mainElement\": \"{HARMONY_ENTRY_ABILITY_NAME}\",\n\
    \"deviceTypes\": [\n\
      {dev_types}\n\
    ],\n\
    \"deliveryWithInstall\": true,\n\
    \"installationFree\": false,\n\
    \"pages\": \"$profile:main_pages\",\n\
    \"metadata\": [\n\
      {{\n\
        \"name\": \"allowBackup\",\n\
        \"value\": \"{allow_backup_val}\"\n\
      }}\n\
    ],\n\
    \"abilities\": [\n\
      {{\n\
        \"name\": \"{HARMONY_ENTRY_ABILITY_NAME}\",\n\
        \"srcEntry\": \"./ets/entryability/EntryAbility.ets\",\n\
        \"description\": \"Euv Native UIAbility\",\n\
        \"icon\": \"$media:app_icon\",\n\
        \"label\": \"$string:app_name\",\n\
        \"startWindowIcon\": \"$media:app_icon\",\n\
        \"startWindowBackground\": \"#09090B\",\n\
        \"supportWindowMode\": {win_modes},{win_limits}\n\
        \"exported\": true,\n\
        \"skills\": [\n\
          {{\n\
            \"entities\": [\"entity.system.home\"],\n\
            \"actions\": [\"action.system.home\"]\n\
          }},\n\
          {{\n\
            \"actions\": [\"ohos.want.action.viewData\"],\n\
            \"uris\": [{{ \"scheme\": \"euv\" }}]\n\
          }}\n\
        ]\n\
      }}\n\
    ],\n\
    \"requestPermissions\": [\n\
{HARMONY_REQUEST_PERMISSIONS_JSON5}\n\
    ]\n\
  }}\n\
}}\n"
    );
    let ability_ets: String =
        HARMONY_ENTRY_ABILITY_TEMPLATE.replace(PLACEHOLDER_DEVICE_TYPE, device_kind.as_label());
    let root_escaped: String = escape_toml_path(workspace_root);
    let showcase_escaped: String = escape_toml_path(&workspace_root.join(MOBILE_DIR_SHOWCASE));
    let rust_cargo_toml: String = format!(
        "[workspace]\n\n\
[package]\n\
name = \"euv-harmony-core\"\n\
version = \"{version}\"\n\
edition = \"2024\"\n\n\
[lib]\n\
crate-type = [\"staticlib\"]\n\n\
[dependencies]\n\
euv = {{ path = \"{root_escaped}\" }}\n\
euv-showcase = {{ path = \"{showcase_escaped}\" }}\n\n\
[profile.dev]\n\
incremental = false\n\n\
[profile.release]\n\
opt-level = 3\n\
lto = \"thin\"\n\
codegen-units = 1\n\
incremental = false\n\
panic = \"unwind\"\n"
    );
    let rust_host_cfg: String = format!(
        "use euv::HarmonyDeviceType;\n\n\
pub const HOST_HARMONY_DEVICE: HarmonyDeviceType = {};\n",
        device_kind.rust_device_expr()
    );
    fs::write(out_dir.join(FILE_OH_PACKAGE_JSON5), root_oh_pkg)?;
    fs::write(out_dir.join(FILE_HVIGORFILE_TS), HARMONY_ROOT_HVIGORFILE)?;
    fs::write(
        out_dir.join(REL_HVIGOR).join(FILE_HVIGOR_CONFIG_JSON5),
        HARMONY_HVIGOR_CONFIG_JSON5,
    )?;
    fs::write(
        out_dir.join(FILE_BUILD_PROFILE_JSON5),
        HARMONY_ROOT_BUILD_PROFILE_JSON5,
    )?;
    fs::write(
        out_dir.join(DIR_ENTRY).join(FILE_OH_PACKAGE_JSON5),
        entry_oh_pkg,
    )?;
    fs::write(
        out_dir.join(DIR_ENTRY).join(FILE_HVIGORFILE_TS),
        HARMONY_ENTRY_HVIGORFILE,
    )?;
    fs::write(
        out_dir.join(DIR_ENTRY).join(FILE_BUILD_PROFILE_JSON5),
        HARMONY_ENTRY_BUILD_PROFILE_JSON5,
    )?;
    fs::write(
        out_dir
            .join(REL_HARMONY_CPP_TYPES)
            .join(FILE_OH_PACKAGE_JSON5),
        types_oh_pkg,
    )?;
    fs::write(out_dir.join(REL_APPSCOPE_APP_JSON5), app_json5)?;
    fs::write(
        out_dir.join(REL_APPSCOPE_ELEMENT).join(FILE_STRING_JSON),
        HARMONY_APP_STRING_JSON,
    )?;
    let entry_element_dir: PathBuf = out_dir.join(REL_HARMONY_ENTRY_ELEMENT);
    fs::create_dir_all(&entry_element_dir)?;
    fs::write(
        entry_element_dir.join(FILE_STRING_JSON),
        HARMONY_APP_STRING_JSON,
    )?;
    let harmony_icon_path: PathBuf = out_dir.join(REL_APPSCOPE_MEDIA).join(FILE_APP_ICON_PNG);
    write_icon_or_fallback(icon_writer, &harmony_icon_path, ECOSYSTEM_ICON_SIZE_512)?;
    convert_png_file_to_studio_card_icon(&harmony_icon_path, ECOSYSTEM_ICON_SIZE_512)?;
    fs::write(out_dir.join(REL_HARMONY_MODULE_JSON5), module_json5)?;
    fs::write(
        out_dir.join(REL_HARMONY_PROFILE).join(FILE_MAIN_PAGES_JSON),
        HARMONY_MAIN_PAGES_JSON,
    )?;
    fs::write(
        out_dir.join(REL_HARMONY_CPP_TYPES).join(FILE_INDEX_DTS),
        HARMONY_INDEX_DTS_TEMPLATE,
    )?;
    fs::write(
        out_dir
            .join(REL_HARMONY_ENTRYABILITY)
            .join(FILE_ENTRY_ABILITY_ETS),
        ability_ets,
    )?;
    fs::write(
        out_dir.join(REL_HARMONY_PAGES).join(FILE_INDEX_ETS),
        HARMONY_INDEX_ETS_TEMPLATE,
    )?;
    let cpp_dir: PathBuf = out_dir.join(REL_HARMONY_CPP);
    fs::write(cpp_dir.join(FILE_CMAKE_LISTS), HARMONY_CMAKE_TEMPLATE)?;
    fs::write(cpp_dir.join(FILE_NAPI_INIT_CPP), HARMONY_NAPI_INIT_TEMPLATE)?;
    let rust_dir: PathBuf = build_dir.join(MOBILE_DIR_RUST);
    fs::write(rust_dir.join(MOBILE_FILE_CARGO_TOML), &rust_cargo_toml)?;
    fs::write(
        rust_dir
            .join(MOBILE_DIR_SRC)
            .join(MOBILE_FILE_HOST_CONFIG_RS),
        &rust_host_cfg,
    )?;
    fs::write(
        rust_dir.join(MOBILE_DIR_SRC).join(MOBILE_FILE_LIB_RS),
        HARMONY_HOST_LIB_RS_TEMPLATE,
    )?;
    fs::write(cpp_dir.join(MOBILE_FILE_CARGO_TOML), rust_cargo_toml)?;
    fs::write(cpp_dir.join(MOBILE_FILE_HOST_CONFIG_RS), rust_host_cfg)?;
    fs::write(
        cpp_dir.join(MOBILE_FILE_LIB_RS),
        HARMONY_HOST_LIB_RS_TEMPLATE,
    )
}

/// Patches a parsed HarmonyOS `module.json5` JSON tree into an installation-free Atomic Service module.
///
/// # Arguments
///
/// - `&mut Value` - Parsed `module.json5` JSON root.
///
/// # Returns
///
/// - `io::Result<()>` - Patching outcome.
fn patch_harmony_atomic_module_json(module_val: &mut Value) -> io::Result<()> {
    let module_obj: &mut Map<String, Value> = module_val
        .get_mut(JSON_KEY_MODULE)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_HARMONY_MODULE_JSON_INVALID))?;
    let _: Option<Value> = module_obj.insert(
        JSON_KEY_MAIN_ELEMENT.to_string(),
        Value::String(HARMONY_ATOMIC_ABILITY_NAME.to_string()),
    );
    let _: Option<Value> =
        module_obj.insert(JSON_KEY_INSTALLATION_FREE.to_string(), Value::Bool(true));
    let _: Option<Value> = module_obj.insert(
        JSON_KEY_DEVICE_TYPES.to_string(),
        Value::Array(vec![
            Value::String(HARMONY_DEVICE_PHONE.to_string()),
            Value::String(HARMONY_DEVICE_TABLET.to_string()),
            Value::String(HARMONY_DEVICE_2IN1.to_string()),
            Value::String(HARMONY_DEVICE_WEARABLE.to_string()),
        ]),
    );
    if let Some(first_ability) = module_obj
        .get_mut(JSON_KEY_ABILITIES)
        .and_then(Value::as_array_mut)
        .and_then(|items: &mut Vec<Value>| items.first_mut())
        .and_then(Value::as_object_mut)
    {
        let _: Option<Value> = first_ability.insert(
            JSON_KEY_NAME.to_string(),
            Value::String(HARMONY_ATOMIC_ABILITY_NAME.to_string()),
        );
        let _: Option<Value> = first_ability.insert(
            JSON_KEY_SRC_ENTRY.to_string(),
            Value::String(HARMONY_ATOMIC_SRC_ENTRY.to_string()),
        );
    }
    Ok(())
}

/// Compiles `libeuv_harmony_core.a` and links `libeuv_harmony_host.so` for one OpenHarmony ABI.
///
/// # Arguments
///
/// - `&Path` - HarmonyOS host staging directory containing `rust/`.
/// - `&Path` - HarmonyOS project output directory.
/// - `HarmonyAbi` - Target OpenHarmony ABI.
/// - `&Path` - Path to OHOS NDK `clang`.
/// - `&Path` - Path to OHOS NDK `clang++`.
/// - `&Path` - Path to OHOS NDK `sysroot`.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Linked `libeuv_harmony_host.so` path verified free of AI schema markers.
fn compile_harmony_abi_so(
    build_dir: &Path,
    out_dir: &Path,
    abi: HarmonyAbi,
    clang_bin: &Path,
    clangxx_bin: &Path,
    sysroot_dir: &Path,
) -> io::Result<PathBuf> {
    let abi_dir: &str = abi.as_abi_dir();
    let clang_triple: &str = abi.clang_triple();
    let wrapper_suffix: &str = if cfg!(windows) {
        HARMONY_WRAPPER_WIN_SUFFIX
    } else {
        HARMONY_WRAPPER_SUFFIX
    };
    let wrapper_path: PathBuf =
        build_dir.join(format!("{HARMONY_WRAPPER_PREFIX}{abi_dir}{wrapper_suffix}"));
    let wrapper_body: String = if cfg!(windows) {
        format!(
            "@echo off\r\n\"{}\" --target={clang_triple} --sysroot=\"{}\" %*\r\n",
            clang_bin.display(),
            sysroot_dir.display()
        )
    } else {
        format!(
            "#!/usr/bin/env bash\nexec \"{}\" --target={clang_triple} --sysroot=\"{}\" \"$@\"\n",
            clang_bin.display(),
            sysroot_dir.display()
        )
    };
    fs::write(&wrapper_path, wrapper_body)?;
    mark_executable_if_unix(&wrapper_path)?;
    let cc_key: String = format!("CC_{}", abi.env_triple());
    let rust_dir: PathBuf = build_dir.join(MOBILE_DIR_RUST);
    let envs: [(&str, &OsStr); 2] = [
        (cc_key.as_str(), wrapper_path.as_os_str()),
        (abi.cargo_linker_env(), wrapper_path.as_os_str()),
    ];
    let _: Output = run_checked_command(
        Path::new(MOBILE_CMD_CARGO),
        &[
            OsStr::new(MOBILE_ARG_BUILD),
            OsStr::new(MOBILE_ARG_RELEASE),
            OsStr::new(MOBILE_ARG_TARGET),
            OsStr::new(abi.rust_triple()),
        ],
        Some(&rust_dir),
        &envs,
    )?;
    let static_lib: PathBuf = rust_dir
        .join(MOBILE_DIR_TARGET)
        .join(abi.rust_triple())
        .join(MOBILE_DIR_RELEASE)
        .join(HARMONY_STATICLIB_NAME);
    let out_libs_dir: PathBuf = out_dir.join(REL_HARMONY_LIBS).join(abi_dir);
    fs::create_dir_all(&out_libs_dir)?;
    let out_so: PathBuf = out_libs_dir.join(HARMONY_HOST_SO_NAME);
    let target_flag: String = format!("--target={clang_triple}");
    let sysroot_flag: String = format!("--sysroot={}", sysroot_dir.display());
    let napi_cpp: PathBuf = out_dir.join(REL_HARMONY_CPP).join(FILE_NAPI_INIT_CPP);
    let mut link_args: Vec<&OsStr> = vec![
        OsStr::new(&target_flag),
        OsStr::new(&sysroot_flag),
        OsStr::new("-O3"),
        OsStr::new(ARG_STD_CPP17),
        OsStr::new(ARG_FPIC),
        OsStr::new(ARG_SHARED),
        napi_cpp.as_os_str(),
        OsStr::new(ARG_WHOLE_ARCHIVE),
        static_lib.as_os_str(),
        OsStr::new(ARG_NO_WHOLE_ARCHIVE),
    ];
    for sys_lib in HARMONY_CLANGXX_SYSTEM_LIBS.iter().copied() {
        link_args.push(OsStr::new(sys_lib));
    }
    link_args.push(OsStr::new(ARG_HARMONY_SONAME));
    link_args.push(OsStr::new("-o"));
    link_args.push(out_so.as_os_str());
    let _: Output = run_checked_command(clangxx_bin, &link_args, None, &[])?;
    assert_release_binary_ai_schema_clean(&out_so)?;
    Ok(out_so)
}

/// Locates OpenHarmony NDK `clang`, `clang++`, and `sysroot` paths under configured or standard SDK roots.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit OpenHarmony SDK root directory.
///
/// # Returns
///
/// - `Option<(PathBuf, PathBuf, PathBuf)>` - `(clang, clang++, sysroot)` when all three exist.
fn detect_ohos_ndk_tools(explicit_root: Option<&Path>) -> Option<(PathBuf, PathBuf, PathBuf)> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(root) = explicit_root {
        roots.push(root.to_path_buf());
    }
    if let Ok(env_root) = env::var(ENV_OHOS_SDK_HOME) {
        let trimmed: &str = env_root.trim();
        if !trimmed.is_empty() {
            roots.push(PathBuf::from(trimmed));
        }
    }
    if let Some(home_dir) = resolve_user_home_dir() {
        roots.push(home_dir.join(OHOS_MACOS_ARM64_SDK_REL));
        roots.push(home_dir.join(OHOS_MACOS_SDK_REL));
        roots.push(home_dir.join(OHOS_LINUX_SDK_REL));
    }
    roots.push(PathBuf::from(OHOS_DEVECO_SDK_PATH));
    for root in roots.into_iter() {
        if !root.is_dir() {
            continue;
        }
        if let Some(tools) = find_ohos_tools_in_tree(&root, 5) {
            return Some(tools);
        }
    }
    None
}

/// Searches up to `max_depth` levels under `sdk_root` for `native/llvm/bin/{clang,clang++}` and `native/sysroot`.
///
/// # Arguments
///
/// - `&Path` - OpenHarmony SDK root directory to scan.
/// - `usize` - Maximum directory recursion depth.
///
/// # Returns
///
/// - `Option<(PathBuf, PathBuf, PathBuf)>` - Resolved `(clang, clang++, sysroot)` triple.
fn find_ohos_tools_in_tree(
    sdk_root: &Path,
    max_depth: usize,
) -> Option<(PathBuf, PathBuf, PathBuf)> {
    let direct_native: PathBuf = sdk_root.join(DIR_NATIVE);
    if let Some(found) = check_ohos_native_dir(&direct_native) {
        return Some(found);
    }
    if let Some(found) = check_ohos_native_dir(sdk_root) {
        return Some(found);
    }
    if max_depth == 0 {
        return None;
    }
    let Ok(entries) = fs::read_dir(sdk_root) else {
        return None;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let child: PathBuf = entry.path();
        if child.is_dir()
            && let Some(found) = find_ohos_tools_in_tree(&child, max_depth - 1)
        {
            return Some(found);
        }
    }
    None
}

/// Checks whether `native_dir` contains `llvm/bin/clang`, `llvm/bin/clang++`, and `sysroot/`.
///
/// # Arguments
///
/// - `&Path` - Candidate OpenHarmony NDK `native/` directory.
///
/// # Returns
///
/// - `Option<(PathBuf, PathBuf, PathBuf)>` - Validated `(clang, clang++, sysroot)` tuple.
fn check_ohos_native_dir(native_dir: &Path) -> Option<(PathBuf, PathBuf, PathBuf)> {
    let llvm_bin: PathBuf = native_dir.join(DIR_LLVM).join(MOBILE_DIR_BIN);
    let clang_path: PathBuf = resolve_ohos_llvm_tool(&llvm_bin, TOOL_CLANG)?;
    let clangxx_path: PathBuf = resolve_ohos_llvm_tool(&llvm_bin, TOOL_CLANGXX)?;
    let sysroot_path: PathBuf = native_dir.join(DIR_SYSROOT);
    if sysroot_path.is_dir() {
        return Some((clang_path, clangxx_path, sysroot_path));
    }
    None
}

/// Resolves an OpenHarmony LLVM executable inside `llvm_bin`, preferring `.exe` on Windows.
///
/// # Arguments
///
/// - `&Path` - OpenHarmony `llvm/bin` directory.
/// - `&str` - Tool stem (`clang` or `clang++`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Matching executable path when present on disk.
fn resolve_ohos_llvm_tool(llvm_bin: &Path, tool_name: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        let exe_path: PathBuf = llvm_bin.join(format!("{tool_name}{MOBILE_WIN_EXE_EXT}"));
        if exe_path.is_file() {
            return Some(exe_path);
        }
    }
    let direct: PathBuf = llvm_bin.join(tool_name);
    if direct.is_file() {
        return Some(direct);
    }
    None
}

/// Renders the IDE configuration file (`project.config.json`, `mini.project.json`, or `project.swan.json`) for a MiniApp vendor.
///
/// # Arguments
///
/// - `MiniAppVendor` - Target MiniApp vendor.
///
/// # Returns
///
/// - `String` - Formatted JSON configuration text.
fn render_miniapp_project_config(vendor: MiniAppVendor) -> String {
    let label: &str = vendor.as_label();
    if vendor.uses_alipay_syntax() {
        return format!(
            "{{\n\
  \"format\": 2,\n\
  \"appid\": \"euv-showcase-{label}\",\n\
  \"projectname\": \"euv-miniapp-{label}\",\n\
  \"compileOptions\": {{\n\
    \"component2\": true,\n\
    \"typescript\": false\n\
  }},\n\
  \"developOptions\": {{\n\
    \"hotReload\": true\n\
  }}\n\
}}\n"
        );
    }
    format!(
        "{{\n\
  \"appid\": \"euv-showcase-{label}\",\n\
  \"projectname\": \"euv-miniapp-{label}\",\n\
  \"compileType\": \"miniprogram\",\n\
  \"setting\": {{\n\
    \"es6\": true,\n\
    \"minified\": true,\n\
    \"urlCheck\": false,\n\
    \"enhance\": true\n\
  }}\n\
}}\n"
    )
}

/// Routes the `wearos` wearable target to `build_android_apk` or generates a shell-only README.
///
/// # Arguments
///
/// - `&WearableBuildConfig` - Wearable build configuration.
/// - `&Path` - Absolute workspace root path.
/// - `&Path` - Base wearable output directory.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Output Wear OS directory or signed APK path.
fn build_wearos_wearable_target(
    config: &WearableBuildConfig,
    workspace_root: &Path,
    out_base: &Path,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    if config.get_shell_only() {
        let wearos_dir: PathBuf = out_base.join(VENDOR_WEAROS);
        fs::create_dir_all(&wearos_dir)?;
        fs::write(wearos_dir.join(FILE_README_TXT), WEAROS_SHELL_README)?;
        return Ok(wearos_dir);
    }
    let mut android_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = android_cfg
        .set_workspace_root(workspace_root.to_path_buf())
        .set_target_kind(AndroidTargetKind::WearOs)
        .set_app_version(config.try_get_app_version().clone())
        .set_release(config.get_release())
        .set_install(config.get_install());
    let report: AndroidBuildReport = build_android_apk(&android_cfg, icon_writer)?;
    Ok(report.get_apk_path().clone())
}

/// Routes the `watchos` wearable target to `build_apple_bundle` (`WatchOsSim`).
///
/// # Arguments
///
/// - `&WearableBuildConfig` - Wearable build configuration.
/// - `&Path` - Absolute workspace root path.
/// - `&Path` - Base wearable output directory.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Output watchOS project directory.
fn build_watchos_wearable_target(
    config: &WearableBuildConfig,
    workspace_root: &Path,
    out_base: &Path,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let watch_out: PathBuf = out_base.join(VENDOR_WATCHOS);
    let mut apple_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = apple_cfg
        .set_workspace_root(workspace_root.to_path_buf())
        .set_target_kind(AppleTargetKind::WatchOsSim)
        .set_app_version(config.try_get_app_version().clone())
        .set_out_dir(Some(watch_out.clone()))
        .set_release(config.get_release())
        .set_shell_only(config.get_shell_only())
        .set_no_launch(true);
    let _: AppleBuildReport = build_apple_bundle(&apple_cfg, icon_writer)?;
    Ok(watch_out)
}

/// Routes the `harmony-watch` wearable target to `build_harmony_app` (`HarmonyDeviceKind::Wearable`).
///
/// # Arguments
///
/// - `&WearableBuildConfig` - Wearable build configuration.
/// - `&Path` - Absolute workspace root path.
/// - `&Path` - Base wearable output directory.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Output HarmonyOS Watch project directory.
fn build_harmony_wearable_target(
    config: &WearableBuildConfig,
    workspace_root: &Path,
    out_base: &Path,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let harmony_out: PathBuf = out_base.join(VENDOR_HARMONY_WATCH);
    let mut harmony_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = harmony_cfg
        .set_workspace_root(workspace_root.to_path_buf())
        .set_device_kind(HarmonyDeviceKind::Wearable)
        .set_app_version(config.try_get_app_version().clone())
        .set_out_dir(Some(harmony_out.clone()))
        .set_shell_only(config.get_shell_only())
        .set_install_hap(config.get_install());
    let report: HarmonyBuildReport = build_harmony_app(&harmony_cfg, icon_writer)?;
    Ok(report.get_out_dir().clone())
}

/// Renders a configured wearable WASM bridge JS file with either ESM or CommonJS export footer.
///
/// # Arguments
///
/// - `&str` - Vendor identifier constant string.
/// - `&str` - Default screen shape (`round` or `squircle`).
/// - `&str` - Default physical width string.
/// - `&str` - Default physical height string.
/// - `&str` - Default WASM asset path string.
/// - `bool` - When `true`, emits ES Module exports; otherwise CommonJS `module.exports`.
///
/// # Returns
///
/// - `String` - Complete `euv-bridge.js` text.
fn render_wearable_bridge_js(
    vendor_id: &str,
    shape: &str,
    width_str: &str,
    height_str: &str,
    wasm_path: &str,
    esm_format: bool,
) -> String {
    let mut body: String = WEARABLE_WASM_BRIDGE_TEMPLATE
        .replace(PLACEHOLDER_VENDOR, vendor_id)
        .replace(PLACEHOLDER_SHAPE, shape)
        .replace(PLACEHOLDER_WIDTH, width_str)
        .replace(PLACEHOLDER_HEIGHT, height_str)
        .replace(PLACEHOLDER_DPR, WEARABLE_DEFAULT_DPR_STR)
        .replace(PLACEHOLDER_WASM_PATH, wasm_path);
    body.push_str(if esm_format {
        WEARABLE_BRIDGE_ESM_FOOTER
    } else {
        WEARABLE_BRIDGE_CJS_FOOTER
    });
    body
}

/// Generates the Xiaomi HyperOS / Vela Watch host project.
///
/// # Arguments
///
/// - `&Path` - Base wearable output directory.
/// - `&str` - Semantic version string.
/// - `u32` - Computed numeric version code.
/// - `Option<&SharedWasmHostArtifacts>` - Optional precompiled zero-DOM WASM core artifacts.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated Vela project root path.
fn generate_vela_watch_project(
    out_base: &Path,
    version: &str,
    version_code: u32,
    wasm_artifacts: Option<&SharedWasmHostArtifacts>,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let out_dir: PathBuf = out_base.join(VENDOR_VELA);
    let pages_dir: PathBuf = out_dir.join(REL_WEARABLE_PAGES_INDEX);
    let common_dir: PathBuf = out_dir.join(REL_WEARABLE_COMMON);
    fs::create_dir_all(&pages_dir)?;
    fs::create_dir_all(&common_dir)?;
    let manifest: String = format!(
        "{{\n\
  \"package\": \"dev.euv.vela.watch\",\n\
  \"name\": \"Euv Watch\",\n\
  \"versionName\": \"{version}\",\n\
  \"versionCode\": {version_code},\n\
  \"minPlatformVersion\": 1000,\n\
  \"icon\": \"/common/logo.png\",\n\
  \"config\": {{\n\
    \"designWidth\": 466\n\
  }},\n\
  \"deviceTypeList\": [\"watch\"],\n\
  \"features\": [\n\
    {{ \"name\": \"system.vibrator\" }},\n\
    {{ \"name\": \"system.storage\" }},\n\
    {{ \"name\": \"system.router\" }},\n\
    {{ \"name\": \"system.sensor\" }}\n\
  ],\n\
  \"router\": {{\n\
    \"entry\": \"pages/index\",\n\
    \"pages\": {{\n\
      \"pages/index\": {{\n\
        \"component\": \"index\"\n\
      }}\n\
    }}\n\
  }}\n\
}}\n"
    );
    let bridge_js: String = render_wearable_bridge_js(
        WEARABLE_ID_HYPEROS_VELA,
        SHAPE_ROUND,
        WEARABLE_DIM_466,
        WEARABLE_DIM_466,
        WEARABLE_COMMON_WASM_PATH,
        true,
    );
    fs::write(out_dir.join(REL_SRC_MANIFEST_JSON), manifest)?;
    fs::write(common_dir.join(FILE_EUV_BRIDGE_JS), bridge_js)?;
    fs::write(out_dir.join(REL_SRC_APP_UX), VELA_APP_UX)?;
    fs::write(pages_dir.join(FILE_INDEX_UX), VELA_INDEX_UX_TEMPLATE)?;
    let wearable_logo_path: PathBuf = common_dir.join(FILE_LOGO_PNG);
    write_icon_or_fallback(icon_writer, &wearable_logo_path, ECOSYSTEM_ICON_SIZE_192)?;
    convert_png_file_to_studio_card_icon(&wearable_logo_path, ECOSYSTEM_ICON_SIZE_192)?;
    if let Some(artifacts) = wasm_artifacts {
        let _: u64 = fs::copy(
            artifacts.get_wasm_path(),
            common_dir.join(WASM_HOST_BIN_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_esm_path(),
            common_dir.join(WASM_HOST_GLUE_JS_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_cjs_path(),
            common_dir.join(WASM_HOST_GLUE_CJS_FILE),
        )?;
    }
    Ok(out_dir)
}

/// Generates the vivo BlueOS Watch Studio project (466x466 round + GT squircle profiles).
///
/// # Arguments
///
/// - `&Path` - Base wearable output directory.
/// - `&str` - Semantic version string.
/// - `u32` - Computed numeric version code.
/// - `Option<&SharedWasmHostArtifacts>` - Optional precompiled zero-DOM WASM core artifacts.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated vivo BlueOS Watch project root path.
fn generate_vivo_blueos_project(
    out_base: &Path,
    version: &str,
    version_code: u32,
    wasm_artifacts: Option<&SharedWasmHostArtifacts>,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let out_dir: PathBuf = out_base.join(VENDOR_VIVO_WATCH);
    let pages_dir: PathBuf = out_dir.join(REL_WEARABLE_PAGES_INDEX);
    let common_dir: PathBuf = out_dir.join(REL_WEARABLE_COMMON);
    fs::create_dir_all(&pages_dir)?;
    fs::create_dir_all(&common_dir)?;
    let blueos_cfg: String = format!(
        "{{\n\
  \"appId\": \"dev.euv.blueos.watch\",\n\
  \"projectName\": \"euv-vivo-blueos-watch\",\n\
  \"appType\": \"watch\",\n\
  \"versionName\": \"{version}\",\n\
  \"versionCode\": {version_code},\n\
  \"minBlueOsVersion\": \"1.0.0\",\n\
  \"designWidth\": 466,\n\
  \"profiles\": [\n\
    {{ \"name\": \"vivo-watch-round\", \"shape\": \"round\", \"width\": 466, \"height\": 466, \"dpr\": 2.0 }},\n\
    {{ \"name\": \"vivo-watch-gt\", \"shape\": \"squircle\", \"width\": 390, \"height\": 450, \"dpr\": 2.0 }}\n\
  ],\n\
  \"wasmRuntime\": {{\n\
    \"module\": \"src/common/euv_app.wasm\",\n\
    \"glue\": \"src/common/euv_wasm_glue.js\",\n\
    \"bridge\": \"src/common/euv-bridge.js\",\n\
    \"entry\": \"euv_host_init\"\n\
  }}\n\
}}\n"
    );
    let manifest: String = format!(
        "{{\n\
  \"package\": \"dev.euv.blueos.watch\",\n\
  \"name\": \"Euv Watch\",\n\
  \"versionName\": \"{version}\",\n\
  \"versionCode\": {version_code},\n\
  \"minPlatformVersion\": 1100,\n\
  \"icon\": \"/common/logo.png\",\n\
  \"deviceTypeList\": [\"watch\"],\n\
  \"config\": {{\n\
    \"logLevel\": \"off\",\n\
    \"designWidth\": 466\n\
  }},\n\
  \"features\": [\n\
    {{ \"name\": \"blueos.rotary\" }},\n\
    {{ \"name\": \"blueos.vibrator\" }},\n\
    {{ \"name\": \"blueos.display\" }},\n\
    {{ \"name\": \"system.storage\" }},\n\
    {{ \"name\": \"system.router\" }}\n\
  ],\n\
  \"router\": {{\n\
    \"entry\": \"pages/index\",\n\
    \"pages\": {{\n\
      \"pages/index\": {{\n\
        \"component\": \"index\"\n\
      }}\n\
    }}\n\
  }},\n\
  \"display\": {{\n\
    \"titleBar\": false,\n\
    \"fullScreen\": true,\n\
    \"backgroundColor\": \"#09090B\"\n\
  }}\n\
}}\n"
    );
    let bridge_js: String = render_wearable_bridge_js(
        VENDOR_VIVO_WATCH,
        SHAPE_ROUND,
        WEARABLE_DIM_466,
        WEARABLE_DIM_466,
        WEARABLE_COMMON_WASM_PATH,
        true,
    );
    fs::write(out_dir.join(FILE_BLUEOS_CONFIG_JSON), blueos_cfg)?;
    fs::write(out_dir.join(REL_SRC_MANIFEST_JSON), manifest)?;
    fs::write(common_dir.join(FILE_EUV_BRIDGE_JS), bridge_js)?;
    fs::write(out_dir.join(REL_SRC_APP_UX), VIVO_APP_UX_TEMPLATE)?;
    fs::write(pages_dir.join(FILE_INDEX_UX), VIVO_INDEX_UX_TEMPLATE)?;
    let wearable_logo_path: PathBuf = common_dir.join(FILE_LOGO_PNG);
    write_icon_or_fallback(icon_writer, &wearable_logo_path, ECOSYSTEM_ICON_SIZE_192)?;
    convert_png_file_to_studio_card_icon(&wearable_logo_path, ECOSYSTEM_ICON_SIZE_192)?;
    if let Some(artifacts) = wasm_artifacts {
        let _: u64 = fs::copy(
            artifacts.get_wasm_path(),
            common_dir.join(WASM_HOST_BIN_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_esm_path(),
            common_dir.join(WASM_HOST_GLUE_JS_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_cjs_path(),
            common_dir.join(WASM_HOST_GLUE_CJS_FILE),
        )?;
    }
    Ok(out_dir)
}

/// Generates the OPPO ColorOS Watch / Wear OS SurfaceView + Rotary Crown project shell.
///
/// # Arguments
///
/// - `&Path` - Base wearable output directory.
/// - `&str` - Semantic version string.
/// - `u32` - Computed numeric version code.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated OPPO Watch project root path.
fn generate_oppo_watch_project(
    out_base: &Path,
    version: &str,
    version_code: u32,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let out_dir: PathBuf = out_base.join(VENDOR_OPPO_WATCH);
    let java_dir: PathBuf = out_dir.join(REL_OPPO_JAVA_DIR);
    fs::create_dir_all(&java_dir)?;
    let oppo_cfg: String = format!(
        "{{\n\
  \"vendor\": \"oppo-watch\",\n\
  \"ecosystem\": \"OPPO ColorOS Watch / Wear OS Hybrid\",\n\
  \"versionName\": \"{version}\",\n\
  \"versionCode\": {version_code},\n\
  \"display\": {{\n\
    \"shape\": \"squircle\",\n\
    \"width\": 402,\n\
    \"height\": 476,\n\
    \"dpr\": 2.0,\n\
    \"hasRotaryCrown\": true,\n\
    \"supportsAod\": true\n\
  }}\n\
}}\n"
    );
    let manifest_xml: String = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"\n\
    package=\"dev.euv.oppowatch\"\n\
    android:versionCode=\"{version_code}\"\n\
    android:versionName=\"{version}\">\n\
  <uses-sdk android:minSdkVersion=\"30\" android:targetSdkVersion=\"35\" />\n\
  <uses-feature android:name=\"android.hardware.type.watch\" />\n\
{ANDROID_PERMISSIONS_XML}\
  <application\n\
      android:icon=\"@mipmap/ic_launcher\"\n\
      android:label=\"Euv Watch (OPPO)\"\n\
      android:usesCleartextTraffic=\"true\"\n\
      android:networkSecurityConfig=\"@xml/network_security_config\"\n\
      android:requestLegacyExternalStorage=\"true\"\n\
      android:preserveLegacyExternalStorage=\"true\"\n\
      android:theme=\"@android:style/Theme.DeviceDefault.NoActionBar\">\n\
    <meta-data android:name=\"com.google.android.wearable.standalone\" android:value=\"true\" />\n\
    <activity\n\
        android:name=\".EuvOppoWatchActivity\"\n\
        android:exported=\"true\"\n\
        android:configChanges=\"orientation|screenSize|screenLayout|smallestScreenSize|uiMode\"\n\
        android:launchMode=\"singleTask\">\n\
      <intent-filter>\n\
        <action android:name=\"android.intent.action.MAIN\" />\n\
        <category android:name=\"android.intent.category.LAUNCHER\" />\n\
      </intent-filter>\n\
    </activity>\n\
  </application>\n\
</manifest>\n"
    );
    fs::write(out_dir.join(FILE_OPPO_CONFIG_JSON), oppo_cfg)?;
    fs::write(out_dir.join(ANDROID_MANIFEST_FILE), manifest_xml)?;
    let oppo_xml_dir: PathBuf = out_dir.join(DIR_RES).join(DIR_XML);
    fs::create_dir_all(&oppo_xml_dir)?;
    fs::write(
        oppo_xml_dir.join(FILE_NETWORK_SECURITY_CONFIG_XML),
        ANDROID_NETWORK_SECURITY_CONFIG_XML,
    )?;
    fs::write(
        java_dir.join(FILE_OPPO_ACTIVITY_JAVA),
        OPPO_WATCH_ACTIVITY_TEMPLATE,
    )?;
    let oppo_144_path: PathBuf = out_dir.join(REL_OPPO_ICON_XXHDPI);
    write_icon_or_fallback(icon_writer, &oppo_144_path, ECOSYSTEM_ICON_SIZE_144)?;
    convert_png_file_to_studio_card_icon(&oppo_144_path, ECOSYSTEM_ICON_SIZE_144)?;
    let oppo_192_path: PathBuf = out_dir.join(REL_OPPO_ICON_XXXHDPI);
    write_icon_or_fallback(icon_writer, &oppo_192_path, ECOSYSTEM_ICON_SIZE_192)?;
    convert_png_file_to_studio_card_icon(&oppo_192_path, ECOSYSTEM_ICON_SIZE_192)?;
    Ok(out_dir)
}

/// Generates the Garmin Connect IQ (Monkey C + AOD + Storage) watch project shell.
///
/// # Arguments
///
/// - `&Path` - Base wearable output directory.
/// - `&str` - Semantic version string.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated Garmin project root path.
fn generate_garmin_watch_project(
    out_base: &Path,
    version: &str,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let out_dir: PathBuf = out_base.join(VENDOR_GARMIN);
    let source_path: PathBuf = out_dir.join(REL_GARMIN_SOURCE_MC);
    let strings_path: PathBuf = out_dir.join(REL_GARMIN_STRINGS);
    let drawables_path: PathBuf = out_dir.join(REL_GARMIN_DRAWABLES);
    if let Some(parent_dir) = source_path.parent() {
        fs::create_dir_all(parent_dir)?;
    }
    if let Some(parent_dir) = strings_path.parent() {
        fs::create_dir_all(parent_dir)?;
    }
    if let Some(parent_dir) = drawables_path.parent() {
        fs::create_dir_all(parent_dir)?;
    }
    let manifest_xml: String = format!(
        "<?xml version=\"1.0\"?>\n\
<iq:manifest xmlns:iq=\"http://www.garmin.com/xml/connectiq\" version=\"3\">\n\
  <iq:application\n\
      entry=\"EuvWatchApp\"\n\
      id=\"euv-garmin-connectiq-watch\"\n\
      minSdkVersion=\"4.2.0\"\n\
      name=\"@Strings.AppName\"\n\
      launcherIcon=\"@Drawables.LauncherIcon\"\n\
      type=\"watch-app\"\n\
      version=\"{version}\">\n\
    <iq:products>\n\
      <iq:product id=\"fenix7\" />\n\
      <iq:product id=\"epix2\" />\n\
      <iq:product id=\"venu3\" />\n\
      <iq:product id=\"forerunner965\" />\n\
    </iq:products>\n\
    <iq:permissions />\n\
    <iq:languages>\n\
      <iq:language>eng</iq:language>\n\
    </iq:languages>\n\
  </iq:application>\n\
</iq:manifest>\n"
    );
    fs::write(out_dir.join(FILE_GARMIN_MANIFEST_XML), manifest_xml)?;
    fs::write(out_dir.join(FILE_MONKEY_JUNGLE), GARMIN_MONKEY_JUNGLE)?;
    fs::write(&strings_path, GARMIN_STRINGS_XML)?;
    fs::write(&drawables_path, GARMIN_DRAWABLES_XML)?;
    fs::write(&source_path, GARMIN_APP_MC_TEMPLATE)?;
    let garmin_icon_path: PathBuf = out_dir.join(REL_GARMIN_ICON);
    write_icon_or_fallback(icon_writer, &garmin_icon_path, ECOSYSTEM_ICON_SIZE_64)?;
    convert_png_file_to_studio_card_icon(&garmin_icon_path, ECOSYSTEM_ICON_SIZE_64)?;
    Ok(out_dir)
}

/// Generates the Amazfit Zepp OS v3 Wearable host project (round-480 + squircle-390).
///
/// # Arguments
///
/// - `&Path` - Base wearable output directory.
/// - `&str` - Semantic version string.
/// - `u32` - Computed numeric version code.
/// - `Option<&SharedWasmHostArtifacts>` - Optional precompiled zero-DOM WASM core artifacts.
/// - `Option<&MobileIconWriter<'_>>` - Optional icon writer callback.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Generated Zepp OS project root path.
fn generate_zeppos_watch_project(
    out_base: &Path,
    version: &str,
    version_code: u32,
    wasm_artifacts: Option<&SharedWasmHostArtifacts>,
    icon_writer: Option<&MobileIconWriter<'_>>,
) -> io::Result<PathBuf> {
    let out_dir: PathBuf = out_base.join(VENDOR_ZEPPOS);
    let page_dir: PathBuf = out_dir.join(DIR_PAGE);
    let utils_dir: PathBuf = out_dir.join(DIR_UTILS);
    let assets_dir: PathBuf = out_dir.join(DIR_ASSETS);
    fs::create_dir_all(&page_dir)?;
    fs::create_dir_all(&utils_dir)?;
    fs::create_dir_all(&assets_dir)?;
    let app_json: String = format!(
        "{{\n\
  \"configVersion\": \"v3\",\n\
  \"app\": {{\n\
    \"appId\": 45000,\n\
    \"appName\": \"Euv Watch\",\n\
    \"appType\": \"app\",\n\
    \"icon\": \"icon.png\",\n\
    \"version\": {{ \"code\": {version_code}, \"name\": \"{version}\" }},\n\
    \"vender\": \"euv.dev\",\n\
    \"description\": \"Euv Native Rust UI Zepp OS Wearable Host\"\n\
  }},\n\
  \"permissions\": [\"device:os.local_storage\"],\n\
  \"runtime\": {{\n\
    \"apiVersion\": {{ \"compatible\": \"3.0.0\", \"target\": \"3.0.0\", \"minVersion\": \"3.0.0\" }}\n\
  }},\n\
  \"targets\": {{\n\
    \"round-480\": {{\n\
      \"module\": {{\n\
        \"page\": {{ \"pages\": [\"page/index\"] }}\n\
      }},\n\
      \"platforms\": [{{ \"st\": \"r\" }}],\n\
      \"designWidth\": 480\n\
    }},\n\
    \"squircle-390\": {{\n\
      \"module\": {{\n\
        \"page\": {{ \"pages\": [\"page/index\"] }}\n\
      }},\n\
      \"platforms\": [{{ \"st\": \"s\" }}],\n\
      \"designWidth\": 390\n\
    }}\n\
  }}\n\
}}\n"
    );
    let bridge_js: String = render_wearable_bridge_js(
        VENDOR_ZEPPOS,
        SHAPE_ROUND,
        WEARABLE_DIM_480,
        WEARABLE_DIM_480,
        WEARABLE_ZEPPOS_WASM_PATH,
        false,
    );
    fs::write(out_dir.join(FILE_APP_JSON), app_json)?;
    fs::write(out_dir.join(FILE_APP_JS), ZEPPOS_APP_JS_TEMPLATE)?;
    fs::write(utils_dir.join(FILE_EUV_BRIDGE_JS), bridge_js)?;
    fs::write(page_dir.join(FILE_INDEX_JS), ZEPPOS_INDEX_JS_TEMPLATE)?;
    let zeppos_icon_path: PathBuf = assets_dir.join(FILE_ICON_PNG);
    write_icon_or_fallback(icon_writer, &zeppos_icon_path, ECOSYSTEM_ICON_SIZE_100)?;
    convert_png_file_to_studio_card_icon(&zeppos_icon_path, ECOSYSTEM_ICON_SIZE_100)?;
    if let Some(artifacts) = wasm_artifacts {
        let _: u64 = fs::copy(
            artifacts.get_wasm_path(),
            assets_dir.join(WASM_HOST_BIN_FILE),
        )?;
        let _: u64 = fs::copy(
            artifacts.get_glue_cjs_path(),
            utils_dir.join(WASM_HOST_GLUE_JS_FILE),
        )?;
    }
    Ok(out_dir)
}

/// Checks whether a given Rust target triple is installed in the active `rustup` toolchain.
///
/// # Arguments
///
/// - `&str` - Rust compiler target triple.
///
/// # Returns
///
/// - `bool` - `true` when listed by `rustup target list --installed`.
fn is_rustup_target_installed(triple: &str) -> bool {
    let Ok(output) = Command::new(ECO_CMD_RUSTUP)
        .args([ARG_TARGET_SUBCMD, ARG_LIST_SUBCMD, ARG_INSTALLED_FLAG])
        .output()
    else {
        return false;
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .any(|line: &str| line.trim() == triple)
}

/// Checks whether an external CLI executable is discoverable and runnable on the host `PATH`.
///
/// # Arguments
///
/// - `&str` - Executable binary name.
///
/// # Returns
///
/// - `bool` - `true` when the command can be spawned.
fn command_is_available(program: &str) -> bool {
    Command::new(program)
        .arg(ECO_ARG_PROBE_VERSION)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

/// Recursively finds the first regular file matching `ext` under `root_dir`.
///
/// # Arguments
///
/// - `&Path` - Directory to search.
/// - `&str` - Extension without leading dot.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching file path when found.
fn find_first_file_with_ext(root_dir: &Path, ext: &str) -> Option<PathBuf> {
    let Ok(entries) = fs::read_dir(root_dir) else {
        return None;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if path.is_dir() {
            if let Some(found) = find_first_file_with_ext(&path, ext) {
                return Some(found);
            }
        } else if path.extension().and_then(OsStr::to_str) == Some(ext) {
            return Some(path);
        }
    }
    None
}

/// Marks a generated shell wrapper script executable (`0o755`) on Unix hosts.
///
/// # Arguments
///
/// - `&Path` - Script file path.
///
/// # Returns
///
/// - `io::Result<()>` - Permission update outcome.
#[cfg(unix)]
fn mark_executable_if_unix(path: &Path) -> io::Result<()> {
    let perms: Permissions = Permissions::from_mode(UNIX_EXECUTABLE_MODE);
    fs::set_permissions(path, perms)
}

/// No-op executable permission helper on non-Unix hosts.
///
/// # Arguments
///
/// - `&Path` - Script file path.
///
/// # Returns
///
/// - `io::Result<()>` - Always `Ok(())`.
#[cfg(not(unix))]
fn mark_executable_if_unix(_path: &Path) -> io::Result<()> {
    Ok(())
}
