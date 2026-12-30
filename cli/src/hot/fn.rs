use super::*;

/// Builds a complete static documentation site from all `.md` files beneath `src_dir` into `out_dir`.
///
/// # Arguments
///
/// - `&Path` - Project or Markdown source root directory.
/// - `&Path` - Destination output directory.
/// - `&DocsBuildOptions` - Site title, base URL, clean URL, asset copy, and optional dev HMR configuration.
///
/// # Returns
///
/// - `io::Result<GeneratedSiteReport>` - Summary report of generated pages or I/O error.
pub(crate) fn build_docs_site(
    src_dir: &Path,
    out_dir: &Path,
    options: &DocsBuildOptions,
) -> io::Result<GeneratedSiteReport> {
    DocsBuildOptions::build_docs_bundle(src_dir, out_dir, options)
}

/// Compiles a fresh signed Dynamic WASM OTA hot-update bundle for version `version`.
///
/// # Arguments
///
/// - `u64` - Monotonic OTA bundle version number.
/// - `&str` - Human-readable title embedded into the executable `.wasm` module.
/// - `Vec<String>` - Source file paths triggering this hot update.
///
/// # Returns
///
/// - `OtaBundleState` - Signed manifest and executable `.wasm` bytes.
#[must_use]
pub(crate) fn build_dev_ota_state(
    version: u64,
    title: &str,
    changed_files: Vec<String>,
) -> OtaBundleState {
    let accent_hex: u32 = if version.is_multiple_of(2) {
        0x2563EB
    } else {
        0x059669
    };
    let wasm_bytes: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm(title, version, accent_hex);
    let checksum: u64 = WasmSandboxConfig::compute_checksum(&wasm_bytes);
    let signature: String =
        WasmSandboxConfig::compute_signature(&wasm_bytes, version, OTA_DEV_SIGNING_KEY);
    let manifest: OtaManifest = OtaManifest::new(
        version,
        OTA_SLOT_DEV.to_string(),
        OTA_MODULE_ENDPOINT.to_string(),
        checksum,
        signature,
        wasm_bytes.len(),
        changed_files,
    );
    OtaBundleState::new(manifest, wasm_bytes)
}

/// Injects the dev-only SSE hot-reload script right before `</body>` in an HTML document.
///
/// # Arguments
///
/// - `&str` - Original HTML source string.
/// - `&str` - SSE HMR endpoint URL path.
///
/// # Returns
///
/// - `String` - HTML document containing the live-reload client snippet.
#[must_use]
pub(crate) fn inject_dev_hmr_into_html(html: &str, hmr_endpoint: &str) -> String {
    if html.contains(hmr_endpoint) {
        return html.to_string();
    }
    let snippet: String = format!("{DEV_HMR_SCRIPT_PREFIX}{hmr_endpoint}{DEV_HMR_SCRIPT_SUFFIX}");
    if let Some(pos) = html.rfind(HTML_BODY_CLOSE_TAG) {
        let mut out: String = String::with_capacity(html.len() + snippet.len());
        out.push_str(&html[..pos]);
        out.push_str(&snippet);
        out.push_str(&html[pos..]);
        out
    } else {
        format!("{html}{snippet}")
    }
}

/// Resolves the active v1 OTA store directory for `config` (defaults to `<out_dir>/.euv-updates`).
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
///
/// # Returns
///
/// - `PathBuf` - Local update store root path.
#[must_use]
pub(crate) fn resolve_dev_ota_store_dir(config: &DevServerConfig) -> PathBuf {
    match config.try_get_ota_store_dir() {
        Some(explicit) => explicit.clone(),
        None => config.get_out_dir().join(DEV_OTA_STORE_SUBDIR),
    }
}

/// Resolves the effective `(project, channel, signing_key)` tuple for `config`, applying sensible dev defaults when empty.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
///
/// # Returns
///
/// - `(String, String, String)` - Non-empty `(project, channel, signing_key)` triple.
#[must_use]
pub(crate) fn resolve_dev_ota_identity(config: &DevServerConfig) -> (String, String, String) {
    let project: String = if config.get_ota_project().trim().is_empty() {
        DEFAULT_DEV_OTA_PROJECT.to_string()
    } else {
        config.get_ota_project().trim().to_string()
    };
    let channel: String = if config.get_ota_channel().trim().is_empty() {
        DEFAULT_DEV_OTA_CHANNEL.to_string()
    } else {
        config.get_ota_channel().trim().to_string()
    };
    let signing_key: String = if config.get_ota_signing_key().trim().is_empty() {
        OTA_DEV_SIGNING_KEY.to_string()
    } else {
        config.get_ota_signing_key().clone()
    };
    (project, channel, signing_key)
}

/// Computes the exact environment variables injected into native/mobile/web child processes launched by `euv dev`.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
/// - `&str` - Bound base HTTP URL of the live dev server.
///
/// # Returns
///
/// - `Vec<(String, String)>` - Ordered `(key, value)` environment variable pairs.
#[must_use]
pub(crate) fn build_child_dev_env(
    config: &DevServerConfig,
    dev_url: &str,
) -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = vec![
        (ENV_DEV_URL.to_string(), dev_url.to_string()),
        (ENV_HMR_URL.to_string(), format!("{dev_url}{HMR_ENDPOINT}")),
    ];
    if config.get_enable_ota() {
        let (_project, channel, signing_key): (String, String, String) =
            resolve_dev_ota_identity(config);
        let cache_dir: PathBuf =
            resolve_dev_ota_store_dir(config).join(DEV_OTA_CLIENT_CACHE_SUBDIR);
        vars.push((ENV_EUV_UPDATE_URL.to_string(), dev_url.to_string()));
        vars.push((ENV_EUV_UPDATE_CHANNEL.to_string(), channel));
        vars.push((ENV_DEV_UPDATE_SIGNING_KEY.to_string(), signing_key));
        vars.push((
            ENV_EUV_UPDATE_CACHE_DIR.to_string(),
            cache_dir.display().to_string(),
        ));
        vars.push((
            ENV_OTA_MANIFEST_URL.to_string(),
            format!("{dev_url}{OTA_MANIFEST_ENDPOINT}"),
        ));
        vars.push((
            ENV_OTA_MODULE_URL.to_string(),
            format!("{dev_url}{OTA_MODULE_ENDPOINT}"),
        ));
    }
    vars
}

/// Validates, signs, and publishes a `.json` `DynamicNodeSpec`, `.wasm` binary, or Rust widget crate into `store` without restarting the host app.
///
/// # Arguments
///
/// - `&UpdateStore` - Mounted v1 OTA store.
/// - `&DevServerConfig` - Active dev server configuration carrying project/channel/route/slot/key metadata.
/// - `&Path` - Watched `.json`, `.wasm`, `Cargo.toml`, or Rust crate directory path.
///
/// # Returns
///
/// - `io::Result<PublishReport>` - Atomic publish summary triggering live v1 SSE delivery.
pub(crate) fn push_hot_ota_artifact(
    store: &UpdateStore,
    config: &DevServerConfig,
    artifact_path: &Path,
) -> io::Result<PublishReport> {
    let (project, channel, signing_key): (String, String, String) =
        resolve_dev_ota_identity(config);
    push_watched_ota_source(
        store,
        artifact_path,
        (&project, &channel),
        (
            config.try_get_ota_route().as_deref(),
            config.try_get_ota_slot().as_deref(),
            None,
        ),
        config.try_get_package().as_deref(),
        signing_key.as_bytes(),
    )
}

/// Publishes a synthetic signed v1 declarative status release into `store` so dev v1 OTA endpoints are immediately live.
///
/// # Arguments
///
/// - `&UpdateStore` - Mounted v1 OTA store.
/// - `&DevServerConfig` - Active dev server configuration.
/// - `&str` - Status card heading text.
///
/// # Returns
///
/// - `io::Result<PublishReport>` - Atomic publish summary.
fn publish_dev_status_v1_release(
    store: &UpdateStore,
    config: &DevServerConfig,
    title: &str,
) -> io::Result<PublishReport> {
    let (project, channel, signing_key): (String, String, String) =
        resolve_dev_ota_identity(config);
    let card: DynamicNodeSpec = DynamicNodeSpec::column()
        .child(DynamicNodeSpec::text(title.to_string()))
        .child(DynamicNodeSpec::text(DEV_OTA_INITIAL_BODY.to_string()));
    let json_bytes: Vec<u8> = to_string_pretty(&card)
        .map(String::into_bytes)
        .map_err(|err: serde_json::Error| Error::other(err.to_string()))?;
    store.publish_artifact_direct(
        &project,
        &channel,
        config.try_get_ota_route().as_deref(),
        config.try_get_ota_slot().as_deref(),
        &json_bytes,
        signing_key.as_bytes(),
    )
}

/// Starts a live HTTP, SSE hot-reload, debounced file-watcher, and real v1 OTA dev server in background threads.
///
/// # Arguments
///
/// - `DevServerConfig` - Full dev server configuration.
///
/// # Returns
///
/// - `io::Result<DevServerHandle>` - Running server handle or startup error.
pub(crate) fn start_dev_server(config: DevServerConfig) -> io::Result<DevServerHandle> {
    start_dev_server_with_hook(config, None)
}

/// Starts a live hot-reload dev server with an optional pluggable ecosystem rebuild hook.
///
/// # Arguments
///
/// - `DevServerConfig` - Full dev server configuration.
/// - `Option<DevRebuildHook>` - Optional rebuild callback for `harmony`/`wearable`/`miniapp`/`quickapp` targets.
///
/// # Returns
///
/// - `io::Result<DevServerHandle>` - Running server handle or startup error.
pub(crate) fn start_dev_server_with_hook(
    config: DevServerConfig,
    rebuild_hook: Option<DevRebuildHook>,
) -> io::Result<DevServerHandle> {
    let is_process_target: bool = matches!(
        config.get_target(),
        DevTargetArg::Native | DevTargetArg::Tui | DevTargetArg::Cli
    );
    if !is_process_target {
        fs::create_dir_all(config.get_out_dir())?;
    }
    let docs_uses_wasm: bool =
        config.get_target() == DevTargetArg::Docs && should_build_docs_wasm(&config);
    let effective_spa_fallback: bool = if config.get_target() == DevTargetArg::Docs {
        docs_uses_wasm && config.get_spa_fallback()
    } else {
        config.get_spa_fallback()
    };
    let hmr_endpoint: String = hmr_endpoint_for_base(config.get_base_url());
    let mut initial_pages: usize = 0;
    let mode_label: String = match config.get_target() {
        DevTargetArg::Docs => {
            let report: GeneratedSiteReport = build_docs_for_dev(&config)?;
            initial_pages = report.get_page_count();
            MODE_LABEL_DOCS.to_string()
        }
        DevTargetArg::Web => {
            if let Some(hook) = rebuild_hook.as_ref() {
                let _: String = hook(&config, &[])?;
            } else {
                rebuild_web_dev_bundle(&config)?;
            }
            MODE_LABEL_WEB.to_string()
        }
        DevTargetArg::Native => MODE_LABEL_NATIVE.to_string(),
        DevTargetArg::Tui => MODE_LABEL_TUI.to_string(),
        DevTargetArg::Cli => MODE_LABEL_CLI.to_string(),
        DevTargetArg::Harmony => MODE_LABEL_HARMONY.to_string(),
        DevTargetArg::Wearable => MODE_LABEL_WEARABLE.to_string(),
        DevTargetArg::Miniapp => MODE_LABEL_MINIAPP.to_string(),
        DevTargetArg::Quickapp => MODE_LABEL_QUICKAPP.to_string(),
    };
    let (ota_project, ota_channel, _signing_key): (String, String, String) =
        resolve_dev_ota_identity(&config);
    let ota_store_dir: PathBuf = resolve_dev_ota_store_dir(&config);
    let mut ota_store: UpdateStore = UpdateStore::new(ota_store_dir);
    let _: &mut UpdateStore = ota_store.set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES);
    if config.get_enable_ota() {
        ota_store.init_layout()?;
        if let Some(watch_path) = config.try_get_watch_ota_path()
            && watch_path.exists()
        {
            let _: PublishReport = push_hot_ota_artifact(&ota_store, &config, watch_path)?;
        } else {
            let _: io::Result<PublishReport> =
                publish_dev_status_v1_release(&ota_store, &config, OTA_INITIAL_TITLE);
        }
    }
    let initial_ota: OtaBundleState = build_dev_ota_state(1, OTA_INITIAL_TITLE, Vec::new());
    let hub: Arc<HmrHub> = Arc::new(HmrHub::new(initial_ota));
    let (listener, requested_port, bound_port): (TcpListener, u16, u16) =
        bind_tcp_with_port_fallback(
            config.get_host(),
            config.get_port(),
            config.get_max_port_scan(),
        )?;
    if requested_port != 0 && bound_port != requested_port {
        eprintln!(
            "[euv-dev] port {requested_port} occupied; shifted automatically to {bound_port}"
        );
    }
    let address: SocketAddr = listener.local_addr()?;
    listener.set_nonblocking(true)?;
    let (server_url, advertised_urls): (String, Vec<String>) =
        build_advertised_server_urls(config.get_host(), bound_port, "");
    let serve_ctx: HttpServeContext = HttpServeContext {
        out_dir: config.get_out_dir().clone(),
        base_url: config.get_base_url().clone(),
        enable_ota: config.get_enable_ota(),
        coop_coep: config.get_coop_coep(),
        spa_fallback: effective_spa_fallback,
        ota_store: ota_store.clone(),
        server_url: server_url.clone(),
        advertised_urls,
        hub: Arc::clone(&hub),
    };
    let http_thread: JoinHandle<()> = thread::spawn(move || {
        run_http_accept_loop(listener, serve_ctx);
    });
    let watch_hub: Arc<HmrHub> = Arc::clone(&hub);
    let watch_cfg: DevServerConfig = config.clone();
    let watch_store: UpdateStore = ota_store.clone();
    let dev_url: String = server_url;
    let watch_thread: JoinHandle<()> = thread::spawn(move || {
        run_watch_rebuild_loop(watch_cfg, dev_url, watch_store, watch_hub, rebuild_hook);
    });
    Ok(DevServerHandle {
        requested_port,
        address,
        out_dir: config.get_out_dir().clone(),
        mode: mode_label,
        hmr_endpoint,
        page_count: initial_pages,
        ota_store,
        ota_project,
        ota_channel,
        hub,
        http_thread: Some(http_thread),
        watch_thread: Some(watch_thread),
    })
}

/// Starts the dev server and either exits immediately (`once=true`) or serves continuously until interrupted.
///
/// # Arguments
///
/// - `DevServerConfig` - Dev server configuration.
///
/// # Returns
///
/// - `io::Result<DevServerReport>` - Server startup summary report or I/O error.
pub(crate) fn run_dev_blocking(config: DevServerConfig) -> io::Result<DevServerReport> {
    run_dev_blocking_with_hook(config, None)
}

/// Starts the dev server with an optional ecosystem rebuild hook and serves continuously unless `once=true`.
///
/// # Arguments
///
/// - `DevServerConfig` - Dev server configuration.
/// - `Option<DevRebuildHook>` - Optional pluggable ecosystem rebuild callback.
///
/// # Returns
///
/// - `io::Result<DevServerReport>` - Server startup summary report or I/O error.
pub(crate) fn run_dev_blocking_with_hook(
    config: DevServerConfig,
    rebuild_hook: Option<DevRebuildHook>,
) -> io::Result<DevServerReport> {
    let once: bool = config.get_once();
    let mut handle: DevServerHandle = start_dev_server_with_hook(config, rebuild_hook)?;
    let report: DevServerReport = handle.report();
    if once {
        handle.shutdown();
        return Ok(report);
    }
    eprintln!(
        "[euv-dev] mode={} url={} hmr={} ota_v1={} health={}",
        report.get_mode(),
        report.get_url(),
        report.get_hmr_url(),
        report.get_v1_manifest_url(),
        report.get_health_url()
    );
    for lan_url in report.get_lan_urls().iter() {
        eprintln!("[euv-dev] lan={lan_url}");
    }
    while handle.hub.is_running() {
        thread::sleep(Duration::from_millis(250));
    }
    handle.shutdown();
    Ok(report)
}

/// Normalizes a configured base URL into a bare path segment without leading or trailing slashes.
///
/// # Arguments
///
/// - `&str` - Configured base URL prefix (for example `""`, `"/"`, `"./"`, or `"/euv/"`).
///
/// # Returns
///
/// - `&str` - Trimmed non-root prefix segment, or empty string for root hosting.
#[must_use]
fn normalize_base_segment(base_url: &str) -> &str {
    let trimmed: &str = base_url.trim().trim_matches('/');
    if trimmed == DOT_CURRENT_DIR {
        ""
    } else {
        trimmed
            .trim_start_matches(DOT_SLASH_PREFIX)
            .trim_matches('/')
    }
}

/// Computes the SSE HMR endpoint path prefixed with `base_url` when configured.
///
/// # Arguments
///
/// - `&str` - Configured base URL prefix.
///
/// # Returns
///
/// - `String` - Normalized HMR endpoint path (`"/__euv_hmr"` or `"/<base>/__euv_hmr"`).
#[must_use]
fn hmr_endpoint_for_base(base_url: &str) -> String {
    let normalized: &str = normalize_base_segment(base_url);
    if normalized.is_empty() {
        HMR_ENDPOINT.to_string()
    } else {
        format!("/{normalized}{HMR_ENDPOINT}")
    }
}

/// Determines whether docs dev/watch mode should build a multi-locale WASM site instead of static HTML.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
///
/// # Returns
///
/// - `bool` - `true` when WASM site bundling should be invoked.
#[must_use]
fn should_build_docs_wasm(config: &DevServerConfig) -> bool {
    if config.get_docs_static_html() {
        return false;
    }
    if config.get_docs_wasm() {
        return true;
    }
    let config_prefers_wasm: bool = load_euv_config(config.get_src_dir())
        .ok()
        .flatten()
        .is_some_and(|loaded: LoadedEuvConfig| loaded.get_config().get_docs().get_wasm());
    let has_multilocale_frontmatter: bool = DocSiteConfig::load(config.get_src_dir())
        .is_some_and(|site_cfg: DocSiteConfig| !site_cfg.get_locales().is_empty());
    config_prefers_wasm || has_multilocale_frontmatter
}

/// Rebuilds documentation for dev/watch mode, routing to multi-locale WASM or pruning static HTML as configured.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
///
/// # Returns
///
/// - `io::Result<GeneratedSiteReport>` - Summary of generated pages or build error.
fn build_docs_for_dev(config: &DevServerConfig) -> io::Result<GeneratedSiteReport> {
    if should_build_docs_wasm(config) {
        let report: GeneratedSiteReport = DocsBuildOptions::build_multilocale_wasm_site(
            config.get_src_dir(),
            config.get_out_dir(),
            config.get_release(),
            config.try_get_docs_locale().as_deref(),
        )?;
        let hmr_path: String = hmr_endpoint_for_base(config.get_base_url());
        inject_hmr_into_wasm_docs_shells(config.get_out_dir(), &hmr_path)?;
        return Ok(report);
    }
    let docs_opts: DocsBuildOptions = docs_options_for_dev(config);
    build_docs_site_pruning(config.get_src_dir(), config.get_out_dir(), &docs_opts)
}

/// Injects the dev SSE HMR client snippet into generated root and locale WASM shell HTML files.
///
/// # Arguments
///
/// - `&Path` - Root WASM documentation output directory.
/// - `&str` - Active SSE HMR endpoint URL path.
///
/// # Returns
///
/// - `io::Result<()>` - Injection result.
pub(crate) fn inject_hmr_into_wasm_docs_shells(
    out_dir: &Path,
    hmr_endpoint: &str,
) -> io::Result<()> {
    let mut dirs: Vec<PathBuf> = vec![out_dir.to_path_buf()];
    if let Ok(entries) = fs::read_dir(out_dir) {
        for entry_res in entries {
            let Ok(entry) = entry_res else {
                continue;
            };
            let name: OsString = entry.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            let path: PathBuf = entry.path();
            if path.is_dir() {
                dirs.push(path);
            }
        }
    }
    for dir in dirs.into_iter() {
        for file_name in [INDEX_HTML_NAME, NOT_FOUND_HTML_NAME] {
            let candidate: PathBuf = dir.join(file_name);
            if candidate.is_file() {
                let raw: String = fs::read_to_string(&candidate)?;
                let injected: String = inject_dev_hmr_into_html(&raw, hmr_endpoint);
                fs::write(&candidate, injected)?;
            }
        }
    }
    Ok(())
}

/// Builds static docs through a clean staging directory, replacing updated artifacts and pruning stale deleted `.html` pages and empty route directories.
///
/// # Arguments
///
/// - `&Path` - Documentation Markdown source directory.
/// - `&Path` - Served static output directory.
/// - `&DocsBuildOptions` - Documentation build options.
///
/// # Returns
///
/// - `io::Result<GeneratedSiteReport>` - Summary report pointing at `out_dir` or build error.
fn build_docs_site_pruning(
    src_dir: &Path,
    out_dir: &Path,
    options: &DocsBuildOptions,
) -> io::Result<GeneratedSiteReport> {
    fs::create_dir_all(out_dir)?;
    let stage_dir: PathBuf = out_dir.join(DOCS_STAGE_DIR_NAME);
    if stage_dir.exists() {
        fs::remove_dir_all(&stage_dir)?;
    }
    fs::create_dir_all(&stage_dir)?;
    let report: GeneratedSiteReport = match build_docs_site(src_dir, &stage_dir, options) {
        Ok(rep) => rep,
        Err(err) => {
            drop(fs::remove_dir_all(&stage_dir));
            return Err(err);
        }
    };
    if let (Ok(canon_src), Ok(canon_out)) = (fs::canonicalize(src_dir), fs::canonicalize(out_dir))
        && let Ok(rel_out) = canon_out.strip_prefix(&canon_src)
        && !rel_out.as_os_str().is_empty()
    {
        let mirrored: PathBuf = stage_dir.join(rel_out);
        if mirrored.is_dir() {
            drop(fs::remove_dir_all(&mirrored));
        }
    }
    let mut produced_html: BTreeSet<PathBuf> = BTreeSet::new();
    sync_staged_docs_dir(&stage_dir, &stage_dir, out_dir, &mut produced_html)?;
    drop(fs::remove_dir_all(&stage_dir));
    prune_stale_docs_html(out_dir, out_dir, &produced_html)?;
    let _: bool = prune_empty_docs_dirs(out_dir, out_dir)?;
    let index_path: PathBuf = out_dir.join(DOCS_SEARCH_INDEX_NAME);
    Ok(GeneratedSiteReport::new(
        report.get_page_count(),
        report.get_generated_at().clone(),
        index_path.display().to_string(),
    ))
}

/// Atomically moves a staged output file into its destination path, falling back to copy + delete across filesystems.
///
/// # Arguments
///
/// - `&Path` - Source file path inside the staging directory.
/// - `&Path` - Final destination file path inside the served output directory.
///
/// # Returns
///
/// - `io::Result<()>` - Replacement result.
fn replace_staged_file(staged_file: &Path, dest_file: &Path) -> io::Result<()> {
    if let Some(parent) = dest_file.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::rename(staged_file, dest_file).is_err() {
        let _: u64 = fs::copy(staged_file, dest_file)?;
        fs::remove_file(staged_file)?;
    }
    Ok(())
}

/// Recursively syncs all staged docs outputs into `out_dir` while recording every generated `.html` relative path.
///
/// # Arguments
///
/// - `&Path` - Root staging directory path.
/// - `&Path` - Current staging subdirectory being walked.
/// - `&Path` - Root served output directory.
/// - `&mut BTreeSet<PathBuf>` - Accumulator of relative `.html` paths produced by the latest build.
///
/// # Returns
///
/// - `io::Result<()>` - Sync result.
fn sync_staged_docs_dir(
    stage_root: &Path,
    cur_dir: &Path,
    out_dir: &Path,
    produced_html: &mut BTreeSet<PathBuf>,
) -> io::Result<()> {
    for entry_res in fs::read_dir(cur_dir)? {
        let entry: DirEntry = entry_res?;
        let path: PathBuf = entry.path();
        if path.is_dir() {
            sync_staged_docs_dir(stage_root, &path, out_dir, produced_html)?;
        } else if path.is_file()
            && let Ok(rel) = path.strip_prefix(stage_root)
        {
            if path
                .extension()
                .and_then(|ext_os: &OsStr| ext_os.to_str())
                .is_some_and(|ext: &str| ext.eq_ignore_ascii_case(EXT_HTML))
            {
                let _: bool = produced_html.insert(rel.to_path_buf());
            }
            replace_staged_file(&path, &out_dir.join(rel))?;
        }
    }
    Ok(())
}

/// Removes stale previously generated `.html` files from `out_root` that were not produced by the latest build.
///
/// # Arguments
///
/// - `&Path` - Root served output directory.
/// - `&Path` - Current output subdirectory being pruned.
/// - `&BTreeSet<PathBuf>` - Set of relative `.html` paths produced by the latest build.
///
/// # Returns
///
/// - `io::Result<()>` - Pruning result.
fn prune_stale_docs_html(
    out_root: &Path,
    cur_dir: &Path,
    produced_html: &BTreeSet<PathBuf>,
) -> io::Result<()> {
    let not_found_rel: &Path = Path::new(NOT_FOUND_HTML_NAME);
    for entry_res in fs::read_dir(cur_dir)? {
        let entry: DirEntry = entry_res?;
        let file_name: OsString = entry.file_name();
        if file_name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path: PathBuf = entry.path();
        if path.is_dir() {
            prune_stale_docs_html(out_root, &path, produced_html)?;
        } else if path.is_file()
            && path
                .extension()
                .and_then(|ext_os: &OsStr| ext_os.to_str())
                .is_some_and(|ext: &str| ext.eq_ignore_ascii_case(EXT_HTML))
            && let Ok(rel) = path.strip_prefix(out_root)
            && rel != not_found_rel
            && !produced_html.contains(rel)
        {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// Removes empty non-dot route subdirectories beneath `out_root` without removing `out_root` itself.
///
/// # Arguments
///
/// - `&Path` - Root served output directory.
/// - `&Path` - Current directory being inspected bottom-up.
///
/// # Returns
///
/// - `io::Result<bool>` - `true` when `cur_dir` has no remaining entries.
fn prune_empty_docs_dirs(out_root: &Path, cur_dir: &Path) -> io::Result<bool> {
    let mut has_entries: bool = false;
    for entry_res in fs::read_dir(cur_dir)? {
        let entry: DirEntry = entry_res?;
        let file_name: OsString = entry.file_name();
        if file_name.to_string_lossy().starts_with('.') {
            has_entries = true;
            continue;
        }
        let path: PathBuf = entry.path();
        if path.is_dir() {
            let child_empty: bool = prune_empty_docs_dirs(out_root, &path)?;
            if child_empty && path != out_root {
                drop(fs::remove_dir(&path));
            } else {
                has_entries = true;
            }
        } else {
            has_entries = true;
        }
    }
    Ok(!has_entries)
}

/// Scans watched source files for `config`, also tracking an enclosing `euv.toml` in Docs mode.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
/// - `&[&str]` - Allowed lowercase file extensions.
/// - `Option<&Path>` - Optional output directory excluded from scanning.
///
/// # Returns
///
/// - `WatchSnapshot` - Collected modification snapshot.
fn scan_watch_snapshot(
    config: &DevServerConfig,
    allowed_exts: &[&str],
    exclude_out: Option<&Path>,
) -> WatchSnapshot {
    let mut snap: WatchSnapshot =
        WatchSnapshot::scan_excluding(config.get_src_dir(), allowed_exts, exclude_out)
            .unwrap_or_default();
    if config.get_target() == DevTargetArg::Docs
        && let Some(cfg_path) = find_euv_config_path(config.get_src_dir())
        && !snap.entries.contains_key(&cfg_path)
        && let Ok(meta) = fs::metadata(&cfg_path)
    {
        let _: Option<FileStamp> = snap.entries.insert(cfg_path, stamp_from_metadata(&meta));
    }
    snap
}

/// Constructs `DocsBuildOptions` wired for live dev hot reload from a `DevServerConfig`.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
///
/// # Returns
///
/// - `DocsBuildOptions` - Populated docs build options with dev HMR endpoint.
fn docs_options_for_dev(config: &DevServerConfig) -> DocsBuildOptions {
    let mut opts: DocsBuildOptions = DocsBuildOptions::default();
    let hmr_path: String = hmr_endpoint_for_base(config.get_base_url());
    let _: &mut DocsBuildOptions = opts
        .set_title(config.try_get_title().clone())
        .set_base_url(config.get_base_url().clone())
        .set_hmr_endpoint(Some(hmr_path))
        .set_assets_root(Some(config.get_src_dir().clone()))
        .set_clean_urls(true);
    opts
}

/// Runs the non-blocking HTTP accept loop dispatching static files, SSE `/__euv_hmr`, and OTA endpoints.
///
/// # Arguments
///
/// - `TcpListener` - Bound non-blocking TCP listener.
/// - `HttpServeContext` - Output directory, base prefix, OTA gate, and shared HMR hub.
fn run_http_accept_loop(listener: TcpListener, ctx: HttpServeContext) {
    while ctx.get_hub().is_running() {
        match listener.accept() {
            Ok((stream, _)) => {
                if !ctx.get_hub().is_running() {
                    break;
                }
                let conn_ctx: HttpServeContext = ctx.clone();
                drop(thread::spawn(move || {
                    serve_http_connection(stream, &conn_ctx);
                }));
            }
            Err(err) if err.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// Runs the debounced recursive file watcher loop rebuilding docs, web bundles, ecosystem bundles, v1 OTA artifacts, or native binaries via build-before-swap.
///
/// # Arguments
///
/// - `DevServerConfig` - Active dev server configuration.
/// - `String` - Base HTTP URL of the active dev server forwarded to native child processes.
/// - `UpdateStore` - Mounted v1 OTA update store.
/// - `Arc<HmrHub>` - Shared HMR and OTA hub.
/// - `Option<DevRebuildHook>` - Optional pluggable ecosystem rebuild callback.
fn run_watch_rebuild_loop(
    config: DevServerConfig,
    dev_url: String,
    ota_store: UpdateStore,
    hub: Arc<HmrHub>,
    rebuild_hook: Option<DevRebuildHook>,
) {
    let allowed_exts: &[&str] = match config.get_target() {
        DevTargetArg::Docs => &WATCH_EXTS_DOCS,
        _ => &WATCH_EXTS_CODE,
    };
    let is_process_target: bool = matches!(
        config.get_target(),
        DevTargetArg::Native | DevTargetArg::Tui | DevTargetArg::Cli
    );
    let exclude_out: Option<&Path> = if is_process_target {
        None
    } else {
        Some(config.get_out_dir().as_path())
    };
    let mut prev_snap: WatchSnapshot = scan_watch_snapshot(&config, allowed_exts, exclude_out);
    let mut prev_ota_stamp: String = config
        .try_get_watch_ota_path()
        .as_deref()
        .map(compute_ota_artifact_stamp)
        .unwrap_or_default();
    let mut child_guard: ChildProcessGuard = ChildProcessGuard::default();
    let mut swap_ctrl: BuildBeforeSwapController = BuildBeforeSwapController::default();
    if is_process_target
        && !config.get_once()
        && let Ok(initial_child) = spawn_native_app_child(&config, &dev_url)
    {
        child_guard.replace(initial_child);
        swap_ctrl.mark_initial_launched();
    }
    let mut debouncer: DebouncedWatcher = DebouncedWatcher::new(config.get_debounce_ms());
    let base_poll_ms: u64 = config.get_poll_ms().clamp(25, 5000);
    let settle_poll_ms: u64 = base_poll_ms.min(30);
    while hub.is_running() {
        let sleep_ms: u64 = if debouncer.has_pending() {
            settle_poll_ms
        } else {
            base_poll_ms
        };
        thread::sleep(Duration::from_millis(sleep_ms));
        if !hub.is_running() {
            break;
        }
        if config.get_enable_ota()
            && let Some(watch_ota_path) = config.try_get_watch_ota_path()
            && watch_ota_path.exists()
        {
            let next_ota_stamp: String = compute_ota_artifact_stamp(watch_ota_path);
            if next_ota_stamp != prev_ota_stamp {
                prev_ota_stamp = next_ota_stamp;
                let changed_ota: Vec<String> = vec![watch_ota_path.display().to_string()];
                match push_hot_ota_artifact(&ota_store, &config, watch_ota_path) {
                    Ok(pub_report) => {
                        let next_ver: u64 = hub.revision() + 1;
                        let ota_title: String = format!(
                            "Hot OTA v{} (seq {})",
                            next_ver,
                            pub_report.get_to_release()
                        );
                        hub.set_ota_state(build_dev_ota_state(
                            next_ver,
                            &ota_title,
                            changed_ota.clone(),
                        ));
                        let _: u64 = hub.publish(
                            HmrEventKind::OtaUpdate,
                            format!("{MSG_HOT_OTA_PUSHED} (seq={})", pub_report.get_to_release()),
                            changed_ota,
                        );
                    }
                    Err(err) => {
                        let _: u64 =
                            hub.publish(HmrEventKind::BuildError, err.to_string(), changed_ota);
                    }
                }
                if config.get_hot_ota() {
                    continue;
                }
            }
        }
        let now: Instant = Instant::now();
        let next_snap: WatchSnapshot = scan_watch_snapshot(&config, allowed_exts, exclude_out);
        let changes: FileChangeSet = prev_snap.diff(&next_snap);
        if !changes.is_empty() {
            prev_snap = next_snap;
            debouncer.record_changes(changes, now);
        }
        let Some(flushed) = debouncer.flush_ready(now) else {
            continue;
        };
        let changed_files: Vec<String> = flushed.all_paths();
        match config.get_target() {
            DevTargetArg::Docs => match build_docs_for_dev(&config) {
                Ok(report) => {
                    let next_ver: u64 = hub.revision() + 1;
                    if config.get_enable_ota() {
                        let ota_title: String = format!(
                            "Docs Hot Update v{next_ver} ({} pages)",
                            report.get_page_count()
                        );
                        let _: io::Result<PublishReport> =
                            publish_dev_status_v1_release(&ota_store, &config, &ota_title);
                        hub.set_ota_state(build_dev_ota_state(
                            next_ver,
                            &ota_title,
                            changed_files.clone(),
                        ));
                    }
                    let _: u64 = hub.publish(
                        HmrEventKind::Reload,
                        format!("{MSG_DOCS_REBUILT} ({} pages)", report.get_page_count()),
                        changed_files,
                    );
                }
                Err(err) => {
                    let _: u64 =
                        hub.publish(HmrEventKind::BuildError, err.to_string(), changed_files);
                }
            },
            DevTargetArg::Web => {
                let rebuild_result: io::Result<String> = match rebuild_hook.as_ref() {
                    Some(hook) => hook(&config, &changed_files),
                    None => {
                        rebuild_web_dev_bundle(&config).map(|_: ()| MSG_WEB_REBUILT.to_string())
                    }
                };
                match rebuild_result {
                    Ok(summary) => {
                        let next_ver: u64 = hub.revision() + 1;
                        if config.get_enable_ota() {
                            let ota_title: String = format!("Web WASM Hot Update v{next_ver}");
                            let _: io::Result<PublishReport> =
                                publish_dev_status_v1_release(&ota_store, &config, &ota_title);
                            hub.set_ota_state(build_dev_ota_state(
                                next_ver,
                                &ota_title,
                                changed_files.clone(),
                            ));
                        }
                        let _: u64 = hub.publish(HmrEventKind::Reload, summary, changed_files);
                    }
                    Err(err) => {
                        let _: u64 =
                            hub.publish(HmrEventKind::BuildError, err.to_string(), changed_files);
                    }
                }
            }
            DevTargetArg::Native | DevTargetArg::Tui | DevTargetArg::Cli => {
                if config.get_hot_ota()
                    && let Some(watch_ota_path) = config.try_get_watch_ota_path()
                    && watch_ota_path.exists()
                {
                    match push_hot_ota_artifact(&ota_store, &config, watch_ota_path) {
                        Ok(pub_report) => {
                            let next_ver: u64 = hub.revision() + 1;
                            let ota_title: String = format!(
                                "Hot OTA v{} (seq {})",
                                next_ver,
                                pub_report.get_to_release()
                            );
                            hub.set_ota_state(build_dev_ota_state(
                                next_ver,
                                &ota_title,
                                changed_files.clone(),
                            ));
                            let _: u64 = hub.publish(
                                HmrEventKind::OtaUpdate,
                                format!(
                                    "{MSG_HOT_OTA_PUSHED} (seq={})",
                                    pub_report.get_to_release()
                                ),
                                changed_files,
                            );
                        }
                        Err(err) => {
                            let _: u64 = hub.publish(
                                HmrEventKind::BuildError,
                                err.to_string(),
                                changed_files,
                            );
                        }
                    }
                    continue;
                }
                let outcome: SwapOutcome = swap_ctrl.apply_rebuild(
                    || build_native_binary_first(&config),
                    || {},
                    || {
                        child_guard.terminate();
                        let next_child: Child = spawn_native_app_child(&config, &dev_url)?;
                        child_guard.replace(next_child);
                        Ok(())
                    },
                );
                match outcome {
                    SwapOutcome::LaunchedInitial | SwapOutcome::Swapped => {
                        let next_ver: u64 = hub.revision() + 1;
                        if config.get_enable_ota() {
                            let ota_title: String = format!("Native OTA Hot Update v{next_ver}");
                            let _: io::Result<PublishReport> =
                                publish_dev_status_v1_release(&ota_store, &config, &ota_title);
                            hub.set_ota_state(build_dev_ota_state(
                                next_ver,
                                &ota_title,
                                changed_files.clone(),
                            ));
                        }
                        let _: u64 = hub.publish(
                            HmrEventKind::OtaUpdate,
                            MSG_NATIVE_RESTARTED.to_string(),
                            changed_files,
                        );
                    }
                    SwapOutcome::KeptRunningOnError(err_msg) => {
                        eprintln!("[euv-dev] {MSG_NATIVE_BUILD_FAILED_KEPT}: {err_msg}");
                        let _: u64 = hub.publish(
                            HmrEventKind::BuildError,
                            format!("{MSG_NATIVE_BUILD_FAILED_KEPT}: {err_msg}"),
                            changed_files,
                        );
                    }
                }
            }
            DevTargetArg::Harmony
            | DevTargetArg::Wearable
            | DevTargetArg::Miniapp
            | DevTargetArg::Quickapp => {
                let rebuild_result: io::Result<String> = match rebuild_hook.as_ref() {
                    Some(hook) => hook(&config, &changed_files),
                    None => rebuild_ecosystem_dev_target(&config),
                };
                match rebuild_result {
                    Ok(summary) => {
                        let next_ver: u64 = hub.revision() + 1;
                        if config.get_enable_ota() {
                            let ota_title: String =
                                format!("{:?} OTA Hot Update v{next_ver}", config.get_target());
                            let _: io::Result<PublishReport> =
                                publish_dev_status_v1_release(&ota_store, &config, &ota_title);
                            hub.set_ota_state(build_dev_ota_state(
                                next_ver,
                                &ota_title,
                                changed_files.clone(),
                            ));
                        }
                        let _: u64 = hub.publish(HmrEventKind::OtaUpdate, summary, changed_files);
                    }
                    Err(err) => {
                        let _: u64 =
                            hub.publish(HmrEventKind::BuildError, err.to_string(), changed_files);
                    }
                }
            }
        }
    }
    child_guard.terminate();
}

/// Computes a fast deterministic fingerprint for a watched OTA file or widget crate directory.
///
/// # Arguments
///
/// - `&Path` - Watched `.json`, `.wasm`, or crate directory path.
///
/// # Returns
///
/// - `String` - SHA-256 hex digest representing the watched artifact state.
fn compute_ota_artifact_stamp(watch_path: &Path) -> String {
    if watch_path.is_file() {
        return fs::read(watch_path)
            .map(|bytes: Vec<u8>| DynamicCrypto::sha256_hex(&bytes))
            .unwrap_or_default();
    }
    let snap: WatchSnapshot = WatchSnapshot::scan(watch_path, &WATCH_EXTS_CODE).unwrap_or_default();
    let mut acc: String = String::new();
    for (entry_path, stamp) in snap.get_entries().iter() {
        acc.push_str(&format!(
            "{}:{}:{}\n",
            entry_path.display(),
            stamp.get_modified_nanos(),
            stamp.get_size_bytes()
        ));
    }
    DynamicCrypto::sha256_hex(acc.as_bytes())
}

/// Resolves the crate directory for `package` under `src_dir` so `wasm-pack` compiles the right workspace member.
///
/// # Arguments
///
/// - `&Path` - Project or workspace root directory.
/// - `Option<&str>` - Optional `--package` name.
///
/// # Returns
///
/// - `PathBuf` - Directory containing the target crate's `Cargo.toml`.
#[must_use]
pub(crate) fn resolve_web_package_dir(src_dir: &Path, package: Option<&str>) -> PathBuf {
    let Some(pkg_name) = package
        .map(str::trim)
        .filter(|name: &&str| !name.is_empty())
    else {
        return src_dir.to_path_buf();
    };
    let direct: PathBuf = src_dir.join(pkg_name);
    if direct.join(CARGO_TOML_NAME).is_file() {
        return direct;
    }
    if let Some(short_name) = pkg_name.strip_prefix(PKG_EUV_PREFIX) {
        let short_dir: PathBuf = src_dir.join(short_name);
        if short_dir.join(CARGO_TOML_NAME).is_file() {
            return short_dir;
        }
    }
    let expected_name_line: String = format!("name = \"{pkg_name}\"");
    if let Ok(entries) = fs::read_dir(src_dir) {
        for entry_res in entries.flatten() {
            let candidate: PathBuf = entry_res.path();
            let manifest: PathBuf = candidate.join(CARGO_TOML_NAME);
            if candidate.is_dir()
                && manifest.is_file()
                && let Ok(contents) = fs::read_to_string(&manifest)
                && contents.contains(&expected_name_line)
            {
                return candidate;
            }
        }
    }
    src_dir.to_path_buf()
}

/// Rebuilds the WebAssembly bundle into `config.out_dir` (honoring `--package`) and injects the dev SSE hot-reload + error-overlay script.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active web dev configuration.
///
/// # Returns
///
/// - `io::Result<()>` - Build result.
fn rebuild_web_dev_bundle(config: &DevServerConfig) -> io::Result<()> {
    let out_dir: &Path = config.get_out_dir();
    let crate_dir: PathBuf =
        resolve_web_package_dir(config.get_src_dir(), config.try_get_package().as_deref());
    let abs_out_dir: PathBuf = if out_dir.is_absolute() {
        out_dir.to_path_buf()
    } else {
        let cwd: PathBuf = env::current_dir()?;
        cwd.join(out_dir)
    };
    let mut wp_args: Vec<String> = vec![
        ARG_BUILD.to_string(),
        ARG_TARGET.to_string(),
        ARG_TARGET_WEB.to_string(),
        ARG_OUT_DIR.to_string(),
        abs_out_dir.display().to_string(),
    ];
    if config.get_release() {
        wp_args.push(ARG_RELEASE.to_string());
    }
    let output: Output = Command::new(BIN_WASM_PACK)
        .args(&wp_args)
        .current_dir(&crate_dir)
        .output()?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(Error::other(format!("{ERR_STEP_FAILED}: {stderr}")));
    }
    if abs_out_dir.exists() {
        let index_path: PathBuf = package_zero_js_web_bundle(&abs_out_dir, WEB_BUNDLE_TITLE)?;
        let html: String = fs::read_to_string(&index_path)?;
        let with_hmr: String = inject_dev_hmr_into_html(&html, HMR_ENDPOINT);
        fs::write(&index_path, with_hmr)?;
    }
    Ok(())
}

/// Maps `DevTargetArg` to the exact `TargetArg` preserved when launching native, TUI, or CLI apps.
///
/// # Arguments
///
/// - `DevTargetArg` - Active dev pipeline target.
///
/// # Returns
///
/// - `TargetArg` - Concrete run target (`Native`, `Tui`, or `Cli`).
#[must_use]
pub(crate) const fn run_target_for_dev(target: DevTargetArg) -> TargetArg {
    match target {
        DevTargetArg::Tui => TargetArg::Tui,
        DevTargetArg::Cli => TargetArg::Cli,
        DevTargetArg::Web => TargetArg::Web,
        DevTargetArg::Harmony => TargetArg::Harmony,
        DevTargetArg::Wearable => TargetArg::Wearable,
        DevTargetArg::Miniapp => TargetArg::Wechat,
        DevTargetArg::Quickapp => TargetArg::Quickapp,
        DevTargetArg::Native | DevTargetArg::Docs => TargetArg::Native,
    }
}

/// Compiles the native/TUI/CLI binary via `cargo build` BEFORE terminating the active running process.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev configuration.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when compilation succeeds; error carrying compiler stderr otherwise.
fn build_native_binary_first(config: &DevServerConfig) -> io::Result<()> {
    let mut args: Vec<String> = vec![ARG_BUILD.to_string()];
    if let Some(pkg) = config.try_get_package() {
        args.push(ARG_PACKAGE.to_string());
        args.push(pkg.clone());
    }
    if config.get_release() {
        args.push(ARG_RELEASE.to_string());
    }
    let output: Output = Command::new(BIN_CARGO)
        .args(&args)
        .current_dir(config.get_src_dir())
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        Err(Error::other(stderr))
    }
}

/// Spawns a fresh native/TUI/CLI `cargo run` child process preserving exact target flags, TTY stdio, and v1 OTA env vars.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev configuration.
/// - `&str` - Base HTTP URL of the active dev server.
///
/// # Returns
///
/// - `io::Result<Child>` - Spawned child process handle or error.
fn spawn_native_app_child(config: &DevServerConfig, dev_url: &str) -> io::Result<Child> {
    let run_target: TargetArg = run_target_for_dev(config.get_target());
    let step: BuildStep = resolve_run_step(
        run_target,
        config.get_render(),
        config.get_release(),
        config.try_get_package().as_deref(),
    );
    let mut cmd: Command = Command::new(step.get_program());
    let is_terminal_target: bool =
        matches!(config.get_target(), DevTargetArg::Tui | DevTargetArg::Cli);
    let _: &mut Command = cmd
        .args(step.get_args())
        .current_dir(config.get_src_dir())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    if is_terminal_target {
        let _: &mut Command = cmd.stdin(Stdio::inherit());
    } else {
        let _: &mut Command = cmd.stdin(Stdio::null());
    }
    for (env_key, env_val) in build_child_dev_env(config, dev_url).into_iter() {
        let _: &mut Command = cmd.env(env_key, env_val);
    }
    cmd.spawn()
}

/// Executes the real resolved build plan for `harmony`, `wearable`, `miniapp`, or `quickapp` dev targets.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active ecosystem dev configuration.
///
/// # Returns
///
/// - `io::Result<String>` - Human-readable rebuild summary or build error.
fn rebuild_ecosystem_dev_target(config: &DevServerConfig) -> io::Result<String> {
    let target_arg: TargetArg = run_target_for_dev(config.get_target());
    let plans: Vec<BuildPlan> =
        resolve_build_plans(target_arg, config.get_render(), config.get_release());
    for plan in plans.iter() {
        for step in plan.get_steps().iter() {
            let output: Output = Command::new(step.get_program())
                .args(step.get_args())
                .current_dir(config.get_src_dir())
                .output()?;
            if !output.status.success() {
                let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
                return Err(Error::other(format!(
                    "{ERR_STEP_FAILED} ({}): {stderr}",
                    plan.get_target().get_name()
                )));
            }
        }
    }
    Ok(format!(
        "{MSG_ECOSYSTEM_REBUILT} ({:?})",
        config.get_target()
    ))
}

/// Handles a single incoming HTTP/1.1 connection for static files, SPA fallback, SSE `/__euv_hmr`, real v1 OTA endpoints, and legacy OTA shims.
///
/// # Arguments
///
/// - `TcpStream` - Connected client socket.
/// - `&HttpServeContext` - Output directory, base prefix, OTA store, COOP/COEP, SPA fallback, and shared HMR hub.
fn serve_http_connection(mut stream: TcpStream, ctx: &HttpServeContext) {
    drop(stream.set_nonblocking(false));
    drop(stream.set_read_timeout(Some(Duration::from_secs(3))));
    let (req_line, headers): (String, BTreeMap<String, String>) = {
        let mut reader: BufReader<&TcpStream> = BufReader::new(&stream);
        let mut line: String = String::new();
        if reader.read_line(&mut line).is_err() || line.is_empty() {
            return;
        }
        let mut hdr_map: BTreeMap<String, String> = BTreeMap::new();
        let mut header_count: usize = 0;
        while header_count < 64 {
            let mut hdr: String = String::new();
            match reader.read_line(&mut hdr) {
                Ok(0) => break,
                Ok(_) if hdr == "\r\n" || hdr == "\n" => break,
                Ok(_) => {
                    if let Some((name, value)) = hdr.split_once(':') {
                        let _: Option<String> = hdr_map
                            .insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
                    }
                    header_count += 1;
                }
                Err(_) => break,
            }
        }
        (line, hdr_map)
    };
    let mut parts: SplitWhitespace<'_> = req_line.split_whitespace();
    let method: &str = parts.next().unwrap_or("");
    let raw_target: &str = parts.next().unwrap_or("/");
    let (path_only, query_only): (&str, &str) = match raw_target.split_once('?') {
        Some((path_part, query_part)) => (path_part, query_part),
        None => (raw_target, ""),
    };
    let hub: &Arc<HmrHub> = ctx.get_hub();
    let prefixed_hmr: String = hmr_endpoint_for_base(ctx.get_base_url());
    if path_only == HMR_ENDPOINT || path_only == prefixed_hmr {
        if method.eq_ignore_ascii_case(HTTP_METHOD_OPTIONS) {
            drop(stream.write_all(HTTP_204_OPTIONS_RESP.as_bytes()));
            drop(stream.flush());
            return;
        }
        serve_sse_stream(stream, hub);
        return;
    }
    if ctx.get_enable_ota()
        && let Some((project, channel)) = parse_v1_events_path(path_only)
    {
        if method.eq_ignore_ascii_case(HTTP_METHOD_OPTIONS) {
            drop(stream.write_all(HTTP_204_OPTIONS_RESP.as_bytes()));
            drop(stream.flush());
            return;
        }
        let last_event_id: Option<u64> = headers
            .get(HTTP_HDR_LAST_EVENT_ID)
            .cloned()
            .or_else(|| extract_query_param(query_only, QUERY_KEY_DEV_LAST_EVENT_ID))
            .and_then(|raw: String| raw.trim().parse::<u64>().ok());
        serve_v1_ota_sse_stream(
            stream,
            ctx.get_ota_store(),
            (&project, &channel),
            last_event_id,
            ctx.get_server_url(),
            ctx.get_advertised_urls(),
            hub,
        );
        return;
    }
    if ctx.get_enable_ota() {
        let if_none_match: Option<&str> = headers.get(HTTP_HDR_IF_NONE_MATCH).map(String::as_str);
        let range_hdr: Option<&str> = headers.get(HTTP_HDR_RANGE).map(String::as_str);
        if let Some(ota_resp) = handle_embedded_v1_ota_request(
            ctx.get_ota_store(),
            method,
            raw_target,
            if_none_match,
            range_hdr,
        ) {
            let head_only: bool = method.eq_ignore_ascii_case(HTTP_METHOD_HEAD);
            write_embedded_ota_response(&mut stream, &ota_resp, head_only);
            return;
        }
    }
    if method.eq_ignore_ascii_case(HTTP_METHOD_OPTIONS) {
        drop(stream.write_all(HTTP_204_OPTIONS_RESP.as_bytes()));
        drop(stream.flush());
        return;
    }
    let head_only: bool = method.eq_ignore_ascii_case(HTTP_METHOD_HEAD);
    if path_only == OTA_MANIFEST_ENDPOINT {
        if ctx.get_enable_ota()
            && let Some(ota) = hub.ota_snapshot()
            && let Ok(json) = to_string_pretty(ota.get_manifest())
        {
            write_http_response(
                &mut stream,
                MIME_JSON,
                json.as_bytes(),
                head_only,
                ctx.get_coop_coep(),
            );
            return;
        }
        drop(stream.write_all(HTTP_404_RESP.as_bytes()));
        return;
    }
    if path_only == OTA_MODULE_ENDPOINT {
        if ctx.get_enable_ota()
            && let Some(ota) = hub.ota_snapshot()
        {
            write_http_response(
                &mut stream,
                MIME_WASM,
                ota.get_wasm_bytes().as_slice(),
                head_only,
                ctx.get_coop_coep(),
            );
            return;
        }
        drop(stream.write_all(HTTP_404_RESP.as_bytes()));
        return;
    }
    if path_only == DEV_STATUS_ENDPOINT {
        let payload: String = match hub.current_event() {
            Some(ui_event) => {
                to_string_pretty(&ui_event).unwrap_or_else(|_| EMPTY_JSON_OBJECT.to_string())
            }
            None => format!("{{\"revision\":{}}}", hub.revision()),
        };
        write_http_response(
            &mut stream,
            MIME_JSON,
            payload.as_bytes(),
            head_only,
            ctx.get_coop_coep(),
        );
        return;
    }
    let decoded_path: String = percent_decode_path(path_only);
    if let Some(stripped_path) = strip_base_prefix(&decoded_path, ctx.get_base_url())
        && let Some(file_path) =
            resolve_static_file_with_spa(ctx.get_out_dir(), stripped_path, ctx.get_spa_fallback())
        && let Ok(bytes) = fs::read(&file_path)
    {
        let mime: &str = mime_type_for_path(&file_path);
        write_http_response(&mut stream, mime, &bytes, head_only, ctx.get_coop_coep());
        return;
    }
    write_http_not_found(
        &mut stream,
        ctx.get_out_dir(),
        head_only,
        ctx.get_coop_coep(),
    );
}

/// Streams real v1 OTA `release.activated` SSE frames with `Last-Event-ID` replay from `ota_store`.
///
/// # Arguments
///
/// - `TcpStream` - Long-lived SSE client socket.
/// - `&UpdateStore` - Backing atomic update store.
/// - `(&str, &str)` - Target `(project, channel)` pair.
/// - `Option<u64>` - Optional `Last-Event-ID` cursor for replay.
/// - `&str` - Primary canonical server URL advertised to matching clients.
/// - `&[String]` - All advertised server URL aliases served by this instance.
/// - `&Arc<HmrHub>` - Shared hub coordinating server shutdown.
fn serve_v1_ota_sse_stream(
    mut stream: TcpStream,
    ota_store: &UpdateStore,
    target_channel: (&str, &str),
    last_event_id: Option<u64>,
    server_url: &str,
    advertised_urls: &[String],
    hub: &Arc<HmrHub>,
) {
    let (project, channel): (&str, &str) = target_channel;
    if stream.write_all(HTTP_V1_SSE_HEADERS.as_bytes()).is_err() || stream.flush().is_err() {
        return;
    }
    let mut last_sent_seq: u64 = match last_event_id {
        Some(cursor) => {
            let replay: Vec<StoredReleaseEvent> = ota_store
                .read_events_after(project, channel, cursor)
                .unwrap_or_default();
            let mut highest: u64 = cursor;
            for rec in replay.into_iter() {
                let mut enriched: ReleaseActivatedEvent = rec.get_event().clone();
                if !server_url.is_empty() {
                    let _: &mut ReleaseActivatedEvent =
                        enriched.set_server_url(server_url.to_string());
                }
                if !advertised_urls.is_empty() {
                    let _: &mut ReleaseActivatedEvent =
                        enriched.set_advertised_urls(advertised_urls.to_vec());
                }
                if let Ok(json) = to_string(&enriched) {
                    let frame: String = format!(
                        "id: {}\nevent: {SSE_EVENT_RELEASE_ACTIVATED}\ndata: {json}\n\n",
                        rec.get_event_id()
                    );
                    if stream.write_all(frame.as_bytes()).is_err() || stream.flush().is_err() {
                        return;
                    }
                    if rec.get_event_id() > highest {
                        highest = rec.get_event_id();
                    }
                }
            }
            highest
        }
        None => ota_store
            .read_channel_pointer(project, channel)
            .ok()
            .flatten()
            .map(|ptr: ChannelPointer| ptr.get_active_release_seq())
            .unwrap_or(0),
    };
    let mut idle_ticks: u32 = 0;
    while hub.is_running() {
        thread::sleep(Duration::from_millis(50));
        if let Ok(events) = ota_store.read_events_after(project, channel, last_sent_seq)
            && !events.is_empty()
        {
            idle_ticks = 0;
            for rec in events.into_iter() {
                let mut enriched: ReleaseActivatedEvent = rec.get_event().clone();
                if !server_url.is_empty() {
                    let _: &mut ReleaseActivatedEvent =
                        enriched.set_server_url(server_url.to_string());
                }
                if !advertised_urls.is_empty() {
                    let _: &mut ReleaseActivatedEvent =
                        enriched.set_advertised_urls(advertised_urls.to_vec());
                }
                if let Ok(json) = to_string(&enriched) {
                    let frame: String = format!(
                        "id: {}\nevent: {SSE_EVENT_RELEASE_ACTIVATED}\ndata: {json}\n\n",
                        rec.get_event_id()
                    );
                    if stream.write_all(frame.as_bytes()).is_err() || stream.flush().is_err() {
                        return;
                    }
                    if rec.get_event_id() > last_sent_seq {
                        last_sent_seq = rec.get_event_id();
                    }
                }
            }
        } else {
            idle_ticks += 1;
            if idle_ticks >= 100 {
                idle_ticks = 0;
                if stream.write_all(SSE_PING_LINE.as_bytes()).is_err() || stream.flush().is_err() {
                    return;
                }
            }
        }
    }
}

/// Extracts a single named parameter from a raw HTTP query string.
///
/// # Arguments
///
/// - `&str` - Query string without leading `?`.
/// - `&str` - Parameter key name.
///
/// # Returns
///
/// - `Option<String>` - Parameter value if found.
fn extract_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((param_key, param_val)) = pair.split_once('=')
            && param_key == key
        {
            return Some(param_val.to_string());
        }
    }
    None
}

/// Serializes an `EmbeddedOtaResponse` onto a raw HTTP/1.1 `TcpStream` with CORS headers.
///
/// # Arguments
///
/// - `&mut TcpStream` - Client socket.
/// - `&EmbeddedOtaResponse` - Protocol-level v1 OTA response.
/// - `bool` - When `true`, suppresses body bytes (`HEAD` or `304`/`204`).
fn write_embedded_ota_response(
    stream: &mut TcpStream,
    resp: &EmbeddedOtaResponse,
    head_only: bool,
) {
    let status_code: u16 = resp.get_status_code();
    let omit_body: bool = head_only || status_code == 204 || status_code == 304;
    let body_len: usize = if status_code == 204 || status_code == 304 {
        0
    } else {
        resp.get_body().len()
    };
    let mut header_buf: String = format!(
        "HTTP/1.1 {status_code} {}\r\nContent-Type: {}\r\n{HTTP_EMBEDDED_CORS_BLOCK}",
        resp.get_status_text(),
        resp.get_content_type()
    );
    for (name, value) in resp.get_headers().iter() {
        header_buf.push_str(&format!("{name}: {value}\r\n"));
    }
    header_buf.push_str(&format!("Content-Length: {body_len}{HTTP_CONN_CLOSE_SEP}"));
    drop(stream.write_all(header_buf.as_bytes()));
    if !omit_body && !resp.get_body().is_empty() {
        drop(stream.write_all(resp.get_body()));
    }
    drop(stream.flush());
}

/// Streams live Server-Sent Events (`event: reload` / `ota` / `error`) whenever `hub` increments revision.
///
/// # Arguments
///
/// - `TcpStream` - Long-lived client TCP stream.
/// - `&Arc<HmrHub>` - Shared HMR hub.
fn serve_sse_stream(mut stream: TcpStream, hub: &Arc<HmrHub>) {
    if stream.write_all(HTTP_SSE_HEADERS.as_bytes()).is_err() || stream.flush().is_err() {
        return;
    }
    let mut last_sent_rev: u64 = hub.revision();
    let mut idle_ticks: u32 = 0;
    while hub.is_running() {
        thread::sleep(Duration::from_millis(50));
        let cur_rev: u64 = hub.revision();
        if cur_rev != last_sent_rev {
            last_sent_rev = cur_rev;
            idle_ticks = 0;
            if let Some(ui_event) = hub.current_event() {
                let ev_name: &str = match ui_event.get_kind() {
                    HmrEventKind::Reload => HMR_EVENT_RELOAD,
                    HmrEventKind::OtaUpdate => HMR_EVENT_OTA,
                    HmrEventKind::BuildError => HMR_EVENT_ERROR,
                };
                let data: String = to_string_pretty(&ui_event)
                    .unwrap_or_else(|_| format!("{{\"revision\":{cur_rev}}}"))
                    .replace('\n', " ");
                let frame: String = format!("event: {ev_name}\ndata: {data}\n\n");
                if stream.write_all(frame.as_bytes()).is_err() || stream.flush().is_err() {
                    return;
                }
            }
        } else {
            idle_ticks += 1;
            if idle_ticks >= 100 {
                idle_ticks = 0;
                if stream.write_all(SSE_PING_LINE.as_bytes()).is_err() || stream.flush().is_err() {
                    return;
                }
            }
        }
    }
}

/// Writes an HTTP/1.1 response with an explicit status line prefix, CORS, no-cache, and optional COOP/COEP headers, omitting the body on `HEAD` requests.
///
/// # Arguments
///
/// - `&mut TcpStream` - Client socket.
/// - `&str` - Status line plus `Content-Type: ` prefix.
/// - `&str` - Content-Type header value.
/// - `&[u8]` - Response payload bytes.
/// - `bool` - When `true`, writes headers only (`HEAD`).
/// - `bool` - When `true`, emits `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` headers.
fn write_http_status_response(
    stream: &mut TcpStream,
    status_prefix: &str,
    mime: &str,
    body: &[u8],
    head_only: bool,
    coop_coep: bool,
) {
    let isolation_hdrs: &str = if coop_coep {
        HTTP_COOP_COEP_HEADERS
    } else {
        ""
    };
    let header: String = format!(
        "{status_prefix}{mime}{HTTP_CORS_HEADERS}{}{HTTP_PERMISSIONS_POLICY_HEADER}{isolation_hdrs}{HTTP_CONN_CLOSE_SEP}",
        body.len()
    );
    drop(stream.write_all(header.as_bytes()));
    if !head_only {
        drop(stream.write_all(body));
    }
    drop(stream.flush());
}

/// Writes an HTTP/1.1 200 response with CORS, no-cache, and optional COOP/COEP headers, omitting the body on `HEAD` requests.
///
/// # Arguments
///
/// - `&mut TcpStream` - Client socket.
/// - `&str` - Content-Type header value.
/// - `&[u8]` - Response payload bytes.
/// - `bool` - When `true`, writes headers only (`HEAD`).
/// - `bool` - When `true`, emits `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` headers.
fn write_http_response(
    stream: &mut TcpStream,
    mime: &str,
    body: &[u8],
    head_only: bool,
    coop_coep: bool,
) {
    write_http_status_response(stream, HTTP_200_PREFIX, mime, body, head_only, coop_coep);
}

/// Writes an HTTP/1.1 404 Not Found response, serving `<out_dir>/404.html` when present.
///
/// # Arguments
///
/// - `&mut TcpStream` - Client socket.
/// - `&Path` - Served output directory checked for a custom `404.html`.
/// - `bool` - When `true`, omits the response body (`HEAD`).
/// - `bool` - When `true`, emits `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` headers.
fn write_http_not_found(stream: &mut TcpStream, out_dir: &Path, head_only: bool, coop_coep: bool) {
    let custom_404: PathBuf = out_dir.join(NOT_FOUND_HTML_NAME);
    if custom_404.is_file()
        && let Ok(bytes) = fs::read(&custom_404)
    {
        write_http_status_response(
            stream,
            HTTP_404_PREFIX,
            MIME_HTML,
            &bytes,
            head_only,
            coop_coep,
        );
        return;
    }
    write_http_status_response(
        stream,
        HTTP_404_PREFIX,
        MIME_TEXT,
        HTTP_404_BODY,
        head_only,
        coop_coep,
    );
}

/// Strips a configured `base_url` prefix from an incoming request path, returning `None` when a non-empty base prefix does not match.
///
/// # Arguments
///
/// - `&'a str` - Percent-decoded HTTP request path.
/// - `&str` - Configured base URL prefix (for example `""` or `"/docs"`).
///
/// # Returns
///
/// - `Option<&'a str>` - Relative path rooted at the output directory, or `None` if outside the configured base prefix.
fn strip_base_prefix<'a>(path: &'a str, base_url: &str) -> Option<&'a str> {
    let normalized: &str = normalize_base_segment(base_url);
    if normalized.is_empty() {
        return Some(path);
    }
    let trimmed: &str = path.trim_start_matches('/');
    if let Some(rest) = trimmed.strip_prefix(normalized)
        && (rest.is_empty() || rest.starts_with('/'))
    {
        return Some(rest);
    }
    None
}

/// Decodes `%XX` percent-encoded byte sequences in a URL path into UTF-8 text.
///
/// # Arguments
///
/// - `&str` - Raw URL path component.
///
/// # Returns
///
/// - `String` - Decoded UTF-8 URL path.
fn percent_decode_path(input: &str) -> String {
    if !input.contains('%') {
        return input.to_string();
    }
    let bytes: &[u8] = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut item_index: usize = 0;
    while item_index < bytes.len() {
        if bytes[item_index] == ASCII_PERCENT
            && item_index + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (
                hex_nibble(bytes[item_index + 1]),
                hex_nibble(bytes[item_index + 2]),
            )
        {
            out.push((hi << 4) | lo);
            item_index += 3;
            continue;
        }
        out.push(bytes[item_index]);
        item_index += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

/// Converts a single ASCII hexadecimal byte into its 4-bit value.
///
/// # Arguments
///
/// - `u8` - Candidate ASCII hex byte.
///
/// # Returns
///
/// - `Option<u8>` - Numeric nibble (`0..=15`) when valid.
fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        ASCII_DIGIT_ZERO..=ASCII_DIGIT_NINE => Some(byte - ASCII_DIGIT_ZERO),
        ASCII_LOWER_A..=ASCII_LOWER_F => Some(byte - ASCII_LOWER_A + 10),
        ASCII_UPPER_A..=ASCII_UPPER_F => Some(byte - ASCII_UPPER_A + 10),
        _ => None,
    }
}

/// Resolves an HTTP request path safely within `out_dir` supporting clean URLs, `index.html`, and optional SPA route fallback.
///
/// # Arguments
///
/// - `&Path` - Served output directory root.
/// - `&str` - Sanitized URL path component.
/// - `bool` - When `true`, falls back to `out_dir/index.html` for non-asset client-side routes.
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing file path inside `out_dir`, if found.
#[must_use]
pub(crate) fn resolve_static_file_with_spa(
    out_dir: &Path,
    url_path: &str,
    spa_fallback: bool,
) -> Option<PathBuf> {
    let trimmed: &str = url_path.trim_matches('/');
    let mut safe_rel: PathBuf = PathBuf::new();
    let mut last_seg: &str = "";
    for seg in trimmed.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            continue;
        }
        last_seg = seg;
        safe_rel.push(seg);
    }
    if safe_rel.as_os_str().is_empty() {
        let root_idx: PathBuf = out_dir.join(INDEX_HTML_NAME);
        return root_idx.is_file().then_some(root_idx);
    }
    let direct: PathBuf = out_dir.join(&safe_rel);
    if direct.is_file() {
        return Some(direct);
    }
    let clean_idx: PathBuf = direct.join(INDEX_HTML_NAME);
    if clean_idx.is_file() {
        return Some(clean_idx);
    }
    let html_file: PathBuf = out_dir.join(format!("{}.html", safe_rel.display()));
    if html_file.is_file() {
        return Some(html_file);
    }
    if spa_fallback && !last_seg.contains('.') {
        if let Some(first_seg) = trimmed
            .split('/')
            .find(|seg: &&str| !seg.is_empty() && *seg != DOT_CURRENT_DIR && *seg != DOT_PARENT_DIR)
        {
            let locale_idx: PathBuf = out_dir.join(first_seg).join(INDEX_HTML_NAME);
            if locale_idx.is_file() {
                return Some(locale_idx);
            }
        }
        let root_idx: PathBuf = out_dir.join(INDEX_HTML_NAME);
        if root_idx.is_file() {
            return Some(root_idx);
        }
    }
    None
}

/// Determines the HTTP `Content-Type` header for a static file path by extension.
///
/// # Arguments
///
/// - `&Path` - File path.
///
/// # Returns
///
/// - `&'static str` - Appropriate MIME type string.
#[must_use]
pub(crate) fn mime_type_for_path(path: &Path) -> &'static str {
    let Some(ext) = path.extension().and_then(|ext_os: &OsStr| ext_os.to_str()) else {
        return MIME_OCTET;
    };
    if ext.eq_ignore_ascii_case(EXT_HTML) {
        MIME_HTML
    } else if ext.eq_ignore_ascii_case(EXT_JSON) || ext.eq_ignore_ascii_case(EXT_MAP) {
        MIME_JSON
    } else if ext.eq_ignore_ascii_case(EXT_XML) {
        MIME_XML
    } else if ext.eq_ignore_ascii_case(EXT_CSS) {
        MIME_CSS
    } else if ext.eq_ignore_ascii_case(EXT_JS) || ext.eq_ignore_ascii_case(EXT_MJS) {
        MIME_JS
    } else if ext.eq_ignore_ascii_case(EXT_WASM) {
        MIME_WASM
    } else if ext.eq_ignore_ascii_case(EXT_EUVZ) || ext.eq_ignore_ascii_case(EXT_BR) {
        MIME_OCTET
    } else if ext.eq_ignore_ascii_case(EXT_SVG) {
        MIME_SVG
    } else if ext.eq_ignore_ascii_case(EXT_PNG) {
        MIME_PNG
    } else if ext.eq_ignore_ascii_case(EXT_JPG) || ext.eq_ignore_ascii_case(EXT_JPEG) {
        MIME_JPEG
    } else if ext.eq_ignore_ascii_case(EXT_WEBP) {
        MIME_WEBP
    } else if ext.eq_ignore_ascii_case(EXT_GIF) {
        MIME_GIF
    } else if ext.eq_ignore_ascii_case(EXT_AVIF) {
        MIME_AVIF
    } else if ext.eq_ignore_ascii_case(EXT_ICO) {
        MIME_ICO
    } else if ext.eq_ignore_ascii_case(EXT_WOFF2) {
        MIME_WOFF2
    } else if ext.eq_ignore_ascii_case(EXT_WOFF) {
        MIME_WOFF
    } else if ext.eq_ignore_ascii_case(EXT_TTF) {
        MIME_TTF
    } else if ext.eq_ignore_ascii_case(EXT_MP4) {
        MIME_MP4
    } else if ext.eq_ignore_ascii_case(EXT_WEBM) {
        MIME_WEBM
    } else if ext.eq_ignore_ascii_case(EXT_PDF) {
        MIME_PDF
    } else if ext.eq_ignore_ascii_case(EXT_TXT) {
        MIME_TEXT
    } else {
        MIME_OCTET
    }
}

/// Recursively populates `entries` with modification stamps for all watched files under `dir`.
///
/// # Arguments
///
/// - `&Path` - Current directory to scan.
/// - `&[&str]` - Allowed lowercase file extensions.
/// - `Option<&Path>` - Optional canonical output directory excluded from watching.
/// - `Option<&Path>` - Canonical path of `dir` when `exclude_dir` lies within `dir`.
/// - `bool` - Whether non-symlink child directories must be tested against `exclude_dir`.
/// - `&mut BTreeMap<PathBuf, FileStamp>` - Accumulator map.
///
/// # Returns
///
/// - `io::Result<()>` - Scan result.
pub(crate) fn scan_dir_stamps(
    dir: &Path,
    allowed_exts: &[&str],
    exclude_dir: Option<&Path>,
    canon_dir: Option<&Path>,
    check_real_exclude: bool,
    entries: &mut BTreeMap<PathBuf, FileStamp>,
) -> io::Result<()> {
    for entry_res in fs::read_dir(dir)? {
        let entry: DirEntry = entry_res?;
        let path: PathBuf = entry.path();
        if let Ok(ft) = entry.file_type() {
            if ft.is_dir() {
                let file_name: OsString = entry.file_name();
                let name: Cow<'_, str> = file_name.to_string_lossy();
                if should_skip_watch_dir(&name) {
                    continue;
                }
                if check_real_exclude && let Some(excluded) = exclude_dir {
                    if let Some(cur_canon) = canon_dir {
                        let child_canon: PathBuf = cur_canon.join(&file_name);
                        if child_canon == excluded || child_canon.starts_with(excluded) {
                            continue;
                        }
                        let recurse_check: bool = excluded.starts_with(&child_canon);
                        let next_canon: Option<&Path> =
                            recurse_check.then_some(child_canon.as_path());
                        scan_dir_stamps(
                            &path,
                            allowed_exts,
                            exclude_dir,
                            next_canon,
                            recurse_check,
                            entries,
                        )?;
                        continue;
                    }
                    let canon: PathBuf = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                    if canon == excluded || canon.starts_with(excluded) {
                        continue;
                    }
                }
                scan_dir_stamps(
                    &path,
                    allowed_exts,
                    exclude_dir,
                    None,
                    check_real_exclude,
                    entries,
                )?;
                continue;
            }
            if ft.is_file() {
                if has_allowed_extension(&path, allowed_exts)
                    && let Ok(meta) = entry.metadata()
                {
                    let _: Option<FileStamp> = entries.insert(path, stamp_from_metadata(&meta));
                }
                continue;
            }
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            let file_name: OsString = entry.file_name();
            let name: Cow<'_, str> = file_name.to_string_lossy();
            if should_skip_watch_dir(&name) {
                continue;
            }
            if let Some(excluded) = exclude_dir {
                let canon: PathBuf = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                if canon == excluded || canon.starts_with(excluded) {
                    continue;
                }
                let recurse_check: bool = excluded.starts_with(&canon);
                let next_canon: Option<&Path> = recurse_check.then_some(canon.as_path());
                scan_dir_stamps(
                    &path,
                    allowed_exts,
                    exclude_dir,
                    next_canon,
                    recurse_check,
                    entries,
                )?;
                continue;
            }
            scan_dir_stamps(&path, allowed_exts, None, None, false, entries)?;
        } else if meta.is_file() && has_allowed_extension(&path, allowed_exts) {
            let _: Option<FileStamp> = entries.insert(path, stamp_from_metadata(&meta));
        }
    }
    Ok(())
}

/// Returns `true` when directory `name` should be excluded from file watching.
///
/// # Arguments
///
/// - `&str` - Directory name.
///
/// # Returns
///
/// - `bool` - Whether the watcher skips this directory.
fn should_skip_watch_dir(name: &str) -> bool {
    name.starts_with('.')
        || WATCH_IGNORED_DIRS
            .iter()
            .any(|ignored: &&str| name.eq_ignore_ascii_case(ignored))
}

/// Returns `true` when `path` has an extension listed in `allowed_exts`.
///
/// # Arguments
///
/// - `&Path` - Candidate file path.
/// - `&[&str]` - Allowed lowercase extensions.
///
/// # Returns
///
/// - `bool` - Whether the file should be watched.
fn has_allowed_extension(path: &Path, allowed_exts: &[&str]) -> bool {
    path.extension()
        .and_then(|ext_os: &OsStr| ext_os.to_str())
        .is_some_and(|ext: &str| {
            allowed_exts
                .iter()
                .any(|allowed: &&str| ext.eq_ignore_ascii_case(allowed))
        })
}

/// Extracts a deterministic `FileStamp` from filesystem `Metadata`.
///
/// # Arguments
///
/// - `&Metadata` - File metadata.
///
/// # Returns
///
/// - `FileStamp` - Modification timestamp and byte size pair.
fn stamp_from_metadata(meta: &Metadata) -> FileStamp {
    let nanos: u128 = meta
        .modified()
        .ok()
        .and_then(|modified_time: SystemTime| modified_time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed: Duration| elapsed.as_nanos())
        .unwrap_or(0);
    FileStamp::new(nanos, meta.len())
}
