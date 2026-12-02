use super::*;

/// Runs the real local HTTP `.wasm` download flow on native targets or the sandboxed browser flow on `wasm32`.
///
/// # Arguments
///
/// - `&WasmDynamicManager` - Active dynamic WASM manager.
/// - `Signal<String>` - Live status readout signal.
pub(crate) fn run_dynamic_http_wasm(mgr: &WasmDynamicManager, status_sig: Signal<String>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let bytes: Vec<u8> = build_partial_widget_wasm(DYNAMIC_HTTP_MODULE_TITLE, 3, 0x059669);
        let bytes_srv: Vec<u8> = bytes.clone();
        match TcpListener::bind(DYNAMIC_HTTP_BIND_ADDR) {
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
                let url: String = format!("http://127.0.0.1:{port}/live-module-v3.wasm");
                let req: WasmDownloadRequest =
                    WasmDownloadRequest::partial(url.clone(), SLOT_WASM_WIDGET.to_string(), 3)
                        .with_checksum(compute_wasm_checksum(&bytes))
                        .with_signature(compute_wasm_signature(
                            &bytes,
                            3,
                            WASM_SHOWCASE_SIGNING_KEY,
                        ))
                        .with_allow_downgrade(true);
                match mgr.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
                    Ok(item_val) => {
                        let _: bool = status_sig.set(format!(
                            "Downloaded {} bytes over real HTTP ({url}) -> executed & mounted .wasm v{item_val} natively!",
                            bytes.len()
                        ));
                    }
                    Err(event_ref) => {
                        let _: bool =
                            status_sig.set(format!("HTTP .wasm download failed: {event_ref}"));
                    }
                }
            }
            Err(err) => {
                let _: bool = status_sig.set(format!("Local HTTP server bind error: {err}"));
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
        match mgr.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
            Ok(tex_v) => {
                let _: bool = status_sig.set(format!(
                    "Fetched & executed .wasm v{tex_v} natively in browser sandbox"
                ));
            }
            Err(error_val) => {
                let _: bool = status_sig.set(format!("WASM fetch failed: {error_val}"));
            }
        }
    }
}

/// Mounts the native hot-swapped banner v2 widget returned by `DynamicUpdateHub::swap_component_builder`.
///
/// # Arguments
///
/// - `u64` - Target banner revision number.
/// - `DynamicUpdateHub` - Hub receiving offer claim actions.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted native banner node.
pub(crate) fn mount_dynamic_native_banner(
    next_v: u64,
    hub_click: DynamicUpdateHub,
    tokens: ThemeTokens,
) -> NodeId {
    let banner_title: String = format!("Native Hot-Swapped Banner v{next_v} (Zero Restart)");
    let on_claim = move |_: &UiEvent| {
        hub_click.dispatch_action(DynamicActionEvent::new(
            SLOT_PROMO_BANNER.to_string(),
            DYNAMIC_ACTION_CLAIM_OFFER.to_string(),
            format!("native-v{next_v}"),
        ));
    };
    let row_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexWrap::Wrap
        Padding(Edges::all(SPACE_MD))
        Gap(SPACE_MD)
        AlignItems::Center
        Background(Color::hex(0x064E3B))
        Radius(8.0)
        Overflow::Hidden
    };
    let text_twelfth_style: Style = style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FontSize(14.0)
        FontWeight::Bold
        TextColor(Color::hex(0xECFDF5))
    };
    view! {
        row {
            style: row_quaternary_style
            text {
                style: text_twelfth_style
                { banner_title }
            }
            EuvButton {
                label: BTN_CLAIM_OFFER.to_string()
                tokens: tokens
                on_click: on_claim
            }
        }
    }
}

/// Mounts the Scoped / Partial Dynamic WASM Execution card.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted partial WASM card node.
pub(crate) fn mount_dynamic_partial_wasm_card(
    state: &ShowcaseState,
    tokens: ThemeTokens,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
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
    let m_http: WasmDynamicManager = wasm_mgr.clone();
    let m_p1: WasmDynamicManager = wasm_mgr.clone();
    let m_p2: WasmDynamicManager = wasm_mgr.clone();
    let m_prb: WasmDynamicManager = wasm_mgr.clone();
    let m_pun: WasmDynamicManager = wasm_mgr;
    let on_http = move |_: &UiEvent| {
        run_dynamic_http_wasm(&m_http, wasm_status_sig);
    };
    let on_p1 = move |_: &UiEvent| {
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
            Ok(item_val) => {
                let _: bool = wasm_status_sig.set(format!(
                    "Mounted Partial .wasm v{item_val} natively (verified checksum + signature)"
                ));
            }
            Err(event_ref) => {
                let _: bool = wasm_status_sig.set(format!("Partial v1 failed: {event_ref}"));
            }
        }
    };
    let on_p2 = move |_: &UiEvent| {
        let bytes: Vec<u8> = build_partial_widget_wasm(DYNAMIC_PARTIAL_V2_TITLE, 2, 0x7C3AED);
        let req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_PARTIAL_V2.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            2,
        )
        .with_checksum(compute_wasm_checksum(&bytes))
        .with_signature(compute_wasm_signature(&bytes, 2, WASM_SHOWCASE_SIGNING_KEY))
        .with_allow_downgrade(true);
        match m_p2.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
            Ok(tex_v) => {
                let _: bool = wasm_status_sig.set(format!(
                    "Hot-swapped Partial .wasm v{tex_v} natively (sibling UI untouched)"
                ));
            }
            Err(error_val) => {
                let _: bool = wasm_status_sig.set(format!("Partial v2 failed: {error_val}"));
            }
        }
    };
    let on_offline = move |_: &UiEvent| {
        let next: bool = !wasm_offline_sig.get_untracked();
        let _: bool = wasm_offline_sig.set(next);
        wasm_reg.set_offline(next);
        let msg: &str = if next {
            DYNAMIC_OFFLINE_ON_MSG
        } else {
            DYNAMIC_OFFLINE_OFF_MSG
        };
        let _: bool = wasm_status_sig.set(msg.to_string());
    };
    let on_rollback_partial = move |_: &UiEvent| match m_prb
        .rollback_partial(SLOT_WASM_WIDGET, DYNAMIC_ROLLBACK_REASON)
    {
        Ok(bary_v) => {
            let _: bool =
                wasm_status_sig.set(format!("Rolled back partial WASM slot to v{bary_v}"));
        }
        Err(entry_ref) => {
            let _: bool = wasm_status_sig.set(format!("Rollback: {entry_ref}"));
        }
    };
    let on_unmount = move |_: &UiEvent| {
        m_pun.unmount_partial(SLOT_WASM_WIDGET);
        let _: bool = wasm_status_sig.set(DYNAMIC_UNMOUNT_MSG.to_string());
    };
    let wasm_tel_text = move || -> String {
        let node_style: WasmLoadState = partial_state_sig.get();
        let gst: WasmLoadState = global_state_sig.get();
        let tel: WasmDynamicTelemetry = wasm_tel_sig.get();
        format!(
            "Partial={node_style:?} | Global={gst:?} | OK={}/{} Cache={} Retries={} Rollbacks={} Traps={} FuelStops={} Rejects={} Events={}",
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
    };
    let column_eighth_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let row_tertiary_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_MD))
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_md())
        Overflow::Hidden
    };
    let text_tenth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.0)
        TextColor(palette.get_muted_foreground())
    };
    let text_eleventh_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        FontFamily::Monospace
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DYNAMIC_PARTIAL_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_PARTIAL_CARD_SUB
            column {
                style: column_eighth_style
                EuvActionRow {
                    EuvButton {
                        label: DYNAMIC_BTN_HTTP_WASM.to_string()
                        tokens: tokens
                        on_click: on_http
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_PARTIAL_V1.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_p1
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_PARTIAL_V2.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_p2
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_TOGGLE_OFFLINE.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_offline
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_ROLLBACK_PARTIAL.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_rollback_partial
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_UNMOUNT_SLOT.to_string()
                        tokens: tokens
                        ghost()
                        on_click: on_unmount
                    }
                }
                slot {
                    id: SLOT_WASM_WIDGET
                    row {
                        style: row_tertiary_style
                        text {
                            style: text_tenth_style
                            { DYNAMIC_SLOT_WASM_FALLBACK }
                        }
                    }
                }
                text {
                    style: text_eleventh_style
                    { wasm_tel_text }
                }
            }
        }
    }
}

/// Mounts the Global / Full-App Dynamic WASM Takeover card.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted global WASM takeover card node.
pub(crate) fn mount_dynamic_global_wasm_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let wasm_mgr: WasmDynamicManager = state.get_wasm_manager().clone();
    let wasm_status_sig: Signal<String> = state.get_wasm_fault_status();
    let m_g1: WasmDynamicManager = wasm_mgr.clone();
    let m_g2: WasmDynamicManager = wasm_mgr.clone();
    let m_gbad: WasmDynamicManager = wasm_mgr.clone();
    let m_grb: WasmDynamicManager = wasm_mgr;
    let on_g1 = move |_: &UiEvent| {
        let bytes: Vec<u8> = build_global_app_wasm(DYNAMIC_GLOBAL_V1_TITLE, 1);
        let req: WasmDownloadRequest =
            WasmDownloadRequest::global(URL_WASM_GLOBAL_V1.to_string(), 1)
                .with_checksum(compute_wasm_checksum(&bytes))
                .with_signature(compute_wasm_signature(&bytes, 1, WASM_SHOWCASE_SIGNING_KEY))
                .with_allow_downgrade(true);
        match m_g1.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
            Ok(item_val) => {
                let _: bool = wasm_status_sig.set(format!(
                    "Global .wasm v{item_val} took over root shell natively!"
                ));
            }
            Err(event_ref) => {
                let _: bool = wasm_status_sig.set(format!("Global v1 failed: {event_ref}"));
            }
        }
    };
    let on_g2 = move |_: &UiEvent| {
        let bytes: Vec<u8> = build_global_app_wasm(DYNAMIC_GLOBAL_V2_TITLE, 2);
        let req: WasmDownloadRequest =
            WasmDownloadRequest::global(URL_WASM_GLOBAL_V2.to_string(), 2)
                .with_checksum(compute_wasm_checksum(&bytes))
                .with_signature(compute_wasm_signature(&bytes, 2, WASM_SHOWCASE_SIGNING_KEY))
                .with_allow_downgrade(true);
        match m_g2.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
            Ok(tex_v) => {
                let _: bool =
                    wasm_status_sig.set(format!("Upgraded Global .wasm to v{tex_v} atomically"));
            }
            Err(error_val) => {
                let _: bool = wasm_status_sig.set(format!("Global v2 failed: {error_val}"));
            }
        }
    };
    let on_gbad = move |_: &UiEvent| {
        let req: WasmDownloadRequest = WasmDownloadRequest::global(URL_WASM_TRAP.to_string(), 99);
        match m_gbad.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
            Ok(bary_v) => {
                let _: bool = wasm_status_sig.set(format!("Unexpected global mount v{bary_v}"));
            }
            Err(entry_ref) => {
                let _: bool = wasm_status_sig.set(format!(
                    "Global fault isolated & LKG preserved: {entry_ref}"
                ));
            }
        }
    };
    let on_restore = move |_: &UiEvent| {
        m_grb.restore_native_global();
        let _: bool = wasm_status_sig.set(STATUS_RESTORED_NATIVE_SHELL.to_string());
    };
    let status_text = move || -> String { wasm_status_sig.get() };
    let column_seventh_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let text_ninth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.5)
        FontWeight::Medium
        TextColor(palette.get_primary())
    };
    view! {
        EuvCard {
            title: DYNAMIC_GLOBAL_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_GLOBAL_CARD_SUB
            column {
                style: column_seventh_style
                EuvActionRow {
                    EuvButton {
                        label: DYNAMIC_BTN_GLOBAL_V1.to_string()
                        tokens: tokens
                        on_click: on_g1
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_GLOBAL_V2.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_g2
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_GLOBAL_FAULT.to_string()
                        tokens: tokens
                        destructive()
                        on_click: on_gbad
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_RESTORE_NATIVE.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_restore
                    }
                }
                text {
                    style: text_ninth_style
                    { status_text }
                }
            }
        }
    }
}

/// Mounts the Security, Fault & Sandbox Verification Matrix card.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fault matrix card node.
pub(crate) fn mount_dynamic_fault_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let wasm_mgr: WasmDynamicManager = state.get_wasm_manager().clone();
    let wasm_status_sig: Signal<String> = state.get_wasm_fault_status();
    let m_retry: WasmDynamicManager = wasm_mgr.clone();
    let on_retry = move |_: &UiEvent| {
        let req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_TIMEOUT_RETRY.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            10,
        )
        .with_allow_downgrade(true);
        match m_retry.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY) {
            Ok(item_val) => {
                let _: bool = wasm_status_sig.set(format!(
                    "PASS Timeout->Retry recovered and mounted v{item_val}!"
                ));
            }
            Err(event_ref) => {
                let _: bool = wasm_status_sig.set(format!("Retry failed: {event_ref}"));
            }
        }
    };
    let m_tamper: WasmDynamicManager = wasm_mgr.clone();
    let on_tamper = move |_: &UiEvent| {
        let good: Vec<u8> = build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
        let req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_TAMPERED.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            13,
        )
        .with_checksum(compute_wasm_checksum(&good))
        .with_allow_downgrade(true);
        let res: String = format!(
            "Blocked Tampered Checksum -> {:?}",
            m_tamper.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY)
        );
        let _: bool = wasm_status_sig.set(res);
    };
    let m_sig: WasmDynamicManager = wasm_mgr.clone();
    let on_sig = move |_: &UiEvent| {
        let req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_PARTIAL_V1.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            14,
        )
        .with_signature(DYNAMIC_FORGED_SIG.to_string())
        .with_allow_downgrade(true);
        let res: String = format!(
            "Blocked Forged Signature -> {:?}",
            m_sig.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY)
        );
        let _: bool = wasm_status_sig.set(res);
    };
    let m_cancel: WasmDynamicManager = wasm_mgr.clone();
    let on_cancel = move |_: &UiEvent| {
        let gen_id: u64 = m_cancel.cancel_scope(&WasmDynamicScope::Partial {
            slot_id: SLOT_WASM_WIDGET.to_string(),
        });
        let _: bool = wasm_status_sig.set(format!(
            "Cancelled scope request cleanly (generation #{gen_id} blocks stale responses)"
        ));
    };
    let standard_faults: [(&str, &str, u64, &str); 7] = [
        (
            DYNAMIC_BTN_FAULT_500,
            URL_WASM_HTTP_500,
            11,
            DYNAMIC_FAULT_MSG_500,
        ),
        (
            DYNAMIC_BTN_FAULT_CORRUPT,
            URL_WASM_CORRUPTED,
            12,
            DYNAMIC_FAULT_MSG_CORRUPT,
        ),
        (
            DYNAMIC_BTN_FAULT_ABI,
            URL_WASM_BAD_ABI,
            15,
            DYNAMIC_FAULT_MSG_ABI,
        ),
        (
            DYNAMIC_BTN_FAULT_EXPORT,
            URL_WASM_MISSING_EXPORT,
            16,
            DYNAMIC_FAULT_MSG_EXPORT,
        ),
        (
            DYNAMIC_BTN_FAULT_FUEL,
            URL_WASM_FUEL_BOMB,
            17,
            DYNAMIC_FAULT_MSG_FUEL,
        ),
        (
            DYNAMIC_BTN_FAULT_TRAP,
            URL_WASM_TRAP,
            18,
            DYNAMIC_FAULT_MSG_TRAP,
        ),
        (
            DYNAMIC_BTN_FAULT_BIG,
            URL_WASM_OVERSIZED,
            19,
            DYNAMIC_FAULT_MSG_BIG,
        ),
    ];
    let standard_btns: Vec<NodeId> = standard_faults
        .into_iter()
        .map(|(label, url, ver, prefix): (&str, &str, u64, &str)| {
            let mgr_c: WasmDynamicManager = wasm_mgr.clone();
            let on_fault = move |_: &UiEvent| {
                let req: WasmDownloadRequest = WasmDownloadRequest::partial(
                    url.to_string(),
                    SLOT_WASM_WIDGET.to_string(),
                    ver,
                )
                .with_allow_downgrade(true);
                let res: String = format!(
                    "{prefix} -> {:?}",
                    mgr_c.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY)
                );
                let _: bool = wasm_status_sig.set(res);
            };
            view! {
                EuvButton {
                    label: label.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_fault
                }
            }
        })
        .collect();
    let status_text = move || -> String { wasm_status_sig.get() };
    let column_sixth_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let text_eighth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.5)
        FontWeight::Medium
        TextColor(palette.get_primary())
    };
    view! {
        EuvCard {
            title: DYNAMIC_FAULT_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_FAULT_CARD_SUB
            column {
                style: column_sixth_style
                EuvActionRow {
                    EuvButton {
                        label: DYNAMIC_BTN_FAULT_RETRY.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_retry
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_FAULT_TAMPER.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_tamper
                    }
                    EuvButton {
                        label: DYNAMIC_BTN_FAULT_SIG.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_sig
                    }
                    ..standard_btns
                    EuvButton {
                        label: DYNAMIC_BTN_FAULT_CANCEL.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cancel
                    }
                }
                text {
                    style: text_eighth_style
                    { status_text }
                }
            }
        }
    }
}

/// Mounts the Component-Level Dynamic Slots card preserving sibling counter state across hot swaps.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted component slots card node.
pub(crate) fn mount_dynamic_component_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let hub: DynamicUpdateHub = state.get_dynamic_hub().clone();
    let sibling_counter: Signal<i32> = state.get_sibling_counter();
    let hub_v1: DynamicUpdateHub = hub.clone();
    let hub_v2: DynamicUpdateHub = hub.clone();
    let hub_rb: DynamicUpdateHub = hub.clone();
    let hub_m1: DynamicUpdateHub = hub.clone();
    let hub_mrb: DynamicUpdateHub = hub;
    let sibling_text = move || -> String {
        let count: i32 = sibling_counter.get();
        format!("Sibling State Preserved: count={count}")
    };
    let on_inc_sibling = move |_: &UiEvent| {
        let _: bool = sibling_counter.set(sibling_counter.get_untracked() + 1);
    };
    let on_push_banner_v1 = move |_: &UiEvent| {
        let next_v: u64 = hub_v1
            .component_version(SLOT_PROMO_BANNER)
            .saturating_add(1);
        let mut badge: DynamicNodeSpec = DynamicNodeSpec::badge(format!("OTA v{next_v}"));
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
            DYNAMIC_ACTION_CLAIM_OFFER.to_string(),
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
        let mut upd: DynamicComponentUpdate =
            DynamicComponentUpdate::new(SLOT_PROMO_BANNER.to_string(), next_v, box_spec);
        upd.sign();
        if let Ok(json) = upd.to_json() {
            let _: Result<u64, DynamicUpdateError> = hub_v1.apply_component_json(&json);
        }
    };
    let on_push_banner_v2 = move |_: &UiEvent| {
        let next_v: u64 = hub_v2
            .component_version(SLOT_PROMO_BANNER)
            .saturating_add(1)
            .max(2);
        let hub_act: DynamicUpdateHub = hub_v2.clone();
        let _: Result<u64, DynamicUpdateError> =
            hub_v2.swap_component_builder(SLOT_PROMO_BANNER.to_string(), next_v, move || {
                mount_dynamic_native_banner(next_v, hub_act.clone(), tokens)
            });
    };
    let on_rollback_banner = move |_: &UiEvent| {
        let _: Result<u64, DynamicUpdateError> = hub_rb.rollback_component(SLOT_PROMO_BANNER);
    };
    let on_patch_metrics = move |_: &UiEvent| {
        let next_v: u64 = hub_m1
            .component_version(SLOT_METRICS_WIDGET)
            .saturating_add(1);
        let mut card_spec: DynamicNodeSpec = DynamicNodeSpec::card(format!(
            "Live Metrics Widget v{next_v}"
        ))
        .child(DynamicNodeSpec::text(format!(
            "Updated independently without touching promo_banner or sibling state (rev {next_v})."
        )));
        card_spec
            .get_mut_style()
            .set_background_hex(Some(0xFEFCE8))
            .set_border_width(Some(1.0))
            .set_border_hex(Some(0xFACC15));
        let mut upd: DynamicComponentUpdate =
            DynamicComponentUpdate::new(SLOT_METRICS_WIDGET.to_string(), next_v, card_spec);
        upd.sign();
        let _: Result<u64, DynamicUpdateError> = hub_m1.apply_component(upd);
    };
    let on_rollback_metrics = move |_: &UiEvent| {
        let _: Result<u64, DynamicUpdateError> = hub_mrb.rollback_component(SLOT_METRICS_WIDGET);
    };
    let column_fifth_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let text_fifth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.0)
        FontWeight::SemiBold
        TextColor(palette.get_primary())
    };
    let row_secondary_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_MD))
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_md())
        Overflow::Hidden
    };
    let text_sixth_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.0)
        TextColor(palette.get_foreground())
    };
    let text_seventh_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.0)
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DYNAMIC_COMP_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_COMP_CARD_SUB
            column {
                style: column_fifth_style
                EuvActionRow {
                    EuvButton {
                        label: BTN_INC_SIBLING.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_inc_sibling
                    }
                }
                text {
                    style: text_fifth_style
                    { sibling_text }
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_PUSH_BANNER_V1.to_string()
                        tokens: tokens
                        on_click: on_push_banner_v1
                    }
                    EuvButton {
                        label: BTN_PUSH_BANNER_V2.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_push_banner_v2
                    }
                    EuvButton {
                        label: BTN_ROLLBACK_BANNER.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_rollback_banner
                    }
                }
                slot {
                    id: SLOT_PROMO_BANNER
                    row {
                        style: row_secondary_style
                        text {
                            style: text_sixth_style
                            { DYNAMIC_SLOT_BANNER_FALLBACK }
                        }
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_PATCH_METRICS.to_string()
                        tokens: tokens
                        on_click: on_patch_metrics
                    }
                    EuvButton {
                        label: BTN_ROLLBACK_METRICS.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_rollback_metrics
                    }
                }
                slot {
                    id: SLOT_METRICS_WIDGET
                    row {
                        style: row_secondary_style
                        text {
                            style: text_seventh_style
                            { DYNAMIC_SLOT_METRICS_FALLBACK }
                        }
                    }
                }
            }
        }
    }
}

/// Mounts the Page-Level Dynamic Updates & Runtime Route Injection card.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page-level dynamic updates card node.
pub(crate) fn mount_dynamic_page_slot_card(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let hub: DynamicUpdateHub = state.get_dynamic_hub().clone();
    let action_log: Signal<String> = state.get_dynamic_action_log();
    let route_sig: Signal<String> = state.get_route();
    let tel_sig: Signal<DynamicTelemetry> = hub.telemetry();
    let banner_rev: Signal<u64> = hub.component_revision_signal(SLOT_PROMO_BANNER);
    let metrics_rev: Signal<u64> = hub.component_revision_signal(SLOT_METRICS_WIDGET);
    let panel_rev: Signal<u64> = hub.page_revision_signal(ROUTE_DYNAMIC_PANEL);
    let hub_p1: DynamicUpdateHub = hub.clone();
    let hub_bundle: DynamicUpdateHub = hub.clone();
    let hub_prb: DynamicUpdateHub = hub.clone();
    let hub_inject: DynamicUpdateHub = hub.clone();
    let hub_for_status: DynamicUpdateHub = hub;
    let on_update_page = move |_: &UiEvent| {
        let next_v: u64 = hub_p1.page_version(ROUTE_DYNAMIC_PANEL).saturating_add(1);
        let spec: DynamicNodeSpec =
            DynamicNodeSpec::card(format!("Hot-Updated Dynamic Page Panel v{next_v}"))
                .child(DynamicNodeSpec::badge(format!("Page Revision v{next_v}")))
                .child(DynamicNodeSpec::text(
                    DYNAMIC_PAGE_REPLACED_BODY.to_string(),
                ));
        let mut upd: DynamicPageUpdate = DynamicPageUpdate::new(
            ROUTE_DYNAMIC_PANEL.to_string(),
            format!("Dynamic Panel v{next_v}"),
            next_v,
            spec,
        );
        upd.sign();
        let _: Result<u64, DynamicUpdateError> = hub_p1.apply_page(upd);
    };
    let on_apply_bundle = move |_: &UiEvent| {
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
                DynamicNodeSpec::text(DYNAMIC_ATOMIC_METRICS_BODY.to_string()),
            ),
        );
        comp_upd.sign();
        let mut page_upd: DynamicPageUpdate = DynamicPageUpdate::new(
            ROUTE_DYNAMIC_PANEL.to_string(),
            format!("Atomic Panel v{next_page_v}"),
            next_page_v,
            DynamicNodeSpec::card(format!("Atomic Bundle Page Panel v{next_page_v}"))
                .child(DynamicNodeSpec::text(DYNAMIC_ATOMIC_PAGE_BODY.to_string())),
        );
        page_upd.sign();
        let bundle: DynamicUpdateBundle =
            DynamicUpdateBundle::new(DYNAMIC_ATOMIC_BUNDLE_ID.to_string(), next_page_v)
                .push_component(comp_upd)
                .push_page(page_upd);
        if let Ok(json) = bundle.to_json() {
            let _: Result<DynamicTelemetry, DynamicUpdateError> =
                hub_bundle.apply_bundle_json(&json);
        }
    };
    let on_rollback_page = move |_: &UiEvent| {
        let _: Result<u64, DynamicUpdateError> = hub_prb.rollback_page(ROUTE_DYNAMIC_PANEL);
    };
    let on_inject_route = move |_: &UiEvent| {
        let next_v: u64 = hub_inject.page_version(ROUTE_PROMO_LIVE).saturating_add(1);
        let mut back_btn: DynamicNodeSpec = DynamicNodeSpec::button(
            BTN_RETURN_DYNAMIC.to_string(),
            DYNAMIC_ACTION_RETURN.to_string(),
        );
        back_btn.set_payload(format!("from-promo-v{next_v}"));
        let page_spec: DynamicNodeSpec = DynamicNodeSpec::column().child(
            DynamicNodeSpec::card(format!("Runtime-Injected Page /promo-live (v{next_v})"))
                .child(DynamicNodeSpec::badge(DYNAMIC_PROMO_BADGE.to_string()))
                .child(DynamicNodeSpec::text(DYNAMIC_PROMO_BODY.to_string()))
                .child(back_btn),
        );
        let mut upd: DynamicPageUpdate = DynamicPageUpdate::new(
            ROUTE_PROMO_LIVE.to_string(),
            DYNAMIC_PROMO_TITLE.to_string(),
            next_v,
            page_spec,
        );
        upd.sign();
        if let Ok(json) = upd.to_json()
            && hub_inject.apply_page_json(&json).is_ok()
        {
            let _: bool = route_sig.set_if_changed(ROUTE_PROMO_LIVE.to_string());
        }
    };
    let versions_text = move || -> String {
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
    };
    let column_tertiary_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let column_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_MD))
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_md())
        Overflow::Hidden
    };
    let text_tertiary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(13.0)
        TextColor(palette.get_foreground())
    };
    let text_quaternary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        FontFamily::Monospace
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DYNAMIC_PAGE_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_PAGE_CARD_SUB
            column {
                style: column_tertiary_style
                EuvActionRow {
                    EuvButton {
                        label: BTN_UPDATE_PAGE_V1.to_string()
                        tokens: tokens
                        on_click: on_update_page
                    }
                    EuvButton {
                        label: BTN_APPLY_BUNDLE.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_apply_bundle
                    }
                    EuvButton {
                        label: BTN_ROLLBACK_PAGE.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_rollback_page
                    }
                    EuvButton {
                        label: BTN_INJECT_ROUTE.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_inject_route
                    }
                }
                page_slot {
                    route: ROUTE_DYNAMIC_PANEL
                    column {
                        style: column_quaternary_style
                        text {
                            style: text_tertiary_style
                            { DYNAMIC_PAGE_FALLBACK }
                        }
                    }
                }
                text {
                    style: text_quaternary_style
                    { versions_text }
                }
            }
        }
    }
}

/// Reads a persisted hot-update preference from browser `localStorage` on `wasm32`.
///
/// # Arguments
///
/// - `&str` - Storage key name.
///
/// # Returns
///
/// - `Option<String>` - Stored non-empty string if present.
#[cfg(target_arch = "wasm32")]
fn read_hot_update_storage(key: &str) -> Option<String> {
    window()
        .and_then(|win: Window| win.local_storage().ok().flatten())
        .and_then(|storage: web_sys::Storage| storage.get_item(key).ok().flatten())
        .map(|val: String| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
}

/// Persists a hot-update preference into browser `localStorage` on `wasm32`.
///
/// # Arguments
///
/// - `&str` - Storage key name.
/// - `&str` - Value to store (empty string removes the key).
#[cfg(target_arch = "wasm32")]
fn write_hot_update_storage(key: &str, value: &str) {
    if let Some(storage) = window().and_then(|win: Window| win.local_storage().ok().flatten()) {
        let trimmed: &str = value.trim();
        if trimmed.is_empty() {
            let _: Result<(), JsValue> = storage.remove_item(key);
        } else {
            let _: Result<(), JsValue> = storage.set_item(key, trimmed);
        }
    }
}

/// Mounts the Proxy-Aware On-Device Hot Update control card connected to `euv update serve` + `DynamicUpdateHub`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted proxy hot-update card node.
pub(crate) fn mount_dynamic_proxy_hot_update_card(
    state: &ShowcaseState,
    tokens: ThemeTokens,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let env_cfg: HotUpdateProxyConfig = resolve_proxy_env();
    #[cfg(target_arch = "wasm32")]
    let init_server: String = read_hot_update_storage(DYNAMIC_LS_SERVER_KEY)
        .unwrap_or_else(|| env_cfg.get_server_url().clone());
    #[cfg(not(target_arch = "wasm32"))]
    let init_server: String = env_cfg.get_server_url().clone();
    #[cfg(target_arch = "wasm32")]
    let init_proxy: String = read_hot_update_storage(DYNAMIC_LS_PROXY_KEY)
        .or_else(|| env_cfg.proxy_url_str().map(str::to_string))
        .unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    let init_proxy: String = env_cfg
        .proxy_url_str()
        .map(str::to_string)
        .unwrap_or_default();
    let channel_name: String = env_cfg.get_channel().clone();
    let server_sig: Signal<String> = Signal::new(init_server);
    let proxy_sig: Signal<String> = Signal::new(init_proxy);
    let connected_sig: Signal<bool> = Signal::new(false);
    let version_sig: Signal<u64> = Signal::new(0);
    let sha_sig: Signal<String> = Signal::new("none".to_string());
    let detail_sig: Signal<String> = Signal::new(
        "Idle — ready to connect via direct URL, reverse proxy, or HTTP forward proxy.".to_string(),
    );
    #[cfg(not(target_arch = "wasm32"))]
    let worker_slot: Rc<RefCell<Option<UpdateWorkerHandle>>> = Rc::new(RefCell::new(None));
    #[cfg(target_arch = "wasm32")]
    {
        let s_persist: Signal<String> = server_sig;
        let p_persist: Signal<String> = proxy_sig;
        let _: Effect = Effect::new(move || {
            let next_srv: String = s_persist.get();
            write_hot_update_storage(DYNAMIC_LS_SERVER_KEY, &next_srv);
            let next_prx: String = p_persist.get();
            write_hot_update_storage(DYNAMIC_LS_PROXY_KEY, &next_prx);
        });
    }
    let ch_toggle: String = channel_name.clone();
    #[cfg(not(target_arch = "wasm32"))]
    let worker_pull: Rc<RefCell<Option<UpdateWorkerHandle>>> = Rc::clone(&worker_slot);
    let hub_pull: DynamicUpdateHub = state.get_dynamic_hub().clone();
    let ch_pull: String = channel_name.clone();
    let on_pull_now = move |_: &UiEvent| {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Ok(guard) = worker_pull.try_borrow()
                && let Some(handle) = guard.as_ref()
            {
                handle.request_reconcile();
                match hub_pull.sync_from_worker(handle) {
                    Ok(Some(cand)) => {
                        let seq: u64 = cand.get_manifest().get_release_seq();
                        let sha: String = cand
                            .get_manifest_sha256()
                            .chars()
                            .take(12)
                            .collect::<String>();
                        let _: bool = version_sig.set_if_changed(seq);
                        let _: bool = sha_sig.set_if_changed(sha.clone());
                        let _: bool = detail_sig.set(format!(
                            "Applied verified release v{seq} (sha256={sha}..) atomically!"
                        ));
                        return;
                    }
                    Ok(None) => {
                        if let Some(err) = handle.last_error() {
                            let _: bool =
                                detail_sig.set(format!("Reconcile requested (last: {err})"));
                        } else {
                            let _: bool = detail_sig.set(format!(
                                "Reconcile requested on channel `{ch_pull}` — up to date."
                            ));
                        }
                        return;
                    }
                    Err(err) => {
                        let _: bool = detail_sig.set(format!("Apply failed (rolled back): {err}"));
                        return;
                    }
                }
            }
            let srv: String = server_sig.get_untracked();
            let prx: String = proxy_sig.get_untracked();
            let prx_opt: Option<String> = if prx.trim().is_empty() {
                None
            } else {
                Some(prx.trim().to_string())
            };
            let config_spec: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
                srv,
                prx_opt,
                None,
                ch_pull.clone(),
                true,
                DEFAULT_POLL_FALLBACK_SECS,
            );
            let mut transport: HttpReleaseTransport =
                HttpReleaseTransport::new(config_spec.get_server_url().clone(), 1_500);
            if let Some(proxy) = config_spec.proxy_url_str() {
                let _: &mut HttpReleaseTransport = transport.set_proxy_url(Some(proxy.to_string()));
            }
            let neg: ClientNegotiation = ClientNegotiation::new(
                DYNAMIC_PROTOCOL_VERSION_V1,
                DYNAMIC_HOST_ABI_V1,
                DeliveryChannelMode::DeclarativeData,
            );
            match transport.fetch_manifest(DYNAMIC_PROXY_PROJECT, config_spec.get_channel(), &neg) {
                Ok(manifest) => {
                    let seq: u64 = manifest.get_release_seq();
                    let sha: String = manifest
                        .manifest_sha256()
                        .unwrap_or_default()
                        .chars()
                        .take(12)
                        .collect::<String>();
                    let _: bool = version_sig.set_if_changed(seq);
                    let _: bool = sha_sig.set_if_changed(sha.clone());
                    let _: bool = detail_sig.set(format!(
                        "Fetched manifest v{seq} (sha256={sha}..) from {}",
                        config_spec.get_server_url()
                    ));
                }
                Err(err) => {
                    let _: bool = detail_sig.set(format!("Manifest check failed: {err}"));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&DynamicUpdateHub, &String) = (&hub_pull, &ch_pull);
            let srv: String = server_sig.get_untracked();
            let prx: String = proxy_sig.get_untracked();
            let prx_opt: Option<String> = if prx.trim().is_empty() {
                None
            } else {
                Some(prx.trim().to_string())
            };
            let active_config: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
                srv,
                prx_opt,
                None,
                ch_pull.clone(),
                true,
                DEFAULT_POLL_FALLBACK_SECS,
            );
            let _: bool = detail_sig.set(format!(
                "Checked {} (channel={})",
                active_config.effective_web_base_url(),
                active_config.get_channel()
            ));
        }
    };
    let hub_rb: DynamicUpdateHub = state.get_dynamic_hub().clone();
    let on_rollback_hot = move |_: &UiEvent| {
        let page_rb: bool = hub_rb.rollback_page(ROUTE_DYNAMIC_PANEL).is_ok();
        let comp_rb: bool = hub_rb.rollback_component(SLOT_PROMO_BANNER).is_ok();
        if page_rb || comp_rb {
            let _: bool = {
                if let Some(mut updated_value) = version_sig.try_get_untracked() {
                    {
                        let item_val: &mut u64 = &mut updated_value;
                        *item_val = item_val.saturating_sub(1);
                    }
                    version_sig.set(updated_value)
                } else {
                    false
                }
            };
            let _: bool = detail_sig.set("Rolled back active hot-update revision.".to_string());
        } else {
            let _: bool = detail_sig.set("No prior hot-update revision to roll back.".to_string());
        }
    };
    let ch_badge: String = channel_name;
    let status_badge_text = move || -> String {
        let is_conn: bool = connected_sig.get();
        let prx: String = proxy_sig.get();
        let mode: &str = if !is_conn {
            "Disconnected"
        } else if prx.trim().is_empty() {
            "Connected (Direct)"
        } else {
            "Connected (Proxy)"
        };
        format!(
            "State: {mode} | Channel: {ch_badge} | Version: v{} | SHA-256: {}",
            version_sig.get(),
            sha_sig.get()
        )
    };
    let detail_text = move || -> String { detail_sig.get() };
    #[cfg(not(target_arch = "wasm32"))]
    let worker_slot_slot: Rc<RefCell<Option<UpdateWorkerHandle>>> = Rc::clone(&worker_slot);
    let ch_slot: String = ch_toggle;
    let connect_btn_slot = move || -> Vec<NodeId> {
        let is_conn: bool = connected_sig.get();
        let label: String = if is_conn {
            DYNAMIC_PROXY_BTN_DISCONNECT.to_string()
        } else {
            DYNAMIC_PROXY_BTN_CONNECT.to_string()
        };
        #[cfg(not(target_arch = "wasm32"))]
        let w_cb: Rc<RefCell<Option<UpdateWorkerHandle>>> = Rc::clone(&worker_slot_slot);
        let ch_cb: String = ch_slot.clone();
        let on_toggle_click = move |_: &UiEvent| {
            if connected_sig.get_untracked() {
                #[cfg(not(target_arch = "wasm32"))]
                if let Ok(mut guard) = w_cb.try_borrow_mut()
                    && let Some(mut handle) = guard.take()
                {
                    handle.stop();
                }
                let _: bool = connected_sig.set_if_changed(false);
                let _: bool = detail_sig.set("Disconnected from live SSE feed.".to_string());
                return;
            }
            let srv: String = server_sig.get_untracked();
            let prx: String = proxy_sig.get_untracked();
            let prx_opt: Option<String> = if prx.trim().is_empty() {
                None
            } else {
                Some(prx.trim().to_string())
            };
            let config_spec_primary: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
                srv,
                prx_opt.clone(),
                None,
                ch_cb.clone(),
                true,
                DEFAULT_POLL_FALLBACK_SECS,
            );
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut client_cfg: UpdateClientConfig = config_spec_primary.to_client_config(
                    DYNAMIC_PROXY_PROJECT.to_string(),
                    WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
                );
                let _: &mut UpdateClientConfig =
                    client_cfg.set_delivery_mode(DeliveryChannelMode::DeclarativeData);
                match start_updates(client_cfg, Arc::new(DefaultStateMigrator::default()), None) {
                    Ok(handle) => {
                        if let Ok(mut guard) = w_cb.try_borrow_mut() {
                            if let Some(mut prev) = guard.take() {
                                prev.stop();
                            }
                            *guard = Some(handle);
                        }
                        let _: bool = connected_sig.set_if_changed(true);
                        let via: &str = if prx_opt.is_some() { "proxy" } else { "direct" };
                        let _: bool = detail_sig.set(format!(
                            "Connected SSE ({via}) -> {}/v1/projects/{DYNAMIC_PROXY_PROJECT}/channels/{ch_cb}/events",
                            config_spec_primary.get_server_url()
                        ));
                    }
                    Err(err) => {
                        let _: bool = detail_sig.set(format!("SSE start error: {err}"));
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: bool = connected_sig.set_if_changed(true);
                let web_base: String = config_spec_primary.effective_web_base_url();
                let _: bool = detail_sig.set(format!(
                    "Browser SSE configured -> {web_base}/v1/projects/{DYNAMIC_PROXY_PROJECT}/channels/{ch_cb}/events"
                ));
            }
        };
        let node_id: NodeId = view! {
            EuvButton {
                label: label
                tokens: tokens
                on_click: on_toggle_click
            }
        };
        vec![node_id]
    };
    let column_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
        Overflow::Hidden
    };
    let row_style: Style = style! {
        AlignItems::Center
    };
    let column_secondary_style: Style = style! {
        Width(Length::Percent(100.0))
        Padding(Edges::all(SPACE_SM))
        Gap(SPACE_XS)
        Background(palette.get_muted())
        Border::new(geometry.get_border_width(), palette.get_border())
        Radius(geometry.get_radius_sm())
        Overflow::Hidden
    };
    let text_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        FontWeight::SemiBold
        FontFamily::Monospace
        TextColor(palette.get_foreground())
    };
    let text_secondary_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(12.0)
        TextColor(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DYNAMIC_PROXY_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_PROXY_CARD_SUB
            column {
                style: column_style
                EuvInput {
                    value: server_sig
                    placeholder: DYNAMIC_PROXY_SERVER_PLACEHOLDER
                    tokens: tokens
                }
                EuvInput {
                    value: proxy_sig
                    placeholder: DYNAMIC_PROXY_URL_PLACEHOLDER
                    tokens: tokens
                }
                EuvActionRow {
                    row {
                        style: row_style
                        bind_children: connect_btn_slot
                    }
                    EuvButton {
                        label: DYNAMIC_PROXY_BTN_PULL.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_pull_now
                    }
                    EuvButton {
                        label: DYNAMIC_PROXY_BTN_ROLLBACK.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_rollback_hot
                    }
                }
                column {
                    style: column_secondary_style
                    text {
                        style: text_style
                        { status_badge_text }
                    }
                    text {
                        style: text_secondary_style
                        { detail_text }
                    }
                }
            }
        }
    }
}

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
    let proxy_card: NodeId = mount_dynamic_proxy_hot_update_card(state, tokens);
    let partial_card: NodeId = mount_dynamic_partial_wasm_card(state, tokens);
    let global_card: NodeId = mount_dynamic_global_wasm_card(state, tokens);
    let fault_card: NodeId = mount_dynamic_fault_card(state, tokens);
    let comp_card: NodeId = mount_dynamic_component_card(state, tokens);
    let page_card: NodeId = mount_dynamic_page_slot_card(state, tokens);
    let wasm_grid: NodeId = mount_responsive_grid(vec![partial_card, global_card], 2);
    let slots_grid: NodeId = mount_responsive_grid(vec![comp_card, page_card], 2);
    view! {
        EuvPage {
            title: DYNAMIC_TITLE.to_string()
            subtitle: DYNAMIC_SUBTITLE.to_string()
            tokens: tokens
            { proxy_card }
            { wasm_grid }
            { fault_card }
            { slots_grid }
        }
    }
}
