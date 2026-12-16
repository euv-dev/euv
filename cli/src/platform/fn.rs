use super::*;

/// Resolves the host's native `TargetArg`.
///
/// # Returns
///
/// - `TargetArg` - Host platform target argument.
#[must_use]
pub(crate) const fn host_native_target() -> TargetArg {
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

/// Returns the ecosystem `TargetCategory` for a concrete `TargetArg`.
///
/// # Arguments
///
/// - `TargetArg` - Concrete platform target.
///
/// # Returns
///
/// - `TargetCategory` - High-level ecosystem category.
#[must_use]
pub(crate) const fn category_for_target(target: TargetArg) -> TargetCategory {
    match target {
        TargetArg::Web => TargetCategory::Web,
        TargetArg::Macos | TargetArg::Windows | TargetArg::Linux | TargetArg::Desktop => {
            TargetCategory::Desktop
        }
        TargetArg::Android
        | TargetArg::Ios
        | TargetArg::IosSim
        | TargetArg::Ipad
        | TargetArg::IpadSim
        | TargetArg::Mobile
        | TargetArg::Apple => TargetCategory::Mobile,
        TargetArg::Tui | TargetArg::Cli | TargetArg::Terminal => TargetCategory::Terminal,
        TargetArg::Harmony | TargetArg::HarmonyPc | TargetArg::HarmonyAll => {
            TargetCategory::Harmony
        }
        TargetArg::Wearos
        | TargetArg::Watchos
        | TargetArg::HarmonyWearable
        | TargetArg::Vela
        | TargetArg::VivoWatch
        | TargetArg::OppoWatch
        | TargetArg::Garmin
        | TargetArg::Zeppos
        | TargetArg::Wearable
        | TargetArg::Wearables => TargetCategory::Wearable,
        TargetArg::Wechat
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
        | TargetArg::HarmonyAtomic
        | TargetArg::Miniapps => TargetCategory::MiniApp,
        TargetArg::Quickapp
        | TargetArg::QuickappAlliance
        | TargetArg::QuickappHuawei
        | TargetArg::Quickapps => TargetCategory::QuickApp,
        TargetArg::Native | TargetArg::All => TargetCategory::Desktop,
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
pub(crate) const fn target_triple_for_host(target: TargetArg) -> &'static str {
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
        | TargetArg::QuickappHuawei
        | TargetArg::Miniapps
        | TargetArg::Quickapps => TRIPLE_WEB,
        TargetArg::Android | TargetArg::Wearos | TargetArg::OppoWatch | TargetArg::Mobile => {
            TRIPLE_ANDROID
        }
        TargetArg::Ios | TargetArg::Ipad | TargetArg::Apple => TRIPLE_IOS,
        TargetArg::IosSim | TargetArg::IpadSim => TRIPLE_IOS_SIM,
        TargetArg::Watchos => TRIPLE_WATCHOS,
        TargetArg::Harmony
        | TargetArg::HarmonyPc
        | TargetArg::HarmonyWearable
        | TargetArg::HarmonyAtomic
        | TargetArg::HarmonyAll => TRIPLE_HARMONY,
        TargetArg::Vela | TargetArg::Garmin | TargetArg::Wearable | TargetArg::Wearables => {
            TRIPLE_VELA
        }
        TargetArg::Macos => HOST_MACOS_TRIPLE,
        TargetArg::Windows => HOST_WINDOWS_TRIPLE,
        TargetArg::Linux => HOST_LINUX_TRIPLE,
        TargetArg::Tui
        | TargetArg::Cli
        | TargetArg::Terminal
        | TargetArg::Desktop
        | TargetArg::Native
        | TargetArg::All => target_triple_for_host(host_native_target()),
    }
}

/// Returns the ordered list of all 36 production concrete targets expanded by `TargetArg::All`.
///
/// # Returns
///
/// - `Vec<TargetArg>` - Ordered 36 production targets.
#[must_use]
pub(crate) fn resolve_production_targets() -> Vec<TargetArg> {
    vec![
        TargetArg::Web,
        TargetArg::Android,
        TargetArg::Ios,
        TargetArg::Ipad,
        TargetArg::Macos,
        TargetArg::Windows,
        TargetArg::Linux,
        TargetArg::Tui,
        TargetArg::Cli,
        TargetArg::Wearos,
        TargetArg::Watchos,
        TargetArg::HarmonyWearable,
        TargetArg::Vela,
        TargetArg::VivoWatch,
        TargetArg::OppoWatch,
        TargetArg::Garmin,
        TargetArg::Zeppos,
        TargetArg::Wearable,
        TargetArg::Harmony,
        TargetArg::HarmonyPc,
        TargetArg::Wechat,
        TargetArg::Alipay,
        TargetArg::Douyin,
        TargetArg::Baidu,
        TargetArg::Qq,
        TargetArg::Kuaishou,
        TargetArg::Jd,
        TargetArg::Xhs,
        TargetArg::Dingtalk,
        TargetArg::Feishu,
        TargetArg::Taobao,
        TargetArg::Meituan,
        TargetArg::HarmonyAtomic,
        TargetArg::Quickapp,
        TargetArg::QuickappAlliance,
        TargetArg::QuickappHuawei,
    ]
}

/// Returns all 38 concrete euv targets including `ios-sim` and `ipad-sim` simulators.
///
/// # Returns
///
/// - `Vec<TargetArg>` - Ordered list of all 38 concrete platform targets.
#[must_use]
pub(crate) fn resolve_all_concrete_targets() -> Vec<TargetArg> {
    let mut targets: Vec<TargetArg> = Vec::with_capacity(38);
    targets.push(TargetArg::Web);
    targets.push(TargetArg::Android);
    targets.push(TargetArg::Ios);
    targets.push(TargetArg::IosSim);
    targets.push(TargetArg::Ipad);
    targets.push(TargetArg::IpadSim);
    targets.extend(resolve_production_targets().into_iter().skip(4));
    targets
}

/// Expands a single `TargetArg` (concrete target, `native`, or target group) into concrete targets.
///
/// # Arguments
///
/// - `TargetArg` - Target or target group selector.
///
/// # Returns
///
/// - `Vec<TargetArg>` - Expanded concrete targets in canonical order.
#[must_use]
pub(crate) fn expand_target_arg(target: TargetArg) -> Vec<TargetArg> {
    match target {
        TargetArg::All => resolve_production_targets(),
        TargetArg::Native => vec![host_native_target()],
        TargetArg::Desktop => vec![TargetArg::Macos, TargetArg::Windows, TargetArg::Linux],
        TargetArg::Mobile => vec![
            TargetArg::Android,
            TargetArg::Ios,
            TargetArg::Ipad,
            TargetArg::IosSim,
            TargetArg::IpadSim,
            TargetArg::Harmony,
        ],
        TargetArg::Apple => vec![
            TargetArg::Macos,
            TargetArg::Ios,
            TargetArg::Ipad,
            TargetArg::IosSim,
            TargetArg::IpadSim,
            TargetArg::Watchos,
        ],
        TargetArg::Terminal => vec![TargetArg::Tui, TargetArg::Cli],
        TargetArg::HarmonyAll => vec![
            TargetArg::Harmony,
            TargetArg::HarmonyPc,
            TargetArg::HarmonyWearable,
            TargetArg::HarmonyAtomic,
        ],
        TargetArg::Wearables => vec![
            TargetArg::Wearos,
            TargetArg::Watchos,
            TargetArg::HarmonyWearable,
            TargetArg::Vela,
            TargetArg::VivoWatch,
            TargetArg::OppoWatch,
            TargetArg::Garmin,
            TargetArg::Zeppos,
            TargetArg::Wearable,
        ],
        TargetArg::Miniapps => vec![
            TargetArg::Wechat,
            TargetArg::Alipay,
            TargetArg::Douyin,
            TargetArg::Baidu,
            TargetArg::Qq,
            TargetArg::Kuaishou,
            TargetArg::Jd,
            TargetArg::Xhs,
            TargetArg::Dingtalk,
            TargetArg::Feishu,
            TargetArg::Taobao,
            TargetArg::Meituan,
            TargetArg::HarmonyAtomic,
        ],
        TargetArg::Quickapps => vec![
            TargetArg::Quickapp,
            TargetArg::QuickappAlliance,
            TargetArg::QuickappHuawei,
        ],
        concrete => vec![concrete],
    }
}

/// Expands and deduplicates a slice of targets and groups while preserving first-seen order (defaults to `[Native]` when empty).
///
/// # Arguments
///
/// - `&[TargetArg]` - Requested targets or target groups.
///
/// # Returns
///
/// - `Vec<TargetArg>` - Deduplicated list of concrete platform targets.
#[must_use]
pub(crate) fn resolve_targets_dedup(targets: &[TargetArg]) -> Vec<TargetArg> {
    let input: Vec<TargetArg> = if targets.is_empty() {
        vec![TargetArg::Native]
    } else {
        targets.to_vec()
    };
    let mut resolved: Vec<TargetArg> = Vec::new();
    for selector in input.into_iter() {
        for concrete in expand_target_arg(selector).into_iter() {
            if !resolved.contains(&concrete) {
                resolved.push(concrete);
            }
        }
    }
    resolved
}

/// Returns the canonical `TargetSpec` list for a CLI `TargetArg` (concrete target, `Native`, `All`, or group).
///
/// # Arguments
///
/// - `TargetArg` - Requested platform, group, or `Native`/`All`.
///
/// # Returns
///
/// - `Vec<TargetSpec>` - Resolved platform target specifications (36 for `All`).
#[must_use]
pub(crate) fn resolve_target_specs(target: TargetArg) -> Vec<TargetSpec> {
    expand_target_arg(target)
        .into_iter()
        .map(spec_for_platform)
        .collect()
}

/// Returns deduplicated `TargetSpec` entries for multiple CLI targets and groups.
///
/// # Arguments
///
/// - `&[TargetArg]` - Requested targets or groups.
///
/// # Returns
///
/// - `Vec<TargetSpec>` - Ordered deduplicated target specifications.
#[must_use]
pub(crate) fn resolve_target_specs_many(targets: &[TargetArg]) -> Vec<TargetSpec> {
    resolve_targets_dedup(targets)
        .into_iter()
        .map(spec_for_platform)
        .collect()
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
pub(crate) fn spec_for_platform(target: TargetArg) -> TargetSpec {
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
        TargetArg::IosSim => (
            NAME_IOS_SIM,
            API_IOS_SIM,
            ARTIFACT_IOS_SIM,
            KIND_IOS_SIM,
            GPU_METAL,
        ),
        TargetArg::IpadSim => (
            NAME_IPAD_SIM,
            API_IPAD_SIM,
            ARTIFACT_IPAD_SIM,
            KIND_IPAD_SIM,
            GPU_METAL,
        ),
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
/// - `TargetArg` - Target platform (or `Native` / `All` / group).
/// - `RenderArg` - Default render pipeline mode.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildPlan>` - Resolved build plans for every selected target.
#[must_use]
pub(crate) fn resolve_build_plans(
    target: TargetArg,
    render: RenderArg,
    release: bool,
) -> Vec<BuildPlan> {
    resolve_build_plans_with_form_factor(target, HarmonyFormFactorArg::Phone, render, release)
}

/// Generates declarative cross-platform build plans for `target` with explicit HarmonyOS device form factor selection.
///
/// # Arguments
///
/// - `TargetArg` - Target platform (or `Native` / `All` / group).
/// - `HarmonyFormFactorArg` - Device form factor forwarded to HarmonyOS builds.
/// - `RenderArg` - Default render pipeline mode.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildPlan>` - Resolved build plans for every selected target.
#[must_use]
pub(crate) fn resolve_build_plans_with_form_factor(
    target: TargetArg,
    form_factor: HarmonyFormFactorArg,
    render: RenderArg,
    release: bool,
) -> Vec<BuildPlan> {
    resolve_build_plans_for_targets(&[target], form_factor, render, release)
}

/// Generates deduplicated declarative build plans for one or more targets and target groups.
///
/// # Arguments
///
/// - `&[TargetArg]` - Requested targets or groups.
/// - `HarmonyFormFactorArg` - Device form factor forwarded to HarmonyOS builds.
/// - `RenderArg` - Default render pipeline mode.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildPlan>` - Ordered deduplicated build plans.
#[must_use]
pub(crate) fn resolve_build_plans_for_targets(
    targets: &[TargetArg],
    form_factor: HarmonyFormFactorArg,
    render: RenderArg,
    release: bool,
) -> Vec<BuildPlan> {
    let specs: Vec<TargetSpec> = resolve_target_specs_many(targets);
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

/// Resolves native `euv` build and packaging steps for one `TargetSpec`.
///
/// # Arguments
///
/// - `&TargetSpec` - Target platform metadata.
/// - `HarmonyFormFactorArg` - Form factor when building HarmonyOS.
/// - `bool` - Whether release optimization is enabled.
///
/// # Returns
///
/// - `Vec<BuildStep>` - Ordered native build/packaging commands.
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
            BIN_EUV.to_string(),
            wp_args,
        )];
    }
    if name == NAME_ANDROID {
        let mut args: Vec<String> = vec![
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            NAME_ANDROID.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_ANDROID_DESC.to_string(),
            BIN_EUV.to_string(),
            args,
        )];
    }
    if name == NAME_IOS || name == NAME_IOS_SIM || name == NAME_IPAD || name == NAME_IPAD_SIM {
        let mut args: Vec<String> = vec![
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            name.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_APPLE_DESC.to_string(),
            BIN_EUV.to_string(),
            args,
        )];
    }
    if name == NAME_HARMONY || name == NAME_HARMONY_PC {
        let ff: &str = if name == NAME_HARMONY_PC {
            ARG_VALUE_PC
        } else {
            form_factor.as_str()
        };
        let mut args: Vec<String> = vec![
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            name.to_string(),
            ARG_FORM_FACTOR.to_string(),
            ff.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_HARMONY_DESC.to_string(),
            BIN_EUV.to_string(),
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
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            name.to_string(),
            ARG_VENDOR.to_string(),
            name.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_WEARABLE_DESC.to_string(),
            BIN_EUV.to_string(),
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
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            name.to_string(),
            ARG_VENDOR.to_string(),
            name.to_string(),
        ];
        if release {
            args.push(ARG_RELEASE.to_string());
        }
        return vec![BuildStep::new(
            STEP_PACKAGE_MINIAPP_DESC.to_string(),
            BIN_EUV.to_string(),
            args,
        )];
    }
    if name == NAME_QUICKAPP || name == NAME_QUICKAPP_ALLIANCE || name == NAME_QUICKAPP_HUAWEI {
        let mut args: Vec<String> = vec![
            ARG_BUILD.to_string(),
            ARG_TARGET.to_string(),
            name.to_string(),
        ];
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
            BIN_EUV.to_string(),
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

/// Queries every installed Rust target triple reported by `rustup target list --installed`.
///
/// # Returns
///
/// - `Vec<String>` - Every installed Rust target triple line in output order.
pub(crate) fn probe_installed_rust_targets() -> Vec<String> {
    match Command::new(BIN_RUSTUP)
        .args([ARG_TARGET_SUB, ARG_LIST, ARG_INSTALLED])
        .output()
    {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|line: &&str| !line.is_empty())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

/// Resolves the highest versioned Android NDK directory beneath `<android_home>/ndk/`.
///
/// # Arguments
///
/// - `&str` - Android SDK root directory path.
///
/// # Returns
///
/// - `Option<String>` - Path string of the latest discovered NDK directory, if present.
pub(crate) fn discover_android_ndk_under_sdk(android_home: &str) -> Option<String> {
    let ndk_parent: PathBuf = Path::new(android_home).join(DIR_NDK_SUBDIR);
    let mut candidates: Vec<PathBuf> = fs::read_dir(&ndk_parent)
        .ok()?
        .filter_map(|entry: io::Result<DirEntry>| entry.ok())
        .map(|entry: DirEntry| entry.path())
        .filter(|path: &PathBuf| path.is_dir())
        .collect();
    candidates.sort();
    candidates
        .pop()
        .map(|path: PathBuf| path.display().to_string())
}

/// Probes an external executable and returns its first non-empty stdout/stderr line, or `"missing"`.
///
/// # Arguments
///
/// - `&str` - Executable binary name or full path.
/// - `&[&str]` - Probe arguments.
///
/// # Returns
///
/// - `String` - Version/detail text or `"missing"`.
pub(crate) fn probe_host_tool(program: &str, args: &[&str]) -> String {
    match Command::new(program).args(args).output() {
        Ok(output) if output.status.success() => {
            let stdout_text: String = String::from_utf8_lossy(&output.stdout).into_owned();
            if let Some(first) = stdout_text
                .lines()
                .map(str::trim)
                .find(|line: &&str| !line.is_empty())
            {
                return first.to_string();
            }
            let stderr_text: String = String::from_utf8_lossy(&output.stderr).into_owned();
            stderr_text
                .lines()
                .map(str::trim)
                .find(|line: &&str| !line.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| STATUS_OK.to_string())
        }
        _ => STATUS_MISSING.to_string(),
    }
}

/// Records an available CLI tool in `map` when `probe_host_tool` succeeds.
///
/// # Arguments
///
/// - `&mut BTreeMap<String, String>` - Destination available-tools map.
/// - `&str` - Tool executable name.
/// - `&[&str]` - Probe arguments.
pub(crate) fn record_probe_tool(map: &mut BTreeMap<String, String>, program: &str, args: &[&str]) {
    let probed: String = probe_host_tool(program, args);
    if probed != STATUS_MISSING {
        let _: Option<String> = map.insert(program.to_string(), probed);
    }
}

/// Records an Android SDK tool checking `PATH` first and then `$ANDROID_HOME/<subdir>/`.
///
/// # Arguments
///
/// - `&mut BTreeMap<String, String>` - Destination available-tools map.
/// - `&str` - Tool binary base name (`adb`, `aapt2`, `d8`, `zipalign`, `apksigner`).
/// - `&str` - Android SDK subdirectory (`platform-tools` or `build-tools`).
/// - `Option<&str>` - Resolved `ANDROID_HOME` path, if configured.
pub(crate) fn record_android_sdk_tool(
    map: &mut BTreeMap<String, String>,
    tool_name: &str,
    sdk_subdir: &str,
    android_home: Option<&str>,
) {
    let on_path: String = probe_host_tool(tool_name, &[ARG_VERSION]);
    if on_path != STATUS_MISSING {
        let _: Option<String> = map.insert(tool_name.to_string(), on_path);
        return;
    }
    let Some(home) = android_home else {
        return;
    };
    let root: PathBuf = PathBuf::from(home).join(sdk_subdir);
    if sdk_subdir == DIR_PLATFORM_TOOLS {
        if let Some(found) = find_executable_in_dir(&root, tool_name) {
            let _: Option<String> = map.insert(tool_name.to_string(), found.display().to_string());
        }
        return;
    }
    if let Ok(entries) = fs::read_dir(&root) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|item: io::Result<DirEntry>| item.ok().map(|e: DirEntry| e.path()))
            .filter(|path: &PathBuf| path.is_dir())
            .collect();
        versions.sort();
        for dir in versions.into_iter().rev() {
            if let Some(found) = find_executable_in_dir(&dir, tool_name) {
                let _: Option<String> =
                    map.insert(tool_name.to_string(), found.display().to_string());
                return;
            }
        }
    }
}

/// Checks for `tool_name` (prioritizing `.exe`/`.cmd`/`.bat` on Windows hosts) inside `dir`.
///
/// # Arguments
///
/// - `&Path` - Directory to check.
/// - `&str` - Executable base name.
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing binary path if found.
pub(crate) fn find_executable_in_dir(dir: &Path, tool_name: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        for suffix in [MOBILE_WIN_EXE_EXT, MOBILE_WIN_CMD_EXT, MOBILE_WIN_BAT_EXT] {
            let with_ext: PathBuf = dir.join(format!("{tool_name}{suffix}"));
            if with_ext.is_file() {
                return Some(with_ext);
            }
        }
        let direct: PathBuf = dir.join(tool_name);
        if direct.is_file() {
            return Some(direct);
        }
        return None;
    }
    let direct: PathBuf = dir.join(tool_name);
    if direct.is_file() {
        return Some(direct);
    }
    for suffix in [MOBILE_WIN_EXE_EXT, MOBILE_WIN_CMD_EXT, MOBILE_WIN_BAT_EXT] {
        let with_ext: PathBuf = dir.join(format!("{tool_name}{suffix}"));
        if with_ext.is_file() {
            return Some(with_ext);
        }
    }
    None
}

/// Returns the first non-empty environment variable value among `keys`.
///
/// # Arguments
///
/// - `&[&str]` - Candidate environment variable names.
///
/// # Returns
///
/// - `Option<String>` - First non-empty value if set.
pub(crate) fn resolve_first_env(keys: &[&str]) -> Option<String> {
    for key in keys.iter() {
        if let Ok(val) = env::var(key)
            && !val.trim().is_empty()
        {
            return Some(val);
        }
    }
    None
}

/// Validates that a CLI path component contains only safe ASCII filename characters (`[A-Za-z0-9._-]`) with zero path traversal.
///
/// # Arguments
///
/// - `&str` - Candidate identifier segment.
/// - `&str` - Error prefix message included on failure.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when safe, or `ErrorKind::InvalidInput`.
pub(crate) fn validate_safe_identifier(ident: &str, err_prefix: &str) -> io::Result<()> {
    let all_allowed: bool = ident.bytes().all(|byte: u8| {
        byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' || byte == b'.'
    });
    if ident.is_empty()
        || ident == "."
        || ident == ".."
        || ident.contains("..")
        || ident.contains('/')
        || ident.contains('\\')
        || !all_allowed
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{err_prefix}: `{ident}`"),
        ));
    }
    Ok(())
}

/// Parses an `http://host[:port][/prefix]` base URL into `(host_port, base_path_prefix)`.
///
/// # Arguments
///
/// - `&str` - Raw HTTP URL string.
/// - `&str` - Error prefix message included on failure.
///
/// # Returns
///
/// - `io::Result<(String, String)>` - Socket address target and path prefix.
pub(crate) fn parse_http_url_authority(
    base_url: &str,
    err_prefix: &str,
) -> io::Result<(String, String)> {
    let trimmed: &str = base_url.trim().trim_end_matches('/');
    let Some(rest) = trimmed.strip_prefix("http://") else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{err_prefix}: `{base_url}`"),
        ));
    };
    let (authority, prefix): (&str, &str) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    if authority.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{err_prefix}: `{base_url}`"),
        ));
    }
    let host_port: String = if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:80")
    };
    Ok((host_port, prefix.to_string()))
}
