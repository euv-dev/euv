use super::*;

/// Canonical string helpers for `TargetCategory`.
impl TargetCategory {
    /// Returns the canonical lowercase label for this ecosystem category.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase category string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Web => CATEGORY_WEB,
            Self::Desktop => CATEGORY_DESKTOP,
            Self::Mobile => CATEGORY_MOBILE,
            Self::Terminal => CATEGORY_TERMINAL,
            Self::Harmony => CATEGORY_HARMONY,
            Self::Wearable => CATEGORY_WEARABLE,
            Self::MiniApp => CATEGORY_MINIAPP,
            Self::QuickApp => CATEGORY_QUICKAPP,
        }
    }
}

/// Host capability detection and per-target readiness evaluation on `HostCapabilityProbe`.
impl HostCapabilityProbe {
    /// Detects the active host OS, installed Rust targets, SDK environment variables, and external build tools.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated host capability snapshot.
    #[must_use]
    pub fn detect() -> Self {
        let host_os: String = env::consts::OS.to_string();
        let host_arch: String = env::consts::ARCH.to_string();
        let installed_triples: Vec<String> = probe_installed_rust_targets();
        let mut env_sdks: BTreeMap<String, String> = BTreeMap::new();
        if let Some(android_home) = resolve_first_env(&[ENV_ANDROID_HOME, ENV_ANDROID_SDK_ROOT]) {
            let _: Option<String> = env_sdks.insert(ENV_ANDROID_HOME.to_string(), android_home);
        }
        let discovered_ndk: Option<String> =
            resolve_first_env(&[ENV_ANDROID_NDK, ENV_ANDROID_NDK_LATEST_HOME]).or_else(|| {
                env_sdks
                    .get(ENV_ANDROID_HOME)
                    .and_then(|sdk: &String| discover_android_ndk_under_sdk(sdk))
            });
        if let Some(android_ndk) = discovered_ndk {
            let _: Option<String> = env_sdks.insert(ENV_ANDROID_NDK.to_string(), android_ndk);
        }
        if let Some(ohos_sdk) = resolve_first_env(&[ENV_OHOS_SDK, ENV_DEVECO_SDK]) {
            let _: Option<String> = env_sdks.insert(ENV_OHOS_SDK.to_string(), ohos_sdk);
        }
        let mut available_tools: BTreeMap<String, String> = BTreeMap::new();
        record_probe_tool(&mut available_tools, BIN_RUSTC, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_CARGO, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_RUSTUP, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_WASM_BINDGEN, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_WASM_OPT, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_WASM_PACK, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_CARGO_NDK, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_JAVA, &[ARG_SHORT_VERSION]);
        record_probe_tool(&mut available_tools, BIN_JAVAC, &[ARG_SHORT_VERSION]);
        record_probe_tool(&mut available_tools, BIN_XCRUN, &[ARG_SHOW_SDK]);
        record_probe_tool(&mut available_tools, BIN_XCODEBUILD, &[ARG_SHORT_VERSION]);
        record_probe_tool(&mut available_tools, BIN_CODESIGN, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_HVIGORW, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_HDC, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_CRATE_CLI, &[ARG_VERSION]);
        record_probe_tool(&mut available_tools, BIN_NODE, &[ARG_VERSION]);
        let simctl_out: String = probe_host_tool(BIN_XCRUN, &[ARG_SIMCTL, ARG_HELP]);
        if simctl_out != STATUS_MISSING {
            let _: Option<String> =
                available_tools.insert(TOOL_KEY_SIMCTL.to_string(), STATUS_OK.to_string());
        }
        let android_home_ref: Option<&str> = env_sdks.get(ENV_ANDROID_HOME).map(String::as_str);
        record_android_sdk_tool(
            &mut available_tools,
            BIN_ADB,
            DIR_PLATFORM_TOOLS,
            android_home_ref,
        );
        for bt_tool in [BIN_AAPT2, BIN_D8, BIN_ZIPALIGN, BIN_APKSIGNER].iter() {
            record_android_sdk_tool(
                &mut available_tools,
                bt_tool,
                DIR_BUILD_TOOLS,
                android_home_ref,
            );
        }
        Self::new(
            host_os,
            host_arch,
            installed_triples,
            available_tools,
            env_sdks,
        )
    }

    /// Returns `true` when `triple` is installed in this capability snapshot.
    ///
    /// # Arguments
    ///
    /// - `&str` - Rust compiler target triple.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the target triple is present.
    #[must_use]
    pub fn has_triple(&self, triple: &str) -> bool {
        self.get_installed_triples()
            .iter()
            .any(|installed: &String| installed == triple)
    }

    /// Returns `true` when tool `name` was detected in this capability snapshot.
    ///
    /// # Arguments
    ///
    /// - `&str` - Tool key name.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the tool is available.
    #[must_use]
    pub fn has_tool(&self, name: &str) -> bool {
        self.get_available_tools().contains_key(name)
    }

    /// Returns `true` when SDK environment key `name` was detected in this snapshot.
    ///
    /// # Arguments
    ///
    /// - `&str` - SDK key name (e.g. `ANDROID_NDK_HOME`).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the SDK path is configured.
    #[must_use]
    pub fn has_sdk(&self, name: &str) -> bool {
        self.get_env_sdks().contains_key(name)
    }

    /// Evaluates build readiness, missing prerequisites, and install hints for one concrete `target`.
    ///
    /// # Arguments
    ///
    /// - `TargetArg` - Concrete platform target.
    ///
    /// # Returns
    ///
    /// - `TargetCapability` - Detailed readiness report for `target`.
    #[must_use]
    pub fn probe_target(&self, target: TargetArg) -> TargetCapability {
        let concrete: TargetArg = if target == TargetArg::Native || target.is_group() {
            host_native_target()
        } else {
            target
        };
        let spec: TargetSpec = spec_for_platform(concrete);
        let triple: String = spec.get_rust_triple().clone();
        let category: TargetCategory = category_for_target(concrete);
        let host_os: &str = self.get_host_os().as_str();
        let mut missing: Vec<String> = Vec::new();
        let mut hints: Vec<String> = Vec::new();
        let host_supported: bool = match concrete {
            TargetArg::Macos
            | TargetArg::Ios
            | TargetArg::IosSim
            | TargetArg::Ipad
            | TargetArg::IpadSim
            | TargetArg::Watchos => host_os == HOST_OS_MACOS,
            TargetArg::Windows => host_os == HOST_OS_WINDOWS,
            TargetArg::Linux => host_os == HOST_OS_LINUX,
            _ => true,
        };
        if !host_supported {
            match concrete {
                TargetArg::Macos
                | TargetArg::Ios
                | TargetArg::IosSim
                | TargetArg::Ipad
                | TargetArg::IpadSim
                | TargetArg::Watchos => {
                    missing.push(HOST_OS_MACOS.to_string());
                    hints.push(HINT_MACOS_HOST_ONLY.to_string());
                }
                TargetArg::Windows => {
                    missing.push(HOST_OS_WINDOWS.to_string());
                    hints.push(HINT_WINDOWS_HOST_ONLY.to_string());
                }
                TargetArg::Linux => {
                    missing.push(HOST_OS_LINUX.to_string());
                    hints.push(HINT_LINUX_HOST_ONLY.to_string());
                }
                _ => {}
            }
        }
        if !self.has_triple(&triple) {
            missing.push(triple.clone());
            hints.push(format!("rustup target add {triple}"));
        }
        match concrete {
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
            | TargetArg::QuickappHuawei => {
                if !self.has_tool(BIN_WASM_BINDGEN) && !self.has_tool(BIN_WASM_PACK) {
                    missing.push(BIN_WASM_BINDGEN.to_string());
                    hints.push(HINT_INSTALL_WASM_BINDGEN.to_string());
                }
            }
            TargetArg::Android | TargetArg::Wearos | TargetArg::OppoWatch => {
                if !self.has_sdk(ENV_ANDROID_NDK) {
                    missing.push(ENV_ANDROID_NDK.to_string());
                    hints.push(HINT_INSTALL_ANDROID_NDK.to_string());
                }
                let android_tools: [&str; 5] =
                    [BIN_JAVAC, BIN_AAPT2, BIN_D8, BIN_ZIPALIGN, BIN_APKSIGNER];
                let mut added_bt_hint: bool = false;
                for tool in android_tools.iter() {
                    if !self.has_tool(tool) {
                        missing.push((*tool).to_string());
                        if !added_bt_hint {
                            hints.push(HINT_INSTALL_ANDROID_BUILD_TOOLS.to_string());
                            added_bt_hint = true;
                        }
                    }
                }
            }
            TargetArg::Ios
            | TargetArg::IosSim
            | TargetArg::Ipad
            | TargetArg::IpadSim
            | TargetArg::Watchos => {
                if host_supported && !self.has_tool(BIN_XCRUN) {
                    missing.push(BIN_XCRUN.to_string());
                    hints.push(HINT_INSTALL_XCODE.to_string());
                }
            }
            TargetArg::Harmony
            | TargetArg::HarmonyPc
            | TargetArg::HarmonyWearable
            | TargetArg::HarmonyAtomic
                if !self.has_sdk(ENV_OHOS_SDK) =>
            {
                missing.push(ENV_OHOS_SDK.to_string());
                hints.push(HINT_INSTALL_OHOS_SDK.to_string());
            }
            _ => {}
        }
        let ready: bool = host_supported && missing.is_empty();
        TargetCapability::new(
            spec.get_name().clone(),
            triple,
            category.as_str().to_string(),
            host_supported,
            ready,
            missing,
            hints,
        )
    }

    /// Evaluates readiness across a deduplicated list of requested targets and groups.
    ///
    /// # Arguments
    ///
    /// - `&[TargetArg]` - Requested targets or groups.
    ///
    /// # Returns
    ///
    /// - `Vec<TargetCapability>` - Per-target readiness reports in deterministic order.
    #[must_use]
    pub fn probe_targets(&self, targets: &[TargetArg]) -> Vec<TargetCapability> {
        let concrete: Vec<TargetArg> = resolve_targets_dedup(targets);
        concrete
            .into_iter()
            .map(|item: TargetArg| self.probe_target(item))
            .collect()
    }

    /// Evaluates readiness across all 38 concrete euv targets (36 production + `ios-sim` / `ipad-sim`).
    ///
    /// # Returns
    ///
    /// - `Vec<TargetCapability>` - Complete readiness matrix.
    #[must_use]
    pub fn probe_all(&self) -> Vec<TargetCapability> {
        let concrete: Vec<TargetArg> = resolve_all_concrete_targets();
        concrete
            .into_iter()
            .map(|item: TargetArg| self.probe_target(item))
            .collect()
    }

    /// Partitions requested targets into `(ready_targets, skipped_capabilities)` for `--skip-unavailable`.
    ///
    /// # Arguments
    ///
    /// - `&[TargetArg]` - Requested targets or target groups.
    ///
    /// # Returns
    ///
    /// - `(Vec<TargetArg>, Vec<TargetCapability>)` - Buildable targets paired with skipped capability reports.
    #[must_use]
    pub fn filter_buildable(
        &self,
        targets: &[TargetArg],
    ) -> (Vec<TargetArg>, Vec<TargetCapability>) {
        let concrete: Vec<TargetArg> = resolve_targets_dedup(targets);
        let mut ready: Vec<TargetArg> = Vec::new();
        let mut skipped: Vec<TargetCapability> = Vec::new();
        for item in concrete.into_iter() {
            let cap: TargetCapability = self.probe_target(item);
            if cap.get_ready() {
                ready.push(item);
            } else {
                skipped.push(cap);
            }
        }
        (ready, skipped)
    }

    /// Returns deduplicated missing `rustup` target triples supported on this host OS for `euv doctor --fix`.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered list of installable missing target triples.
    #[must_use]
    pub fn missing_installable_triples(&self) -> Vec<String> {
        let mut missing_triples: Vec<String> = Vec::new();
        for cap in self.probe_all().into_iter() {
            if !cap.get_host_supported() {
                continue;
            }
            let triple: &String = cap.get_triple();
            if !self.has_triple(triple) && !missing_triples.contains(triple) {
                missing_triples.push(triple.clone());
            }
        }
        missing_triples
    }
}
