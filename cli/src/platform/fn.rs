use super::*;

/// Resolves the host's native `TargetArg`.
///
/// # Returns
///
/// - `TargetArg` - Host platform target argument.
#[must_use]
pub const fn host_native_target() -> TargetArg {
    if cfg!(target_os = "macos") {
        TargetArg::Macos
    } else if cfg!(target_os = "windows") {
        TargetArg::Windows
    } else if cfg!(target_os = "linux") {
        TargetArg::Linux
    } else if cfg!(target_os = "ios") {
        TargetArg::Ios
    } else if cfg!(target_os = "android") {
        TargetArg::Android
    } else {
        TargetArg::Web
    }
}

/// Resolves the preferred Rust target triple for `target`, adapting native desktop triples to host CPU architecture.
///
/// # Arguments
///
/// - `TargetArg` - Concrete platform target.
///
/// # Returns
///
/// - `&'static str` - Host-aware Rust target triple.
#[must_use]
pub const fn target_triple_for_host(target: TargetArg) -> &'static str {
    match target {
        TargetArg::Web
        | TargetArg::VivoWatch
        | TargetArg::Zeppos
        | TargetArg::Wechat
        | TargetArg::Alipay
        | TargetArg::Douyin
        | TargetArg::Baidu
        | TargetArg::Qq
        | TargetArg::Kuaishou
        | TargetArg::Jd
        | TargetArg::Xhs
        | TargetArg::Dingtalk
        | TargetArg::Feishu
        | TargetArg::Taobao
        | TargetArg::Meituan
        | TargetArg::Quickapp
        | TargetArg::QuickappAlliance
        | TargetArg::QuickappHuawei => TRIPLE_WEB,
        TargetArg::Android | TargetArg::Wearos | TargetArg::OppoWatch => TRIPLE_ANDROID,
        TargetArg::Ios | TargetArg::Ipad => TRIPLE_IOS,
        TargetArg::Watchos => TRIPLE_WATCHOS,
        TargetArg::Harmony
        | TargetArg::HarmonyPc
        | TargetArg::HarmonyWearable
        | TargetArg::HarmonyAtomic => TRIPLE_HARMONY,
        TargetArg::Vela | TargetArg::Garmin | TargetArg::Wearable => TRIPLE_VELA,
        TargetArg::Macos => HOST_MACOS_TRIPLE,
        TargetArg::Windows => HOST_WINDOWS_TRIPLE,
        TargetArg::Linux => HOST_LINUX_TRIPLE,
        TargetArg::Tui | TargetArg::Cli | TargetArg::Native | TargetArg::All => {
            target_triple_for_host(host_native_target())
        }
    }
}

/// Returns the canonical `TargetSpec` list for a CLI `TargetArg`.
///
/// # Arguments
///
/// - `TargetArg` - Requested platform or `Native`/`All`.
///
/// # Returns
///
/// - `Vec<TargetSpec>` - One or all 27 resolved platform target specifications.
#[must_use]
pub fn resolve_target_specs(target: TargetArg) -> Vec<TargetSpec> {
    match target {
        TargetArg::All => vec![
            spec_for_platform(TargetArg::Web),
            spec_for_platform(TargetArg::Android),
            spec_for_platform(TargetArg::Ios),
            spec_for_platform(TargetArg::Ipad),
            spec_for_platform(TargetArg::Macos),
            spec_for_platform(TargetArg::Windows),
            spec_for_platform(TargetArg::Linux),
            spec_for_platform(TargetArg::Tui),
            spec_for_platform(TargetArg::Cli),
            spec_for_platform(TargetArg::Wearos),
            spec_for_platform(TargetArg::Watchos),
            spec_for_platform(TargetArg::HarmonyWearable),
            spec_for_platform(TargetArg::Vela),
            spec_for_platform(TargetArg::VivoWatch),
            spec_for_platform(TargetArg::OppoWatch),
            spec_for_platform(TargetArg::Garmin),
            spec_for_platform(TargetArg::Zeppos),
            spec_for_platform(TargetArg::Wearable),
            spec_for_platform(TargetArg::Harmony),
            spec_for_platform(TargetArg::HarmonyPc),
            spec_for_platform(TargetArg::Wechat),
            spec_for_platform(TargetArg::Alipay),
            spec_for_platform(TargetArg::Douyin),
            spec_for_platform(TargetArg::Baidu),
            spec_for_platform(TargetArg::Qq),
            spec_for_platform(TargetArg::Kuaishou),
            spec_for_platform(TargetArg::Jd),
            spec_for_platform(TargetArg::Xhs),
            spec_for_platform(TargetArg::Dingtalk),
            spec_for_platform(TargetArg::Feishu),
            spec_for_platform(TargetArg::Taobao),
            spec_for_platform(TargetArg::Meituan),
            spec_for_platform(TargetArg::HarmonyAtomic),
            spec_for_platform(TargetArg::Quickapp),
            spec_for_platform(TargetArg::QuickappAlliance),
            spec_for_platform(TargetArg::QuickappHuawei),
        ],
        TargetArg::Native => vec![spec_for_platform(host_native_target())],
        other => vec![spec_for_platform(other)],
    }
}

/// Returns the `TargetSpec` for a single concrete platform target.
///
/// # Arguments
///
/// - `TargetArg` - Concrete platform target.
///
/// # Returns
///
/// - `TargetSpec` - Platform specification with triple, system APIs, and GPU backend.
#[must_use]
pub fn spec_for_platform(target: TargetArg) -> TargetSpec {
    let triple: &str = target_triple_for_host(target);
    let core_kind_opt: Option<(&str, &str, &str, PlatformKind)> = match target {
        TargetArg::Web => Some((NAME_WEB, API_WEB, ARTIFACT_WEB, PlatformKind::Web)),
        TargetArg::Android => Some((
            NAME_ANDROID,
            API_ANDROID,
            ARTIFACT_ANDROID,
            PlatformKind::Android,
        )),
        TargetArg::Ios => Some((NAME_IOS, API_IOS, ARTIFACT_IOS, PlatformKind::Ios)),
        TargetArg::Ipad => Some((NAME_IPAD, API_IPAD, ARTIFACT_IPAD, PlatformKind::IpadOs)),
        TargetArg::Macos => Some((NAME_MACOS, API_MACOS, ARTIFACT_MACOS, PlatformKind::MacOs)),
        TargetArg::Windows => Some((
            NAME_WINDOWS,
            API_WINDOWS,
            ARTIFACT_WINDOWS,
            PlatformKind::Windows,
        )),
        TargetArg::Linux => Some((NAME_LINUX, API_LINUX, ARTIFACT_LINUX, PlatformKind::Linux)),
        TargetArg::Native | TargetArg::All => return spec_for_platform(host_native_target()),
        _ => None,
    };
    if let Some((name, api, artifact, kind)) = core_kind_opt {
        let caps: PlatformCapabilities = PlatformCapabilities::for_platform(kind);
        let gpu: GraphicsBackend =
            Renderer::new(kind, caps, 1, 1, RenderConfig::hardware()).get_active_backend();
        return TargetSpec::new(
            name.to_string(),
            triple.to_string(),
            api.to_string(),
            artifact.to_string(),
            format!("{kind:?}"),
            format!("{gpu:?}"),
        );
    }
    let (name, api, artifact, kind_label, gpu_label): (&str, &str, &str, &str, &str) = match target
    {
        TargetArg::Tui => (NAME_TUI, API_TUI, ARTIFACT_TUI, KIND_TUI, GPU_TERMINAL),
        TargetArg::Cli => (NAME_CLI, API_CLI, ARTIFACT_CLI, KIND_CLI, GPU_TERMINAL),
        TargetArg::Wearos => (
            NAME_WEAROS,
            API_WEAROS,
            ARTIFACT_WEAROS,
            KIND_WEAROS,
            GPU_GLES3,
        ),
        TargetArg::Watchos => (
            NAME_WATCHOS,
            API_WATCHOS,
            ARTIFACT_WATCHOS,
            KIND_WATCHOS,
            GPU_METAL,
        ),
        TargetArg::HarmonyWearable => (
            NAME_HARMONY_WEARABLE,
            API_HARMONY_WEARABLE,
            ARTIFACT_HARMONY_WEARABLE,
            KIND_HARMONY_WEARABLE,
            GPU_GLES3,
        ),
        TargetArg::Vela => (NAME_VELA, API_VELA, ARTIFACT_VELA, KIND_VELA, GPU_SOFTWARE),
        TargetArg::VivoWatch => (
            NAME_VIVO_WATCH,
            API_VIVO_WATCH,
            ARTIFACT_VIVO_WATCH,
            KIND_VIVO_WATCH,
            GPU_SOFTWARE,
        ),
        TargetArg::OppoWatch => (
            NAME_OPPO_WATCH,
            API_OPPO_WATCH,
            ARTIFACT_OPPO_WATCH,
            KIND_OPPO_WATCH,
            GPU_GLES3,
        ),
        TargetArg::Garmin => (
            NAME_GARMIN,
            API_GARMIN,
            ARTIFACT_GARMIN,
            KIND_GARMIN,
            GPU_SOFTWARE,
        ),
        TargetArg::Zeppos => (
            NAME_ZEPPOS,
            API_ZEPPOS,
            ARTIFACT_ZEPPOS,
            KIND_ZEPPOS,
            GPU_SOFTWARE,
        ),
        TargetArg::Wearable => (
            NAME_WEARABLE,
            API_WEARABLE,
            ARTIFACT_WEARABLE,
            KIND_WEARABLE,
            GPU_SOFTWARE,
        ),
        TargetArg::Harmony => (
            NAME_HARMONY,
            API_HARMONY,
            ARTIFACT_HARMONY,
            KIND_HARMONY,
            GPU_GLES3,
        ),
        TargetArg::HarmonyPc => (
            NAME_HARMONY_PC,
            API_HARMONY_PC,
            ARTIFACT_HARMONY_PC,
            KIND_HARMONY_PC,
            GPU_GLES3,
        ),
        TargetArg::Wechat => (
            NAME_WECHAT,
            API_WECHAT,
            ARTIFACT_WECHAT,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Alipay => (
            NAME_ALIPAY,
            API_ALIPAY,
            ARTIFACT_ALIPAY,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Douyin => (
            NAME_DOUYIN,
            API_DOUYIN,
            ARTIFACT_DOUYIN,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Baidu => (
            NAME_BAIDU,
            API_BAIDU,
            ARTIFACT_BAIDU,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Qq => (NAME_QQ, API_QQ, ARTIFACT_QQ, KIND_MINIAPP, GPU_WEBGL2),
        TargetArg::Kuaishou => (
            NAME_KUAISHOU,
            API_KUAISHOU,
            ARTIFACT_KUAISHOU,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Jd => (NAME_JD, API_JD, ARTIFACT_JD, KIND_MINIAPP, GPU_WEBGL2),
        TargetArg::Xhs => (NAME_XHS, API_XHS, ARTIFACT_XHS, KIND_MINIAPP, GPU_WEBGL2),
        TargetArg::Dingtalk => (
            NAME_DINGTALK,
            API_DINGTALK,
            ARTIFACT_DINGTALK,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Feishu => (
            NAME_FEISHU,
            API_FEISHU,
            ARTIFACT_FEISHU,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Taobao => (
            NAME_TAOBAO,
            API_TAOBAO,
            ARTIFACT_TAOBAO,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::Meituan => (
            NAME_MEITUAN,
            API_MEITUAN,
            ARTIFACT_MEITUAN,
            KIND_MINIAPP,
            GPU_WEBGL2,
        ),
        TargetArg::HarmonyAtomic => (
            NAME_HARMONY_ATOMIC,
            API_HARMONY_ATOMIC,
            ARTIFACT_HARMONY_ATOMIC,
            KIND_MINIAPP,
            GPU_GLES3,
        ),
        TargetArg::Quickapp => (
            NAME_QUICKAPP,
            API_QUICKAPP,
            ARTIFACT_QUICKAPP,
            KIND_QUICKAPP,
            GPU_WEBGL2,
        ),
        TargetArg::QuickappAlliance => (
            NAME_QUICKAPP_ALLIANCE,
            API_QUICKAPP_ALLIANCE,
            ARTIFACT_QUICKAPP_ALLIANCE,
            KIND_QUICKAPP,
            GPU_WEBGL2,
        ),
        TargetArg::QuickappHuawei => (
            NAME_QUICKAPP_HUAWEI,
            API_QUICKAPP_HUAWEI,
            ARTIFACT_QUICKAPP_HUAWEI,
            KIND_QUICKAPP,
            GPU_WEBGL2,
        ),
        _ => (
            NAME_LINUX,
            API_LINUX,
            ARTIFACT_LINUX,
            KIND_CLI,
            GPU_SOFTWARE,
        ),
    };
    TargetSpec::new(
        name.to_string(),
        triple.to_string(),
        api.to_string(),
        artifact.to_string(),
        kind_label.to_string(),
        gpu_label.to_string(),
    )
}

/// Generates declarative cross-platform build plans for `target` using the default phone form factor for HarmonyOS.
///
/// # Arguments
///
/// - `TargetArg` - Target platform (or `Native` / `All`).
/// - `RenderArg` - Default render pipeline mode.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildPlan>` - Resolved build plans for every selected target.
#[must_use]
pub fn resolve_build_plans(target: TargetArg, render: RenderArg, release: bool) -> Vec<BuildPlan> {
    resolve_build_plans_with_form_factor(target, HarmonyFormFactorArg::Phone, render, release)
}

/// Generates declarative cross-platform build plans for `target` with explicit HarmonyOS device form factor selection.
///
/// # Arguments
///
/// - `TargetArg` - Target platform (or `Native` / `All`).
/// - `HarmonyFormFactorArg` - Device form factor forwarded to HarmonyOS builds.
/// - `RenderArg` - Default render pipeline mode.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildPlan>` - Resolved build plans for every selected target.
#[must_use]
pub fn resolve_build_plans_with_form_factor(
    target: TargetArg,
    form_factor: HarmonyFormFactorArg,
    render: RenderArg,
    release: bool,
) -> Vec<BuildPlan> {
    let specs: Vec<TargetSpec> = resolve_target_specs(target);
    let mode: RenderMode = render.to_render_mode();
    let mode_label: String = format!("{mode:?}");
    specs
        .into_iter()
        .map(|spec: TargetSpec| {
            let steps: Vec<BuildStep> = build_steps_for_target_spec(&spec, form_factor, release);
            BuildPlan::new(spec, mode_label.clone(), release, steps)
        })
        .collect()
}

/// Resolves concrete build and packaging steps for one `TargetSpec`.
///
/// # Arguments
///
/// - `&TargetSpec` - Target platform metadata.
/// - `HarmonyFormFactorArg` - Form factor when building HarmonyOS.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildStep>` - Ordered build/packaging commands.
fn build_steps_for_target_spec(
    spec: &TargetSpec,
    form_factor: HarmonyFormFactorArg,
    release: bool,
) -> Vec<BuildStep> {
    let name: &str = spec.get_name().as_str();
    if name == NAME_WEB {
        let mut wp_args: Vec<String> = vec![
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            ARG_TARGET_WEB.to_string(),
            ARG_OUT_DIR.to_string(),
            OUT_DIR_WEB.to_string(),
        ];
        if release {
            wp_args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_DESC.to_string(),
            BIN_WASM_PACK.to_string(),
            wp_args,
        )];
    }
    if name == NAME_HARMONY || name == NAME_HARMONY_PC {
        let ff: &str = if name == NAME_HARMONY_PC {
            ARG_VALUE_PC
        } else {
            form_factor.as_str()
        };
        let mut args: Vec<String> = vec![
            SCRIPT_BUILD_HARMONY.to_string(),
            ARG_FORM_FACTOR.to_string(),
            ff.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_HARMONY_DESC.to_string(),
            BIN_BASH.to_string(),
            args,
        )];
    }
    if name == NAME_WEAROS
        || name == NAME_WATCHOS
        || name == NAME_HARMONY_WEARABLE
        || name == NAME_VELA
        || name == NAME_VIVO_WATCH
        || name == NAME_OPPO_WATCH
        || name == NAME_GARMIN
        || name == NAME_ZEPPOS
        || name == NAME_WEARABLE
    {
        let mut args: Vec<String> = vec![
            SCRIPT_BUILD_WEARABLE.to_string(),
            ARG_VENDOR.to_string(),
            name.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_WEARABLE_DESC.to_string(),
            BIN_BASH.to_string(),
            args,
        )];
    }
    if name == NAME_WECHAT
        || name == NAME_ALIPAY
        || name == NAME_DOUYIN
        || name == NAME_BAIDU
        || name == NAME_QQ
        || name == NAME_KUAISHOU
        || name == NAME_JD
        || name == NAME_XHS
        || name == NAME_DINGTALK
        || name == NAME_FEISHU
        || name == NAME_TAOBAO
        || name == NAME_MEITUAN
        || name == NAME_HARMONY_ATOMIC
    {
        let mut args: Vec<String> = vec![
            SCRIPT_BUILD_MINIAPP.to_string(),
            ARG_VENDOR.to_string(),
            name.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_MINIAPP_DESC.to_string(),
            BIN_BASH.to_string(),
            args,
        )];
    }
    if name == NAME_QUICKAPP || name == NAME_QUICKAPP_ALLIANCE || name == NAME_QUICKAPP_HUAWEI {
        let mut args: Vec<String> = vec![SCRIPT_BUILD_QUICKAPP.to_string()];
        if name == NAME_QUICKAPP_ALLIANCE {
            args.push(ARG_VENDOR.to_string());
            args.push(ARG_VALUE_ALLIANCE.to_string());
        } else if name == NAME_QUICKAPP_HUAWEI {
            args.push(ARG_VENDOR.to_string());
            args.push(ARG_VALUE_HUAWEI.to_string());
        }
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_QUICKAPP_DESC.to_string(),
            BIN_BASH.to_string(),
            args,
        )];
    }
    let mut cargo_args: Vec<String> = vec![
        ARG_BUILD.to_string(),
        ARG_TARGET.to_string(),
        spec.get_rust_triple().clone(),
    ];
    if release {
        cargo_args.push(ARG_RELEASE.to_string());
    }
    vec![BuildStep::new(
        STEP_COMPILE_DESC.to_string(),
        BIN_CARGO.to_string(),
        cargo_args,
    )]
}
