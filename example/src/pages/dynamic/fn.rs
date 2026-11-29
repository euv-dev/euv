use super::*;

/// Mounts the interactive component-level and page-level dynamic OTA updates showcase page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted dynamic updates page node.
pub fn mount_dynamic_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    state.ensure_wasm_registry_loaded();
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let hub: DynamicUpdateHub = state.get_dynamic_hub().clone();
    let sibling_counter: Signal<i32> = state.get_sibling_counter();
    let action_log: Signal<String> = state.get_dynamic_action_log();
    let route_sig: Signal<String> = state.get_route();
    let tel_sig: Signal<DynamicTelemetry> = hub.telemetry();
    let banner_rev: Signal<u64> = hub.component_revision_signal(SLOT_PROMO_BANNER);
    let metrics_rev: Signal<u64> = hub.component_revision_signal(SLOT_METRICS_WIDGET);
    let panel_rev: Signal<u64> = hub.page_revision_signal(ROUTE_DYNAMIC_PANEL);
    let hub_v1: DynamicUpdateHub = hub.clone();
    let hub_v2: DynamicUpdateHub = hub.clone();
    let hub_rb: DynamicUpdateHub = hub.clone();
    let hub_m1: DynamicUpdateHub = hub.clone();
    let hub_mrb: DynamicUpdateHub = hub.clone();
    let hub_p1: DynamicUpdateHub = hub.clone();
    let hub_bundle: DynamicUpdateHub = hub.clone();
    let hub_prb: DynamicUpdateHub = hub.clone();
    let hub_inject: DynamicUpdateHub = hub.clone();
    let hub_for_status: DynamicUpdateHub = hub.clone();
    let wasm_mgr: WasmDynamicManager = state.get_wasm_manager().clone();
    let wasm_reg: RegistryWasmFetcher = state.get_wasm_registry().clone();
    let wasm_offline_sig: Signal<bool> = state.get_wasm_offline();
    let wasm_status_sig: Signal<String> = state.get_wasm_fault_status();
    let partial_scope: WasmDynamicScope = WasmDynamicScope::Partial {
        slot_id: SLOT_WASM_WIDGET.to_string(),
    };
    let partial_state_sig: Signal<WasmLoadState> = wasm_mgr.state_signal(&partial_scope);
    let global_state_sig: Signal<WasmLoadState> = wasm_mgr.state_signal(&WasmDynamicScope::Global);
    let wasm_tel_sig: Signal<WasmDynamicTelemetry> = wasm_mgr.telemetry();
    let m_p1: WasmDynamicManager = wasm_mgr.clone();
    let s_p1: Signal<String> = wasm_status_sig;
    let m_p2: WasmDynamicManager = wasm_mgr.clone();
    let s_p2: Signal<String> = wasm_status_sig;
    let m_prb: WasmDynamicManager = wasm_mgr.clone();
    let s_prb: Signal<String> = wasm_status_sig;
    let m_pun: WasmDynamicManager = wasm_mgr.clone();
    let s_pun: Signal<String> = wasm_status_sig;
    let r_off: RegistryWasmFetcher = wasm_reg.clone();
    let s_off: Signal<String> = wasm_status_sig;
    let m_g1: WasmDynamicManager = wasm_mgr.clone();
    let s_g1: Signal<String> = wasm_status_sig;
    let m_g2: WasmDynamicManager = wasm_mgr.clone();
    let s_g2: Signal<String> = wasm_status_sig;
    let m_gbad: WasmDynamicManager = wasm_mgr.clone();
    let s_gbad: Signal<String> = wasm_status_sig;
    let m_grb: WasmDynamicManager = wasm_mgr.clone();
    let s_grb: Signal<String> = wasm_status_sig;
    let m_f_retry: WasmDynamicManager = wasm_mgr.clone();
    let s_f_retry: Signal<String> = wasm_status_sig;
    let m_f_500: WasmDynamicManager = wasm_mgr.clone();
    let s_f_500: Signal<String> = wasm_status_sig;
    let m_f_corrupt: WasmDynamicManager = wasm_mgr.clone();
    let s_f_corrupt: Signal<String> = wasm_status_sig;
    let m_f_tamper: WasmDynamicManager = wasm_mgr.clone();
    let s_f_tamper: Signal<String> = wasm_status_sig;
    let m_f_sig: WasmDynamicManager = wasm_mgr.clone();
    let s_f_sig: Signal<String> = wasm_status_sig;
    let m_f_abi: WasmDynamicManager = wasm_mgr.clone();
    let s_f_abi: Signal<String> = wasm_status_sig;
    let m_f_exp: WasmDynamicManager = wasm_mgr.clone();
    let s_f_exp: Signal<String> = wasm_status_sig;
    let m_f_fuel: WasmDynamicManager = wasm_mgr.clone();
    let s_f_fuel: Signal<String> = wasm_status_sig;
    let m_f_trap: WasmDynamicManager = wasm_mgr.clone();
    let s_f_trap: Signal<String> = wasm_status_sig;
    let m_f_big: WasmDynamicManager = wasm_mgr.clone();
    let s_f_big: Signal<String> = wasm_status_sig;
    let m_f_cancel: WasmDynamicManager = wasm_mgr.clone();
    let s_f_cancel: Signal<String> = wasm_status_sig;
    let m_http: WasmDynamicManager = wasm_mgr.clone();
    let s_http: Signal<String> = wasm_status_sig;
    view! {
        EuvPage {
            title: DYNAMIC_TITLE.to_string()
            subtitle: DYNAMIC_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: "Scoped / Partial Dynamic WASM Execution".to_string()
                tokens: tokens
                subtitle: "Download genuine .wasm binaries into a single native slot with checksum/signature verification, offline cache, interactive euv_on_event & rollback"
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvActionRow {
                        EuvButton {
                            label: "Download Real HTTP .wasm".to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    let bytes: Vec<u8> = build_partial_widget_wasm(
                                        "Live HTTP-Downloaded .wasm Module v3",
                                        3,
                                        0x059669,
                                    );
                                    let bytes_srv: Vec<u8> = bytes.clone();
                                    match TcpListener::bind("127.0.0.1:0") {
                                        Ok(listener) => {
                                            let port: u16 = listener
                                            .local_addr()
                                            .map(|addr: SocketAddr| addr.port())
                                            .unwrap_or(0);
                                            drop(spawn(move || {
                                                if let Ok((mut stream, _)) = listener.accept() {
                                                    let mut req_buf: [u8; 512] = [0; 512];
                                                    let _: Result<usize, Error> = stream.read(&mut req_buf);
                                                    let hdr: String = format!(
                                                        "HTTP/1.1 200 OK\r\nContent-Type: application/wasm\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                                        bytes_srv.len()
                                                    );
                                                    let _: Result<(), Error> = stream.write_all(hdr.as_bytes());
                                                    let _: Result<(), Error> = stream.write_all(&bytes_srv);
                                                    let _: Result<(), Error> = stream.flush();
                                                }
                                            }));
                                            let url: String =
                                            format!("http://127.0.0.1:{port}/live-module-v3.wasm");
                                            let req: WasmDownloadRequest = WasmDownloadRequest::partial(
                                                url.clone(),
                                                SLOT_WASM_WIDGET.to_string(),
                                                3,
                                            )
                                            .with_checksum(compute_wasm_checksum(&bytes))
                                            .with_signature(compute_wasm_signature(
                                                &bytes,
                                                3,
                                                WASM_SHOWCASE_SIGNING_KEY,
                                            ))
                                            .with_allow_downgrade(true);
                                            match m_http.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                                Ok(v) => {
                                                    let _: bool = s_http.set(format!(
                                                        "Downloaded {} bytes over real HTTP ({url}) -> executed & mounted .wasm v{v} natively!",
                                                        bytes.len()
                                                    ));
                                                }
                                                Err(e) => {
                                                    let _: bool = s_http.set(format!("HTTP .wasm download failed: {e}"));
                                                }
                                            }
                                        }
                                        Err(err) => {
                                            let _: bool = s_http.set(format!("Local HTTP server bind error: {err}"));
                                        }
                                    }
                                }
                                #[cfg(target_arch = "wasm32")]
                                {
                                    let bytes: Vec<u8> = build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
                                    let req: WasmDownloadRequest = WasmDownloadRequest::partial(
                                        URL_WASM_PARTIAL_V1.to_string(),
                                        SLOT_WASM_WIDGET.to_string(),
                                        1,
                                    )
                                    .with_checksum(compute_wasm_checksum(&bytes))
                                    .with_signature(compute_wasm_signature(&bytes, 1, WASM_SHOWCASE_SIGNING_KEY))
                                    .with_allow_downgrade(true);
                                    match m_http.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                        Ok(v) => { let _: bool = s_http.set(format!("Fetched & executed .wasm v{v} natively in browser sandbox")); }
                                        Err(e) => { let _: bool = s_http.set(format!("WASM fetch failed: {e}")); }
                                    }
                                }
                            }
                        }
                        EuvButton {
                            label: "Download Partial WASM v1".to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let bytes: Vec<u8> = build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(
                                    URL_WASM_PARTIAL_V1.to_string(),
                                    SLOT_WASM_WIDGET.to_string(),
                                    1,
                                )
                                .with_checksum(compute_wasm_checksum(&bytes))
                                .with_signature(compute_wasm_signature(&bytes, 1, WASM_SHOWCASE_SIGNING_KEY))
                                .with_allow_downgrade(true);
                                match m_p1.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                    Ok(v) => { let _: bool = s_p1.set(format!("Mounted Partial .wasm v{v} natively (verified checksum + signature)")); }
                                    Err(e) => { let _: bool = s_p1.set(format!("Partial v1 failed: {e}")); }
                                }
                            }
                        }
                        EuvButton {
                            label: "Hot-Swap Partial WASM v2".to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let bytes: Vec<u8> = build_partial_widget_wasm("Hot-Swapped Partial WASM Widget v2", 2, 0x7C3AED);
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(
                                    URL_WASM_PARTIAL_V2.to_string(),
                                    SLOT_WASM_WIDGET.to_string(),
                                    2,
                                )
                                .with_checksum(compute_wasm_checksum(&bytes))
                                .with_signature(compute_wasm_signature(&bytes, 2, WASM_SHOWCASE_SIGNING_KEY))
                                .with_allow_downgrade(true);
                                match m_p2.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                    Ok(v) => { let _: bool = s_p2.set(format!("Hot-swapped Partial .wasm v{v} natively (sibling UI untouched)")); }
                                    Err(e) => { let _: bool = s_p2.set(format!("Partial v2 failed: {e}")); }
                                }
                            }
                        }
                        EuvButton {
                            label: "Toggle Offline (Cache Hit)".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let next: bool = !wasm_offline_sig.get_untracked();
                                let _: bool = wasm_offline_sig.set(next);
                                r_off.set_offline(next);
                                let _: bool = s_off.set(if next {
                                    "Simulated OFFLINE enabled — re-downloading v1 will serve verified offline cache!".to_string()
                                    } else {
                                        "Simulated ONLINE restored — fetching live .wasm from CDN".to_string()
                                });
                            }
                        }
                        EuvButton {
                            label: "Rollback Partial".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                match m_prb.rollback_partial(SLOT_WASM_WIDGET, "manual rollback") {
                                    Ok(v) => { let _: bool = s_prb.set(format!("Rolled back partial WASM slot to v{v}")); }
                                    Err(e) => { let _: bool = s_prb.set(format!("Rollback: {e}")); }
                                }
                            }
                        }
                        EuvButton {
                            label: "Unmount Slot".to_string()
                            tokens: tokens
                            ghost()
                            on_click: move |_: &UiEvent| {
                                m_pun.unmount_partial(SLOT_WASM_WIDGET);
                                let _: bool = s_pun.set("Unmounted partial WASM instance and restored compiled fallback".to_string());
                            }
                        }
                    }
                    slot {
                        id: SLOT_WASM_WIDGET
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                padding: Edges::all(SPACE_MD)
                                background: p.get_muted()
                                border: (g.get_border_width(), p.get_border())
                                radius: g.get_radius_md()
                            }
                            text {
                                style: {
                                    font_size: 13.0
                                    color: p.get_muted_foreground()
                                }
                                "Compiled Native Slot (v0) — click 'Download Partial WASM v1' to fetch, verify, execute .wasm in sandbox & render natively."
                            }
                        }
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || {
                            let st: WasmLoadState = partial_state_sig.get();
                            let gst: WasmLoadState = global_state_sig.get();
                            let tel: WasmDynamicTelemetry = wasm_tel_sig.get();
                            format!(
                                "Partial={st:?} | Global={gst:?} | OK={}/{} Cache={} Retries={} Rollbacks={} Traps={} FuelStops={} Rejects={} Events={}",
                                tel.get_downloads_succeeded(),
                                tel.get_downloads_started(),
                                tel.get_cache_hits(),
                                tel.get_retries_performed(),
                                tel.get_rollbacks_executed(),
                                tel.get_sandbox_traps_caught(),
                                tel.get_fuel_exhaustions_caught(),
                                tel.get_integrity_rejections(),
                                tel.get_events_handled()
                            )
                        } }
                    }
                }
            }
            EuvCard {
                title: "Global / Full-App Dynamic WASM Takeover".to_string()
                tokens: tokens
                subtitle: "Atomically replace the entire native app shell from a downloaded .wasm release with automatic Last-Known-Good (LKG) rollback on any fault"
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvActionRow {
                        EuvButton {
                            label: "Download Global WASM v1".to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                let bytes: Vec<u8> =
                                build_global_app_wasm("Global Dynamic WASM App Shell v1", 1);
                                let req: WasmDownloadRequest =
                                WasmDownloadRequest::global(URL_WASM_GLOBAL_V1.to_string(), 1)
                                .with_checksum(compute_wasm_checksum(&bytes))
                                .with_signature(compute_wasm_signature(
                                    &bytes,
                                    1,
                                    WASM_SHOWCASE_SIGNING_KEY,
                                ))
                                .with_allow_downgrade(true);
                                match m_g1.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                    Ok(v) => {
                                        let _: bool = s_g1
                                        .set(format!("Global .wasm v{v} took over root shell natively!"));
                                    }
                                    Err(e) => {
                                        let _: bool = s_g1.set(format!("Global v1 failed: {e}"));
                                    }
                                }
                            }
                        }
                        EuvButton {
                            label: "Upgrade Global WASM v2".to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let bytes: Vec<u8> =
                                build_global_app_wasm("Global Dynamic WASM App Shell v2", 2);
                                let req: WasmDownloadRequest =
                                WasmDownloadRequest::global(URL_WASM_GLOBAL_V2.to_string(), 2)
                                .with_checksum(compute_wasm_checksum(&bytes))
                                .with_signature(compute_wasm_signature(
                                    &bytes,
                                    2,
                                    WASM_SHOWCASE_SIGNING_KEY,
                                ))
                                .with_allow_downgrade(true);
                                match m_g2.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                    Ok(v) => {
                                        let _: bool =
                                        s_g2.set(format!("Upgraded Global .wasm to v{v} atomically"));
                                    }
                                    Err(e) => {
                                        let _: bool = s_g2.set(format!("Global v2 failed: {e}"));
                                    }
                                }
                            }
                        }
                        EuvButton {
                            label: "Faulty Global (Auto LKG Rollback)".to_string()
                            tokens: tokens
                            destructive()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest =
                                WasmDownloadRequest::global(URL_WASM_TRAP.to_string(), 99);
                                match m_gbad.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                    Ok(v) => {
                                        let _: bool = s_gbad.set(format!("Unexpected global mount v{v}"));
                                    }
                                    Err(e) => {
                                        let _: bool =
                                        s_gbad.set(format!("Global fault isolated & LKG preserved: {e}"));
                                    }
                                }
                            }
                        }
                        EuvButton {
                            label: "Restore Native Shell".to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                m_grb.restore_native_global();
                                let _: bool = s_grb.set(STATUS_RESTORED_NATIVE_SHELL.to_string());
                            }
                        }
                    }
                }
            }
            EuvCard {
                title: "All-Case Security, Fault & Sandbox Verification Matrix".to_string()
                tokens: tokens
                subtitle: "Verify every edge case live: auto-retry, offline cache, integrity rejection, ABI mismatch, infinite-loop fuel cutoff, trap isolation & stale cancel guard"
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvActionRow {
                        EuvButton {
                            label: "Timeout -> Auto Retry".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_TIMEOUT_RETRY.to_string(), SLOT_WASM_WIDGET.to_string(), 10).with_allow_downgrade(true);
                                match m_f_retry.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                                    Ok(v) => { let _: bool = s_f_retry.set(format!("PASS Timeout->Retry recovered and mounted v{v}!")); }
                                    Err(e) => { let _: bool = s_f_retry.set(format!("Retry failed: {e}")); }
                                }
                            }
                        }
                        EuvButton {
                            label: "HTTP 500".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_HTTP_500.to_string(), SLOT_WASM_WIDGET.to_string(), 11).with_allow_downgrade(true);
                                let res: String = format!("Handled HTTP 500 -> {:?}", m_f_500.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_500.set(res);
                            }
                        }
                        EuvButton {
                            label: "Corrupted Magic".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_CORRUPTED.to_string(), SLOT_WASM_WIDGET.to_string(), 12).with_allow_downgrade(true);
                                let res: String = format!("Blocked Corrupted Magic -> {:?}", m_f_corrupt.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_corrupt.set(res);
                            }
                        }
                        EuvButton {
                            label: "Tampered Checksum".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let good: Vec<u8> = build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_TAMPERED.to_string(), SLOT_WASM_WIDGET.to_string(), 13)
                                .with_checksum(compute_wasm_checksum(&good))
                                .with_allow_downgrade(true);
                                let res: String = format!("Blocked Tampered Checksum -> {:?}", m_f_tamper.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_tamper.set(res);
                            }
                        }
                        EuvButton {
                            label: "Invalid Signature".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_PARTIAL_V1.to_string(), SLOT_WASM_WIDGET.to_string(), 14)
                                .with_signature("euv-sig-v1:forged".to_string())
                                .with_allow_downgrade(true);
                                let res: String = format!("Blocked Forged Signature -> {:?}", m_f_sig.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_sig.set(res);
                            }
                        }
                        EuvButton {
                            label: "ABI Mismatch".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_BAD_ABI.to_string(), SLOT_WASM_WIDGET.to_string(), 15).with_allow_downgrade(true);
                                let res: String = format!("Blocked ABI Mismatch -> {:?}", m_f_abi.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_abi.set(res);
                            }
                        }
                        EuvButton {
                            label: "Missing Export".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_MISSING_EXPORT.to_string(), SLOT_WASM_WIDGET.to_string(), 16).with_allow_downgrade(true);
                                let res: String = format!("Blocked Missing Export -> {:?}", m_f_exp.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_exp.set(res);
                            }
                        }
                        EuvButton {
                            label: "Infinite-Loop Fuel".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_FUEL_BOMB.to_string(), SLOT_WASM_WIDGET.to_string(), 17).with_allow_downgrade(true);
                                let res: String = format!("Terminated Runaway Loop -> {:?}", m_f_fuel.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_fuel.set(res);
                            }
                        }
                        EuvButton {
                            label: "Runtime Trap".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_TRAP.to_string(), SLOT_WASM_WIDGET.to_string(), 18).with_allow_downgrade(true);
                                let res: String = format!("Isolated Runtime Trap -> {:?}", m_f_trap.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_trap.set(res);
                            }
                        }
                        EuvButton {
                            label: "Oversized Binary".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let req: WasmDownloadRequest = WasmDownloadRequest::partial(URL_WASM_OVERSIZED.to_string(), SLOT_WASM_WIDGET.to_string(), 19).with_allow_downgrade(true);
                                let res: String = format!("Blocked Oversized Binary -> {:?}", m_f_big.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY));
                                let _: bool = s_f_big.set(res);
                            }
                        }
                        EuvButton {
                            label: "Cancel / Stale Guard".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let gen_id: u64 = m_f_cancel.cancel_scope(&WasmDynamicScope::Partial { slot_id: SLOT_WASM_WIDGET.to_string() });
                                let _: bool = s_f_cancel.set(format!("Cancelled scope request cleanly (generation #{gen_id} blocks stale responses)"));
                            }
                        }
                    }
                    text {
                        style: {
                            font_size: 12.5
                            font_weight: FontWeight::Medium
                            color: p.get_primary()
                        }
                        { move || wasm_status_sig.get() }
                    }
                }
            }
            EuvCard {
                title: DYNAMIC_COMP_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: DYNAMIC_COMP_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_INC_SIBLING.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: bool = sibling_counter.update(|v: &mut i32| *v += 1);
                            }
                        }
                    }
                    text {
                        style: {
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_primary()
                        }
                        { move || format!("Sibling State Preserved: count={}", sibling_counter.get()) }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_PUSH_BANNER_V1.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                let next_v: u64 = hub_v1
                                .component_version(SLOT_PROMO_BANNER)
                                .saturating_add(1);
                                let mut badge: DynamicNodeSpec =
                                DynamicNodeSpec::badge(format!("OTA v{next_v}"));
                                badge
                                .get_mut_style()
                                .set_background_hex(Some(0x1D4ED8))
                                .set_color_hex(Some(0xFFFFFF));
                                let mut title: DynamicNodeSpec = DynamicNodeSpec::text(format!(
                                    "Dynamic JSON Banner v{next_v}: Surgical Component Patch"
                                ));
                                title
                                .get_mut_style()
                                .set_bold(true)
                                .set_color_hex(Some(0x1E3A8A));
                                let mut offer_btn: DynamicNodeSpec = DynamicNodeSpec::button(
                                    BTN_CLAIM_OFFER.to_string(),
                                    "claim_offer".to_string(),
                                );
                                offer_btn.set_payload(format!("json-v{next_v}"));
                                let mut box_spec: DynamicNodeSpec = DynamicNodeSpec::row()
                                .child(badge)
                                .child(title)
                                .child(offer_btn);
                                box_spec
                                .get_mut_style()
                                .set_full_width(true)
                                .set_padding(Some(SPACE_MD))
                                .set_radius(Some(SPACE_SM))
                                .set_background_hex(Some(0xEFF6FF))
                                .set_border_width(Some(1.0))
                                .set_border_hex(Some(0x93C5FD));
                                let mut upd: DynamicComponentUpdate = DynamicComponentUpdate::new(
                                    SLOT_PROMO_BANNER.to_string(),
                                    next_v,
                                    box_spec,
                                );
                                upd.sign();
                                if let Ok(json) = upd.to_json() {
                                    let _: Result<u64, DynamicUpdateError> = hub_v1.apply_component_json(&json);
                                }
                            }
                        }
                        EuvButton {
                            label: BTN_PUSH_BANNER_V2.to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let next_v: u64 = hub_v2.component_version(SLOT_PROMO_BANNER).saturating_add(1).max(2);
                                let hub_act: DynamicUpdateHub = hub_v2.clone();
                                let _: Result<u64, DynamicUpdateError> = hub_v2.swap_component_builder(
                                    SLOT_PROMO_BANNER.to_string(),
                                    next_v,
                                    move || {
                                        let hub_click: DynamicUpdateHub = hub_act.clone();
                                        view! {
                                            row {
                                                style: {
                                                    width: Length::Percent(100.0)
                                                    flex_wrap: FlexWrap::Wrap
                                                    padding: Edges::all(SPACE_MD)
                                                    gap: SPACE_MD
                                                    align: AlignItems::Center
                                                    background: Color::hex(0x064E3B)
                                                    radius: 8.0
                                                }
                                                text {
                                                    style: {
                                                        font_size: 14.0
                                                        font_weight: FontWeight::Bold
                                                        color: Color::hex(0xECFDF5)
                                                    }
                                                    { format!("Native Hot-Swapped Banner v{next_v} (Zero Restart)") }
                                                }
                                                EuvButton {
                                                    label: BTN_CLAIM_OFFER.to_string()
                                                    tokens: tokens
                                                    on_click: move |_: &UiEvent| {
                                                        hub_click.dispatch_action(DynamicActionEvent::new(
                                                            SLOT_PROMO_BANNER.to_string(),
                                                            "claim_offer".to_string(),
                                                            format!("native-v{next_v}"),
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                    },
                                );
                            }
                        }
                        EuvButton {
                            label: BTN_ROLLBACK_BANNER.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: Result<u64, DynamicUpdateError> = hub_rb.rollback_component(SLOT_PROMO_BANNER);
                            }
                        }
                    }
                    slot {
                        id: SLOT_PROMO_BANNER
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                padding: Edges::all(SPACE_MD)
                                background: p.get_muted()
                                border: (g.get_border_width(), p.get_border())
                                radius: g.get_radius_md()
                            }
                            text {
                                style: {
                                    font_size: 13.0
                                    color: p.get_foreground()
                                }
                                "Compiled Fallback Banner (v0) — click a button above to hot-update only this component."
                            }
                        }
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_PATCH_METRICS.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                let next_v: u64 = hub_m1.component_version(SLOT_METRICS_WIDGET).saturating_add(1);
                                let mut card_spec: DynamicNodeSpec = DynamicNodeSpec::card(format!("Live Metrics Widget v{next_v}"))
                                .child(DynamicNodeSpec::text(format!("Updated independently without touching promo_banner or sibling state (rev {next_v}).")));
                                card_spec
                                .get_mut_style()
                                .set_background_hex(Some(0xFEFCE8))
                                .set_border_width(Some(1.0))
                                .set_border_hex(Some(0xFACC15));
                                let mut upd: DynamicComponentUpdate = DynamicComponentUpdate::new(
                                    SLOT_METRICS_WIDGET.to_string(),
                                    next_v,
                                    card_spec,
                                );
                                upd.sign();
                                let _: Result<u64, DynamicUpdateError> = hub_m1.apply_component(upd);
                            }
                        }
                        EuvButton {
                            label: BTN_ROLLBACK_METRICS.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: Result<u64, DynamicUpdateError> =
                                hub_mrb.rollback_component(SLOT_METRICS_WIDGET);
                            }
                        }
                    }
                    slot {
                        id: SLOT_METRICS_WIDGET
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                padding: Edges::all(SPACE_MD)
                                background: p.get_muted()
                                border: (g.get_border_width(), p.get_border())
                                radius: g.get_radius_md()
                            }
                            text {
                                style: {
                                    font_size: 13.0
                                    color: p.get_muted_foreground()
                                }
                                "Compiled Fallback Metrics Widget (v0) — independent surgical slot."
                            }
                        }
                    }
                }
            }
            EuvCard {
                title: DYNAMIC_PAGE_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: DYNAMIC_PAGE_CARD_SUB
                column {
                    style: {
                        gap: SPACE_MD
                    }
                    EuvActionRow {
                        EuvButton {
                            label: BTN_UPDATE_PAGE_V1.to_string()
                            tokens: tokens
                            on_click: move |_: &UiEvent| {
                                let next_v: u64 = hub_p1.page_version(ROUTE_DYNAMIC_PANEL).saturating_add(1);
                                let spec: DynamicNodeSpec = DynamicNodeSpec::card(format!(
                                    "Hot-Updated Dynamic Page Panel v{next_v}"
                                ))
                                .child(DynamicNodeSpec::badge(format!("Page Revision v{next_v}")))
                                .child(DynamicNodeSpec::text(
                                    "Page-level layout replaced live without restarting the application."
                                    .to_string(),
                                ));
                                let mut upd: DynamicPageUpdate = DynamicPageUpdate::new(
                                    ROUTE_DYNAMIC_PANEL.to_string(),
                                    format!("Dynamic Panel v{next_v}"),
                                    next_v,
                                    spec,
                                );
                                upd.sign();
                                let _: Result<u64, DynamicUpdateError> = hub_p1.apply_page(upd);
                            }
                        }
                        EuvButton {
                            label: BTN_APPLY_BUNDLE.to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let next_comp_v: u64 = hub_bundle
                                .component_version(SLOT_METRICS_WIDGET)
                                .saturating_add(1);
                                let next_page_v: u64 = hub_bundle
                                .page_version(ROUTE_DYNAMIC_PANEL)
                                .saturating_add(1);
                                let mut comp_upd: DynamicComponentUpdate = DynamicComponentUpdate::new(
                                    SLOT_METRICS_WIDGET.to_string(),
                                    next_comp_v,
                                    DynamicNodeSpec::card(format!("Atomic Bundle Metrics v{next_comp_v}")).child(
                                        DynamicNodeSpec::text(
                                            "Committed together with page panel inside one atomic transaction."
                                            .to_string(),
                                        ),
                                    ),
                                );
                                comp_upd.sign();
                                let mut page_upd: DynamicPageUpdate = DynamicPageUpdate::new(
                                    ROUTE_DYNAMIC_PANEL.to_string(),
                                    format!("Atomic Panel v{next_page_v}"),
                                    next_page_v,
                                    DynamicNodeSpec::card(format!("Atomic Bundle Page Panel v{next_page_v}")).child(
                                        DynamicNodeSpec::text(
                                            "Both component slot and page slot updated atomically via signed JSON."
                                            .to_string(),
                                        ),
                                    ),
                                );
                                page_upd.sign();
                                let bundle: DynamicUpdateBundle =
                                DynamicUpdateBundle::new("ota-atomic-bundle".to_string(), next_page_v)
                                .push_component(comp_upd)
                                .push_page(page_upd);
                                if let Ok(json) = bundle.to_json() {
                                    let _: Result<DynamicTelemetry, DynamicUpdateError> =
                                    hub_bundle.apply_bundle_json(&json);
                                }
                            }
                        }
                        EuvButton {
                            label: BTN_ROLLBACK_PAGE.to_string()
                            tokens: tokens
                            outline()
                            on_click: move |_: &UiEvent| {
                                let _: Result<u64, DynamicUpdateError> = hub_prb.rollback_page(ROUTE_DYNAMIC_PANEL);
                            }
                        }
                        EuvButton {
                            label: BTN_INJECT_ROUTE.to_string()
                            tokens: tokens
                            secondary()
                            on_click: move |_: &UiEvent| {
                                let next_v: u64 = hub_inject.page_version(ROUTE_PROMO_LIVE).saturating_add(1);
                                let mut back_btn: DynamicNodeSpec = DynamicNodeSpec::button(
                                    BTN_RETURN_DYNAMIC.to_string(),
                                    "return_dynamic".to_string(),
                                );
                                back_btn.set_payload(format!("from-promo-v{next_v}"));
                                let page_spec: DynamicNodeSpec = DynamicNodeSpec::column().child(
                                    DynamicNodeSpec::card(format!("Runtime-Injected Page /promo-live (v{next_v})"))
                                    .child(DynamicNodeSpec::badge("Zero Recompile Route".to_string()))
                                    .child(DynamicNodeSpec::text(
                                        "This entire route was injected dynamically at runtime via signed JSON manifest."
                                        .to_string(),
                                    ))
                                    .child(back_btn),
                                );
                                let mut upd: DynamicPageUpdate = DynamicPageUpdate::new(
                                    ROUTE_PROMO_LIVE.to_string(),
                                    "Flash Promo (OTA)".to_string(),
                                    next_v,
                                    page_spec,
                                );
                                upd.sign();
                                if let Ok(json) = upd.to_json()
                                && hub_inject.apply_page_json(&json).is_ok()
                                {
                                    let _: bool = route_sig.set_if_changed(ROUTE_PROMO_LIVE.to_string());
                                }
                            }
                        }
                    }
                    page_slot {
                        route: ROUTE_DYNAMIC_PANEL
                        column {
                            style: {
                                width: Length::Percent(100.0)
                                padding: Edges::all(SPACE_MD)
                                background: p.get_muted()
                                border: (g.get_border_width(), p.get_border())
                                radius: g.get_radius_md()
                            }
                            text {
                                style: {
                                    font_size: 13.0
                                    color: p.get_foreground()
                                }
                                "Compiled Fallback Page Panel (v0) — click Hot-Update Page or Apply Atomic Bundle."
                            }
                        }
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || {
                            let _: u64 = banner_rev.get();
                            let _: u64 = metrics_rev.get();
                            let _: u64 = panel_rev.get();
                            let tel: DynamicTelemetry = tel_sig.get();
                            format!(
                                "Versions: banner=v{} metrics=v{} panel=v{} | Applied: comp={} page={} rollbacks={} rejected={} | Last Action: {}",
                                hub_for_status.component_version(SLOT_PROMO_BANNER),
                                hub_for_status.component_version(SLOT_METRICS_WIDGET),
                                hub_for_status.page_version(ROUTE_DYNAMIC_PANEL),
                                tel.get_components_applied(),
                                tel.get_pages_applied(),
                                tel.get_rollbacks(),
                                tel.get_rejected(),
                                action_log.get(),
                            )
                        } }
                    }
                }
            }
        }
    }
}
