use super::*;

fn create_temp_workspace(label: &str, version: &str) -> PathBuf {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!(
        "euv-builder-mobile-{label}-{}-{stamp}",
        process::id()
    ));
    let _: io::Result<()> = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("showcase")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        format!("[workspace.package]\nversion = \"{version}\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    root
}

fn assert_default_profiles_disable_incremental(cargo_toml: &str) {
    let profiles: Vec<&str> = cargo_toml.split("[profile.").skip(1).collect();
    assert_eq!(profiles.len(), 2);
    for profile in profiles {
        let (name, body): (&str, &str) = profile.split_once(']').unwrap();
        assert!(name == "dev" || name == "release");
        assert!(
            body.lines()
                .any(|line: &str| line.trim() == "incremental = false"),
            "{name} profile must disable incremental compilation: {body}"
        );
    }
}

fn write_empty_zip(zip_path: &Path) {
    let mut eocd: Vec<u8> = Vec::with_capacity(22);
    eocd.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u32.to_le_bytes());
    eocd.extend_from_slice(&0u32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    fs::write(zip_path, eocd).unwrap();
}

#[test]
fn android_ndk_host_tag_abi_parsing_and_linker_fallback() {
    assert_eq!(resolve_android_ndk_host_tag("macos"), "darwin-x86_64");
    assert_eq!(resolve_android_ndk_host_tag("linux"), "linux-x86_64");
    assert_eq!(resolve_android_ndk_host_tag("windows"), "windows-x86_64");
    assert_eq!(
        parse_android_abi("arm64-v8a").unwrap(),
        AndroidAbi::Arm64V8a
    );
    assert_eq!(parse_android_abi("arm64").unwrap(), AndroidAbi::Arm64V8a);
    assert_eq!(
        parse_android_abi("armeabi-v7a").unwrap(),
        AndroidAbi::ArmeabiV7a
    );
    assert_eq!(parse_android_abi("x86_64").unwrap(), AndroidAbi::X86_64);
    assert!(parse_android_abi("mips64").is_err());
    let root: PathBuf = create_temp_workspace("ndk-linker", "1.2.3");
    let llvm_bin: PathBuf = root.join("llvm-bin");
    fs::create_dir_all(&llvm_bin).unwrap();
    fs::write(llvm_bin.join("aarch64-linux-android31-clang"), b"").unwrap();
    fs::write(llvm_bin.join("aarch64-linux-android34-clang"), b"").unwrap();
    let fallback: PathBuf =
        resolve_android_ndk_linker(&llvm_bin, AndroidAbi::Arm64V8a, "35").unwrap();
    assert_eq!(
        fallback.file_name().and_then(OsStr::to_str),
        Some("aarch64-linux-android34-clang")
    );
    fs::write(llvm_bin.join("aarch64-linux-android35-clang"), b"").unwrap();
    let exact: PathBuf = resolve_android_ndk_linker(&llvm_bin, AndroidAbi::Arm64V8a, "35").unwrap();
    assert_eq!(
        exact.file_name().and_then(OsStr::to_str),
        Some("aarch64-linux-android35-clang")
    );
    let min_compat: PathBuf =
        resolve_android_ndk_linker(&llvm_bin, AndroidAbi::Arm64V8a, "24").unwrap();
    assert_eq!(
        min_compat.file_name().and_then(OsStr::to_str),
        Some("aarch64-linux-android31-clang")
    );
    fs::write(llvm_bin.join("aarch64-linux-android24-clang"), b"").unwrap();
    let exact_min: PathBuf =
        resolve_android_ndk_linker(&llvm_bin, AndroidAbi::Arm64V8a, "24").unwrap();
    assert_eq!(
        exact_min.file_name().and_then(OsStr::to_str),
        Some("aarch64-linux-android24-clang")
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_phone_and_wearos_host_generation_uses_dynamic_version_and_icons() {
    let root: PathBuf = create_temp_workspace("android-gen", "1.2.3");
    let recorded_sizes: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded_clone: Arc<Mutex<Vec<u32>>> = Arc::clone(&recorded_sizes);
    let icon_cb = move |path: &Path, size_px: u32| -> io::Result<()> {
        recorded_clone.lock().unwrap().push(size_px);
        fs::write(path, b"PNG_STUB")
    };
    let mut phone_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = phone_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AndroidTargetKind::Phone)
        .set_render_mode(RenderArg::Hardware)
        .set_shell_only(true);
    let phone_report: AndroidBuildReport = build_android_apk(&phone_cfg, Some(&icon_cb)).unwrap();
    assert_eq!(phone_report.get_version(), "1.2.3");
    assert_eq!(phone_report.get_version_code(), 10203);
    assert_eq!(phone_report.get_target_kind(), "phone");
    assert_eq!(phone_report.get_abis(), &vec!["arm64-v8a".to_string()]);
    assert_eq!(
        *recorded_sizes.lock().unwrap(),
        vec![
            48, 48, 72, 72, 96, 96, 144, 144, 192, 192, 108, 162, 216, 324, 432
        ]
    );
    assert!(
        phone_report
            .get_build_dir()
            .join("res/mipmap-anydpi-v26/ic_launcher.xml")
            .is_file()
    );
    assert!(
        phone_report
            .get_build_dir()
            .join("res/mipmap-anydpi-v26/ic_launcher_round.xml")
            .is_file()
    );
    assert!(
        phone_report
            .get_build_dir()
            .join("res/values/ic_launcher_background.xml")
            .is_file()
    );
    assert!(
        phone_report
            .get_build_dir()
            .join("res/mipmap-xxxhdpi/ic_launcher_foreground.png")
            .is_file()
    );
    assert!(
        phone_report
            .get_build_dir()
            .join("res/mipmap-xxxhdpi/ic_launcher_round.png")
            .is_file()
    );
    let host_cargo: String =
        fs::read_to_string(phone_report.get_build_dir().join("rust/Cargo.toml")).unwrap();
    assert!(host_cargo.contains("version = \"1.2.3\""));
    assert!(host_cargo.contains("crate-type = [\"cdylib\"]"));
    assert!(host_cargo.contains("lto = \"thin\""));
    assert!(host_cargo.contains("strip = \"symbols\""));
    assert_default_profiles_disable_incremental(&host_cargo);
    assert!(!host_cargo.contains("0.49.4"));
    let host_cfg: String =
        fs::read_to_string(phone_report.get_build_dir().join("rust/src/host_config.rs")).unwrap();
    assert!(host_cfg.contains("PlatformKind::Android"));
    assert!(host_cfg.contains("RenderMode::Hardware"));
    assert!(host_cfg.contains("HOST_IS_WEAROS: bool = false;"));
    let manifest: String =
        fs::read_to_string(phone_report.get_build_dir().join("AndroidManifest.xml")).unwrap();
    assert!(manifest.contains("android:versionCode=\"10203\""));
    assert!(manifest.contains("android:versionName=\"1.2.3\""));
    assert!(manifest.contains("android:minSdkVersion=\"24\""));
    assert!(manifest.contains("android:targetSdkVersion=\"35\""));
    assert!(manifest.contains("android:usesCleartextTraffic=\"true\""));
    assert!(manifest.contains("android:scheme=\"euv\""));
    assert!(manifest.contains("android:label=\"Euv Studio\""));
    assert!(manifest.contains("android:roundIcon=\"@mipmap/ic_launcher_round\""));
    assert!(!manifest.contains("android.hardware.type.watch"));
    assert!(
        phone_report
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvNativeBridge.java")
            .is_file()
    );
    assert!(
        phone_report
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvActivity.java")
            .is_file()
    );
    for style_rel in [
        "res/values/styles.xml",
        "res/values-night/styles.xml",
        "res/values-v29/styles.xml",
        "res/values-night-v29/styles.xml",
        "res/values-v31/styles.xml",
        "res/values-night-v31/styles.xml",
    ] {
        let style_xml: String =
            fs::read_to_string(phone_report.get_build_dir().join(style_rel)).unwrap();
        assert!(style_xml.contains("EuvLaunchTheme"));
        if style_rel == "res/values/styles.xml" || style_rel == "res/values-night/styles.xml" {
            assert!(!style_xml.contains("enforceStatusBarContrast"));
            assert!(!style_xml.contains("enforceNavigationBarContrast"));
        } else {
            assert!(style_xml.contains("enforceStatusBarContrast"));
        }
        if style_rel == "res/values/styles.xml" {
            assert!(style_xml.contains("#FAFAFA"));
        }
        if style_rel == "res/values-v31/styles.xml"
            || style_rel == "res/values-night-v31/styles.xml"
        {
            assert!(style_xml.contains("windowSplashScreenAnimationDuration"));
        }
    }
    let bridge_java: String = fs::read_to_string(
        phone_report
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvNativeBridge.java"),
    )
    .unwrap();
    assert!(bridge_java.contains("if (Build.VERSION.SDK_INT >= 28)"));
    assert!(bridge_java.contains("if (Build.VERSION.SDK_INT >= 26)"));
    assert!(bridge_java.contains("case \"launch_bg\":"));
    let activity_java: String = fs::read_to_string(
        phone_report
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvActivity.java"),
    )
    .unwrap();
    assert!(activity_java.contains("getSystemWindowInsetTop"));
    assert!(activity_java.contains("SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN"));
    assert!(activity_java.contains("setOnExitAnimationListener"));
    assert!(activity_java.contains("applyAndPersistLaunchBackground"));
    assert!(!activity_java.contains("launchCoverView"));
    let mut wear_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = wear_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AndroidTargetKind::WearOs)
        .set_shell_only(true);
    let wear_report: AndroidBuildReport = build_android_apk(&wear_cfg, None).unwrap();
    let wear_manifest: String =
        fs::read_to_string(wear_report.get_build_dir().join("AndroidManifest.xml")).unwrap();
    assert!(wear_manifest.contains("android.hardware.type.watch"));
    assert!(wear_manifest.contains("com.google.android.wearable.standalone"));
    assert!(wear_manifest.contains("android:label=\"Euv Watch\""));
    let wear_host_cfg: String =
        fs::read_to_string(wear_report.get_build_dir().join("rust/src/host_config.rs")).unwrap();
    assert!(wear_host_cfg.contains("PlatformKind::Wearable"));
    assert!(wear_host_cfg.contains("HOST_IS_WEAROS: bool = true;"));
    let wear_cargo: String =
        fs::read_to_string(wear_report.get_build_dir().join("rust/Cargo.toml")).unwrap();
    assert_default_profiles_disable_incremental(&wear_cargo);
    let fallback_icon: Vec<u8> = fs::read(
        wear_report
            .get_build_dir()
            .join("res/mipmap-xxxhdpi/ic_launcher.png"),
    )
    .unwrap();
    assert!(fallback_icon.starts_with(b"\x89PNG\r\n\x1a\n"));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_stored_zip_appender_and_ai_schema_gate() {
    let root: PathBuf = create_temp_workspace("zip-gate", "0.50.0");
    let apk_path: PathBuf = root.join("unaligned.apk");
    write_empty_zip(&apk_path);
    let dex_payload: &[u8] = b"dex\n039\0fake-dex-payload";
    let so_payload: &[u8] = b"\x7fELFfake-arm64-so-bytes";
    append_stored_entries_to_zip(
        &apk_path,
        &[
            ("classes.dex", dex_payload),
            ("lib/arm64-v8a/libeuv_android_host.so", so_payload),
        ],
    )
    .unwrap();
    let raw: Vec<u8> = fs::read(&apk_path).unwrap();
    assert_eq!(&raw[0..4], &0x0403_4B50u32.to_le_bytes());
    let method_first: u16 = u16::from_le_bytes([raw[8], raw[9]]);
    assert_eq!(method_first, 0);
    let crc_first: u32 = u32::from_le_bytes([raw[14], raw[15], raw[16], raw[17]]);
    assert_eq!(crc_first, compute_ieee_crc32(dex_payload));
    let eocd_start: usize = raw.len() - 22;
    assert_eq!(
        &raw[eocd_start..eocd_start + 4],
        &0x0605_4B50u32.to_le_bytes()
    );
    let total_entries: u16 = u16::from_le_bytes([raw[eocd_start + 10], raw[eocd_start + 11]]);
    assert_eq!(total_entries, 2);
    let clean_bin: PathBuf = root.join("clean.so");
    fs::write(
        &clean_bin,
        b"release native binary with zero schema markers",
    )
    .unwrap();
    assert_eq!(count_ai_schema_markers(b"clean"), 0);
    assert!(assert_release_binary_ai_schema_clean(&clean_bin).is_ok());
    let dirty_bin: PathBuf = root.join("dirty.so");
    fs::write(
        &dirty_bin,
        b"prefix euv.ai.schema.v1 mid euv.ai.schema.v2 suffix",
    )
    .unwrap();
    assert_eq!(
        count_ai_schema_markers(b"prefix euv.ai.schema.v1 mid euv.ai.schema.v2 suffix"),
        2
    );
    assert!(assert_release_binary_ai_schema_clean(&dirty_bin).is_err());
    let extra_markers: [&[u8]; 6] = [
        b"euv-verify-protocol",
        b"euv-display-snapshot",
        b"euv-event-trace",
        b"euv-runtime-telemetry",
        b"__euvAiProtocol",
        b"euv_ai_protocol_dispatch",
    ];
    for (idx, marker) in extra_markers.iter().enumerate() {
        assert_eq!(count_ai_schema_markers(marker), 1);
        let marker_bin: PathBuf = root.join(format!("dirty-extra-{idx}.so"));
        fs::write(&marker_bin, marker).unwrap();
        assert!(assert_release_binary_ai_schema_clean(&marker_bin).is_err());
    }
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn custom_mobile_identifiers_preserve_version_and_host_bindings() {
    let root: PathBuf = create_temp_workspace("custom-client", "3.4.5");
    let mut android: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = android
        .set_workspace_root(root.clone())
        .set_package_id("dev.euv.client_one".to_string())
        .set_shell_only(true);
    let phone: AndroidBuildReport = build_android_apk(&android, None).unwrap();
    let staging: &Path = phone.get_build_dir();
    let manifest: String = fs::read_to_string(staging.join("AndroidManifest.xml")).unwrap();
    assert!(manifest.contains("package=\"dev.euv.client_one\""));
    assert!(manifest.contains("android:versionName=\"3.4.5\""));
    assert!(manifest.contains("android:versionCode=\"30405\""));
    for file in ["EuvActivity.java", "EuvNativeBridge.java"] {
        let java: String =
            fs::read_to_string(staging.join("java/dev/euv/client_one").join(file)).unwrap();
        assert!(java.contains("package dev.euv.client_one;"));
    }
    let bindings: String = fs::read_to_string(staging.join("rust/src/lib.rs")).unwrap();
    assert!(bindings.contains("Java_dev_euv_client_1one_EuvNativeBridge_"));
    assert!(!bindings.contains("Java_dev_euv_showcase_EuvNativeBridge_"));
    for (id, name, scheme) in [
        ("dev.euv.agent", "Euv Agent", "deveuvagent"),
        ("com.example.catalog", "Catalog", "comexamplecatalog"),
    ] {
        let mut apple: AppleBuildConfig = AppleBuildConfig::default();
        let _: &mut AppleBuildConfig = apple
            .set_workspace_root(root.clone())
            .set_target_kind(AppleTargetKind::IosSim)
            .set_bundle_id(Some(id.to_string()))
            .set_shell_only(true);
        let bundle: AppleBuildReport = build_apple_bundle(&apple, None).unwrap();
        let plist: String =
            fs::read_to_string(bundle.get_app_bundle_path().join("Info.plist")).unwrap();
        assert!(plist.contains(&format!(
            "<key>CFBundleIdentifier</key><string>{id}</string>"
        )));
        assert!(plist.contains(&format!(
            "<key>CFBundleDisplayName</key><string>{name}</string>"
        )));
        assert!(plist.contains(&format!("<string>{scheme}</string>")));
        assert!(plist.contains("<key>CFBundleShortVersionString</key><string>3.4.5</string>"));
        assert!(plist.contains("<key>CFBundleVersion</key><string>30405</string>"));
        assert!(plist.contains("<key>MinimumOSVersion</key><string>14.0</string>"));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn apple_ios_and_watchos_host_generation_preserves_plist_and_dynamic_version() {
    let root: PathBuf = create_temp_workspace("apple-gen", "2.5.9");
    let ios_sizes: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
    let ios_sizes_clone: Arc<Mutex<Vec<u32>>> = Arc::clone(&ios_sizes);
    let icon_cb = move |path: &Path, size_px: u32| -> io::Result<()> {
        ios_sizes_clone.lock().unwrap().push(size_px);
        fs::write(path, b"PNG_STUB")
    };
    let mut ios_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = ios_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AppleTargetKind::IosSim)
        .set_render_mode(RenderArg::Hybrid)
        .set_shell_only(true)
        .set_no_launch(true);
    let ios_report: AppleBuildReport = build_apple_bundle(&ios_cfg, Some(&icon_cb)).unwrap();
    assert_eq!(ios_report.get_version(), "2.5.9");
    assert_eq!(ios_report.get_build_number(), "20509");
    assert_eq!(ios_report.get_rust_triple(), "aarch64-apple-ios-sim");
    assert_eq!(*ios_sizes.lock().unwrap(), vec![120, 180, 152, 167, 1024]);
    let ios_cargo: String =
        fs::read_to_string(ios_report.get_build_dir().join("Cargo.toml")).unwrap();
    assert!(ios_cargo.contains("version = \"2.5.9\""));
    assert!(ios_cargo.contains("crate-type = [\"staticlib\"]"));
    assert_default_profiles_disable_incremental(&ios_cargo);
    assert!(!ios_cargo.contains("0.49.4"));
    let ios_plist: String =
        fs::read_to_string(ios_report.get_app_bundle_path().join("Info.plist")).unwrap();
    assert!(ios_plist.contains("<string>2.5.9</string>"));
    assert!(ios_plist.contains("<string>20509</string>"));
    assert!(ios_plist.contains("CFBundleIcons~ipad"));
    assert!(ios_plist.contains("AppIcon76x76@2x.png"));
    assert!(ios_plist.contains("AppIcon83.5x83.5@2x.png"));
    assert!(ios_plist.contains("CADisableMinimumFrameDurationOnPhone"));
    assert!(ios_plist.contains("NSAllowsLocalNetworking"));
    assert!(ios_plist.contains("EuvSceneDelegate"));
    assert!(ios_plist.contains("NSMotionUsageDescription"));
    assert!(ios_plist.contains("<integer>1</integer>"));
    assert!(ios_plist.contains("<integer>2</integer>"));
    assert!(ios_report.get_build_dir().join("main.m").is_file());
    assert!(ios_report.get_build_dir().join("src/lib.rs").is_file());
    let mut watch_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = watch_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AppleTargetKind::WatchOsSim)
        .set_shell_only(true);
    let watch_report: AppleBuildReport = build_apple_bundle(&watch_cfg, None).unwrap();
    assert_eq!(watch_report.get_rust_triple(), "aarch64-apple-watchos-sim");
    let watch_cargo: String =
        fs::read_to_string(watch_report.get_build_dir().join("Cargo.toml")).unwrap();
    assert!(watch_cargo.contains("opt-level = \"s\""));
    assert_default_profiles_disable_incremental(&watch_cargo);
    let watch_dir: PathBuf = root.join("dist/wearable/watchos");
    let watch_plist: String = fs::read_to_string(watch_dir.join("EuvWatchApp/Info.plist")).unwrap();
    assert!(watch_plist.contains("<string>2.5.9</string>"));
    assert!(watch_plist.contains("<string>20509</string>"));
    assert!(watch_plist.contains("WKApplication"));
    assert!(watch_dir.join("EuvWatchApp/EuvWatchApp.swift").is_file());
    assert!(watch_dir.join("EuvWatchApp/EuvWatchBridge.h").is_file());
    assert!(
        watch_dir
            .join("EuvWatchApp/Assets.xcassets/AppIcon.appiconset/AppIcon.png")
            .is_file()
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn harmony_all_form_factors_and_atomic_service_generation() {
    let root: PathBuf = create_temp_workspace("harmony-gen", "1.4.2");
    assert_eq!(
        Cli::parse_harmony_device_kind("pc").unwrap(),
        HarmonyDeviceKind::Pc2In1
    );
    assert_eq!(
        HarmonyDeviceKind::Pc2In1.default_abis(),
        vec![HarmonyAbi::Arm64V8a, HarmonyAbi::X86_64]
    );
    assert_eq!(
        HarmonyDeviceKind::Phone.default_abis(),
        vec![HarmonyAbi::Arm64V8a]
    );
    for raw_device in [
        "phone",
        "tablet",
        "2in1",
        "universal",
        "foldable",
        "wearable",
        "tv",
        "car",
    ] {
        let kind: HarmonyDeviceKind = Cli::parse_harmony_device_kind(raw_device).unwrap();
        let mut cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
        let _: &mut HarmonyBuildConfig = cfg
            .set_workspace_root(root.clone())
            .set_device_kind(kind)
            .set_shell_only(true);
        let report: HarmonyBuildReport = build_harmony_app(&cfg, None).unwrap();
        assert_eq!(report.get_version(), "1.4.2");
        assert_eq!(report.get_version_code(), 104020);
        for cargo_path in [
            report.get_build_dir().join("rust/Cargo.toml"),
            report.get_out_dir().join("entry/src/main/cpp/Cargo.toml"),
        ] {
            let cargo_toml: String = fs::read_to_string(cargo_path).unwrap();
            assert!(cargo_toml.contains("opt-level = 3"));
            assert!(cargo_toml.contains("lto = \"thin\""));
            assert_default_profiles_disable_incremental(&cargo_toml);
        }
        let app_json5: String =
            fs::read_to_string(report.get_out_dir().join("AppScope/app.json5")).unwrap();
        assert!(app_json5.contains("\"versionName\": \"1.4.2\""));
        assert!(app_json5.contains("\"versionCode\": 104020"));
        assert!(!app_json5.contains("0.49.4"));
        let ability_ets: String = fs::read_to_string(
            report
                .get_out_dir()
                .join("entry/src/main/ets/entryability/EntryAbility.ets"),
        )
        .unwrap();
        assert!(ability_ets.contains(&format!("DEFAULT_DEVICE_TYPE: string = '{raw_device}';")));
        let module_json5: String =
            fs::read_to_string(report.get_out_dir().join("entry/src/main/module.json5")).unwrap();
        assert!(module_json5.contains("\"$profile:main_pages\""));
        assert!(!module_json5.contains("\\$profile"));
        assert!(
            report
                .get_out_dir()
                .join("entry/src/main/cpp/napi_init.cpp")
                .is_file()
        );
        assert!(
            report
                .get_out_dir()
                .join("entry/src/main/cpp/CMakeLists.txt")
                .is_file()
        );
    }
    let atomic_out: PathBuf = root.join("dist/miniapp/harmony-atomic");
    let mut atomic_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = atomic_cfg
        .set_workspace_root(root.clone())
        .set_out_dir(Some(atomic_out.clone()))
        .set_shell_only(true);
    let atomic_report: HarmonyBuildReport =
        generate_harmony_atomic_project(&atomic_cfg, None).unwrap();
    assert_eq!(atomic_report.get_version_code(), 10402);
    let atomic_app: String = fs::read_to_string(atomic_out.join("AppScope/app.json5")).unwrap();
    assert!(atomic_app.contains("\"bundleName\": \"dev.euv.atomic\""));
    assert!(atomic_app.contains("\"bundleType\": \"atomicService\""));
    let atomic_module: String =
        fs::read_to_string(atomic_out.join("entry/src/main/module.json5")).unwrap();
    assert!(atomic_module.contains("\"installationFree\": true"));
    assert!(atomic_module.contains("\"mainElement\": \"AtomicAbility\""));
    let atomic_ability: String =
        fs::read_to_string(atomic_out.join("entry/src/main/ets/entryability/AtomicAbility.ets"))
            .unwrap();
    assert!(atomic_ability.contains("export default class AtomicAbility"));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn shared_wasm_host_glue_patches_vendor_wasm_and_omits_simd_opt() {
    assert!(!WASM_HOST_OPT_FLAGS.contains(&"--enable-simd"));
    assert!(WASM_HOST_OPT_FLAGS.contains(&"--strip-debug"));
    assert!(WASM_HOST_OPT_FLAGS.contains(&"--strip-producers"));
    let sample_raw: &str = "async function __wbg_load(module, imports) {\n  return WebAssembly.instantiate(module, imports);\n}\nasync function __wbg_init(module_or_path) {\n  if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {\n            module_or_path = fetch(module_or_path);\n        }\n}\n";
    let (cjs_glue, esm_glue): (String, String) = patch_wasm_host_glue(sample_raw);
    assert!(cjs_glue.contains("EuvTextDecoder"));
    assert!(cjs_glue.contains("EuvTextEncoder"));
    assert!(cjs_glue.contains("WXWebAssembly"));
    assert!(cjs_glue.contains("MYWebAssembly"));
    assert!(cjs_glue.contains("TTWebAssembly"));
    assert!(cjs_glue.contains("QQWebAssembly"));
    assert!(cjs_glue.contains("var __euvVendorWasm = __euvResolveVendorWasm();"));
    assert!(cjs_glue.contains("return await vendorWasm.instantiate(module, imports);"));
    assert!(cjs_glue.contains("wasm_bindgen.__euvInitHost"));
    assert!(cjs_glue.contains("module.exports = wasm_bindgen;"));
    assert!(esm_glue.contains("export default wasm_bindgen;"));
    assert!(!esm_glue.contains("module.exports = wasm_bindgen;"));
}

#[test]
fn miniapp_quickapp_and_wearable_projects_generate_all_ecosystems() {
    let root: PathBuf = create_temp_workspace("ecosystems", "3.1.4");
    assert_eq!(Cli::parse_miniapp_vendors("all").unwrap().len(), 13);
    assert_eq!(
        Cli::parse_miniapp_vendors("wx").unwrap(),
        vec![MiniAppVendor::Wechat]
    );
    assert_eq!(
        Cli::parse_miniapp_vendors("lark").unwrap(),
        vec![MiniAppVendor::Feishu]
    );
    assert_eq!(
        Cli::parse_miniapp_vendors("atomic").unwrap(),
        vec![MiniAppVendor::HarmonyAtomic]
    );
    let mut mini_cfg: MiniAppBuildConfig = MiniAppBuildConfig::default();
    let _: &mut MiniAppBuildConfig = mini_cfg
        .set_workspace_root(root.clone())
        .set_shell_only(true);
    let mini_report: MiniAppBuildReport = build_miniapp_targets(&mini_cfg, None).unwrap();
    assert_eq!(mini_report.get_generated_dirs().len(), 13);
    assert!(!mini_report.get_wasm_bundled());
    let wechat_dir: PathBuf = root.join("dist/miniapp/wechat");
    assert!(wechat_dir.join("pages/index/index.wxml").is_file());
    assert!(wechat_dir.join("pages/index/index.wxss").is_file());
    assert!(wechat_dir.join("project.config.json").is_file());
    assert!(wechat_dir.join("assets/logo.png").is_file());
    let wechat_bridge: String =
        fs::read_to_string(wechat_dir.join("runtime/euv-bridge.js")).unwrap();
    assert!(wechat_bridge.contains("const EUV_VENDOR = 'wechat';"));
    assert!(wechat_bridge.contains("const EUV_WASM_GLOBAL = 'WXWebAssembly';"));
    let alipay_dir: PathBuf = root.join("dist/miniapp/alipay");
    let alipay_axml: String =
        fs::read_to_string(alipay_dir.join("pages/index/index.axml")).unwrap();
    assert!(alipay_axml.contains("onTouchStart=\"onTouchStart\""));
    assert!(alipay_dir.join("mini.project.json").is_file());
    assert_eq!(Cli::parse_quickapp_vendors("all").unwrap().len(), 2);
    let mut qa_cfg: QuickAppBuildConfig = QuickAppBuildConfig::default();
    let _: &mut QuickAppBuildConfig = qa_cfg.set_workspace_root(root.clone()).set_shell_only(true);
    let qa_report: QuickAppBuildReport = build_quickapp_targets(&qa_cfg, None).unwrap();
    assert_eq!(qa_report.get_version(), "3.1.4");
    assert_eq!(qa_report.get_version_code(), 30104);
    assert_eq!(qa_report.get_generated_dirs().len(), 2);
    let alliance_manifest: String =
        fs::read_to_string(root.join("dist/quickapp/alliance/src/manifest.json")).unwrap();
    assert!(alliance_manifest.contains("\"package\": \"dev.euv.quickapp\""));
    assert!(alliance_manifest.contains("\"versionName\": \"3.1.4\""));
    assert!(alliance_manifest.contains("\"versionCode\": 30104"));
    let alliance_bridge: String =
        fs::read_to_string(root.join("dist/quickapp/alliance/src/Common/euv-bridge.js")).unwrap();
    assert!(alliance_bridge.contains("state.page.$page"));
    assert!(!alliance_bridge.contains("\\$page"));
    let alliance_ux: String =
        fs::read_to_string(root.join("dist/quickapp/alliance/src/Index/index.ux")).unwrap();
    assert!(alliance_ux.contains("this.$element('euv-canvas')"));
    assert!(!alliance_ux.contains("\\$element"));
    assert_eq!(Cli::parse_wearable_vendors("all").unwrap().len(), 8);
    assert_eq!(
        Cli::parse_wearable_vendors("blueos").unwrap(),
        vec![WearableVendor::VivoWatch]
    );
    let mut wear_cfg: WearableBuildConfig = WearableBuildConfig::default();
    let _: &mut WearableBuildConfig = wear_cfg
        .set_workspace_root(root.clone())
        .set_shell_only(true);
    let wear_report: WearableBuildReport = build_wearable_targets(&wear_cfg, None).unwrap();
    assert_eq!(wear_report.get_generated_paths().len(), 8);
    assert_eq!(wear_report.get_version(), "3.1.4");
    assert_eq!(wear_report.get_version_code(), 30104);
    let vela_bridge: String =
        fs::read_to_string(root.join("dist/wearable/vela/src/common/euv-bridge.js")).unwrap();
    assert!(vela_bridge.contains("export default createWearableBridge;"));
    let zeppos_bridge: String =
        fs::read_to_string(root.join("dist/wearable/zeppos/utils/euv-bridge.js")).unwrap();
    assert!(zeppos_bridge.contains("module.exports = { WEARABLE_VENDOR"));
    let zeppos_app: String =
        fs::read_to_string(root.join("dist/wearable/zeppos/app.json")).unwrap();
    assert!(zeppos_app.contains("\"name\": \"3.1.4\""));
    assert!(zeppos_app.contains("\"code\": 30104"));
    let garmin_manifest: String =
        fs::read_to_string(root.join("dist/wearable/garmin/manifest.xml")).unwrap();
    assert!(garmin_manifest.contains("version=\"3.1.4\""));
    let oppo_manifest: String =
        fs::read_to_string(root.join("dist/wearable/oppo-watch/AndroidManifest.xml")).unwrap();
    assert!(oppo_manifest.contains("android:versionName=\"3.1.4\""));
    assert!(root.join("dist/wearable/wearos/README.txt").is_file());
    assert!(
        root.join("dist/wearable/watchos/EuvWatchApp/EuvWatchApp.swift")
            .is_file()
    );
    assert!(
        root.join("dist/wearable/harmony-watch/entry/src/main/module.json5")
            .is_file()
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn project_version_inherited_by_nested_mobile_and_ecosystem_builds() {
    let root: PathBuf = create_temp_workspace("nested-version", "1.2.3");
    let member: PathBuf = root.join("showcase");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = ['showcase']\n[workspace.package]\nversion = '2.7.9' # release\n",
    )
    .unwrap();
    fs::write(
        member.join("Cargo.toml"),
        "[package]\nname = 'mobile-client'\nversion.workspace = true\n",
    )
    .unwrap();
    assert_eq!(resolve_workspace_semver(&member), "2.7.9");
    assert_eq!(resolve_workspace_semver(&root), "2.7.9");
    let mut config: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = config.set_workspace_root(member).set_shell_only(true);
    let report: AndroidBuildReport = build_android_apk(&config, None).unwrap();
    assert_eq!(report.get_version(), "2.7.9");
    assert_eq!(report.get_version_code(), 20709);
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(resolve_workspace_semver(&root), "0.1.0");
}

#[test]
fn multi_abi_android_apple_variants_and_real_workspace_semver() {
    let cli_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root: &Path = cli_dir.parent().unwrap();
    let workspace_ver: String = resolve_workspace_semver(repo_root);
    assert!(compute_semver_version_code(&workspace_ver) >= 1);
    assert_eq!(
        AppleTargetKind::IpadSim.rust_triple(),
        "aarch64-apple-ios-sim"
    );
    assert_eq!(AppleTargetKind::IosDevice.xcode_sdk(), "iphoneos");
    assert!(AppleTargetKind::IpadDevice.is_ipad());
    assert_eq!(AppleTargetKind::WatchOsDevice.xcode_sdk(), "watchos");
    let root: PathBuf = create_temp_workspace("multi-abi", &workspace_ver);
    let mut cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = cfg
        .set_workspace_root(root.clone())
        .set_abis(vec![
            AndroidAbi::Arm64V8a,
            AndroidAbi::ArmeabiV7a,
            AndroidAbi::X86_64,
        ])
        .set_shell_only(true);
    let report: AndroidBuildReport = build_android_apk(&cfg, None).unwrap();
    assert_eq!(
        report.get_abis(),
        &vec![
            "arm64-v8a".to_string(),
            "armeabi-v7a".to_string(),
            "x86_64".to_string()
        ]
    );
    assert_eq!(report.get_version(), &workspace_ver);
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

fn assert_mobile_studio_card_png(path: &Path, expected_dim: u32) {
    let raw: Vec<u8> = fs::read(path).unwrap();
    assert_eq!(raw[25], 2);
    let img: RgbaImage = decode_png_rgba(&raw).unwrap();
    assert_eq!(img.get_width(), expected_dim);
    assert_eq!(img.get_height(), expected_dim);
    let dim_u: usize = expected_dim as usize;
    let ring: usize = cmp::max(1, dim_u / 10);
    let pixels: &[u8] = img.get_pixels();
    let mut y: usize = 0;
    while y < dim_u {
        let mut x: usize = 0;
        while x < dim_u {
            let in_x_ring: bool = x < ring || x >= dim_u - ring;
            let in_y_ring: bool = y < ring || y >= dim_u - ring;
            if in_x_ring || in_y_ring {
                let off: usize = (y * dim_u + x) * 4;
                assert_eq!(pixels[off + 3], 255);
                assert!(pixels[off] >= 240 && pixels[off + 1] >= 240 && pixels[off + 2] >= 240);
            }
            x += 1;
        }
        y += 1;
    }
}

#[test]
fn mobile_builders_emit_crisp_light_studio_icons_across_ios_watchos_android_and_harmony() {
    let root: PathBuf = create_temp_workspace("mobile-studio-icons", "0.56.0");
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size_px: u32| -> io::Result<()> { write_icon_png(path, size_px, None) };
    let mut ios_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = ios_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AppleTargetKind::IosSim)
        .set_shell_only(true)
        .set_no_launch(true);
    let ios_report: AppleBuildReport = build_apple_bundle(&ios_cfg, Some(icon_writer)).unwrap();
    for &(name, dim) in IOS_BUNDLE_ICON_SPECS.iter() {
        assert_mobile_studio_card_png(&ios_report.get_app_bundle_path().join(name), dim);
    }
    let mut watch_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = watch_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AppleTargetKind::WatchOsSim)
        .set_shell_only(true);
    let _: AppleBuildReport = build_apple_bundle(&watch_cfg, Some(icon_writer)).unwrap();
    assert_mobile_studio_card_png(
        &root.join(
            "dist/wearable/watchos/EuvWatchApp/Assets.xcassets/AppIcon.appiconset/AppIcon.png",
        ),
        1024,
    );
    let mut android_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = android_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AndroidTargetKind::Phone)
        .set_shell_only(true);
    let android_report: AndroidBuildReport =
        build_android_apk(&android_cfg, Some(icon_writer)).unwrap();
    let bg_xml: String = fs::read_to_string(
        android_report
            .get_build_dir()
            .join("res/values/ic_launcher_background.xml"),
    )
    .unwrap();
    assert!(bg_xml.contains("#FFFFFF"));
    assert!(!bg_xml.contains("#09090B"));
    let fg_img: RgbaImage = decode_png_rgba(
        &fs::read(
            android_report
                .get_build_dir()
                .join("res/mipmap-xxxhdpi/ic_launcher_foreground.png"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(fg_img.get_width(), 432);
    let fg_px: &[u8] = fg_img.get_pixels();
    let safe_r: f64 = 432.0 * (33.0 / 108.0);
    let mut fy: usize = 0;
    while fy < 432 {
        let dy: f64 = (fy as f64) + 0.5 - 216.0;
        let mut fx: usize = 0;
        while fx < 432 {
            let dx: f64 = (fx as f64) + 0.5 - 216.0;
            if dx.hypot(dy) > safe_r {
                assert_eq!(fg_px[(fy * 432 + fx) * 4 + 3], 0);
            }
            fx += 1;
        }
        fy += 1;
    }
    let round_img: RgbaImage = decode_png_rgba(
        &fs::read(
            android_report
                .get_build_dir()
                .join("res/mipmap-xxxhdpi/ic_launcher_round.png"),
        )
        .unwrap(),
    )
    .unwrap();
    let round_px: &[u8] = round_img.get_pixels();
    assert_eq!(round_px[3], 0);
    let disc_off: usize = (16 * 192 + 96) * 4;
    assert_eq!(round_px[disc_off + 3], 255);
    assert!(
        round_px[disc_off] >= 240 && round_px[disc_off + 1] >= 240 && round_px[disc_off + 2] >= 240
    );
    let legacy_img: RgbaImage = decode_png_rgba(
        &fs::read(
            android_report
                .get_build_dir()
                .join("res/mipmap-xxxhdpi/ic_launcher.png"),
        )
        .unwrap(),
    )
    .unwrap();
    let legacy_px: &[u8] = legacy_img.get_pixels();
    assert_eq!(legacy_px[3], 255);
    assert!(legacy_px[0] >= 240 && legacy_px[1] >= 240 && legacy_px[2] >= 240);
    let mut harmony_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = harmony_cfg
        .set_workspace_root(root.clone())
        .set_device_kind(HarmonyDeviceKind::Phone)
        .set_shell_only(true);
    let harmony_report: HarmonyBuildReport =
        build_harmony_app(&harmony_cfg, Some(icon_writer)).unwrap();
    assert_mobile_studio_card_png(
        &harmony_report
            .get_out_dir()
            .join("AppScope/resources/base/media/app_icon.png"),
        512,
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn mobile_templates_harden_rotation_surface_rebind_and_crash_guards() {
    let root: PathBuf = create_temp_workspace("rotation-hardening", "1.2.3");
    let icon_cb = |path: &Path, _size_px: u32| -> io::Result<()> { fs::write(path, b"PNG") };
    let mut android_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = android_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AndroidTargetKind::Phone)
        .set_render_mode(RenderArg::Hardware)
        .set_shell_only(true);
    let android_report: AndroidBuildReport =
        build_android_apk(&android_cfg, Some(&icon_cb)).unwrap();
    let host_lib_rs: String =
        fs::read_to_string(android_report.get_build_dir().join("rust/src/lib.rs")).unwrap();
    assert!(host_lib_rs.contains("exception_clear"));
    assert!(host_lib_rs.contains("exception_check"));
    assert!(host_lib_rs.contains("fn jni_clear_pending_exception"));
    assert!(host_lib_rs.contains("eglQuerySurface"));
    assert!(host_lib_rs.contains("ANativeWindow_getWidth"));
    assert!(host_lib_rs.contains("ANativeWindow_getHeight"));
    assert!(host_lib_rs.contains("fn rebind_window_surface"));
    assert!(host_lib_rs.contains("fn sync_surface_size"));
    assert!(host_lib_rs.contains("EglPresentStatus::SurfaceLost"));
    assert!(host_lib_rs.contains("notify_surface_recreated"));
    assert!(host_lib_rs.contains("sw_buf_w"));
    assert!(host_lib_rs.contains("let made_current: bool ="));
    let activity_java: String = fs::read_to_string(
        android_report
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvActivity.java"),
    )
    .unwrap();
    assert!(activity_java.contains("private volatile long handle"));
    assert!(activity_java.contains("private volatile boolean surfaceReady"));
    assert!(activity_java.contains("private volatile int surfaceW"));
    assert!(activity_java.contains("private volatile int surfaceH"));
    assert!(activity_java.contains("surface.isValid()"));
    assert!(activity_java.contains("3000L, TimeUnit.MILLISECONDS"));
    assert!(activity_java.contains("isAttachedToWindow()"));
    assert!(activity_java.contains("getWindowToken()"));
    let bridge_java: String = fs::read_to_string(
        android_report
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvNativeBridge.java"),
    )
    .unwrap();
    assert!(bridge_java.contains("Character.isValidCodePoint(codepoint)"));
    assert!(bridge_java.contains("catch (Throwable"));
    let mut ios_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = ios_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AppleTargetKind::IosSim)
        .set_shell_only(true)
        .set_no_launch(true);
    let ios_report: AppleBuildReport = build_apple_bundle(&ios_cfg, Some(&icon_cb)).unwrap();
    let ios_main_m: String = fs::read_to_string(ios_report.get_build_dir().join("main.m")).unwrap();
    assert!(ios_main_m.contains("syncViewportScaleAndBoundsForSize:"));
    assert!(ios_main_m.contains("[self.canvasView syncViewportScaleAndBoundsForSize:size]"));
    assert!(ios_main_m.contains("[CATransaction begin]"));
    assert!(ios_main_m.contains("[CATransaction setDisableActions:YES]"));
    assert!(ios_main_m.contains("kCAGravityTopLeft"));
    assert!(ios_main_m.contains("w > 16384u || h > 16384u"));
    assert!(ios_main_m.contains("100 * NSEC_PER_MSEC"));
    assert!(ios_main_m.contains("@autoreleasepool"));
    assert!(ios_main_m.contains("if ([NSThread isMainThread])"));
    assert!(ios_main_m.contains("euvApplyAndPersistLaunchBg"));
    assert!(ios_main_m.contains("ensureBlitPipelineReady"));
    assert!(ios_main_m.contains("euvResolveInitialLaunchBgColor"));
    let mut harmony_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = harmony_cfg
        .set_workspace_root(root.clone())
        .set_device_kind(HarmonyDeviceKind::Phone)
        .set_shell_only(true);
    let harmony_report: HarmonyBuildReport =
        build_harmony_app(&harmony_cfg, Some(&icon_cb)).unwrap();
    let harmony_cpp: String = fs::read_to_string(
        harmony_report
            .get_out_dir()
            .join("entry/src/main/cpp/napi_init.cpp"),
    )
    .unwrap();
    assert!(harmony_cpp.contains("rebindEglSurfaceLocked"));
    assert!(harmony_cpp.contains("eglQuerySurface"));
    assert!(harmony_cpp.contains("bool made_current = false;"));
    assert!(harmony_cpp.contains("EGL_CONTEXT_LOST"));
    assert!(harmony_cpp.contains("if (x1 <= x0 || y1 <= y0) continue;"));
    assert!(harmony_cpp.contains("clearPendingNapiException"));
    assert!(harmony_cpp.contains("clampHarmonyDim"));
    assert!(harmony_cpp.contains("sanitizeHarmonyScale"));
    assert!(harmony_cpp.contains("OH_NATIVEXCOMPONENT_RESULT_SUCCESS"));
    let web_html: String = render_zero_js_web_html(
        "Euv Test",
        "./",
        "app.wasm",
        "",
        "data:image/png;base64,AA==",
        1024,
    );
    assert!(web_html.contains("let __euvBooting=false;"));
    assert!(web_html.contains("if(__euvBooting)return;"));
    assert!(web_html.contains("finally{\n    __euvBooting=false;"));
    assert!(web_html.contains("if(!resp.ok)throw new Error('HTTP '+resp.status)"));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_ios_and_harmony_uninstall_data_retention_config_and_artifacts() {
    let root: PathBuf = create_temp_workspace("uninstall-retention", "0.68.0");
    let icon_cb = |path: &Path, _size_px: u32| -> io::Result<()> { fs::write(path, b"PNG_STUB") };
    let mut android_on: AndroidBuildConfig = AndroidBuildConfig::default();
    assert!(android_on.get_retain_data_on_uninstall());
    let _: &mut AndroidBuildConfig = android_on
        .set_workspace_root(root.clone())
        .set_build_dir(Some(root.join("android-on")))
        .set_shell_only(true);
    let on_report: AndroidBuildReport = build_android_apk(&android_on, Some(&icon_cb)).unwrap();
    let on_manifest: String =
        fs::read_to_string(on_report.get_build_dir().join("AndroidManifest.xml")).unwrap();
    assert!(on_manifest.contains("android:hasFragileUserData=\"true\""));
    assert!(on_manifest.contains("android:allowBackup=\"true\""));
    assert!(on_manifest.contains("android:fullBackupContent=\"@xml/backup_rules\""));
    assert!(on_manifest.contains("android:dataExtractionRules=\"@xml/data_extraction_rules\""));
    let backup_rules: String =
        fs::read_to_string(on_report.get_build_dir().join("res/xml/backup_rules.xml")).unwrap();
    assert!(backup_rules.contains("<include domain=\"sharedpref\" path=\".\" />"));
    assert!(backup_rules.contains("<include domain=\"file\" path=\"euv_prefs/\" />"));
    let extraction_rules: String = fs::read_to_string(
        on_report
            .get_build_dir()
            .join("res/xml/data_extraction_rules.xml"),
    )
    .unwrap();
    assert!(extraction_rules.contains("<cloud-backup>"));
    assert!(extraction_rules.contains("<device-transfer>"));
    assert!(extraction_rules.contains("<include domain=\"sharedpref\" path=\".\" />"));
    assert!(extraction_rules.contains("<include domain=\"file\" path=\"euv_prefs/\" />"));
    let mut android_off: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = android_off
        .set_workspace_root(root.clone())
        .set_build_dir(Some(root.join("android-off")))
        .set_retain_data_on_uninstall(false)
        .set_shell_only(true);
    let off_report: AndroidBuildReport = build_android_apk(&android_off, Some(&icon_cb)).unwrap();
    let off_manifest: String =
        fs::read_to_string(off_report.get_build_dir().join("AndroidManifest.xml")).unwrap();
    assert!(off_manifest.contains("android:hasFragileUserData=\"false\""));
    assert!(off_manifest.contains("android:allowBackup=\"false\""));
    assert!(!off_manifest.contains("android:fullBackupContent"));
    assert!(!off_manifest.contains("android:dataExtractionRules"));
    assert!(
        !off_report
            .get_build_dir()
            .join("res/xml/backup_rules.xml")
            .exists()
    );
    assert!(APPLE_IOS_FRAMEWORKS.contains(&"Security"));
    let mut ios_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = ios_cfg
        .set_workspace_root(root.clone())
        .set_target_kind(AppleTargetKind::IosSim)
        .set_shell_only(true)
        .set_no_launch(true);
    let ios_report: AppleBuildReport = build_apple_bundle(&ios_cfg, Some(&icon_cb)).unwrap();
    let ios_main_m: String = fs::read_to_string(ios_report.get_build_dir().join("main.m")).unwrap();
    assert!(ios_main_m.contains("#import <Security/Security.h>"));
    assert!(ios_main_m.contains("kSecClassGenericPassword"));
    assert!(ios_main_m.contains("kSecAttrAccessibleAfterFirstUnlock"));
    assert!(ios_main_m.contains("euvRehydrateUserDefaultsFromKeychainIfEmpty()"));
    assert!(ios_main_m.contains("beginBackgroundTaskWithName:@\"euv-ota-download\""));
    assert!(ios_main_m.contains("ephemeralSessionConfiguration"));
    assert!(ios_main_m.contains("waitsForConnectivity = YES"));
    assert!(ios_main_m.contains("stringByAppendingString:@\".part\""));
    assert!(ios_main_m.contains("forHTTPHeaderField:@\"Range\""));
    assert!(ios_main_m.contains("status == 206"));
    assert!(ios_main_m.contains("status == 416"));
    let mut harmony_on: HarmonyBuildConfig = HarmonyBuildConfig::default();
    assert!(harmony_on.get_retain_data_on_uninstall());
    let _: &mut HarmonyBuildConfig = harmony_on
        .set_workspace_root(root.clone())
        .set_out_dir(Some(root.join("harmony-on")))
        .set_shell_only(true);
    let h_on_report: HarmonyBuildReport = build_harmony_app(&harmony_on, Some(&icon_cb)).unwrap();
    let h_on_app: String =
        fs::read_to_string(h_on_report.get_out_dir().join("AppScope/app.json5")).unwrap();
    let h_on_mod: String = fs::read_to_string(
        h_on_report
            .get_out_dir()
            .join("entry/src/main/module.json5"),
    )
    .unwrap();
    assert!(h_on_app.contains("\"allowBackup\": true"));
    assert!(h_on_mod.contains("\"name\": \"allowBackup\""));
    assert!(h_on_mod.contains("\"value\": \"true\""));
    let h_on_mod_json: Value = from_str(&h_on_mod).unwrap();
    assert_eq!(
        h_on_mod_json["module"]["metadata"][0]["name"].as_str(),
        Some("allowBackup")
    );
    assert_eq!(
        h_on_mod_json["module"]["metadata"][0]["value"].as_str(),
        Some("true")
    );
    let mut harmony_off: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = harmony_off
        .set_workspace_root(root.clone())
        .set_out_dir(Some(root.join("harmony-off")))
        .set_retain_data_on_uninstall(false)
        .set_shell_only(true);
    let h_off_report: HarmonyBuildReport = build_harmony_app(&harmony_off, Some(&icon_cb)).unwrap();
    let h_off_app: String =
        fs::read_to_string(h_off_report.get_out_dir().join("AppScope/app.json5")).unwrap();
    let h_off_mod: String = fs::read_to_string(
        h_off_report
            .get_out_dir()
            .join("entry/src/main/module.json5"),
    )
    .unwrap();
    assert!(h_off_app.contains("\"allowBackup\": false"));
    assert!(h_off_mod.contains("\"value\": \"false\""));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_signing_base64_decoder_and_env_parser_support_persistent_release_keys() {
    let decoded_hello: Vec<u8> = decode_signing_base64("SGVs\nbG8g\r\nV29ybGQ=").unwrap();
    assert_eq!(decoded_hello, b"Hello World");
    let decoded_symbols: Vec<u8> = decode_signing_base64("+/8=").unwrap();
    assert_eq!(decoded_symbols, vec![0xFB, 0xFF]);
    let decoded_pad2: Vec<u8> = decode_signing_base64("TQ==").unwrap();
    assert_eq!(decoded_pad2, b"M");
    let decoded_pad1: Vec<u8> = decode_signing_base64("TWE=").unwrap();
    assert_eq!(decoded_pad1, b"Ma");
    assert!(decode_signing_base64("   ").is_err());
    assert!(decode_signing_base64("abc").is_err());
    assert!(decode_signing_base64("SG=VsbG8=").is_err());
    assert!(decode_signing_base64("AA==AAAA").is_err());
    assert!(decode_signing_base64("AA=A").is_err());
    assert!(decode_signing_base64("!AAA").is_err());
    assert!(decode_signing_base64("A!AA").is_err());
    assert!(decode_signing_base64("AA!A").is_err());
    assert!(decode_signing_base64("AAA!").is_err());
    let parsed: BTreeMap<String, String> = parse_signing_env_file(
        "\n# comment\nNO_EQUALS_LINE\nEUV_ANDROID_KEYSTORE_PASS=\"secret-pass\"\nEUV_ANDROID_KEY_ALIAS='euv-showcase'\nPLAIN_KEY=plain-val\nSINGLE_QUOTE=\"\nEMPTY=\n=missing_key\n",
    );
    assert_eq!(
        parsed.get("EUV_ANDROID_KEYSTORE_PASS").map(String::as_str),
        Some("secret-pass")
    );
    assert_eq!(
        parsed.get("EUV_ANDROID_KEY_ALIAS").map(String::as_str),
        Some("euv-showcase")
    );
    assert_eq!(
        parsed.get("PLAIN_KEY").map(String::as_str),
        Some("plain-val")
    );
    assert_eq!(parsed.get("SINGLE_QUOTE").map(String::as_str), Some("\""));
    assert!(!parsed.contains_key("EMPTY"));

    let temp_root: PathBuf = create_temp_workspace("android-signing-spec", "1.0.0");
    let staging_dir: PathBuf = temp_root.join("staging");
    let fake_home: PathBuf = temp_root.join("home");
    let android_dir: PathBuf = fake_home.join(".android");
    fs::create_dir_all(&android_dir).unwrap();

    let mut custom_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let custom_ks: PathBuf = temp_root.join("custom.keystore");
    let _: &mut AndroidBuildConfig = custom_cfg
        .set_keystore_path(Some(custom_ks.clone()))
        .set_keystore_pass(Some("cfg-store".to_string()))
        .set_key_pass(Some("cfg-key".to_string()))
        .set_key_alias(Some("cfg-alias".to_string()));
    let (p0, sp0, kp0, ka0, tmp0): (PathBuf, String, String, String, Option<PathBuf>) =
        resolve_android_signing_spec_with_env(
            &custom_cfg,
            &staging_dir,
            |_: &str| None,
            Some(fake_home.clone()),
        )
        .unwrap();
    assert_eq!(p0, custom_ks);
    assert_eq!(sp0, "cfg-store");
    assert_eq!(kp0, "cfg-key");
    assert_eq!(ka0, "cfg-alias");
    assert!(tmp0.is_none());

    let default_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let (p_env_path, sp_env, kp_env, ka_env, tmp_env): (
        PathBuf,
        String,
        String,
        String,
        Option<PathBuf>,
    ) = resolve_android_signing_spec_with_env(
        &default_cfg,
        &staging_dir,
        |key: &str| match key {
            "EUV_ANDROID_KEYSTORE" => Some("  /tmp/env.keystore  ".to_string()),
            "EUV_ANDROID_KEYSTORE_PASS" => Some("env-store".to_string()),
            "EUV_ANDROID_KEY_PASS" => Some("   ".to_string()),
            "EUV_ANDROID_KEY_ALIAS" => Some("env-alias".to_string()),
            _ => None,
        },
        Some(fake_home.clone()),
    )
    .unwrap();
    assert_eq!(p_env_path, PathBuf::from("/tmp/env.keystore"));
    assert_eq!(sp_env, "env-store");
    assert_eq!(kp_env, "env-store");
    assert_eq!(ka_env, "env-alias");
    assert!(tmp_env.is_none());

    let (p_b64, sp_b64, kp_b64, ka_b64, tmp_b64): (
        PathBuf,
        String,
        String,
        String,
        Option<PathBuf>,
    ) = resolve_android_signing_spec_with_env(
        &default_cfg,
        &staging_dir,
        |key: &str| match key {
            "EUV_ANDROID_KEYSTORE_BASE64" => Some("SGVsbG8=".to_string()),
            "EUV_ANDROID_KEYSTORE_PASS" => Some("b64-pass".to_string()),
            "EUV_ANDROID_KEY_PASS" => Some("b64-key".to_string()),
            "EUV_ANDROID_KEY_ALIAS" => Some("b64-alias".to_string()),
            _ => None,
        },
        Some(fake_home.clone()),
    )
    .unwrap();
    assert_eq!(tmp_b64.as_ref(), Some(&p_b64));
    assert_eq!(fs::read(&p_b64).unwrap(), b"Hello");
    assert_eq!(sp_b64, "b64-pass");
    assert_eq!(kp_b64, "b64-key");
    assert_eq!(ka_b64, "b64-alias");

    assert!(
        resolve_android_signing_spec_with_env(
            &default_cfg,
            &staging_dir,
            |key: &str| match key {
                "EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE" => Some("true".to_string()),
                _ => None,
            },
            Some(fake_home.clone()),
        )
        .is_err()
    );
    assert!(
        resolve_android_signing_spec_with_env(&default_cfg, &staging_dir, |_: &str| None, None)
            .is_err()
    );

    let (p_dbg, sp_dbg, kp_dbg, ka_dbg, _): (PathBuf, String, String, String, Option<PathBuf>) =
        resolve_android_signing_spec_with_env(
            &default_cfg,
            &staging_dir,
            |key: &str| match key {
                "EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE" => Some("0".to_string()),
                _ => None,
            },
            Some(fake_home.clone()),
        )
        .unwrap();
    assert_eq!(p_dbg, android_dir.join("debug.keystore"));
    assert_eq!(sp_dbg, "android");
    assert_eq!(kp_dbg, "android");
    assert_eq!(ka_dbg, "androiddebugkey");

    let rel_ks: PathBuf = android_dir.join("euv-showcase-release.keystore");
    let rel_env: PathBuf = android_dir.join("euv-showcase-release.env");
    fs::write(&rel_ks, b"fake-ks").unwrap();
    fs::write(
        &rel_env,
        "EUV_ANDROID_KEYSTORE_PASS=local-store\nEUV_ANDROID_KEY_PASS=local-key\nEUV_ANDROID_KEY_ALIAS=euv-showcase\n",
    )
    .unwrap();
    let (p_rel, sp_rel, kp_rel, ka_rel, tmp_rel): (
        PathBuf,
        String,
        String,
        String,
        Option<PathBuf>,
    ) = resolve_android_signing_spec_with_env(
        &default_cfg,
        &staging_dir,
        |key: &str| match key {
            "EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE" => Some("yes".to_string()),
            _ => None,
        },
        Some(fake_home),
    )
    .unwrap();
    assert_eq!(p_rel, rel_ks);
    assert_eq!(sp_rel, "local-store");
    assert_eq!(kp_rel, "local-key");
    assert_eq!(ka_rel, "euv-showcase");
    assert!(tmp_rel.is_none());

    #[cfg(unix)]
    {
        let fake_apksigner: PathBuf = staging_dir.join("fake-apksigner.sh");
        fs::write(&fake_apksigner, "#!/bin/sh\nexit 0\n").unwrap();
        let _: io::Result<()> = fs::set_permissions(&fake_apksigner, Permissions::from_mode(0o755));
        let aligned_apk: PathBuf = staging_dir.join("aligned.apk");
        let signed_apk: PathBuf = staging_dir.join("signed.apk");
        fs::write(&aligned_apk, b"fake-apk").unwrap();
        let toolchain: AndroidToolchain = AndroidToolchain {
            sdk_root: staging_dir.clone(),
            ndk_root: staging_dir.clone(),
            api_level: "35".to_string(),
            build_tools: "35.0.0".to_string(),
            host_tag: "darwin-x86_64".to_string(),
            ndk_llvm_bin: staging_dir.clone(),
            android_jar: staging_dir.clone(),
            aapt2_bin: fake_apksigner.clone(),
            d8_bin: fake_apksigner.clone(),
            zipalign_bin: fake_apksigner.clone(),
            apksigner_bin: fake_apksigner,
            adb_bin: staging_dir.clone(),
            emulator_bin: staging_dir.clone(),
        };
        let mut sign_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
        let _: &mut AndroidBuildConfig = sign_cfg
            .set_keystore_path(Some(rel_ks))
            .set_keystore_pass(Some("local-store".to_string()))
            .set_key_pass(Some("local-key".to_string()))
            .set_key_alias(Some("euv-showcase".to_string()));
        sign_and_verify_apk(&sign_cfg, &toolchain, &aligned_apk, &signed_apk).unwrap();
    }

    let _: io::Result<()> = fs::remove_dir_all(&temp_root);
}

#[test]
fn android_bridge_http_download_persistence_and_permissions_superset() {
    let root: PathBuf = create_temp_workspace("android-perms-bridge", "0.73.31");
    assert_eq!(ENV_EUV_BUILD_VERSION, "EUV_BUILD_VERSION");
    assert_eq!(ENV_APPLE_BUILD_VERSION, "EUV_BUILD_VERSION");
    assert_eq!(ENV_DESKTOP_BUILD_VERSION, "EUV_BUILD_VERSION");
    assert_eq!(ENV_WEB_BUILD_VERSION, "EUV_BUILD_VERSION");
    let mut cfg_no_backup: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = cfg_no_backup
        .set_workspace_root(root.clone())
        .set_retain_data_on_uninstall(false)
        .set_shell_only(true);
    let report_no_backup: AndroidBuildReport = build_android_apk(&cfg_no_backup, None).unwrap();
    let staging: &Path = report_no_backup.get_build_dir();
    let nsc_xml: String =
        fs::read_to_string(staging.join("res/xml/network_security_config.xml")).unwrap();
    assert!(nsc_xml.contains("cleartextTrafficPermitted=\"true\""));
    assert!(nsc_xml.contains("<certificates src=\"system\" />"));
    assert!(nsc_xml.contains("<certificates src=\"user\" />"));
    let manifest: String = fs::read_to_string(staging.join("AndroidManifest.xml")).unwrap();
    assert!(manifest.contains("android:usesCleartextTraffic=\"true\""));
    assert!(manifest.contains("android:networkSecurityConfig=\"@xml/network_security_config\""));
    assert!(manifest.contains("android:requestLegacyExternalStorage=\"true\""));
    assert!(manifest.contains("android:preserveLegacyExternalStorage=\"true\""));
    assert!(!manifest.contains("FileProvider"));
    for perm in [
        "android.permission.INTERNET",
        "android.permission.ACCESS_NETWORK_STATE",
        "android.permission.ACCESS_WIFI_STATE",
        "android.permission.CHANGE_WIFI_STATE",
        "android.permission.CAMERA",
        "android.permission.RECORD_AUDIO",
        "android.permission.MODIFY_AUDIO_SETTINGS",
        "android.permission.ACCESS_FINE_LOCATION",
        "android.permission.ACCESS_COARSE_LOCATION",
        "android.permission.READ_MEDIA_IMAGES",
        "android.permission.READ_MEDIA_VIDEO",
        "android.permission.READ_MEDIA_AUDIO",
        "android.permission.MANAGE_EXTERNAL_STORAGE",
        "android.permission.POST_NOTIFICATIONS",
        "android.permission.REQUEST_INSTALL_PACKAGES",
        "android.permission.BLUETOOTH_CONNECT",
        "android.permission.BLUETOOTH_SCAN",
        "android.permission.NFC",
        "android.permission.USE_BIOMETRIC",
        "android.permission.FOREGROUND_SERVICE_DATA_SYNC",
        "android.permission.WAKE_LOCK",
    ] {
        assert!(manifest.contains(perm), "missing Android permission {perm}");
    }
    for feat in [
        "android.hardware.camera",
        "android.hardware.microphone",
        "android.hardware.location.gps",
        "android.hardware.bluetooth",
        "android.hardware.nfc",
    ] {
        assert!(
            manifest.contains(&format!(
                "<uses-feature android:name=\"{feat}\" android:required=\"false\" />"
            )),
            "missing optional Android feature {feat}"
        );
    }
    let bridge_java: String =
        fs::read_to_string(staging.join("java/dev/euv/showcase/EuvNativeBridge.java")).unwrap();
    for needle in [
        "private static void setEnvIfMissing(String key, String value)",
        "Os.getenv(key)",
        "Os.setenv(key, value, false)",
        "private static void ensureStorageEnvironment(Activity activity)",
        "\"HOME\"",
        "\"XDG_CONFIG_HOME\"",
        "\"XDG_DATA_HOME\"",
        "\"XDG_CACHE_HOME\"",
        "\"EUV_PREFS_PATH\"",
        "\"TMPDIR\"",
        "\"EUV_UPDATES_DIR\"",
        "public static byte[] httpDownloadResult(String urlStr, String destPath)",
        "public static boolean httpDownload(String urlStr, String destPath)",
        "resolveEnvProxy",
        "EUV_PROXY_URL",
        "X-GitHub-Api-Version",
        "2022-11-28",
        "currentUrl.contains(\"/releases\")",
        "\"/releases/download/\"",
        "\"/releases/assets/\"",
        "destPath + \".part\"",
        "conn.setRequestProperty(\"Range\"",
        "code == 416",
        "code == 206",
        "setReadTimeout(15000)",
        "partFile.renameTo(outFile)",
        "getFD().sync()",
    ] {
        assert!(
            bridge_java.contains(needle),
            "missing bridge token: {needle}"
        );
    }
    let activity_java: String =
        fs::read_to_string(staging.join("java/dev/euv/showcase/EuvActivity.java")).unwrap();
    assert!(activity_java.contains("latch.await(750L, TimeUnit.MILLISECONDS);"));
    assert!(activity_java.contains("latch.await(500L, TimeUnit.MILLISECONDS);"));
    assert!(activity_java.contains("EuvNativeBridge.nativeSystemLifecycle(handle, 4);"));
    assert!(activity_java.contains("private volatile Runnable pendingImeShowRunnable = null;"));
    assert!(activity_java.contains("private void cancelPendingImeShow()"));
    assert!(activity_java.contains("imeShrinking = rawImeHeight < cachedImeHeight;"));
    assert!(activity_java.contains("if (imeHiddenNow || imeShrinking) {"));
    assert!(activity_java.contains("if (alreadyVisible && hasFocus()) {"));
    assert!(activity_java.contains("pendingImeShowRunnable = retryShow;"));
    let host_rs: String = fs::read_to_string(staging.join("rust/src/lib.rs")).unwrap();
    assert!(host_rs.contains("get_java_vm:"));
    assert!(host_rs.contains("HTTP_DOWNLOAD_RESULT_METHOD"));
    assert!(host_rs.contains("httpDownloadResult"));
    assert!(host_rs.contains("dest_path.is_none()"));
    let mut cfg_backup: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = cfg_backup
        .set_workspace_root(root.clone())
        .set_retain_data_on_uninstall(true)
        .set_shell_only(true);
    let report_backup: AndroidBuildReport = build_android_apk(&cfg_backup, None).unwrap();
    assert!(
        report_backup
            .get_build_dir()
            .join("res/xml/network_security_config.xml")
            .is_file()
    );
    assert!(
        report_backup
            .get_build_dir()
            .join("res/xml/backup_rules.xml")
            .is_file()
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn apple_harmony_and_oppo_watch_permissions_superset_and_resources() {
    let ios_plist: String = render_ios_info_plist("0.73.31", "7331", "dev.euv.test");
    for key in [
        "NSCameraUsageDescription",
        "NSMicrophoneUsageDescription",
        "NSPhotoLibraryUsageDescription",
        "NSPhotoLibraryAddUsageDescription",
        "NSLocationWhenInUseUsageDescription",
        "NSBluetoothAlwaysUsageDescription",
        "NSLocalNetworkUsageDescription",
        "NSFaceIDUsageDescription",
        "NSSpeechRecognitionUsageDescription",
        "NSContactsUsageDescription",
        "NSCalendarsUsageDescription",
        "NSRemindersUsageDescription",
        "NSMotionUsageDescription",
        "UIFileSharingEnabled",
        "LSSupportsOpeningDocumentsInPlace",
        "UIBackgroundModes",
        "NSBonjourServices",
        "NSAppTransportSecurity",
    ] {
        assert!(ios_plist.contains(key), "missing iOS plist key {key}");
    }
    assert!(
        APPLE_IOS_MAIN_M_TEMPLATE.contains("if (!([v isFirstResponder] && v.keyboardVisible))")
    );
    let watch_plist: String = render_watchos_info_plist("0.73.31", "7331", "dev.euv.test.watch");
    for key in [
        "NSAppTransportSecurity",
        "UIBackgroundModes",
        "NSMicrophoneUsageDescription",
        "NSLocationWhenInUseUsageDescription",
        "NSBluetoothAlwaysUsageDescription",
        "NSMotionUsageDescription",
    ] {
        assert!(watch_plist.contains(key), "missing watchOS plist key {key}");
    }
    let root: PathBuf = create_temp_workspace("ohos-oppo-perms", "0.73.31");
    let mut ohos_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = ohos_cfg
        .set_workspace_root(root.clone())
        .set_device_kind(HarmonyDeviceKind::Phone)
        .set_shell_only(true);
    let ohos_report: HarmonyBuildReport = build_harmony_app(&ohos_cfg, None).unwrap();
    let ohos_module: String = fs::read_to_string(
        ohos_report
            .get_out_dir()
            .join("entry/src/main/module.json5"),
    )
    .unwrap();
    for perm in [
        "ohos.permission.INTERNET",
        "ohos.permission.CAMERA",
        "ohos.permission.MICROPHONE",
        "ohos.permission.READ_MEDIA",
        "ohos.permission.APPROXIMATELY_LOCATION",
        "ohos.permission.ACCESS_BLUETOOTH",
        "ohos.permission.KEEP_BACKGROUND_RUNNING",
        "$string:permission_reason",
        "usedScene",
    ] {
        assert!(ohos_module.contains(perm), "missing OHOS token {perm}");
    }
    for rel_str in [
        "AppScope/resources/base/element/string.json",
        "entry/src/main/resources/base/element/string.json",
    ] {
        let string_json: String =
            fs::read_to_string(ohos_report.get_out_dir().join(rel_str)).unwrap();
        assert!(string_json.contains("\"name\": \"permission_reason\""));
    }
    let mut oppo_cfg: WearableBuildConfig = WearableBuildConfig::default();
    let _: &mut WearableBuildConfig = oppo_cfg
        .set_workspace_root(root.clone())
        .set_vendors(vec![WearableVendor::OppoWatch])
        .set_shell_only(true);
    let _: WearableBuildReport = build_wearable_targets(&oppo_cfg, None).unwrap();
    let oppo_dir: PathBuf = root.join("dist/wearable/oppo-watch");
    let oppo_manifest: String = fs::read_to_string(oppo_dir.join("AndroidManifest.xml")).unwrap();
    assert!(oppo_manifest.contains("android:usesCleartextTraffic=\"true\""));
    assert!(
        oppo_manifest.contains("android:networkSecurityConfig=\"@xml/network_security_config\"")
    );
    assert!(oppo_manifest.contains("android:requestLegacyExternalStorage=\"true\""));
    assert!(oppo_manifest.contains("android:preserveLegacyExternalStorage=\"true\""));
    assert!(oppo_manifest.contains("android.permission.INTERNET"));
    assert!(oppo_manifest.contains("android.permission.BLUETOOTH_CONNECT"));
    let oppo_nsc: String =
        fs::read_to_string(oppo_dir.join("res/xml/network_security_config.xml")).unwrap();
    assert!(oppo_nsc.contains("<certificates src=\"user\" />"));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_touch_history_move_lock_steady_fps_and_ios_app_support_updates_dir() {
    let root: PathBuf = create_temp_workspace("mobile-touch-ios-updates", "0.75.3");
    let mut and_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = and_cfg
        .set_workspace_root(root.clone())
        .set_shell_only(true);
    let and_rep: AndroidBuildReport = build_android_apk(&and_cfg, None).unwrap();
    let activity_java: String = fs::read_to_string(
        and_rep
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvActivity.java"),
    )
    .unwrap();
    for needle in [
        "private static final int TOUCH_BATCH_CAP = 64;",
        "int historySize = event.getHistorySize();",
        "event.getHistoricalX(i, h)",
        "event.getHistoricalY(i, h)",
        "pumpActive = needsNext;",
    ] {
        assert!(
            activity_java.contains(needle),
            "EuvActivity.java missing touch responsiveness token: {needle}"
        );
    }
    let do_frame_idx: usize = activity_java
        .find("public void doFrame(long frameTimeNanos)")
        .expect("doFrame must exist");
    let idle_runnable_idx: usize = activity_java
        .find("private final Runnable idleSettleRunnable")
        .expect("idleSettleRunnable must exist");
    let do_frame_body: &str = &activity_java[do_frame_idx..idle_runnable_idx];
    assert!(
        !do_frame_body.contains("ensureSurfaceFrameRateLocked("),
        "doFrame must not toggle Surface.setFrameRate on every wake/idle frame"
    );
    for needle in [
        "NSApplicationSupportDirectory",
        "stringByAppendingPathComponent:@\"euv-updates\"",
        "setenv(\"EUV_UPDATES_DIR\", [updatesDir UTF8String], 0);",
    ] {
        assert!(
            APPLE_IOS_MAIN_M_TEMPLATE.contains(needle),
            "iOS main.m missing persistent EUV_UPDATES_DIR token: {needle}"
        );
    }
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_launch_bg_never_mutates_night_mode_or_pokes_fullscreen_bars() {
    let root: PathBuf = create_temp_workspace("mobile-launch-bg-no-loop", "0.77.15");
    let mut and_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = and_cfg
        .set_workspace_root(root.clone())
        .set_shell_only(true);
    let and_rep: AndroidBuildReport = build_android_apk(&and_cfg, None).unwrap();
    let activity_java: String = fs::read_to_string(
        and_rep
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvActivity.java"),
    )
    .unwrap();
    assert!(
        !activity_java.contains("setApplicationNightMode"),
        "EuvActivity.java must not call setApplicationNightMode from launch_bg persistence"
    );
    let fn_start: usize = activity_java
        .find("void applyAndPersistLaunchBackground(String hexRgb, boolean isDark)")
        .expect("applyAndPersistLaunchBackground must exist");
    let fn_end: usize = activity_java[fn_start..]
        .find("private void onFirstFramePresentedFromRenderThread()")
        .map(|off: usize| fn_start + off)
        .expect("end of applyAndPersistLaunchBackground");
    let fn_body: &str = &activity_java[fn_start..fn_end];
    assert!(
        fn_body.contains("if (!immersiveFullscreen)"),
        "applyAndPersistLaunchBackground must not poke system bars while immersiveFullscreen is active"
    );
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn mobile_notifications_attach_click_to_jump_deep_link_intents_and_ios_delegate() {
    let root: PathBuf = create_temp_workspace("mobile-notif-click-jump", "0.77.15");
    let mut and_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = and_cfg
        .set_workspace_root(root.clone())
        .set_shell_only(true);
    let and_rep: AndroidBuildReport = build_android_apk(&and_cfg, None).unwrap();
    let bridge_java: String = fs::read_to_string(
        and_rep
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvNativeBridge.java"),
    )
    .unwrap();
    let activity_java: String = fs::read_to_string(
        and_rep
            .get_build_dir()
            .join("java/dev/euv/showcase/EuvActivity.java"),
    )
    .unwrap();
    for needle in [
        "buildNotificationPendingIntent",
        "PendingIntent.getActivity",
        "Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP",
        "euv_notification_route",
        "setContentIntent(",
    ] {
        assert!(
            bridge_java.contains(needle),
            "EuvNativeBridge.java missing notification click token: {needle}"
        );
    }
    let set_intent_hits: usize = bridge_java.matches(".setContentIntent(").count();
    assert!(
        set_intent_hits >= 2,
        "EuvNativeBridge.java must attach setContentIntent on both standard/island and progress notifications, found {set_intent_hits}"
    );
    assert!(
        activity_java.contains("euv_notification_route"),
        "EuvActivity.java forwardIntentDeepLink must support euv_notification_route extra"
    );
    for needle in [
        "UNUserNotificationCenterDelegate",
        "currentNotificationCenter].delegate = self",
        "willPresentNotification:",
        "didReceiveNotificationResponse:",
        "euv_deep_link",
        "euvDispatchOrQueueDeepLink",
    ] {
        assert!(
            APPLE_IOS_MAIN_M_TEMPLATE.contains(needle),
            "iOS main.m missing notification click-to-jump token: {needle}"
        );
    }
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn android_gles3_pbr_template_uploads_sky_view_proj_and_rebinds_base_vertex() {
    for needle in [
        "sky_vp_loc: glGetUniformLocation(sky_program, c\"u_view_proj\".as_ptr())",
        "glUniformMatrix4fv(res.sky_vp_loc, 1, GL_FALSE, sky_vp.as_ptr())",
        "(batch.get_base_vertex() as usize).saturating_mul(24)",
        "(batch.get_base_vertex() as usize).saturating_mul(16)",
    ] {
        assert!(
            ANDROID_HOST_LIB_RS_TEMPLATE.contains(needle),
            "Android GLES3 PBR template missing token: {needle}"
        );
    }
    let dir: PathBuf = create_temp_workspace("zero-js-unified-shell", "0.77.15");
    let out_dir: PathBuf = dir.join("web_out");
    fs::create_dir_all(&out_dir).unwrap();
    fs::write(out_dir.join("demo_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
    let idx: PathBuf = package_zero_js_web_bundle(&out_dir, "Demo <App>").unwrap();
    let html: String = fs::read_to_string(&idx).unwrap();
    assert!(html.contains("euv_launch_bg"));
    assert!(html.contains("arrayBuffer()"));
    assert!(html.contains("Demo &lt;App&gt;"));
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[test]
fn shared_wasm_host_plan_uses_showcase_paths_and_bindgen_out_name() {
    let ws: PathBuf = PathBuf::from("/tmp/euv-ws");
    let stage: PathBuf = PathBuf::from("/tmp/euv-stage");
    for (release, profile, target_opt, expected_prefix) in [
        (true, "release", Some("/tmp/euv-target"), "/tmp/euv-target"),
        (false, "debug", Some("   "), "/tmp/euv-ws/target"),
        (false, "debug", None, "/tmp/euv-ws/target"),
    ] {
        let (showcase_dir, raw_wasm, raw_js, args): (PathBuf, PathBuf, PathBuf, Vec<OsString>) =
            resolve_shared_wasm_host_plan(&ws, &stage, target_opt, release);
        assert_eq!(showcase_dir, ws.join("showcase"));
        assert_eq!(raw_wasm, stage.join("euv_showcase_bg.wasm"));
        assert_eq!(raw_js, stage.join("euv_showcase.js"));
        let strs: Vec<String> = args
            .iter()
            .map(|a: &OsString| a.to_string_lossy().into_owned())
            .collect();
        assert!(strs.iter().any(|s: &String| s == "euv_showcase"));
        let wasm_arg: &String = strs.last().unwrap();
        assert!(wasm_arg.starts_with(expected_prefix));
        assert!(wasm_arg.ends_with(&format!("{profile}/euv_showcase.wasm")));
    }
}

#[test]
fn shared_wasm_host_runner_exercises_showcase_build_opt_fallback_and_reuse() {
    let root: PathBuf = create_temp_workspace("shared-wasm-host-runner", "0.78.4");
    let canonical_root: PathBuf = fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
    let default_stage: PathBuf = canonical_root.join("target/mobile-hosts/euv-host-wasm");
    let mut debug_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
    let _: &mut SharedWasmHostConfig = debug_cfg
        .set_workspace_root(root.clone())
        .set_release(false)
        .set_skip_wasm_opt(false)
        .set_reuse_existing(false);
    let mut debug_calls: Vec<String> = Vec::new();
    let debug_stage_ref: PathBuf = default_stage.clone();
    let debug_root_ref: PathBuf = canonical_root.clone();
    let debug_artifacts: SharedWasmHostArtifacts = build_shared_wasm_host_with_runner(
        &debug_cfg,
        |cmd: &Path,
         args: &[&OsStr],
         cwd: Option<&Path>,
         envs: &[(&str, &OsStr)]|
         -> io::Result<()> {
            let cmd_name: String = cmd.to_string_lossy().into_owned();
            let arg_list: Vec<String> = args
                .iter()
                .map(|a: &&OsStr| a.to_string_lossy().into_owned())
                .collect();
            debug_calls.push(cmd_name.clone());
            if cmd_name == "cargo" {
                assert_eq!(cwd, Some(debug_root_ref.join("showcase").as_path()));
                assert!(envs.is_empty());
                assert!(!arg_list.iter().any(|s: &String| s == "--release"));
            } else if cmd_name == "wasm-bindgen" {
                assert!(arg_list.iter().any(|s: &String| s == "euv_showcase"));
                fs::write(debug_stage_ref.join("euv_showcase_bg.wasm"), b"\0asmdebug")?;
                fs::write(
                    debug_stage_ref.join("euv_showcase.js"),
                    "let wasm_bindgen = {};",
                )?;
            }
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(debug_calls, vec!["cargo", "wasm-bindgen"]);
    assert_eq!(debug_artifacts.get_wasm_bytes(), 9);
    assert!(debug_artifacts.get_glue_cjs_path().is_file());
    assert!(debug_artifacts.get_glue_esm_path().is_file());
    let mut reuse_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
    let _: &mut SharedWasmHostConfig = reuse_cfg
        .set_workspace_root(root.clone())
        .set_stage_dir(Some(default_stage.clone()))
        .set_reuse_existing(true);
    let reused: SharedWasmHostArtifacts = build_shared_wasm_host(&reuse_cfg).unwrap();
    assert_eq!(reused.get_wasm_bytes(), 9);
    assert_eq!(reused.get_wasm_path(), debug_artifacts.get_wasm_path());
    let opt_stage: PathBuf = root.join("stage-opt");
    let mut rel_opt_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
    let _: &mut SharedWasmHostConfig = rel_opt_cfg
        .set_workspace_root(root.clone())
        .set_stage_dir(Some(opt_stage.clone()))
        .set_release(true)
        .set_skip_wasm_opt(false)
        .set_reuse_existing(false);
    let mut opt_calls: Vec<String> = Vec::new();
    let opt_stage_ref: PathBuf = opt_stage.clone();
    let opt_artifacts: SharedWasmHostArtifacts = build_shared_wasm_host_with_runner(
        &rel_opt_cfg,
        |cmd: &Path,
         args: &[&OsStr],
         _cwd: Option<&Path>,
         envs: &[(&str, &OsStr)]|
         -> io::Result<()> {
            let cmd_name: String = cmd.to_string_lossy().into_owned();
            let arg_list: Vec<String> = args
                .iter()
                .map(|a: &&OsStr| a.to_string_lossy().into_owned())
                .collect();
            opt_calls.push(cmd_name.clone());
            if cmd_name == "cargo" {
                assert!(arg_list.iter().any(|s: &String| s == "--release"));
                assert_eq!(envs.len(), 1);
            } else if cmd_name == "wasm-bindgen" {
                fs::write(
                    opt_stage_ref.join("euv_showcase_bg.wasm"),
                    b"\0asmraw123456",
                )?;
                fs::write(
                    opt_stage_ref.join("euv_showcase.js"),
                    "let wasm_bindgen = {};",
                )?;
            } else if cmd_name == "wasm-opt" {
                fs::write(opt_stage_ref.join("euv_app.wasm.tmp"), b"\0asmopt")?;
            }
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(opt_calls, vec!["cargo", "wasm-bindgen", "wasm-opt"]);
    assert_eq!(opt_artifacts.get_wasm_bytes(), 7);
    let fallback_stage: PathBuf = root.join("stage-fallback");
    let mut rel_fb_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
    let _: &mut SharedWasmHostConfig = rel_fb_cfg
        .set_workspace_root(root.clone())
        .set_stage_dir(Some(fallback_stage.clone()))
        .set_release(true)
        .set_skip_wasm_opt(false)
        .set_reuse_existing(false);
    let fb_stage_ref: PathBuf = fallback_stage.clone();
    let fb_artifacts: SharedWasmHostArtifacts = build_shared_wasm_host_with_runner(
        &rel_fb_cfg,
        |cmd: &Path,
         _args: &[&OsStr],
         _cwd: Option<&Path>,
         _envs: &[(&str, &OsStr)]|
         -> io::Result<()> {
            let cmd_name: String = cmd.to_string_lossy().into_owned();
            if cmd_name == "wasm-bindgen" {
                fs::write(fb_stage_ref.join("euv_showcase_bg.wasm"), b"\0asmfallback")?;
                fs::write(
                    fb_stage_ref.join("euv_showcase.js"),
                    "let wasm_bindgen = {};",
                )?;
            } else if cmd_name == "wasm-opt" {
                return Err(Error::new(ErrorKind::NotFound, "wasm-opt unavailable"));
            }
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(fb_artifacts.get_wasm_bytes(), 12);
    let missing_stage: PathBuf = root.join("stage-missing");
    let mut missing_cfg: SharedWasmHostConfig = SharedWasmHostConfig::default();
    let _: &mut SharedWasmHostConfig = missing_cfg
        .set_workspace_root(root.clone())
        .set_stage_dir(Some(missing_stage.clone()))
        .set_release(false)
        .set_reuse_existing(false);
    let missing_wasm: io::Result<SharedWasmHostArtifacts> = build_shared_wasm_host_with_runner(
        &missing_cfg,
        |_cmd: &Path,
         _args: &[&OsStr],
         _cwd: Option<&Path>,
         _envs: &[(&str, &OsStr)]|
         -> io::Result<()> { Ok(()) },
    );
    assert_eq!(missing_wasm.unwrap_err().kind(), ErrorKind::NotFound);
    let missing_js_ref: PathBuf = missing_stage.clone();
    let missing_js: io::Result<SharedWasmHostArtifacts> = build_shared_wasm_host_with_runner(
        &missing_cfg,
        |cmd: &Path,
         _args: &[&OsStr],
         _cwd: Option<&Path>,
         _envs: &[(&str, &OsStr)]|
         -> io::Result<()> {
            if cmd == Path::new("wasm-bindgen") {
                fs::write(missing_js_ref.join("euv_showcase_bg.wasm"), b"\0asm")?;
            }
            Ok(())
        },
    );
    assert_eq!(missing_js.unwrap_err().kind(), ErrorKind::NotFound);
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

#[test]
fn mobile_templates_delegate_guest_ime_swap_gen_and_download_cancellation() {
    let android_rs: &str = include_str!("../../src/builder/android/host_lib.rs.tmpl");
    assert!(
        android_rs
            .contains("h.app.active_ime_delete_surrounding_utf16(before_target, after_target)"),
        "Android deleteSurrounding must delegate to App::active_ime_delete_surrounding_utf16 for active guest WASM"
    );
    assert!(
        android_rs.contains("h.app.guest_swap_generation()"),
        "Android guest updater sync must track App::guest_swap_generation()"
    );
    assert!(
        android_rs.contains("cancelHttpDownload"),
        "Android host bridge must invoke cancelHttpDownload(downloadId) on cancel"
    );
    let android_java: &str = include_str!("../../src/builder/android/euv_native_bridge.java.tmpl");
    assert!(
        android_java.contains("\"EUV_UPDATE_CACHE_DIR\""),
        "Android ensureStorageEnvironment must set EUV_UPDATE_CACHE_DIR"
    );
    assert!(
        android_java.contains("ConcurrentHashMap"),
        "Android bridge must track active HttpURLConnection downloads by ID"
    );
    assert!(
        android_java.contains("public static void cancelHttpDownload(long downloadId)"),
        "Android bridge must expose cancelHttpDownload(long downloadId)"
    );
    let ios_rs: &str = include_str!("../../src/builder/apple/ios_host_lib.rs.tmpl");
    assert!(
        ios_rs.contains("h.app.active_ime_context()"),
        "iOS euv_ios_ime_context must delegate to App::active_ime_context()"
    );
    assert!(
        ios_rs.contains("h.app.active_ime_cursor_rect()"),
        "iOS euv_ios_get_ime_rect must delegate to App::active_ime_cursor_rect()"
    );
    assert!(
        ios_rs.contains("h.app.active_ime_replace_utf16("),
        "iOS euv_ios_ime_replace_utf16 must delegate to App::active_ime_replace_utf16()"
    );
    assert!(
        ios_rs.contains("h.app.guest_swap_generation()"),
        "iOS guest updater sync must track App::guest_swap_generation()"
    );
    let ios_m: &str = include_str!("../../src/builder/apple/ios_main.m.tmpl");
    assert!(
        ios_m.contains("NSURLSessionDataDelegate"),
        "iOS HTTP downloader must stream chunks to .part via NSURLSessionDataTask + NSURLSessionDataDelegate"
    );
    assert!(
        ios_m.contains("NSURLErrorNetworkConnectionLost"),
        "iOS HTTP downloader must retry transient NSURLErrorNetworkConnectionLost errors"
    );
    assert!(
        !ios_m.contains("if ([v isFirstResponder]) {\n                            [v resignFirstResponder];\n                        }"),
        "iOS ime show must not resignFirstResponder when already first responder"
    );
}

#[test]
fn web_shell_boot_guards_compile_streaming_fallback_against_network_errors() {
    assert!(WEB_SHELL_BOOT_BODY.contains("WebAssembly.compileStreaming"));
    assert!(WEB_SHELL_BOOT_BODY.contains("WebAssembly.compile(ab)"));
    assert!(
        !WEB_SHELL_BOOT_BODY.contains("try{return await WebAssembly.compileStreaming(wasmResp);}catch(_e){const fb=await fetch(url);"),
        "WEB_SHELL_BOOT_BODY must not unconditionally refetch on mid-stream network aborts"
    );
}

#[test]
fn mobile_templates_expose_android_accessibility_node_provider_and_ios_keychain_dispatch() {
    let android_activity: &str = include_str!("../../src/builder/android/euv_activity.java.tmpl");
    let android_bridge: &str =
        include_str!("../../src/builder/android/euv_native_bridge.java.tmpl");
    assert!(
        android_activity.contains("extends AccessibilityNodeProvider"),
        "Android canvas view must provide a real AccessibilityNodeProvider subclass"
    );
    assert!(
        android_activity
            .contains("public AccessibilityNodeProvider getAccessibilityNodeProvider()"),
        "Android EuvCanvasView must override getAccessibilityNodeProvider()"
    );
    assert!(
        android_activity.contains(
            "public AccessibilityNodeInfo createAccessibilityNodeInfo(int virtualViewId)"
        ),
        "Android AccessibilityNodeProvider must populate virtual AccessibilityNodeInfo nodes"
    );
    assert!(
        android_activity.contains(
            "public boolean performAction(int virtualViewId, int action, Bundle arguments)"
        ),
        "Android AccessibilityNodeProvider must handle TalkBack actions"
    );
    assert!(
        android_activity.contains("EuvNativeBridge.getLatestA11yTreeJson()"),
        "Android AccessibilityNodeProvider must parse latestA11yTreeJson"
    );
    assert!(
        android_bridge.contains("notifyA11yTreeUpdated()"),
        "Android a11y_tree action must notify EuvActivity accessibility provider"
    );
    let ios_m: &str = include_str!("../../src/builder/apple/ios_main.m.tmpl");
    assert!(
        ios_m.contains("[k isEqualToString:@\"keychain\"]"),
        "iOS native action dispatcher must handle keychain mutations"
    );
    assert!(
        ios_m.contains("euvKeychainMirrorSet(") && ios_m.contains("euvKeychainMirrorDelete("),
        "iOS keychain action must reuse euvKeychainMirrorSet and euvKeychainMirrorDelete"
    );
}
