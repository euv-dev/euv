use super::*;

fn raw_http_exchange(
    addr: SocketAddr,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
) -> String {
    let mut stream: TcpStream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut req: String = format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\n");
    for (name, val) in extra_headers.iter() {
        req.push_str(&format!("{name}: {val}\r\n"));
    }
    req.push_str("Connection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).unwrap();
    stream.flush().unwrap();
    let mut bytes: Vec<u8> = Vec::new();
    let _: usize = stream.read_to_end(&mut bytes).unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn extract_header_value(response: &str, header_name_lower: &str) -> Option<String> {
    let head: &str = response.split("\r\n\r\n").next().unwrap_or(response);
    for line in head.lines().skip(1) {
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case(header_name_lower)
        {
            return Some(value.trim().to_string());
        }
    }
    None
}

fn split_http_body(response: &str) -> &str {
    response
        .split_once("\r\n\r\n")
        .map_or("", |pair: (&str, &str)| pair.1)
}

#[test]
fn hot_ota_keygen_and_init_create_store_and_config_without_leaking_secret() {
    let key1: KeygenReport = generate_ota_keygen_report().unwrap();
    let key2: KeygenReport = generate_ota_keygen_report().unwrap();
    assert_eq!(key1.get_signing_key().len(), 64);
    assert_eq!(key1.get_bit_length(), 256);
    assert_eq!(key1.get_env_var(), DEFAULT_OTA_SIGNING_KEY_ENV);
    assert!(key1.get_export_hint().contains(key1.get_signing_key()));
    assert_ne!(key1.get_signing_key(), key2.get_signing_key());
    assert!(DynamicCrypto::is_valid_sha256_hex(key1.get_signing_key()));
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_ota_init_test");
    drop(fs::remove_dir_all(&base));
    let store_dir: PathBuf = base.join(".euv-updates");
    let config_file: PathBuf = base.join(DEFAULT_OTA_CONFIG_FILE);
    let mut init_cfg: OtaInitConfig = OtaInitConfig::default();
    let _: &mut OtaInitConfig = init_cfg
        .set_store_root(store_dir.clone())
        .set_project("demo-app".to_string())
        .set_channel("staging".to_string())
        .set_config_path(Some(config_file.clone()));
    let report: OtaInitReport = init_ota_store(&init_cfg).unwrap();
    assert_eq!(report.get_project(), "demo-app");
    assert_eq!(report.get_channel(), "staging");
    assert_eq!(report.get_signing_key().len(), 64);
    assert!(store_dir.join(STORE_DIR_STAGING).is_dir());
    assert!(
        store_dir
            .join(STORE_DIR_BLOBS)
            .join(STORE_DIR_SHA256)
            .is_dir()
    );
    assert!(store_dir.join(STORE_DIR_RELEASES).is_dir());
    assert!(store_dir.join(STORE_DIR_CHANNELS).is_dir());
    assert!(
        store_dir
            .join(STORE_DIR_STATE)
            .join(STORE_DIR_EVENTS)
            .is_dir()
    );
    assert!(config_file.is_file());
    let raw_cfg: String = fs::read_to_string(&config_file).unwrap();
    assert!(!raw_cfg.contains(report.get_signing_key()));
    let parsed_cfg: OtaProjectConfig = from_str::<OtaProjectConfig>(&raw_cfg).unwrap();
    assert_eq!(parsed_cfg.get_schema_version(), OTA_CONFIG_SCHEMA_V1);
    assert_eq!(parsed_cfg.get_project(), "demo-app");
    assert_eq!(parsed_cfg.get_channel(), "staging");
    assert_eq!(
        parsed_cfg.get_signing_key_env(),
        DEFAULT_OTA_SIGNING_KEY_ENV
    );
    let default_srv: UpdateServerConfig = UpdateServerConfig::default();
    assert_eq!(
        default_srv.get_store_root(),
        &PathBuf::from(DEFAULT_UPDATE_STORE_PATH)
    );
    drop(fs::remove_dir_all(&base));
}

#[test]
fn hot_ota_validate_dynamic_wasm_accepts_valid_and_rejects_invalid_binaries() {
    let valid_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Widget OK", 1, 0x2563EB);
    let validation: DynamicWasmValidation = validate_dynamic_wasm_bytes(&valid_wasm).unwrap();
    assert_eq!(validation.get_abi_version(), DYNAMIC_HOST_ABI_V1);
    assert_eq!(validation.get_size_bytes(), valid_wasm.len() as u64);
    assert_eq!(
        validation.get_sha256(),
        &DynamicCrypto::sha256_hex(&valid_wasm)
    );
    assert!(
        validation
            .get_exports()
            .iter()
            .any(|name: &String| name == WASM_EXPORT_RENDER)
    );
    assert!(validate_dynamic_wasm_bytes(b"not-a-wasm").is_err());
    assert!(validate_dynamic_wasm_bytes(b"\0asm\x01\0\0\0\xff").is_err());
}

#[test]
fn hot_ota_verify_detects_valid_store_wrong_key_tampered_signature_and_corrupted_blob() {
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_ota_verify_test");
    drop(fs::remove_dir_all(&base));
    let store_dir: PathBuf = base.join("store");
    let secret: &str = "verify-test-secret-key-2026";
    let store: UpdateStore = UpdateStore::new(store_dir.clone());
    let spec: DynamicNodeSpec = DynamicNodeSpec::card("Verify Card v1".to_string());
    let spec_bytes: Vec<u8> = to_string_pretty(&spec).unwrap().into_bytes();
    let pub_rep: PublishReport = store
        .publish_artifact_direct(
            "demo-proj",
            "prod",
            Some("/promo"),
            Some("hero"),
            &spec_bytes,
            secret.as_bytes(),
        )
        .unwrap();
    assert_eq!(pub_rep.get_to_release(), 1);
    let mut cfg: OtaVerifyConfig = OtaVerifyConfig::default();
    let _: &mut OtaVerifyConfig = cfg
        .set_store_root(store_dir.clone())
        .set_signing_key(Some(secret.to_string()));
    let ok_rep: OtaVerifyReport = verify_ota_store(&cfg).unwrap();
    assert!(ok_rep.get_valid());
    assert_eq!(ok_rep.get_channels_checked(), 1);
    assert_eq!(ok_rep.get_releases_checked(), 1);
    assert_eq!(ok_rep.get_signatures_verified(), 1);
    assert!(ok_rep.get_blobs_verified() >= 1);
    assert!(ok_rep.get_issues().is_empty());
    let mut no_key_cfg: OtaVerifyConfig = OtaVerifyConfig::default();
    let _: &mut OtaVerifyConfig = no_key_cfg.set_store_root(store_dir.clone());
    let warn_rep: OtaVerifyReport = verify_ota_store(&no_key_cfg).unwrap();
    assert!(warn_rep.get_valid());
    assert_eq!(warn_rep.get_signatures_verified(), 0);
    assert_eq!(warn_rep.get_issues().len(), 1);
    let mut wrong_key_cfg: OtaVerifyConfig = OtaVerifyConfig::default();
    let _: &mut OtaVerifyConfig = wrong_key_cfg
        .set_store_root(store_dir.clone())
        .set_signing_key(Some("wrong-secret-key".to_string()));
    let bad_key_rep: OtaVerifyReport = verify_ota_store(&wrong_key_cfg).unwrap();
    assert!(!bad_key_rep.get_valid());
    let blob_sha: String = DynamicCrypto::sha256_hex(&spec_bytes);
    let blob_file: PathBuf = store.blob_path(&blob_sha).unwrap();
    let original_blob: Vec<u8> = fs::read(&blob_file).unwrap();
    fs::write(&blob_file, b"{\"tampered\":true}").unwrap();
    let bad_blob_rep: OtaVerifyReport = verify_ota_store(&cfg).unwrap();
    assert!(!bad_blob_rep.get_valid());
    fs::write(&blob_file, &original_blob).unwrap();
    let rel_file: PathBuf = store_dir
        .join(STORE_DIR_RELEASES)
        .join("demo-proj/prod/1.json");
    let raw_manifest: String = fs::read_to_string(&rel_file).unwrap();
    let mut parsed_manifest: ReleaseManifest = from_str::<ReleaseManifest>(&raw_manifest).unwrap();
    let _: &mut ReleaseManifest = parsed_manifest.set_signature("00".repeat(32));
    fs::write(&rel_file, to_string_pretty(&parsed_manifest).unwrap()).unwrap();
    let bad_sig_rep: OtaVerifyReport = verify_ota_store(&cfg).unwrap();
    assert!(!bad_sig_rep.get_valid());
    drop(fs::remove_dir_all(&base));
}

#[test]
fn hot_ota_diff_reports_metadata_track_routes_and_blob_size_deltas() {
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_ota_diff_test");
    drop(fs::remove_dir_all(&base));
    let store_dir: PathBuf = base.join("store");
    let secret: &str = "diff-test-secret-key";
    let store: UpdateStore = UpdateStore::new(store_dir.clone());
    let spec_v1: Vec<u8> = to_string_pretty(&DynamicNodeSpec::card("Diff v1".to_string()))
        .unwrap()
        .into_bytes();
    let _: PublishReport = store
        .publish_artifact_direct(
            "demo-diff",
            "prod",
            Some("/home"),
            Some("banner"),
            &spec_v1,
            secret.as_bytes(),
        )
        .unwrap();
    let wasm_v2: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Diff WASM v2", 2, 0x16A34A);
    let _: PublishReport = store
        .publish_artifact_direct(
            "demo-diff",
            "prod",
            Some("/catalog"),
            Some("banner"),
            &wasm_v2,
            secret.as_bytes(),
        )
        .unwrap();
    let _: PublishReport = store
        .rollback_release("demo-diff", "prod", 1, secret.as_bytes())
        .unwrap();
    let diff_1_2: OtaReleaseDiff =
        diff_ota_releases(&store_dir, "demo-diff", "prod", 1, 2).unwrap();
    assert_eq!(diff_1_2.get_from_seq(), 1);
    assert_eq!(diff_1_2.get_to_seq(), 2);
    assert!(diff_1_2.get_track_changed());
    assert_ne!(
        diff_1_2.get_from_delivery_mode(),
        diff_1_2.get_to_delivery_mode()
    );
    assert!(
        diff_1_2
            .get_added_routes()
            .contains(&"/catalog".to_string())
    );
    assert!(diff_1_2.get_removed_routes().contains(&"/home".to_string()));
    assert!(!diff_1_2.get_artifact_diffs().is_empty());
    assert_eq!(
        diff_1_2.get_total_size_delta_bytes(),
        (diff_1_2.get_total_to_bytes() as i64) - (diff_1_2.get_total_from_bytes() as i64)
    );
    let diff_2_3: OtaReleaseDiff =
        diff_ota_releases(&store_dir, "demo-diff", "prod", 2, 3).unwrap();
    assert_eq!(diff_2_3.try_get_rollback_of(), Some(1));
    assert!(diff_2_3.get_track_changed());
    drop(fs::remove_dir_all(&base));
}

#[test]
fn hot_ota_gc_preserves_active_keep_n_and_rollback_targets_while_pruning_orphans() {
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_ota_gc_test");
    drop(fs::remove_dir_all(&base));
    let store_dir: PathBuf = base.join("store");
    let secret: &str = "gc-test-secret-key";
    let store: UpdateStore = UpdateStore::new(store_dir.clone());
    for version_num in 1..=5u64 {
        let payload: Vec<u8> = to_string_pretty(&DynamicNodeSpec::card(format!(
            "Release Payload v{version_num}"
        )))
        .unwrap()
        .into_bytes();
        let _: PublishReport = store
            .publish_artifact_direct(
                "demo-gc",
                "prod",
                Some("/panel"),
                Some("slot_a"),
                &payload,
                secret.as_bytes(),
            )
            .unwrap();
    }
    let rb_rep: PublishReport = store
        .rollback_release("demo-gc", "prod", 1, secret.as_bytes())
        .unwrap();
    assert_eq!(rb_rep.get_to_release(), 6);
    let orphan_bytes: &[u8] = b"orphan-unreferenced-blob-payload";
    let orphan_sha: String = DynamicCrypto::sha256_hex(orphan_bytes);
    let orphan_path: PathBuf = store.blob_path(&orphan_sha).unwrap();
    fs::write(&orphan_path, orphan_bytes).unwrap();
    let stale_stage_dir: PathBuf = store_dir.join(STORE_DIR_STAGING).join("abandoned-stage-01");
    fs::create_dir_all(&stale_stage_dir).unwrap();
    fs::write(stale_stage_dir.join("manifest.json"), b"{}").unwrap();
    let mut dry_cfg: OtaGcConfig = OtaGcConfig::default();
    let _: &mut OtaGcConfig = dry_cfg
        .set_store_root(store_dir.clone())
        .set_keep_releases(2)
        .set_dry_run(true)
        .set_prune_staging(true);
    let dry_rep: OtaGcReport = gc_ota_store(&dry_cfg).unwrap();
    assert!(dry_rep.get_dry_run());
    assert_eq!(dry_rep.get_releases_kept(), 3);
    assert_eq!(dry_rep.get_releases_removed(), 3);
    assert!(dry_rep.get_blobs_removed() >= 1);
    assert_eq!(dry_rep.get_staging_dirs_removed(), 1);
    assert!(orphan_path.is_file());
    assert!(stale_stage_dir.is_dir());
    let mut real_cfg: OtaGcConfig = dry_cfg.clone();
    let _: &mut OtaGcConfig = real_cfg.set_dry_run(false);
    let real_rep: OtaGcReport = gc_ota_store(&real_cfg).unwrap();
    assert!(!real_rep.get_dry_run());
    assert_eq!(real_rep.get_releases_kept(), 3);
    assert_eq!(real_rep.get_releases_removed(), 3);
    assert!(real_rep.get_bytes_reclaimed() > 0);
    assert!(!orphan_path.is_file());
    assert!(!stale_stage_dir.exists());
    let remaining: Vec<u64> = store.list_release_sequences("demo-gc", "prod").unwrap();
    assert_eq!(remaining, vec![1, 5, 6]);
    let mut verify_cfg: OtaVerifyConfig = OtaVerifyConfig::default();
    let _: &mut OtaVerifyConfig = verify_cfg
        .set_store_root(store_dir.clone())
        .set_signing_key(Some(secret.to_string()));
    let verify_rep: OtaVerifyReport = verify_ota_store(&verify_cfg).unwrap();
    assert!(verify_rep.get_valid());
    drop(fs::remove_dir_all(&base));
}

#[test]
fn hot_ota_stale_writer_lock_recovers_dead_pid_and_expired_timestamp() {
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_ota_lock_test");
    drop(fs::remove_dir_all(&base));
    let store_dir: PathBuf = base.join("store");
    let store: UpdateStore = UpdateStore::new(store_dir.clone());
    store.init_layout().unwrap();
    let lock_path: PathBuf = store_dir.join(STORE_DIR_STATE).join("writer.lock");
    fs::write(&lock_path, "pid=0\ncreated_unix=9999999999\n").unwrap();
    let spec_bytes: Vec<u8> = to_string_pretty(&DynamicNodeSpec::card("Lock Recovery".to_string()))
        .unwrap()
        .into_bytes();
    let rep: PublishReport = store
        .publish_artifact_direct(
            "demo-lock",
            "prod",
            Some("/lock"),
            Some("slot"),
            &spec_bytes,
            b"lock-secret",
        )
        .unwrap();
    assert_eq!(rep.get_to_release(), 1);
    assert!(!lock_path.exists());
    let expired_payload: String = format!("pid={}\ncreated_unix=1\n", process::id());
    fs::write(&lock_path, expired_payload).unwrap();
    let reclaimed: bool = store.recover_stale_writer_lock(60).unwrap();
    assert!(reclaimed);
    assert!(!lock_path.exists());
    drop(fs::remove_dir_all(&base));
}

#[cfg(feature = "update-server")]
#[test]
fn hot_ota_hyperlane_server_supports_healthz_if_none_match_304_and_ota_dev_once() {
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_ota_hyperlane_hardening");
    drop(fs::remove_dir_all(&base));
    let store_dir: PathBuf = base.join("store");
    let watch_json: PathBuf = base.join("banner.json");
    let secret: &str = "hyperlane-hardening-secret";
    fs::create_dir_all(&base).unwrap();
    let spec: DynamicNodeSpec = DynamicNodeSpec::card("Hyperlane Hardening v1".to_string());
    let spec_bytes: Vec<u8> = to_string_pretty(&spec).unwrap().into_bytes();
    fs::write(&watch_json, &spec_bytes).unwrap();
    let mut dev_cfg: OtaDevConfig = OtaDevConfig::default();
    let _: &mut OtaDevConfig = dev_cfg
        .set_store_root(store_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_project("demo-srv".to_string())
        .set_channel("dev".to_string())
        .set_watch_path(Some(watch_json.clone()))
        .set_signing_key(secret.to_string())
        .set_heartbeat_ms(0)
        .set_once(true);
    let dev_rep: OtaDevReport = run_ota_dev_blocking(dev_cfg).unwrap();
    assert!(dev_rep.get_once());
    assert!(
        dev_rep
            .get_manifest_url()
            .contains("/v1/projects/demo-srv/channels/dev/manifest")
    );
    assert!(dev_rep.get_health_url().ends_with(UPDATE_ROUTE_HEALTHZ));
    assert!(dev_rep.try_get_initial_release().is_some());
    let mut srv_cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = srv_cfg
        .set_store_root(store_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_heartbeat_ms(0)
        .set_watch_poll_ms(50);
    let mut handle: UpdateServerHandle = start_update_server(srv_cfg).unwrap();
    let addr: SocketAddr = handle.address();
    let health_resp: String = raw_http_exchange(addr, "GET", UPDATE_ROUTE_HEALTHZ, &[]);
    assert!(health_resp.contains("200 OK"));
    let health_json: UpdateHealthResponse =
        from_str::<UpdateHealthResponse>(split_http_body(&health_resp)).unwrap();
    assert_eq!(health_json.get_status(), "ok");
    assert_eq!(health_json.get_channel_count(), 1);
    assert!(health_json.get_blob_count() >= 1);
    let manifest_path: &str =
        "/v1/projects/demo-srv/channels/dev/manifest?protocol=1&abi=1&mode=declarative_data";
    let manifest_resp: String = raw_http_exchange(addr, "GET", manifest_path, &[]);
    assert!(manifest_resp.contains("200 OK"));
    let manifest_etag: String = extract_header_value(&manifest_resp, "etag").unwrap();
    let manifest_304: String = raw_http_exchange(
        addr,
        "GET",
        manifest_path,
        &[("If-None-Match", manifest_etag.as_str())],
    );
    assert!(manifest_304.contains("304"));
    let blob_sha: String = DynamicCrypto::sha256_hex(&spec_bytes);
    let blob_path: String = format!("/v1/blobs/{blob_sha}");
    let blob_resp: String = raw_http_exchange(addr, "GET", &blob_path, &[]);
    assert!(blob_resp.contains("200 OK"));
    let weak_etag: String = format!("W/\"{blob_sha}\"");
    let blob_304: String = raw_http_exchange(
        addr,
        "GET",
        &blob_path,
        &[("If-None-Match", weak_etag.as_str())],
    );
    assert!(blob_304.contains("304"));
    handle.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn hot_ota_dev_server_mounts_v1_ota_healthz_304_range_sse_replay_and_live_hot_push() {
    let base: PathBuf = env::temp_dir().join("euv_cli_dev_v1_ota_unified");
    drop(fs::remove_dir_all(&base));
    let src_dir: PathBuf = base.join("src");
    let out_dir: PathBuf = base.join("dist");
    let watched_spec: PathBuf = base.join("live_slot.json");
    fs::create_dir_all(&src_dir).unwrap();
    fs::write(src_dir.join("README.md"), "# Unified Dev\n\nInitial.\n").unwrap();
    let spec_v1: DynamicNodeSpec = DynamicNodeSpec::card("Dev Slot v1".to_string());
    let spec_v1_bytes: Vec<u8> = to_string_pretty(&spec_v1).unwrap().into_bytes();
    fs::write(&watched_spec, &spec_v1_bytes).unwrap();
    let mut cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = cfg
        .set_target(DevTargetArg::Docs)
        .set_src_dir(src_dir)
        .set_out_dir(out_dir)
        .set_port(0)
        .set_poll_ms(40)
        .set_debounce_ms(30)
        .set_enable_ota(true)
        .set_hot_ota(true)
        .set_watch_ota_path(Some(watched_spec.clone()))
        .set_ota_project("dev-app".to_string())
        .set_ota_channel("dev".to_string())
        .set_ota_signing_key("dev-v1-secret".to_string());
    let env_vars: Vec<(String, String)> = build_child_dev_env(&cfg, "http://127.0.0.1:8080");
    assert!(env_vars.iter().any(|pair: &(String, String)| {
        pair.0 == ENV_EUV_UPDATE_URL && pair.1 == "http://127.0.0.1:8080"
    }));
    assert!(
        env_vars
            .iter()
            .any(|pair: &(String, String)| { pair.0 == ENV_EUV_UPDATE_CHANNEL && pair.1 == "dev" })
    );
    assert!(env_vars.iter().any(|pair: &(String, String)| {
        pair.0 == ENV_DEV_UPDATE_SIGNING_KEY && pair.1 == "dev-v1-secret"
    }));
    assert!(
        env_vars
            .iter()
            .any(|pair: &(String, String)| pair.0 == ENV_EUV_UPDATE_CACHE_DIR)
    );
    let mut handle: DevServerHandle = Cli::start_dev_server(cfg).unwrap();
    let addr: SocketAddr = handle.address();
    let report: DevServerReport = handle.report();
    assert!(
        report
            .get_v1_manifest_url()
            .contains("/v1/projects/dev-app/channels/dev/manifest")
    );
    assert!(
        report
            .get_v1_events_url()
            .contains("/v1/projects/dev-app/channels/dev/events")
    );
    assert!(report.get_health_url().ends_with(UPDATE_ROUTE_HEALTHZ));
    let health_resp: String = raw_http_exchange(addr, "GET", UPDATE_ROUTE_HEALTHZ, &[]);
    assert!(health_resp.contains("200 OK"));
    assert!(health_resp.contains("\"status\":\"ok\""));
    let manifest_path: &str =
        "/v1/projects/dev-app/channels/dev/manifest?protocol=1&abi=1&mode=declarative_data";
    let manifest_resp: String = raw_http_exchange(addr, "GET", manifest_path, &[]);
    assert!(manifest_resp.contains("200 OK"));
    let parsed_manifest: ReleaseManifest =
        from_str::<ReleaseManifest>(split_http_body(&manifest_resp)).unwrap();
    assert_eq!(parsed_manifest.get_release_seq(), 1);
    assert!(parsed_manifest.verify_signature(b"dev-v1-secret").is_ok());
    let etag: String = extract_header_value(&manifest_resp, "etag").unwrap();
    let not_mod: String = raw_http_exchange(
        addr,
        "GET",
        manifest_path,
        &[("If-None-Match", etag.as_str())],
    );
    assert!(not_mod.contains("304 Not Modified"));
    let blob_sha: String = DynamicCrypto::sha256_hex(&spec_v1_bytes);
    let blob_url: String = format!("/v1/blobs/{blob_sha}");
    let range_resp: String = raw_http_exchange(addr, "GET", &blob_url, &[("Range", "bytes=0-7")]);
    assert!(range_resp.contains("206 Partial Content"));
    assert_eq!(split_http_body(&range_resp).len(), 8);
    let mut sse_stream: TcpStream = TcpStream::connect(addr).unwrap();
    sse_stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    let sse_req: String = "GET /v1/projects/dev-app/channels/dev/events HTTP/1.1\r\nHost: localhost\r\nLast-Event-ID: 0\r\n\r\n".to_string();
    sse_stream.write_all(sse_req.as_bytes()).unwrap();
    sse_stream.flush().unwrap();
    let mut reader: BufReader<TcpStream> = BufReader::new(sse_stream);
    let mut saw_seq_1: bool = false;
    for _ in 0..40 {
        let mut line: String = String::new();
        let read_len: usize = reader.read_line(&mut line).unwrap();
        if read_len == 0 {
            break;
        }
        if line.contains("\"to_release\":1") {
            saw_seq_1 = true;
            break;
        }
    }
    assert!(saw_seq_1);
    let spec_v2: DynamicNodeSpec = DynamicNodeSpec::card("Dev Slot v2 Live Push".to_string());
    fs::write(&watched_spec, to_string_pretty(&spec_v2).unwrap()).unwrap();
    let mut saw_seq_2: bool = false;
    for _ in 0..60 {
        let mut line: String = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if line.contains("\"to_release\":2") {
                    saw_seq_2 = true;
                    break;
                }
            }
            Err(_) => break,
        }
    }
    assert!(saw_seq_2);
    handle.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn hot_ota_build_before_swap_keeps_old_process_alive_on_error_and_swaps_on_success() {
    let mut ctrl: BuildBeforeSwapController = BuildBeforeSwapController::default();
    ctrl.mark_initial_launched();
    assert_eq!(ctrl.get_active_generation(), 1);
    let mut stopped_count: usize = 0;
    let mut spawned_count: usize = 0;
    let failed_outcome: SwapOutcome = ctrl.apply_rebuild(
        || Err(Error::other("simulated compile error")),
        || {
            stopped_count += 1;
        },
        || {
            spawned_count += 1;
            Ok(())
        },
    );
    assert_eq!(
        failed_outcome,
        SwapOutcome::KeptRunningOnError("simulated compile error".to_string())
    );
    assert_eq!(stopped_count, 0);
    assert_eq!(spawned_count, 0);
    assert_eq!(ctrl.get_active_generation(), 1);
    assert_eq!(ctrl.get_kept_alive_on_error_count(), 1);
    assert_eq!(ctrl.get_swap_count(), 0);
    let ok_outcome: SwapOutcome = ctrl.apply_rebuild(
        || Ok(()),
        || {
            stopped_count += 1;
        },
        || {
            spawned_count += 1;
            Ok(())
        },
    );
    assert_eq!(ok_outcome, SwapOutcome::Swapped);
    assert_eq!(stopped_count, 1);
    assert_eq!(spawned_count, 1);
    assert_eq!(ctrl.get_active_generation(), 2);
    assert_eq!(ctrl.get_swap_count(), 1);
    assert!(ctrl.try_get_last_error().is_none());
}

#[test]
fn hot_ota_debounced_watcher_coalesces_rapid_saves_and_flushes_after_quiet_window() {
    let mut watcher: DebouncedWatcher = DebouncedWatcher::new(120);
    let t0: Instant = Instant::now();
    let burst_1: FileChangeSet = FileChangeSet::new(
        vec!["src/a.rs".to_string()],
        vec!["src/b.rs".to_string()],
        Vec::new(),
    );
    watcher.record_changes(burst_1, t0);
    assert!(watcher.has_pending());
    assert!(
        watcher
            .flush_ready(t0 + Duration::from_millis(50))
            .is_none()
    );
    let burst_2: FileChangeSet = FileChangeSet::new(
        vec!["src/a.rs".to_string(), "src/c.rs".to_string()],
        vec!["src/b.rs".to_string()],
        vec!["src/old.rs".to_string()],
    );
    let t1: Instant = t0 + Duration::from_millis(60);
    watcher.record_changes(burst_2, t1);
    assert!(
        watcher
            .flush_ready(t1 + Duration::from_millis(80))
            .is_none()
    );
    let flushed: FileChangeSet = watcher
        .flush_ready(t1 + Duration::from_millis(125))
        .unwrap();
    assert!(!watcher.has_pending());
    assert_eq!(
        flushed.get_added(),
        &vec!["src/a.rs".to_string(), "src/c.rs".to_string()]
    );
    assert_eq!(flushed.get_modified(), &vec!["src/b.rs".to_string()]);
    assert_eq!(flushed.get_removed(), &vec!["src/old.rs".to_string()]);
}

#[test]
fn hot_ota_dev_hmr_overlay_spa_fallback_mime_table_coop_coep_and_ecosystem_hook() {
    let injected: String =
        inject_dev_hmr_into_html("<html><body><h1>App</h1></body></html>", HMR_ENDPOINT);
    assert!(injected.contains(HMR_ERROR_OVERLAY_ID));
    assert!(injected.contains("addEventListener('error'"));
    assert!(injected.contains("backdrop-filter"));
    assert!(injected.contains("Escape"));
    assert_eq!(
        mime_type_for_path(Path::new("app.js")),
        "text/javascript; charset=utf-8"
    );
    assert_eq!(
        mime_type_for_path(Path::new("mod.mjs")),
        "text/javascript; charset=utf-8"
    );
    assert_eq!(
        mime_type_for_path(Path::new("app.wasm")),
        "application/wasm"
    );
    assert_eq!(
        mime_type_for_path(Path::new("bundle.euvz")),
        "application/octet-stream"
    );
    assert_eq!(
        mime_type_for_path(Path::new("bundle.br")),
        "application/octet-stream"
    );
    assert_eq!(mime_type_for_path(Path::new("favicon.ico")), "image/x-icon");
    assert_eq!(mime_type_for_path(Path::new("font.woff2")), "font/woff2");
    assert_eq!(
        mime_type_for_path(Path::new("robots.txt")),
        "text/plain; charset=utf-8"
    );
    assert_eq!(run_target_for_dev(DevTargetArg::Tui), TargetArg::Tui);
    assert_eq!(run_target_for_dev(DevTargetArg::Cli), TargetArg::Cli);
    let base: PathBuf = env::temp_dir().join("euv_cli_dev_spa_coop_hook_test");
    drop(fs::remove_dir_all(&base));
    let out_dir: PathBuf = base.join("dist");
    let src_dir: PathBuf = base.join("src");
    fs::create_dir_all(&out_dir).unwrap();
    fs::create_dir_all(src_dir.join("showcase")).unwrap();
    fs::write(
        src_dir.join("showcase/Cargo.toml"),
        "[package]\nname = \"euv-showcase\"\n",
    )
    .unwrap();
    assert_eq!(
        resolve_web_package_dir(&src_dir, Some("euv-showcase")),
        src_dir.join("showcase")
    );
    fs::write(
        out_dir.join("index.html"),
        "<html><body>SPA_ROOT_INDEX</body></html>",
    )
    .unwrap();
    assert!(resolve_static_file_with_spa(&out_dir, "/charts/overview", true).is_some());
    assert!(resolve_static_file_with_spa(&out_dir, "/charts/overview", false).is_none());
    assert!(resolve_static_file_with_spa(&out_dir, "/missing.wasm", true).is_none());
    fs::write(src_dir.join("lib.rs"), "pub fn v1() {}\n").unwrap();
    let hook_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let hook_counter: Arc<AtomicU64> = Arc::clone(&hook_hits);
    let custom_hook: DevRebuildHook = Arc::new(
        move |_cfg: &DevServerConfig, _changed: &[String]| -> io::Result<String> {
            let _: u64 = hook_counter.fetch_add(1, Ordering::AcqRel);
            Ok("Harmony custom hook rebuilt".to_string())
        },
    );
    let mut cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = cfg
        .set_target(DevTargetArg::Harmony)
        .set_src_dir(src_dir.clone())
        .set_out_dir(out_dir.clone())
        .set_port(0)
        .set_poll_ms(40)
        .set_debounce_ms(30)
        .set_coop_coep(true)
        .set_spa_fallback(true)
        .set_enable_ota(true);
    let mut handle: DevServerHandle = start_dev_server_with_hook(cfg, Some(custom_hook)).unwrap();
    let addr: SocketAddr = handle.address();
    let spa_resp: String = raw_http_exchange(addr, "GET", "/dashboard/settings", &[]);
    assert!(spa_resp.contains("200 OK"));
    assert!(spa_resp.contains("SPA_ROOT_INDEX"));
    assert!(spa_resp.contains("Cross-Origin-Opener-Policy: same-origin"));
    assert!(spa_resp.contains("Cross-Origin-Embedder-Policy: require-corp"));
    assert!(spa_resp.contains("Permissions-Policy: "));
    assert!(spa_resp.contains("camera=*"));
    assert!(spa_resp.contains("microphone=*"));
    assert!(spa_resp.contains("clipboard-write=*"));
    assert!(spa_resp.contains("geolocation=*"));
    let missing_asset: String = raw_http_exchange(addr, "GET", "/does-not-exist.wasm", &[]);
    assert!(missing_asset.contains("404 Not Found"));
    thread::sleep(Duration::from_millis(60));
    fs::write(src_dir.join("lib.rs"), "pub fn v2() {}\n").unwrap();
    let mut hook_fired: bool = false;
    for _ in 0..60 {
        if hook_hits.load(Ordering::Acquire) >= 1 && handle.revision() >= 2 {
            hook_fired = true;
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    assert!(hook_fired);
    let status_resp: String = raw_http_exchange(addr, "GET", DEV_STATUS_ENDPOINT, &[]);
    assert!(status_resp.contains("Harmony custom hook rebuilt"));
    handle.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[cfg(feature = "update-server")]
fn push_v2_wasm_section(module: &mut Vec<u8>, id: u8, payload: &[u8]) {
    module.push(id);
    let mut n: u32 = payload.len() as u32;
    loop {
        let mut b: u8 = (n & 0x7f) as u8;
        n >>= 7;
        if n != 0 {
            b |= 0x80;
        }
        module.push(b);
        if n == 0 {
            break;
        }
    }
    module.extend_from_slice(payload);
}

#[cfg(feature = "update-server")]
#[test]
fn hyperlane_ota_proxy_serves_both_abi_v1_and_abi_v2_scopes() {
    let base: PathBuf = env::temp_dir().join(format!("euv_hyperlane_3tier_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let store: UpdateStore = UpdateStore::new(base.clone());
    let signing_key: &[u8] = b"hyperlane-three-tier-signing-key-32b";
    let v1_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm("V1 Page", 1, 0x16A34A);
    let mut v2_wasm: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let type_sec: Vec<u8> = vec![
        6, 0x60, 0, 1, 0x7f, 0x60, 2, 0x7f, 0x7f, 1, 0x7f, 0x60, 3, 0x7f, 0x7f, 0x7f, 0, 0x60, 2,
        0x7e, 0x7e, 1, 0x7e, 0x60, 5, 0x7d, 0x7d, 0x7d, 0x7f, 0x7f, 1, 0x7f, 0x60, 0, 0,
    ];
    push_v2_wasm_section(&mut v2_wasm, 1, &type_sec);
    push_v2_wasm_section(&mut v2_wasm, 3, &[10, 0, 1, 2, 1, 1, 3, 4, 1, 1, 5]);
    push_v2_wasm_section(&mut v2_wasm, 5, &[1, 0, 1]);
    let mut exp_sec: Vec<u8> = vec![11];
    let exports: [(&str, u8, u8); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, 0),
        (GUEST_EXPORT_ALLOC, 0x00, 1),
        (GUEST_EXPORT_DEALLOC, 0x00, 2),
        (GUEST_EXPORT_INIT, 0x00, 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, 4),
        (GUEST_EXPORT_TICK, 0x00, 5),
        (GUEST_EXPORT_RENDER, 0x00, 6),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, 9),
    ];
    for (name, kind, idx) in exports.iter().copied() {
        exp_sec.push(name.len() as u8);
        exp_sec.extend_from_slice(name.as_bytes());
        exp_sec.push(kind);
        exp_sec.push(idx);
    }
    push_v2_wasm_section(&mut v2_wasm, 7, &exp_sec);
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(1280.0, 800.0));
    dl.set_scale_factor(1.0);
    dl.push(DrawCommand::Clear(Color::rgba(16, 24, 39, 255)));
    let mut dl_bytes: Vec<u8> = Vec::new();
    let _: Result<(), GuestAbiError> = DisplayListWireCodec::encode(&dl, &mut dl_bytes);
    let mut render_body: Vec<u8> = vec![
        0x20, 0x03, 0x41, 0x80, 0x20, 0x36, 0x02, 0x00, 0x20, 0x04, 0x41,
    ];
    let mut rem_len: i32 = dl_bytes.len() as i32;
    loop {
        let mut b: u8 = (rem_len & 0x7f) as u8;
        rem_len >>= 7;
        let done: bool = (rem_len == 0 && (b & 0x40) == 0) || (rem_len == -1 && (b & 0x40) != 0);
        if !done {
            b |= 0x80;
        }
        render_body.push(b);
        if done {
            break;
        }
    }
    render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00]);
    let mut code_sec: Vec<u8> = vec![10];
    let bodies: [&[u8]; 10] = [
        &[0x41, GUEST_APP_ABI_VERSION as u8],
        &[0x41, 0xc0, 0x00],
        &[],
        &[0x41, 0x00],
        &[0x41, 0x00],
        &[0x42, 0x00],
        render_body.as_slice(),
        &[0x41, 0x00],
        &[0x41, 0x00],
        &[],
    ];
    for body in bodies.iter().copied() {
        let len: u8 = (body.len() + 2) as u8;
        code_sec.push(len);
        code_sec.push(0);
        code_sec.extend_from_slice(body);
        code_sec.push(0x0b);
    }
    push_v2_wasm_section(&mut v2_wasm, 10, &code_sec);
    let mut data_sec: Vec<u8> = vec![1, 0x00, 0x41, 0x80, 0x20, 0x0b];
    let mut rem_dlen: u32 = dl_bytes.len() as u32;
    loop {
        let mut b: u8 = (rem_dlen & 0x7f) as u8;
        rem_dlen >>= 7;
        if rem_dlen != 0 {
            b |= 0x80;
        }
        data_sec.push(b);
        if rem_dlen == 0 {
            break;
        }
    }
    data_sec.extend_from_slice(&dl_bytes);
    push_v2_wasm_section(&mut v2_wasm, 11, &data_sec);
    let v1_rep: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (Some("/page-a"), None, Some(UpdateScopeArg::Page)),
            &v1_wasm,
            signing_key,
        )
        .unwrap();
    assert_eq!(v1_rep.get_host_abi(), DYNAMIC_HOST_ABI_V1);
    let v2_rep: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (None, None, Some(UpdateScopeArg::App)),
            &v2_wasm,
            signing_key,
        )
        .unwrap();
    assert_eq!(v2_rep.get_host_abi(), GUEST_APP_ABI_VERSION);
    let mut srv_cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = srv_cfg
        .set_store_root(base.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_default_scope(Some(UpdateScopeArg::App));
    let mut handle: UpdateServerHandle = start_update_server(srv_cfg).unwrap();
    let addr: SocketAddr = handle.address();
    let app_resp: String =
        raw_http_exchange(addr, "GET", "/v1/projects/demo/channels/prod/manifest", &[]);
    assert!(app_resp.contains("200 OK"));
    assert_eq!(
        extract_header_value(&app_resp, "x-euv-update-scope").as_deref(),
        Some("app")
    );
    assert_eq!(
        extract_header_value(&app_resp, "x-euv-host-abi").as_deref(),
        Some("2")
    );
    let page_resp: String = raw_http_exchange(
        addr,
        "GET",
        "/v1/projects/demo/channels/prod/manifest?scope=page",
        &[],
    );
    assert!(page_resp.contains("200 OK"));
    assert_eq!(
        extract_header_value(&page_resp, "x-euv-update-scope").as_deref(),
        Some("page")
    );
    assert_eq!(
        extract_header_value(&page_resp, "x-euv-host-abi").as_deref(),
        Some("1")
    );
    let conflict_resp: String = raw_http_exchange(
        addr,
        "GET",
        "/v1/projects/demo/channels/prod/manifest?scope=app&abi=1",
        &[],
    );
    assert!(conflict_resp.contains("409"));
    let v1_sha: String = DynamicCrypto::sha256_hex(&v1_wasm);
    let v2_sha: String = DynamicCrypto::sha256_hex(&v2_wasm);
    let blob_v1: String = raw_http_exchange(addr, "GET", &format!("/v1/blobs/{v1_sha}"), &[]);
    let blob_v2: String = raw_http_exchange(addr, "GET", &format!("/v1/blobs/{v2_sha}"), &[]);
    assert!(blob_v1.contains("200 OK"));
    assert!(blob_v2.contains("200 OK"));
    handle.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn three_tier_scoped_validation_error_and_fallback_branches() {
    let mut huge_wasm: Vec<u8> = vec![0u8; (DEFAULT_MAX_ARTIFACT_BYTES as usize) + 1];
    huge_wasm[..4].copy_from_slice(WASM_BINARY_MAGIC);
    assert_eq!(
        validate_scoped_wasm_bytes(&huge_wasm, None)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    let corrupt_wasm: [u8; 9] = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0xff];
    assert_eq!(
        validate_scoped_wasm_bytes(&corrupt_wasm, None)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    let empty_manifest: ReleaseManifest = ReleaseManifest::default();
    assert_eq!(infer_manifest_scope(&empty_manifest, None), "component");
    let build_cfg: OtaBuildConfig = OtaBuildConfig::default();
    assert!(build_cfg.get_scope().is_none());
    let base: PathBuf = env::temp_dir().join(format!("euv_3tier_edges_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let store: UpdateStore = UpdateStore::new(base.clone());
    let key: &[u8] = b"three-tier-edge-signing-key-32by";
    assert_eq!(
        store
            .publish_artifact_scoped("demo", "prod", (None, None, None), b"\xff\xfe", key)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        store
            .publish_artifact_scoped("demo", "prod", (None, None, None), b"{bad", key)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    let spec: DynamicNodeSpec = DynamicNodeSpec::text("Edge Coverage".to_string());
    let spec_bytes: Vec<u8> = to_string(&spec).unwrap().into_bytes();
    let rep_both: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (Some("/edge-route"), Some("edge_slot"), None),
            &spec_bytes,
            key,
        )
        .unwrap();
    assert_eq!(rep_both.get_scope(), "component");
    let rep_route: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (Some("/edge-page"), None, None),
            &spec_bytes,
            key,
        )
        .unwrap();
    assert_eq!(rep_route.get_scope(), "page");
    let rep_slot: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "prod",
            (None, Some("only_slot"), None),
            &spec_bytes,
            key,
        )
        .unwrap();
    assert_eq!(rep_slot.get_scope(), "component");
    let rep_none: PublishReport = store
        .publish_artifact_scoped("demo", "prod", (None, None, None), &spec_bytes, key)
        .unwrap();
    assert_eq!(rep_none.get_scope(), "component");
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[test]
fn cli_servers_increment_occupied_ports_error_when_exhausted_and_notify_matching_clients() {
    let blocker: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let occupied_port: u16 = blocker.local_addr().unwrap().port();
    let base: PathBuf = env::temp_dir().join(format!(
        "euv_cli_port_fallback_hot_{}_{}",
        process::id(),
        occupied_port
    ));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    let src_dir: PathBuf = base.join("src");
    let out_dir: PathBuf = base.join("out");
    let store_dir: PathBuf = base.join("store");
    fs::create_dir_all(&src_dir).unwrap();
    fs::create_dir_all(&out_dir).unwrap();
    fs::write(src_dir.join("index.md"), "# Hello").unwrap();
    let mut dev_cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = dev_cfg
        .set_target(DevTargetArg::Docs)
        .set_src_dir(src_dir.clone())
        .set_out_dir(out_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(occupied_port)
        .set_enable_ota(true);
    let mut dev_handle: DevServerHandle = start_dev_server_with_hook(dev_cfg, None).unwrap();
    let dev_rep: DevServerReport = dev_handle.report();
    assert_eq!(dev_rep.get_requested_port(), occupied_port);
    assert!(dev_rep.get_bound_port() > occupied_port);
    dev_handle.shutdown();
    let mut upd_cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = upd_cfg
        .set_store_root(store_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(occupied_port)
        .set_watch_poll_ms(25);
    let mut upd_handle: UpdateServerHandle = start_update_server(upd_cfg).unwrap();
    let upd_rep: UpdateServerReport = upd_handle.report(false);
    assert_eq!(upd_rep.get_requested_port(), occupied_port);
    assert!(upd_rep.get_bound_port() > occupied_port);
    let bound_port: u16 = upd_rep.get_bound_port();
    let mut exhausted_dev_cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = exhausted_dev_cfg
        .set_target(DevTargetArg::Docs)
        .set_src_dir(src_dir.clone())
        .set_out_dir(out_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(occupied_port)
        .set_max_port_scan(1);
    let dev_err: io::Error = start_dev_server_with_hook(exhausted_dev_cfg, None).unwrap_err();
    assert_eq!(dev_err.kind(), ErrorKind::AddrInUse);
    let mut exhausted_upd_cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = exhausted_upd_cfg
        .set_store_root(store_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(occupied_port)
        .set_max_port_scan(1);
    let upd_err: io::Error = match start_update_server(exhausted_upd_cfg) {
        Ok(_) => panic!("expected occupied port error when update server scan is exhausted"),
        Err(err) => err,
    };
    assert_eq!(upd_err.kind(), ErrorKind::AddrInUse);
    let key: &[u8] = b"cli-hot-update-match-key-32bytes";
    let spec_v1: Vec<u8> = to_string(&DynamicNodeSpec::text("Hot V1".to_string()))
        .unwrap()
        .into_bytes();
    let _: PublishReport = upd_handle
        .store()
        .publish_artifact_scoped(
            "euv-test",
            "dev",
            (Some("/home"), Some("hero"), None),
            &spec_v1,
            key,
        )
        .unwrap();
    upd_handle.state().sync_store_events_to_sse();
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let mut client_cfg: UpdateClientConfig = UpdateClientConfig::with_defaults(
        format!("http://localhost:{bound_port}"),
        "euv-test".to_string(),
        "dev".to_string(),
        key.to_vec(),
    );
    let _: &mut UpdateClientConfig = client_cfg
        .set_delivery_mode(DeliveryChannelMode::DeclarativeData)
        .set_reconnect_backoff_ms(100);
    hub.connect_hot_updates(client_cfg).unwrap();
    let safe_pt: InteractionSafePoint = InteractionSafePoint::default();
    let mut applied_v1: bool = false;
    for _ in 0..80 {
        let _: Option<PreparedReleaseCandidate> =
            hub.poll_hot_updates_at_safe_boundary(&safe_pt).unwrap();
        if hub.hot_update_status().get_active_release_seq() >= 1 {
            applied_v1 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        applied_v1,
        "matching client must receive initial hot update"
    );
    let spec_v2: Vec<u8> = to_string(&DynamicNodeSpec::text("Hot V2".to_string()))
        .unwrap()
        .into_bytes();
    let _: PublishReport = upd_handle
        .store()
        .publish_artifact_scoped(
            "euv-test",
            "dev",
            (Some("/home"), Some("hero"), None),
            &spec_v2,
            key,
        )
        .unwrap();
    let mut applied_v2: bool = false;
    for _ in 0..80 {
        let _: Option<PreparedReleaseCandidate> =
            hub.poll_hot_updates_at_safe_boundary(&safe_pt).unwrap();
        if hub.hot_update_status().get_active_release_seq() >= 2 {
            applied_v2 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        applied_v2,
        "matching client must receive live pushed v2 hot update from auto-incremented CLI server"
    );
    let (_, rel_proxy_urls): (String, Vec<String>) =
        build_advertised_server_urls("127.0.0.1", 8787, "/euv-edge/");
    assert!(
        rel_proxy_urls
            .iter()
            .any(|item: &String| item == "http://127.0.0.1:8787/euv-edge")
    );
    assert!(
        rel_proxy_urls
            .iter()
            .any(|item: &String| item == "http://localhost:8787/euv-edge")
    );
    let (_, abs_proxy_urls): (String, Vec<String>) =
        build_advertised_server_urls("127.0.0.1", 8787, "https://ota.example.com/edge/");
    assert!(
        abs_proxy_urls
            .iter()
            .any(|item: &String| item == "https://ota.example.com/edge")
    );
    let (any_url, _): (String, Vec<String>) = build_advertised_server_urls("0.0.0.0", 8787, "");
    assert_eq!(any_url, "http://127.0.0.1:8787");
    let (v6_url, v6_urls): (String, Vec<String>) =
        build_advertised_server_urls("::1", 8787, "edge");
    assert_eq!(v6_url, "http://[::1]:8787");
    assert!(
        v6_urls
            .iter()
            .any(|item: &String| item == "http://[::1]:8787/edge")
    );
    let localhost_listener: TcpListener = bind_single_tcp_listener("localhost", 0).unwrap();
    let localhost_port: u16 = localhost_listener.local_addr().unwrap().port();
    let (fb_listener, req_p, bound_p): (TcpListener, u16, u16) =
        bind_tcp_with_port_fallback("localhost", localhost_port, 0).unwrap();
    assert_eq!(req_p, localhost_port);
    assert!(bound_p > localhost_port);
    drop(fb_listener);
    drop(localhost_listener);
    hub.disconnect_hot_updates();
    upd_handle.shutdown();
    drop(blocker);
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[test]
fn blender_live_sync_server_increments_occupied_ports_and_errors_when_exhausted() {
    let blocker: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let occupied_port: u16 = blocker.local_addr().unwrap().port();
    let mut exhausted_cfg: BlenderLiveSyncConfig = BlenderLiveSyncConfig::default();
    let _: &mut BlenderLiveSyncConfig = exhausted_cfg
        .set_host("127.0.0.1".to_string())
        .set_port(occupied_port)
        .set_max_port_scan(1);
    let exhausted_err: io::Error = start_blender_live_sync_server(exhausted_cfg).unwrap_err();
    assert_eq!(exhausted_err.kind(), ErrorKind::AddrInUse);
    let mut fallback_cfg: BlenderLiveSyncConfig = BlenderLiveSyncConfig::default();
    let _: &mut BlenderLiveSyncConfig = fallback_cfg
        .set_host("127.0.0.1".to_string())
        .set_port(occupied_port)
        .set_max_port_scan(0);
    let mut handle: BlenderLiveSyncHandle = start_blender_live_sync_server(fallback_cfg).unwrap();
    assert!(handle.address().port() > occupied_port);
    handle.shutdown();
    drop(blocker);
}

#[cfg(feature = "update-server")]
#[test]
fn hot_ota_hyperlane_shutdown_closes_live_sse_streams_before_runtime_teardown() {
    for heartbeat_ms in [50u64, 0u64] {
        let base: PathBuf = env::temp_dir().join(format!(
            "euv_cli_sse_shutdown_{}_{}",
            process::id(),
            heartbeat_ms
        ));
        let _: io::Result<()> = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let mut srv_cfg: UpdateServerConfig = UpdateServerConfig::default();
        let _: &mut UpdateServerConfig = srv_cfg
            .set_store_root(base.clone())
            .set_host("127.0.0.1".to_string())
            .set_port(0)
            .set_heartbeat_ms(heartbeat_ms)
            .set_watch_poll_ms(25);
        let mut handle: UpdateServerHandle = start_update_server(srv_cfg).unwrap();
        let addr: SocketAddr = handle.address();
        let mut sse_stream: TcpStream = TcpStream::connect(addr).unwrap();
        sse_stream
            .set_read_timeout(Some(Duration::from_millis(400)))
            .unwrap();
        let req: &str =
            "GET /v1/projects/demo/channels/dev/events HTTP/1.1\r\nHost: localhost\r\n\r\n";
        sse_stream.write_all(req.as_bytes()).unwrap();
        sse_stream.flush().unwrap();
        let mut reader: BufReader<TcpStream> = BufReader::new(sse_stream);
        let mut header_line: String = String::new();
        let head_len: usize = reader.read_line(&mut header_line).unwrap();
        assert!(head_len > 0);
        assert!(header_line.contains("200"));
        loop {
            let mut line: String = String::new();
            let n: usize = reader.read_line(&mut line).unwrap();
            if n == 0 || line == "\r\n" || line == "\n" {
                break;
            }
        }
        let stop_start: Instant = Instant::now();
        handle.state().stop();
        let mut eof_reached: bool = false;
        for _ in 0..32 {
            let mut tail: String = String::new();
            match reader.read_line(&mut tail) {
                Ok(0) => {
                    eof_reached = true;
                    break;
                }
                Ok(_) => {}
                Err(err)
                    if matches!(
                        err.kind(),
                        ErrorKind::ConnectionReset
                            | ErrorKind::BrokenPipe
                            | ErrorKind::UnexpectedEof
                    ) =>
                {
                    eof_reached = true;
                    break;
                }
                Err(_) => break,
            }
        }
        assert!(
            eof_reached,
            "active SSE client must observe stream close when UpdateServerState::stop() fires (heartbeat_ms={heartbeat_ms})"
        );
        assert!(
            stop_start.elapsed() < Duration::from_millis(400),
            "SSE stream took too long to terminate on state.stop() (heartbeat_ms={heartbeat_ms})"
        );
        let mut late_stream: TcpStream = TcpStream::connect(addr).unwrap();
        late_stream
            .set_read_timeout(Some(Duration::from_millis(400)))
            .unwrap();
        late_stream.write_all(req.as_bytes()).unwrap();
        late_stream.flush().unwrap();
        let mut late_buf: Vec<u8> = Vec::new();
        let _: io::Result<usize> = late_stream.read_to_end(&mut late_buf);
        drop(late_stream);
        let shutdown_start: Instant = Instant::now();
        handle.shutdown();
        let shutdown_elapsed: Duration = shutdown_start.elapsed();
        assert!(
            shutdown_elapsed < Duration::from_millis(400),
            "shutdown stalled for {:?} after SSE close (heartbeat_ms={heartbeat_ms})",
            shutdown_elapsed
        );
        drop(reader);
        let _: io::Result<()> = fs::remove_dir_all(&base);
    }
}

fn raw_http_exchange_bytes(
    addr: SocketAddr,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
) -> Vec<u8> {
    let mut stream: TcpStream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut req: String = format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\n");
    for (name, val) in extra_headers.iter() {
        req.push_str(&format!("{name}: {val}\r\n"));
    }
    req.push_str("Connection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).unwrap();
    stream.flush().unwrap();
    let mut bytes: Vec<u8> = Vec::new();
    let _: usize = stream.read_to_end(&mut bytes).unwrap();
    bytes
}

fn split_http_head_body_bytes(response: &[u8]) -> (String, &[u8]) {
    let marker: &[u8; 4] = b"\r\n\r\n";
    let pos: Option<usize> = response
        .windows(marker.len())
        .position(|win: &[u8]| win == marker);
    match pos {
        Some(idx) => (
            String::from_utf8_lossy(&response[..idx]).into_owned(),
            &response[idx + 4..],
        ),
        None => (String::from_utf8_lossy(response).into_owned(), &[]),
    }
}

#[cfg(feature = "update-server")]
#[test]
fn hot_ota_wildcard_bind_healthz_identity_and_preexisting_sse_urls() {
    let base_a: PathBuf = env::temp_dir().join(format!("euv_hot_ota_wild_a_{}", process::id()));
    let base_b: PathBuf = env::temp_dir().join(format!("euv_hot_ota_wild_b_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base_a);
    let _: io::Result<()> = fs::remove_dir_all(&base_b);
    fs::create_dir_all(&base_a).unwrap();
    fs::create_dir_all(&base_b).unwrap();
    let key: &[u8] = b"wildcard-bind-sse-identity-key32";
    let spec_a: Vec<u8> = to_string(&DynamicNodeSpec::text("Store A V1".to_string()))
        .unwrap()
        .into_bytes();
    let spec_b: Vec<u8> = to_string(&DynamicNodeSpec::text("Store B V1".to_string()))
        .unwrap()
        .into_bytes();
    let store_a: UpdateStore = UpdateStore::new(base_a.clone());
    let store_b: UpdateStore = UpdateStore::new(base_b.clone());
    let _: PublishReport = store_a
        .publish_artifact_scoped(
            "proj-a",
            "prod",
            (Some("/a"), Some("slot_a"), None),
            &spec_a,
            key,
        )
        .unwrap();
    let _: PublishReport = store_b
        .publish_artifact_scoped(
            "proj-b",
            "prod",
            (Some("/b"), Some("slot_b"), None),
            &spec_b,
            key,
        )
        .unwrap();
    let mut cfg_a: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = cfg_a
        .set_store_root(base_a.clone())
        .set_host("0.0.0.0".to_string())
        .set_port(0)
        .set_heartbeat_ms(0)
        .set_watch_poll_ms(25);
    let mut cfg_b: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = cfg_b
        .set_store_root(base_b.clone())
        .set_host("0.0.0.0".to_string())
        .set_port(0)
        .set_heartbeat_ms(0)
        .set_watch_poll_ms(25);
    let mut handle_a: UpdateServerHandle = start_update_server(cfg_a).unwrap();
    let mut handle_b: UpdateServerHandle = start_update_server(cfg_b).unwrap();
    let addr_a: SocketAddr = SocketAddr::new(
        "127.0.0.1".parse::<IpAddr>().unwrap(),
        handle_a.address().port(),
    );
    let addr_b: SocketAddr = SocketAddr::new(
        "127.0.0.1".parse::<IpAddr>().unwrap(),
        handle_b.address().port(),
    );
    let health_a_raw: String = raw_http_exchange(addr_a, "GET", "/healthz", &[]);
    let health_b_raw: String = raw_http_exchange(addr_b, "GET", "/healthz", &[]);
    assert!(health_a_raw.contains("200 OK"));
    assert!(health_b_raw.contains("200 OK"));
    let health_a: UpdateHealthResponse = from_str(split_http_body(&health_a_raw)).unwrap();
    let health_b: UpdateHealthResponse = from_str(split_http_body(&health_b_raw)).unwrap();
    assert!(
        health_a
            .get_channels()
            .iter()
            .any(|entry: &ChannelStatusEntry| entry.get_project() == "proj-a"),
        "0.0.0.0 server A must serve store A, got {:?}",
        health_a.get_channels()
    );
    assert!(
        health_b
            .get_channels()
            .iter()
            .any(|entry: &ChannelStatusEntry| entry.get_project() == "proj-b"),
        "0.0.0.0 server B must serve store B, got {:?}",
        health_b.get_channels()
    );
    assert!(!health_a.get_server_url().is_empty());
    assert!(!health_a.get_advertised_urls().is_empty());
    assert!(!health_b.get_server_url().is_empty());
    assert_ne!(health_a.get_server_url(), health_b.get_server_url());
    let mut replay_stream: TcpStream = TcpStream::connect(addr_a).unwrap();
    replay_stream
        .set_read_timeout(Some(Duration::from_millis(800)))
        .unwrap();
    let replay_req: &str = "GET /v1/projects/proj-a/channels/prod/events HTTP/1.1\r\nHost: localhost\r\nLast-Event-ID: 0\r\n\r\n";
    replay_stream.write_all(replay_req.as_bytes()).unwrap();
    replay_stream.flush().unwrap();
    let mut replay_reader: BufReader<TcpStream> = BufReader::new(replay_stream);
    let mut replayed_data: String = String::new();
    for _ in 0..32 {
        let mut line: String = String::new();
        match replay_reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if let Some(json_part) = line.strip_prefix("data:") {
                    replayed_data = json_part.trim().to_string();
                    break;
                }
            }
            Err(_) => break,
        }
    }
    drop(replay_reader);
    assert!(
        !replayed_data.is_empty(),
        "expected replayed pre-existing event from Last-Event-ID: 0"
    );
    let replayed_event: ReleaseActivatedEvent = from_str(&replayed_data).unwrap();
    assert!(
        !replayed_event.get_server_url().is_empty(),
        "replayed pre-existing SSE event must carry non-empty server_url"
    );
    assert!(
        !replayed_event.get_advertised_urls().is_empty(),
        "replayed pre-existing SSE event must carry non-empty advertised_urls"
    );
    let mut caught_up_stream: TcpStream = TcpStream::connect(addr_a).unwrap();
    caught_up_stream
        .set_read_timeout(Some(Duration::from_millis(900)))
        .unwrap();
    let caught_up_req: &str = "GET /v1/projects/proj-a/channels/prod/events HTTP/1.1\r\nHost: localhost\r\nLast-Event-ID: 1\r\n\r\n";
    caught_up_stream
        .write_all(caught_up_req.as_bytes())
        .unwrap();
    caught_up_stream.flush().unwrap();
    let mut caught_up_reader: BufReader<TcpStream> = BufReader::new(caught_up_stream);
    loop {
        let mut line: String = String::new();
        let n: usize = caught_up_reader.read_line(&mut line).unwrap();
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
    }
    let dup_ev: SseEvent = SseEvent::new("{\"to_release\":1}".to_string())
        .with_id("1".to_string())
        .with_event(SSE_EVENT_RELEASE_ACTIVATED);
    let _: Result<u64, SseError> = handle_a
        .state()
        .sse_hub()
        .publish(sse_topic_for_channel("proj-a", "prod"), dup_ev);
    let spec_a2: Vec<u8> = to_string(&DynamicNodeSpec::text("Store A V2".to_string()))
        .unwrap()
        .into_bytes();
    let _: PublishReport = handle_a
        .store()
        .publish_artifact_scoped(
            "proj-a",
            "prod",
            (Some("/a"), Some("slot_a"), None),
            &spec_a2,
            key,
        )
        .unwrap();
    handle_a.state().sync_store_events_to_sse();
    let mut seen_ids: Vec<String> = Vec::new();
    let mut seen_v2_data: String = String::new();
    for _ in 0..40 {
        let mut line: String = String::new();
        match caught_up_reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if let Some(id_val) = line.strip_prefix("id:") {
                    seen_ids.push(id_val.trim().to_string());
                } else if let Some(json_part) = line.strip_prefix("data:") {
                    seen_v2_data = json_part.trim().to_string();
                    if seen_ids.iter().any(|id: &String| id == "2") {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    drop(caught_up_reader);
    assert!(
        !seen_ids.iter().any(|id: &String| id == "1"),
        "SSE stream initialized with Last-Event-ID: 1 must never re-deliver id=1, got {seen_ids:?}"
    );
    assert!(
        seen_ids.iter().any(|id: &String| id == "2"),
        "SSE stream must deliver new release id=2, got {seen_ids:?}"
    );
    let live_v2: ReleaseActivatedEvent = from_str(&seen_v2_data).unwrap();
    assert!(!live_v2.get_server_url().is_empty());
    handle_a.shutdown();
    handle_b.shutdown();
    let _: io::Result<()> = fs::remove_dir_all(&base_a);
    let _: io::Result<()> = fs::remove_dir_all(&base_b);
}

#[cfg(feature = "update-server")]
#[test]
fn hot_ota_scope_distinction_409_json_escape_and_localhost_ipv4() {
    let base: PathBuf = env::temp_dir().join(format!("euv_hot_ota_scope_esc_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let store: UpdateStore = UpdateStore::new(base.clone());
    let key: &[u8] = b"scope-distinction-escape-key-32b";
    let comp_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm("Comp V1", 1, 0x2563EB);
    let rep: PublishReport = store
        .publish_artifact_scoped(
            "demo",
            "comp-only",
            (None, Some("promo_banner"), Some(UpdateScopeArg::Component)),
            &comp_wasm,
            key,
        )
        .unwrap();
    assert_eq!(rep.get_scope(), "component");
    let comp_manifest: ReleaseManifest = store
        .read_release_manifest("demo", "comp-only", 1)
        .unwrap()
        .unwrap();
    assert_eq!(
        infer_manifest_scope(&comp_manifest, Some(UpdateScopeArg::Page)),
        "component"
    );
    let mut cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = cfg
        .set_store_root(base.clone())
        .set_host("localhost".to_string())
        .set_port(0);
    let mut handle: UpdateServerHandle = start_update_server(cfg).unwrap();
    assert!(
        handle.address().is_ipv4(),
        "localhost:0 must bind IPv4 127.0.0.1, got {}",
        handle.address()
    );
    let addr: SocketAddr = handle.address();
    let page_mismatch: String = raw_http_exchange(
        addr,
        "GET",
        "/v1/projects/demo/channels/comp-only/manifest?scope=page",
        &[],
    );
    assert!(
        page_mismatch.contains("409"),
        "component-only channel must reject ?scope=page with 409, got: {page_mismatch}"
    );
    let comp_match: String = raw_http_exchange(
        addr,
        "GET",
        "/v1/projects/demo/channels/comp-only/manifest?scope=component",
        &[],
    );
    assert!(comp_match.contains("200 OK"));
    assert_eq!(
        extract_header_value(&comp_match, "x-euv-update-scope").as_deref(),
        Some("component")
    );
    let bad_scope: String = raw_http_exchange(
        addr,
        "GET",
        "/v1/projects/demo/channels/comp-only/manifest?scope=bad%22quote&abi=1",
        &[],
    );
    assert!(bad_scope.contains("409"));
    let parsed_err: Value = from_str(split_http_body(&bad_scope))
        .expect("409 error response must remain valid JSON when detail contains quotes");
    assert_eq!(
        parsed_err.get("error").and_then(Value::as_str),
        Some("incompatible")
    );
    let embedded_bad: EmbeddedOtaResponse = handle_embedded_v1_ota_request(
        &store,
        "GET",
        "/v1/projects/demo/channels/comp-only/manifest?scope=bad\"quote&abi=1",
        None,
        None,
    )
    .unwrap();
    assert_eq!(embedded_bad.get_status_code(), 409);
    let embedded_parsed: Value = from_str(from_utf8(embedded_bad.get_body()).unwrap())
        .expect("embedded 409 JSON must escape quotes cleanly");
    assert_eq!(
        embedded_parsed.get("error").and_then(Value::as_str),
        Some("incompatible")
    );
    handle.shutdown();
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[cfg(feature = "update-server")]
#[test]
fn hot_ota_blob_gzip_negotiation_respects_identity_and_range() {
    let base: PathBuf = env::temp_dir().join(format!("euv_hot_ota_blob_gz_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let store: UpdateStore = UpdateStore::new(base.clone());
    let key: &[u8] = b"blob-gzip-negotiation-key-32byte";
    let raw_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm("Gzip Test", 1, 0x16A34A);
    let _: PublishReport = store
        .publish_artifact_scoped("demo", "prod", (Some("/gz"), None, None), &raw_wasm, key)
        .unwrap();
    let sha: String = DynamicCrypto::sha256_hex(&raw_wasm);
    let blob_path: PathBuf = store.blob_path(&sha).unwrap();
    let gz_path: PathBuf = PathBuf::from(format!("{}.wasm.gz", blob_path.display()));
    let fake_gz_bytes: Vec<u8> = vec![0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0xff];
    fs::write(&gz_path, &fake_gz_bytes).unwrap();
    let mut cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = cfg
        .set_store_root(base.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(0);
    let mut handle: UpdateServerHandle = start_update_server(cfg).unwrap();
    let addr: SocketAddr = handle.address();
    let gz_resp: Vec<u8> = raw_http_exchange_bytes(
        addr,
        "GET",
        &format!("/v1/blobs/{sha}"),
        &[("Accept-Encoding", "gzip, deflate")],
    );
    let (gz_head, gz_body): (String, &[u8]) = split_http_head_body_bytes(&gz_resp);
    assert!(gz_head.contains("200 OK"));
    assert_eq!(
        extract_header_value(&gz_head, "content-encoding").as_deref(),
        Some("gzip")
    );
    assert_eq!(gz_body, fake_gz_bytes.as_slice());
    let id_resp: Vec<u8> = raw_http_exchange_bytes(
        addr,
        "GET",
        &format!("/v1/blobs/{sha}"),
        &[("Accept-Encoding", "identity")],
    );
    let (id_head, id_body): (String, &[u8]) = split_http_head_body_bytes(&id_resp);
    assert!(id_head.contains("200 OK"));
    assert!(extract_header_value(&id_head, "content-encoding").is_none());
    assert_eq!(id_body, raw_wasm.as_slice());
    let range_resp: Vec<u8> = raw_http_exchange_bytes(
        addr,
        "GET",
        &format!("/v1/blobs/{sha}"),
        &[("Accept-Encoding", "gzip"), ("Range", "bytes=0-3")],
    );
    let (range_head, range_body): (String, &[u8]) = split_http_head_body_bytes(&range_resp);
    assert!(range_head.contains("206"));
    assert!(extract_header_value(&range_head, "content-encoding").is_none());
    assert_eq!(range_body, &raw_wasm[..4]);
    handle.shutdown();
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[test]
fn hot_ota_stale_writer_lock_reclaim_preserves_concurrent_fresh_owner() {
    let base: PathBuf = env::temp_dir().join(format!("euv_hot_ota_lock_race_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    let store: UpdateStore = UpdateStore::new(base.clone());
    store.init_layout().unwrap();
    let lock_path: PathBuf = base.join(STORE_DIR_STATE).join(STORE_WRITER_LOCK_FILE);
    fs::write(&lock_path, "pid=999999\ncreated_unix=1\n").unwrap();
    let active_holders: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let max_concurrent: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut joins: Vec<JoinHandle<()>> = Vec::new();
    for _ in 0..6 {
        let store_clone: UpdateStore = store.clone();
        let active_ref: Arc<AtomicUsize> = Arc::clone(&active_holders);
        let max_ref: Arc<AtomicUsize> = Arc::clone(&max_concurrent);
        joins.push(thread::spawn(move || {
            let guard: UpdateWriterLockGuard = store_clone
                .acquire_writer_lock_with_stale_secs(30)
                .expect("acquire writer lock");
            let now: usize = active_ref.fetch_add(1, Ordering::SeqCst) + 1;
            let _: usize = max_ref.fetch_max(now, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(15));
            let _: usize = active_ref.fetch_sub(1, Ordering::SeqCst);
            drop(guard);
        }));
    }
    for jh in joins.into_iter() {
        jh.join().unwrap();
    }
    assert_eq!(
        max_concurrent.load(Ordering::SeqCst),
        1,
        "at most one concurrent writer may hold writer.lock across stale reclaim"
    );
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[test]
fn hot_ota_wildcard_loopback_shift_gzip_quality_bind_helpers_and_gz_fallback() {
    assert!(!accept_encoding_allows_gzip(None));
    assert!(!accept_encoding_allows_gzip(Some("identity")));
    assert!(!accept_encoding_allows_gzip(Some("gzip;q=0")));
    assert!(accept_encoding_allows_gzip(Some("br, gzip;q=0.5")));
    assert!(accept_encoding_allows_gzip(Some("gzip")));

    assert!(is_addr_in_use_error_text("Address already in use"));
    assert!(is_addr_in_use_error_text("os error EADDRINUSE"));
    assert!(is_addr_in_use_error_text(
        "Only one usage of each socket address is normally permitted"
    ));
    assert!(!is_addr_in_use_error_text("permission denied"));

    let resolved_ephemeral: SocketAddr = resolve_bind_addr("localhost", 0).expect("localhost:0");
    assert_eq!(resolved_ephemeral.ip(), IpAddr::from([127, 0, 0, 1]));
    assert_ne!(resolved_ephemeral.port(), 0);
    let resolved_fixed: SocketAddr = resolve_bind_addr("127.0.0.1", 18080).expect("fixed addr");
    assert_eq!(resolved_fixed.port(), 18080);
    assert!(resolve_bind_addr("not-a-valid-ip-host", 18080).is_err());

    let base: PathBuf = env::temp_dir().join(format!("euv_hot_ota_wildcard_{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let store: UpdateStore = UpdateStore::new(base.clone());
    store.init_layout().unwrap();
    let key: &[u8] = b"wildcard-shift-test-key-32bytes!";
    let raw_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm("Wildcard", 1, 0x2563EB);
    let _: PublishReport = store
        .publish_artifact_scoped("demo", "prod", (Some("/w"), None, None), &raw_wasm, key)
        .unwrap();
    let sha: String = DynamicCrypto::sha256_hex(&raw_wasm);
    assert!(store.read_blob_gzip(&sha).unwrap().is_none());
    let blob_path: PathBuf = store.blob_path(&sha).unwrap();
    let gz_only: PathBuf = PathBuf::from(format!("{}.gz", blob_path.display()));
    fs::write(&gz_only, b"gz-fallback-bytes").unwrap();
    assert_eq!(
        store.read_blob_gzip(&sha).unwrap().as_deref(),
        Some(b"gz-fallback-bytes".as_slice())
    );

    let reclaim_path: PathBuf = base
        .join(STORE_DIR_STATE)
        .join(STORE_WRITER_RECLAIM_LOCK_FILE);
    let lock_path: PathBuf = base.join(STORE_DIR_STATE).join(STORE_WRITER_LOCK_FILE);
    fs::write(&lock_path, "pid=999998\ncreated_unix=1\n").unwrap();
    fs::write(&reclaim_path, "pid=999997\ncreated_unix=1\n").unwrap();
    let acquired: UpdateWriterLockGuard = store
        .acquire_writer_lock_with_stale_secs(5)
        .expect("reclaim stale reclaim lock and writer lock");
    drop(acquired);

    let loopback_blocker: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind blocker");
    let blocked_port: u16 = loopback_blocker.local_addr().unwrap().port();
    let mut cfg: UpdateServerConfig = UpdateServerConfig::default();
    let _: &mut UpdateServerConfig = cfg
        .set_store_root(base.clone())
        .set_host("0.0.0.0".to_string())
        .set_port(blocked_port);
    let mut handle: UpdateServerHandle = start_update_server(cfg).expect("shift past loopback");
    assert_ne!(handle.address().port(), blocked_port);
    let connect_addr: SocketAddr = SocketAddr::from(([127, 0, 0, 1], handle.address().port()));
    let health_resp: Vec<u8> = raw_http_exchange_bytes(connect_addr, "GET", "/healthz", &[]);
    let (health_head, _): (String, &[u8]) = split_http_head_body_bytes(&health_resp);
    assert!(health_head.contains("200 OK"));
    let gz_304_resp: Vec<u8> = raw_http_exchange_bytes(
        connect_addr,
        "GET",
        &format!("/v1/blobs/{sha}"),
        &[
            ("Accept-Encoding", "gzip"),
            ("If-None-Match", &format!("\"{sha}-gzip\"")),
        ],
    );
    let (gz_304_head, gz_304_body): (String, &[u8]) = split_http_head_body_bytes(&gz_304_resp);
    assert!(gz_304_head.contains("304"));
    assert!(gz_304_body.is_empty());
    let gz_head_resp: Vec<u8> = raw_http_exchange_bytes(
        connect_addr,
        "HEAD",
        &format!("/v1/blobs/{sha}"),
        &[("Accept-Encoding", "gzip")],
    );
    let (gz_head_hdr, gz_head_body): (String, &[u8]) = split_http_head_body_bytes(&gz_head_resp);
    assert!(gz_head_hdr.contains("200 OK"));
    assert!(gz_head_body.is_empty());
    let mut bad_proto_neg: ClientNegotiation = ClientNegotiation::default();
    let _: &mut ClientNegotiation = bad_proto_neg.set_protocol_version(99);
    let bad_proto_res: Result<ReleaseManifest, String> = store
        .read_compatible_manifest("demo", "prod", &bad_proto_neg)
        .expect("read manifest bad proto");
    assert!(bad_proto_res.is_err());
    handle.shutdown();
    drop(loopback_blocker);
    let _: io::Result<()> = fs::remove_dir_all(&base);
}
