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
        let bytes: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(DYNAMIC_HTTP_MODULE_TITLE, 3, 0x059669);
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
                let mut req: WasmDownloadRequest =
                    WasmDownloadRequest::partial(url.clone(), SLOT_WASM_WIDGET.to_string(), 3);
                let _: &mut WasmDownloadRequest = req
                    .set_expected_checksum(WasmSandboxConfig::compute_checksum(&bytes))
                    .set_expected_signature(WasmSandboxConfig::compute_signature(
                        &bytes,
                        3,
                        WASM_SHOWCASE_SIGNING_KEY,
                    ))
                    .set_allow_downgrade(true);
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
        let bytes: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
        let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_PARTIAL_V1.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            1,
        );
        let _: &mut WasmDownloadRequest = req
            .set_expected_checksum(WasmSandboxConfig::compute_checksum(&bytes))
            .set_expected_signature(WasmSandboxConfig::compute_signature(
                &bytes,
                1,
                WASM_SHOWCASE_SIGNING_KEY,
            ))
            .set_allow_downgrade(true);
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
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let success_surface: SurfaceColors = live_tok.get_palette().surface(SurfaceRole::Success);
    let banner_title: String = format!("Native Hot-Swapped Banner v{next_v} (Zero Restart)");
    let on_claim = move |_: &Event| {
        hub_click.dispatch_action(DynamicActionEvent::new(
            SLOT_PROMO_BANNER.to_string(),
            DYNAMIC_ACTION_CLAIM_OFFER.to_string(),
            format!("native-v{next_v}"),
        ));
    };
    let row_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Wrap(FlexWrap::Wrap)
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(SPACE_MD))
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(success_surface.get_bg())
        Paint::Radius(Length::Number(live_tok.get_geometry().get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let text_twelfth_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(14.0))
        Text::Weight(FontWeight::Bold)
        Text::Color(success_surface.get_fg())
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
                tokens: live_tok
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
    let on_http = move |_: &Event| {
        run_dynamic_http_wasm(&m_http, wasm_status_sig);
    };
    let on_p1 = move |_: &Event| {
        let bytes: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
        let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_PARTIAL_V1.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            1,
        );
        let _: &mut WasmDownloadRequest = req
            .set_expected_checksum(WasmSandboxConfig::compute_checksum(&bytes))
            .set_expected_signature(WasmSandboxConfig::compute_signature(
                &bytes,
                1,
                WASM_SHOWCASE_SIGNING_KEY,
            ))
            .set_allow_downgrade(true);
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
    let on_p2 = move |_: &Event| {
        let bytes: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(DYNAMIC_PARTIAL_V2_TITLE, 2, 0x7C3AED);
        let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_PARTIAL_V2.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            2,
        );
        let _: &mut WasmDownloadRequest = req
            .set_expected_checksum(WasmSandboxConfig::compute_checksum(&bytes))
            .set_expected_signature(WasmSandboxConfig::compute_signature(
                &bytes,
                2,
                WASM_SHOWCASE_SIGNING_KEY,
            ))
            .set_allow_downgrade(true);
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
    let on_offline = move |_: &Event| {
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
    let on_rollback_partial = move |_: &Event| {
        let status: String = match m_prb.rollback_partial(SLOT_WASM_WIDGET, DYNAMIC_ROLLBACK_REASON)
        {
            Ok(bary_v) => format!("Rolled back partial WASM slot to v{bary_v}"),
            Err(entry_ref) => format!("Rollback: {entry_ref}"),
        };
        let _: bool = wasm_status_sig.set(status);
    };
    let on_unmount = move |_: &Event| {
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
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let row_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let text_tenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Color(palette.get_muted_foreground())
    };
    let text_eleventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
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
    let on_g1 = move |_: &Event| {
        let bytes: Vec<u8> = WasmSandboxConfig::build_global_app_wasm(DYNAMIC_GLOBAL_V1_TITLE, 1);
        let mut req: WasmDownloadRequest =
            WasmDownloadRequest::global(URL_WASM_GLOBAL_V1.to_string(), 1);
        let _: &mut WasmDownloadRequest = req
            .set_expected_checksum(WasmSandboxConfig::compute_checksum(&bytes))
            .set_expected_signature(WasmSandboxConfig::compute_signature(
                &bytes,
                1,
                WASM_SHOWCASE_SIGNING_KEY,
            ))
            .set_allow_downgrade(true);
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
    let on_g2 = move |_: &Event| {
        let bytes: Vec<u8> = WasmSandboxConfig::build_global_app_wasm(DYNAMIC_GLOBAL_V2_TITLE, 2);
        let mut req: WasmDownloadRequest =
            WasmDownloadRequest::global(URL_WASM_GLOBAL_V2.to_string(), 2);
        let _: &mut WasmDownloadRequest = req
            .set_expected_checksum(WasmSandboxConfig::compute_checksum(&bytes))
            .set_expected_signature(WasmSandboxConfig::compute_signature(
                &bytes,
                2,
                WASM_SHOWCASE_SIGNING_KEY,
            ))
            .set_allow_downgrade(true);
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
    let on_gbad = move |_: &Event| {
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
    let on_restore = move |_: &Event| {
        m_grb.restore_native_global();
        let _: bool = wasm_status_sig.set(STATUS_RESTORED_NATIVE_SHELL.to_string());
    };
    let status_text = move || -> String { wasm_status_sig.get() };
    let column_seventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_ninth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(palette.get_primary())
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
    let on_retry = move |_: &Event| {
        let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_TIMEOUT_RETRY.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            10,
        );
        let _: &mut WasmDownloadRequest = req.set_allow_downgrade(true);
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
    let on_tamper = move |_: &Event| {
        let good: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
        let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_TAMPERED.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            13,
        );
        let _: &mut WasmDownloadRequest = req
            .set_expected_checksum(WasmSandboxConfig::compute_checksum(&good))
            .set_allow_downgrade(true);
        let res: String = format!(
            "Blocked Tampered Checksum -> {:?}",
            m_tamper.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY)
        );
        let _: bool = wasm_status_sig.set(res);
    };
    let m_sig: WasmDynamicManager = wasm_mgr.clone();
    let on_sig = move |_: &Event| {
        let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
            URL_WASM_PARTIAL_V1.to_string(),
            SLOT_WASM_WIDGET.to_string(),
            14,
        );
        let _: &mut WasmDownloadRequest = req
            .set_expected_signature(DYNAMIC_FORGED_SIG.to_string())
            .set_allow_downgrade(true);
        let res: String = format!(
            "Blocked Forged Signature -> {:?}",
            m_sig.load_and_mount(req, WASM_SHOWCASE_SIGNING_KEY)
        );
        let _: bool = wasm_status_sig.set(res);
    };
    let m_cancel: WasmDynamicManager = wasm_mgr.clone();
    let on_cancel = move |_: &Event| {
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
            let on_fault = move |_: &Event| {
                let mut req: WasmDownloadRequest = WasmDownloadRequest::partial(
                    url.to_string(),
                    SLOT_WASM_WIDGET.to_string(),
                    ver,
                );
                let _: &mut WasmDownloadRequest = req.set_allow_downgrade(true);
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
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_eighth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(palette.get_primary())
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
    let on_inc_sibling = move |_: &Event| {
        let _: bool = sibling_counter.set(sibling_counter.get_untracked().saturating_add(1));
    };
    let on_push_banner_v1 = move |_: &Event| {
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
    let on_push_banner_v2 = move |_: &Event| {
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
    let on_rollback_banner = move |_: &Event| {
        let _: Result<u64, DynamicUpdateError> = hub_rb.rollback_component(SLOT_PROMO_BANNER);
    };
    let on_patch_metrics = move |_: &Event| {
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
    let on_rollback_metrics = move |_: &Event| {
        let _: Result<u64, DynamicUpdateError> = hub_mrb.rollback_component(SLOT_METRICS_WIDGET);
    };
    let column_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let text_fifth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_primary())
    };
    let row_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let text_sixth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Color(palette.get_foreground())
    };
    let text_seventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Color(palette.get_muted_foreground())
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
    let on_update_page = move |_: &Event| {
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
    let on_apply_bundle = move |_: &Event| {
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
    let on_rollback_page = move |_: &Event| {
        let _: Result<u64, DynamicUpdateError> = hub_prb.rollback_page(ROUTE_DYNAMIC_PANEL);
    };
    let on_inject_route = move |_: &Event| {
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
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let column_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_MD))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let text_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(13.0))
        Text::Color(palette.get_foreground())
    };
    let text_quaternary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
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

/// Decodes minimal URL percent-encoding (`%XX` and `+`) inside `euv://hot-update?...` query parameters.
///
/// # Arguments
///
/// - `&str` - Raw query parameter value.
///
/// # Returns
///
/// - `String` - Decoded UTF-8 parameter string.
pub(crate) fn decode_hot_update_query_value(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut idx: usize = 0;
    while idx < bytes.len() {
        if bytes[idx] == b'%' && idx + 2 < bytes.len() {
            let h1: Option<u8> = (bytes[idx + 1] as char).to_digit(16).map(|v: u32| v as u8);
            let h2: Option<u8> = (bytes[idx + 2] as char).to_digit(16).map(|v: u32| v as u8);
            if let (Some(a), Some(b)) = (h1, h2) {
                out.push((a << 4) | b);
                idx += 3;
                continue;
            }
        } else if bytes[idx] == b'+' {
            out.push(b' ');
            idx += 1;
            continue;
        }
        out.push(bytes[idx]);
        idx += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Automatically restores offline cached hot updates and connects the live SSE worker on native startup when configured by environment variables.
///
/// # Arguments
///
/// - `&DynamicUpdateHub` - Shared application dynamic update hub.
pub(crate) fn bootstrap_showcase_hot_updates(hub: &DynamicUpdateHub) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let has_server_env: bool = env::var(ENV_EUV_UPDATE_URL)
            .ok()
            .is_some_and(|v: String| !v.trim().is_empty());
        let env_cfg: HotUpdateProxyConfig = UpdateClientConfig::resolve_proxy_env();
        let has_cache_dir: bool = env_cfg.cache_dir_path().is_some();
        if !has_server_env && !has_cache_dir {
            return;
        }
        let client_cfg: UpdateClientConfig = env_cfg.to_full_app_client_config(
            DYNAMIC_PROXY_PROJECT.to_string(),
            WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
        );
        if has_server_env {
            let _: Result<(), DynamicReleaseError> = hub.connect_hot_updates(client_cfg);
        } else {
            let _: Result<Option<PreparedReleaseCandidate>, DynamicReleaseError> =
                hub.restore_cached_hot_updates(&client_cfg);
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _: &DynamicUpdateHub = hub;
    }
}

/// Applies a live `euv://hot-update?server=...&proxy=...&channel=...&open=1` deep link to `hub`, returning whether `/dynamic` should be opened.
///
/// # Arguments
///
/// - `&DynamicUpdateHub` - Shared application dynamic update hub.
/// - `&str` - Raw query string following `?`.
///
/// # Returns
///
/// - `bool` - `true` when the deep link requested navigating to `/dynamic`.
pub(crate) fn apply_hot_update_deep_link(hub: &DynamicUpdateHub, query: &str) -> bool {
    let env_cfg: HotUpdateProxyConfig = UpdateClientConfig::resolve_proxy_env();
    let mut server: Option<String> = None;
    let mut proxy: Option<String> = env_cfg.proxy_url_str().map(str::to_string);
    let mut channel: String = env_cfg.get_channel().clone();
    let mut open_dynamic: bool = false;
    for pair in query.split('&') {
        let Some((raw_k, raw_v)) = pair.split_once('=') else {
            continue;
        };
        let key: &str = raw_k.trim();
        let val: String = decode_hot_update_query_value(raw_v.trim());
        if key == DEEP_LINK_PARAM_SERVER {
            let trimmed: &str = val.trim();
            if trimmed.is_empty() {
                server = Some(String::new());
            } else {
                server = Some(trimmed.to_string());
            }
        } else if key == DEEP_LINK_PARAM_PROXY {
            let trimmed: &str = val.trim();
            proxy = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        } else if key == DEEP_LINK_PARAM_CHANNEL && !val.trim().is_empty() {
            channel = val.trim().to_string();
        } else if key == DEEP_LINK_PARAM_OPEN {
            open_dynamic = val == "1" || val.eq_ignore_ascii_case(DEEP_LINK_TRUE_VALUE);
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: &DynamicUpdateHub = hub;
        let cmd: GuestUpdaterCommand = match server {
            Some(srv) if srv.is_empty() => GuestUpdaterCommand::DisconnectProxy,
            Some(srv) => GuestUpdaterCommand::ConnectProxy {
                server_url: srv,
                proxy_url: proxy.unwrap_or_default(),
                channel,
            },
            None => GuestUpdaterCommand::PullProxy,
        };
        let _: bool = GuestSdkHost::host_send_updater_command(&cmd);
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    if let Some(srv) = server {
        if srv.is_empty() {
            hub.disconnect_hot_updates();
            return open_dynamic;
        }
        let mut cfg: HotUpdateProxyConfig =
            HotUpdateProxyConfig::new(srv, proxy, None, channel, true, DEFAULT_POLL_FALLBACK_SECS);
        let _: &mut HotUpdateProxyConfig =
            cfg.set_cache_dir(env_cfg.cache_dir_path().map(Path::to_path_buf));
        let client_cfg: UpdateClientConfig = cfg.to_full_app_client_config(
            DYNAMIC_PROXY_PROJECT.to_string(),
            WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
        );
        let _: Result<(), DynamicReleaseError> = hub.connect_hot_updates(client_cfg);
    } else if !hub.is_hot_updates_connected() {
        let client_cfg: UpdateClientConfig = env_cfg.to_full_app_client_config(
            DYNAMIC_PROXY_PROJECT.to_string(),
            WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
        );
        let _: Result<(), DynamicReleaseError> = hub.connect_hot_updates(client_cfg);
    } else {
        let _: bool = hub.request_hot_update_reconcile();
    }
    open_dynamic
}

/// Reads a persisted hot-update preference from the cross-platform `KeyValueStore`.
///
/// # Arguments
///
/// - `&str` - Storage key name.
///
/// # Returns
///
/// - `Option<String>` - Stored non-empty string if present.
fn read_hot_update_storage(key: &str) -> Option<String> {
    KeyValueStore::platform_default(DYNAMIC_KV_NAMESPACE)
        .get(key)
        .map(|val: String| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
}

/// Persists a hot-update preference into the cross-platform `KeyValueStore`.
///
/// # Arguments
///
/// - `&str` - Storage key name.
/// - `&str` - Value to store (empty string removes the key).
fn write_hot_update_storage(key: &str, value: &str) {
    let store: KeyValueStore = KeyValueStore::platform_default(DYNAMIC_KV_NAMESPACE);
    let trimmed: &str = value.trim();
    if trimmed.is_empty() {
        let _: Option<String> = store.remove(key);
    } else {
        let _: bool = store.set(key, trimmed);
    }
}

/// Executes a CORS browser `fetch()` request on `wasm32` and validates an HTTP 2xx response.
///
/// # Arguments
///
/// - `&str` - Target HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<Response, String>` - Successful `Response` or formatted error string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn fetch_web_response(url: &str) -> Result<Response, String> {
    let win: Window = window().ok_or_else(|| WEB_OTA_ERR_NO_WINDOW.to_string())?;
    let opts: RequestInit = RequestInit::new();
    opts.set_mode(RequestMode::Cors);
    let promise: Promise = win.fetch_with_str_and_init(url, &opts);
    let resp_val: JsValue = JsFuture::from(promise)
        .await
        .map_err(|err: JsValue| format!("{WEB_OTA_ERR_FETCH}: {err:?}"))?;
    let resp: Response = resp_val
        .dyn_into::<Response>()
        .map_err(|_| WEB_OTA_ERR_FETCH.to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    Ok(resp)
}

/// Fetches a UTF-8 response body over browser `fetch()` on `wasm32`.
///
/// # Arguments
///
/// - `&str` - Target HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<String, String>` - Response text payload or error string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn fetch_web_text(url: &str) -> Result<String, String> {
    let resp: Response = fetch_web_response(url).await?;
    let text_promise: Promise = resp
        .text()
        .map_err(|err: JsValue| format!("{WEB_OTA_ERR_FETCH}: {err:?}"))?;
    let text_val: JsValue = JsFuture::from(text_promise)
        .await
        .map_err(|err: JsValue| format!("{WEB_OTA_ERR_FETCH}: {err:?}"))?;
    text_val
        .as_string()
        .ok_or_else(|| WEB_OTA_ERR_FETCH.to_string())
}

/// Fetches raw binary bytes over browser `fetch()` on `wasm32`.
///
/// # Arguments
///
/// - `&str` - Target HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Raw response bytes or error string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn fetch_web_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp: Response = fetch_web_response(url).await?;
    let buf_promise: Promise = resp
        .array_buffer()
        .map_err(|err: JsValue| format!("{WEB_OTA_ERR_FETCH}: {err:?}"))?;
    let buf_val: JsValue = JsFuture::from(buf_promise)
        .await
        .map_err(|err: JsValue| format!("{WEB_OTA_ERR_FETCH}: {err:?}"))?;
    Ok(Uint8Array::new(&buf_val).to_vec())
}

/// Asynchronously fetches, HMAC-verifies, SHA-256-verifies, warms, and atomically applies the latest hot-update release in the browser on `wasm32`.
///
/// # Arguments
///
/// - `DynamicUpdateHub` - Target live dynamic update hub.
/// - `HotUpdateProxyConfig` - Active browser hot-update URL and channel configuration.
/// - `Signal<String>` - Live status detail message signal.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn spawn_web_hot_update_pull(
    hub: DynamicUpdateHub,
    cfg: HotUpdateProxyConfig,
    detail_sig: Signal<String>,
) {
    spawn_local(async move {
        let web_base: String = cfg.effective_web_base_url();
        let channel: String = cfg.get_channel().clone();
        let manifest_url: String = format!(
            "{web_base}/v1/projects/{DYNAMIC_PROXY_PROJECT}/channels/{channel}/manifest?protocol={DYNAMIC_PROTOCOL_VERSION_V1}&abi={GUEST_APP_ABI_VERSION}&mode={WEB_OTA_MODE_QUERY}"
        );
        let manifest_json: String = match fetch_web_text(&manifest_url).await {
            Ok(text) => text,
            Err(err) => {
                let mut st: HotUpdateLiveStatus = hub.hot_update_status_signal().get_untracked();
                let _: &mut HotUpdateLiveStatus = st.set_last_error(err.clone());
                hub.update_hot_update_status(st);
                let _: bool = detail_sig.set(format!("{WEB_OTA_ERR_MANIFEST}: {err}"));
                return;
            }
        };
        let manifest: ReleaseManifest =
            match UpdateClientConfig::parse_release_manifest_json(&manifest_json) {
                Ok(parsed) => parsed,
                Err(err) => {
                    let msg: String = err.to_string();
                    let mut st: HotUpdateLiveStatus =
                        hub.hot_update_status_signal().get_untracked();
                    let _: &mut HotUpdateLiveStatus = st.set_last_error(msg.clone());
                    hub.update_hot_update_status(st);
                    let _: bool = detail_sig.set(msg);
                    return;
                }
            };
        let cur_seq: u64 = hub
            .hot_update_status_signal()
            .get_untracked()
            .get_active_release_seq();
        if manifest.get_release_seq() <= cur_seq {
            let _: bool = detail_sig.set(format!(
                "{WEB_OTA_UP_TO_DATE_PREFIX} v{cur_seq} ({channel})"
            ));
            return;
        }
        let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for sha in manifest.all_blob_hashes().into_iter() {
            let blob_url: String = format!("{web_base}/v1/blobs/{sha}");
            match fetch_web_bytes(&blob_url).await {
                Ok(bytes) => {
                    let _: Option<Vec<u8>> = blobs.insert(sha, bytes);
                }
                Err(err) => {
                    let mut st: HotUpdateLiveStatus =
                        hub.hot_update_status_signal().get_untracked();
                    let _: &mut HotUpdateLiveStatus = st.set_last_error(err.clone());
                    hub.update_hot_update_status(st);
                    let _: bool = detail_sig.set(format!("{WEB_OTA_ERR_BLOB}: {err}"));
                    return;
                }
            }
        }
        let client_cfg: UpdateClientConfig = cfg.to_full_app_client_config(
            DYNAMIC_PROXY_PROJECT.to_string(),
            WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
        );
        let candidate: PreparedReleaseCandidate =
            match UpdateClientConfig::prepare_verified_release_from_blobs(
                &client_cfg,
                &manifest_json,
                &blobs,
            ) {
                Ok(cand) => cand,
                Err(err) => {
                    let msg: String = err.to_string();
                    let mut st: HotUpdateLiveStatus =
                        hub.hot_update_status_signal().get_untracked();
                    let _: &mut HotUpdateLiveStatus = st.set_last_error(msg.clone());
                    hub.update_hot_update_status(st);
                    let _: bool = detail_sig.set(msg);
                    return;
                }
            };
        match hub.apply_prepared_release(&candidate) {
            Ok(_) => {
                let seq: u64 = candidate.get_manifest().get_release_seq();
                let full_sha: String = candidate.get_manifest_sha256().clone();
                let short_sha: String = full_sha.chars().take(12).collect::<String>();
                let mut st: HotUpdateLiveStatus = hub.hot_update_status_signal().get_untracked();
                let next_applied: u64 = st.get_applied_count().saturating_add(1);
                let _: &mut HotUpdateLiveStatus = st
                    .set_active_release_seq(seq)
                    .set_active_manifest_sha256(full_sha)
                    .set_applied_count(next_applied)
                    .set_restored_from_cache(false)
                    .set_pending_safe_boundary(false)
                    .set_last_error(String::new());
                hub.update_hot_update_status(st);
                let _: bool = detail_sig.set(format!(
                    "{WEB_OTA_APPLIED_PREFIX} v{seq} (sha256={short_sha}..)"
                ));
            }
            Err(err) => {
                let msg: String = err.to_string();
                let mut st: HotUpdateLiveStatus = hub.hot_update_status_signal().get_untracked();
                let _: &mut HotUpdateLiveStatus = st.set_last_error(msg.clone());
                hub.update_hot_update_status(st);
                let _: bool = detail_sig.set(msg);
            }
        }
    });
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
    let hub: DynamicUpdateHub = state.get_dynamic_hub().clone();
    let live_status_sig: Signal<HotUpdateLiveStatus> = hub.hot_update_status_signal();
    let init_live: HotUpdateLiveStatus = live_status_sig.get_untracked();
    let env_cfg: HotUpdateProxyConfig = UpdateClientConfig::resolve_proxy_env();
    let cache_dir_opt: Option<PathBuf> = env_cfg.cache_dir_path().map(Path::to_path_buf);
    let init_server: String = if !init_live.get_server_url().is_empty() {
        init_live.get_server_url().clone()
    } else {
        read_hot_update_storage(DYNAMIC_LS_SERVER_KEY)
            .unwrap_or_else(|| env_cfg.get_server_url().clone())
    };
    let init_proxy: String = if !init_live.get_proxy_url().is_empty() {
        init_live.get_proxy_url().clone()
    } else {
        read_hot_update_storage(DYNAMIC_LS_PROXY_KEY)
            .or_else(|| env_cfg.proxy_url_str().map(str::to_string))
            .unwrap_or_default()
    };
    let channel_name: String = if !init_live.get_channel().is_empty() {
        init_live.get_channel().clone()
    } else {
        env_cfg.get_channel().clone()
    };
    let server_sig: Signal<String> = Signal::new(init_server);
    let proxy_sig: Signal<String> = Signal::new(init_proxy);
    let detail_sig: Signal<String> = Signal::new(DYNAMIC_PROXY_IDLE_DETAIL.to_string());
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    let web_sse_slot: WebDynamicSseSlot = Rc::new(RefCell::new(None));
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
    let hub_pull: DynamicUpdateHub = hub.clone();
    let ch_pull: String = channel_name.clone();
    let cache_pull: Option<PathBuf> = cache_dir_opt.clone();
    let on_pull_now = move |_: &Event| {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if hub_pull.request_hot_update_reconcile() {
                let _: bool = detail_sig.set(DYNAMIC_PROXY_RECONCILE_SENT_MSG.to_string());
                return;
            }
            let srv: String = server_sig.get_untracked();
            let prx: String = proxy_sig.get_untracked();
            let prx_opt: Option<String> = if prx.trim().is_empty() {
                None
            } else {
                Some(prx.trim().to_string())
            };
            let mut config_spec: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
                srv,
                prx_opt,
                None,
                ch_pull.clone(),
                true,
                DEFAULT_POLL_FALLBACK_SECS,
            );
            let _: &mut HotUpdateProxyConfig = config_spec.set_cache_dir(cache_pull.clone());
            let client_cfg: UpdateClientConfig = config_spec.to_full_app_client_config(
                DYNAMIC_PROXY_PROJECT.to_string(),
                WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
            );
            match hub_pull.connect_hot_updates(client_cfg) {
                Ok(()) => {
                    let _: bool = detail_sig.set(DYNAMIC_PROXY_RECONCILE_SENT_MSG.to_string());
                }
                Err(err) => {
                    let _: bool = detail_sig.set(err.to_string());
                }
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let _: &Option<PathBuf> = &cache_pull;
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
            spawn_web_hot_update_pull(hub_pull.clone(), active_config, detail_sig);
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&DynamicUpdateHub, &String, &Option<PathBuf>) =
                (&hub_pull, &ch_pull, &cache_pull);
            let _: bool = GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::PullProxy);
            let _: bool = detail_sig.set(DYNAMIC_PROXY_RECONCILE_SENT_MSG.to_string());
        }
    };
    let hub_rb: DynamicUpdateHub = hub.clone();
    let on_rollback_hot = move |_: &Event| {
        let page_rb: bool = hub_rb.rollback_page(ROUTE_DYNAMIC_PANEL).is_ok();
        let comp_rb: bool = hub_rb.rollback_component(SLOT_PROMO_BANNER).is_ok();
        if page_rb || comp_rb {
            let _: bool = detail_sig.set(DYNAMIC_PROXY_ROLLBACK_OK_MSG.to_string());
        } else {
            let _: bool = detail_sig.set(DYNAMIC_PROXY_ROLLBACK_EMPTY_MSG.to_string());
        }
    };
    let ch_badge: String = channel_name;
    let status_badge_text = move || -> String {
        let st: HotUpdateLiveStatus = live_status_sig.get();
        let prx: String = if !st.get_proxy_url().is_empty() {
            st.get_proxy_url().clone()
        } else {
            proxy_sig.get()
        };
        let mode: &str = if !st.get_connected() {
            if st.get_restored_from_cache() {
                DYNAMIC_PROXY_MODE_OFFLINE_CACHE
            } else {
                DYNAMIC_PROXY_MODE_OFF
            }
        } else if !st.get_sse_live() {
            if st.get_restored_from_cache() || st.get_active_release_seq() > 0 {
                DYNAMIC_PROXY_MODE_OFFLINE_CACHE
            } else {
                DYNAMIC_PROXY_MODE_CONNECTING
            }
        } else if prx.trim().is_empty() {
            DYNAMIC_PROXY_MODE_DIRECT
        } else {
            DYNAMIC_PROXY_MODE_PROXY
        };
        let ch: &str = if st.get_channel().is_empty() {
            ch_badge.as_str()
        } else {
            st.get_channel().as_str()
        };
        let sha_short: String = if st.get_active_manifest_sha256().is_empty() {
            DYNAMIC_PROXY_SHA_NONE.to_string()
        } else {
            st.get_active_manifest_sha256()
                .chars()
                .take(12)
                .collect::<String>()
        };
        let cache_tag: &str = if st.get_restored_from_cache() {
            DYNAMIC_PROXY_CACHE_TAG
        } else {
            ""
        };
        let defer_tag: &str = if st.get_pending_safe_boundary() {
            DYNAMIC_PROXY_DEFERRED_TAG
        } else {
            ""
        };
        format!(
            "State: {mode} | Channel: {ch} | Version: v{} | SHA-256: {sha_short}{cache_tag}{defer_tag}",
            st.get_active_release_seq()
        )
    };
    let detail_text = move || -> String {
        let st: HotUpdateLiveStatus = live_status_sig.get();
        if st.get_active_release_seq() > 0 {
            let short_sha: String = st
                .get_active_manifest_sha256()
                .chars()
                .take(12)
                .collect::<String>();
            let cache_note: &str = if st.get_restored_from_cache() {
                DYNAMIC_PROXY_CACHE_TAG
            } else {
                ""
            };
            return format!(
                "Active verified release v{} (sha256={short_sha}.., applied={}{cache_note})",
                st.get_active_release_seq(),
                st.get_applied_count()
            );
        }
        if !st.get_last_error().is_empty() {
            return st.get_last_error().clone();
        }
        if st.get_sse_live() {
            return DYNAMIC_PROXY_WAITING_RELEASE_MSG.to_string();
        }
        detail_sig.get()
    };
    let hub_slot: DynamicUpdateHub = hub;
    let ch_slot: String = ch_toggle;
    let cache_slot: Option<PathBuf> = cache_dir_opt;
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    let web_sse_btn: WebDynamicSseSlot = Rc::clone(&web_sse_slot);
    let connect_btn_slot = move || -> Vec<NodeId> {
        let is_conn: bool = live_status_sig.get().get_connected();
        let label: String = if is_conn {
            DYNAMIC_PROXY_BTN_DISCONNECT.to_string()
        } else {
            DYNAMIC_PROXY_BTN_CONNECT.to_string()
        };
        let hub_cb: DynamicUpdateHub = hub_slot.clone();
        let ch_cb: String = ch_slot.clone();
        let cache_cb: Option<PathBuf> = cache_slot.clone();
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        let sse_cb: WebDynamicSseSlot = Rc::clone(&web_sse_btn);
        let on_toggle_click = move |_: &Event| {
            if live_status_sig.get_untracked().get_connected() {
                #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
                if let Ok(mut guard) = sse_cb.try_borrow_mut()
                    && let Some((es, _)) = guard.take()
                {
                    es.close();
                }
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    let _: bool = GuestSdkHost::host_send_updater_command(
                        &GuestUpdaterCommand::DisconnectProxy,
                    );
                }
                hub_cb.disconnect_hot_updates();
                let _: bool = detail_sig.set(DYNAMIC_PROXY_DISCONNECTED_MSG.to_string());
                return;
            }
            let srv: String = server_sig.get_untracked();
            let prx: String = proxy_sig.get_untracked();
            let prx_opt: Option<String> = if prx.trim().is_empty() {
                None
            } else {
                Some(prx.trim().to_string())
            };
            let mut config_spec_primary: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
                srv,
                prx_opt.clone(),
                None,
                ch_cb.clone(),
                true,
                DEFAULT_POLL_FALLBACK_SECS,
            );
            let _: &mut HotUpdateProxyConfig = config_spec_primary.set_cache_dir(cache_cb.clone());
            #[cfg(not(target_arch = "wasm32"))]
            {
                let client_cfg: UpdateClientConfig = config_spec_primary.to_full_app_client_config(
                    DYNAMIC_PROXY_PROJECT.to_string(),
                    WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
                );
                match hub_cb.connect_hot_updates(client_cfg) {
                    Ok(()) => {
                        let _: bool = detail_sig.set(format!(
                            "{}/v1/projects/{DYNAMIC_PROXY_PROJECT}/channels/{ch_cb}/events",
                            config_spec_primary.get_server_url()
                        ));
                    }
                    Err(err) => {
                        let _: bool = detail_sig.set(err.to_string());
                    }
                }
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            {
                let web_base: String = config_spec_primary.effective_web_base_url();
                let events_url: String = format!(
                    "{web_base}/v1/projects/{DYNAMIC_PROXY_PROJECT}/channels/{ch_cb}/events?protocol={DYNAMIC_PROTOCOL_VERSION_V1}&abi={GUEST_APP_ABI_VERSION}&mode={WEB_OTA_MODE_QUERY}"
                );
                match EventSource::new(&events_url) {
                    Ok(es) => {
                        let hub_ev: DynamicUpdateHub = hub_cb.clone();
                        let cfg_ev: HotUpdateProxyConfig = config_spec_primary.clone();
                        let on_release: Closure<dyn FnMut(MessageEvent)> =
                            Closure::new(move |_: MessageEvent| {
                                spawn_web_hot_update_pull(
                                    hub_ev.clone(),
                                    cfg_ev.clone(),
                                    detail_sig,
                                );
                            });
                        let _: Result<(), JsValue> = es.add_event_listener_with_callback(
                            SSE_EVENT_RELEASE_ACTIVATED,
                            on_release.as_ref().unchecked_ref(),
                        );
                        if let Ok(mut guard) = sse_cb.try_borrow_mut() {
                            if let Some((prev_es, _)) = guard.take() {
                                prev_es.close();
                            }
                            *guard = Some((es, on_release));
                        }
                        let mut st: HotUpdateLiveStatus = live_status_sig.get_untracked();
                        let _: &mut HotUpdateLiveStatus = st
                            .set_connected(true)
                            .set_sse_live(true)
                            .set_server_url(config_spec_primary.get_server_url().clone())
                            .set_proxy_url(prx_opt.unwrap_or_default())
                            .set_channel(ch_cb.clone())
                            .set_last_error(String::new());
                        hub_cb.update_hot_update_status(st);
                        let _: bool =
                            detail_sig.set(format!("{WEB_OTA_SSE_CONNECTED_PREFIX} {events_url}"));
                        spawn_web_hot_update_pull(hub_cb.clone(), config_spec_primary, detail_sig);
                    }
                    Err(err) => {
                        let _: bool = detail_sig.set(format!("{WEB_OTA_SSE_ERR_PREFIX} {err:?}"));
                    }
                }
            }
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            {
                let _: bool =
                    GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::ConnectProxy {
                        server_url: config_spec_primary.get_server_url().clone(),
                        proxy_url: prx_opt.unwrap_or_default(),
                        channel: ch_cb.clone(),
                    });
                let _: bool = detail_sig.set(format!(
                    "{}/v1/projects/{DYNAMIC_PROXY_PROJECT}/channels/{ch_cb}/events",
                    config_spec_primary.get_server_url()
                ));
            }
        };
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let live_geo: ThemeGeometry = live_tok.get_geometry();
        let slot_h: f32 = (live_geo.get_control_md() - 2.0 * CONTROL_INSET).max(24.0);
        let slot_r: f32 = ThemeTokens::concentric_radius(live_geo.get_radius_md(), CONTROL_INSET);
        let slot_btn_st: Style = style! {
            Height::Size(Length::Number(slot_h))
            Paint::Radius(Length::Number(slot_r))
        };
        let node_id: NodeId = view! {
            EuvButton {
                label: label
                tokens: live_tok
                small()
                style: slot_btn_st
                on_click: on_toggle_click
            }
        };
        vec![node_id]
    };
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
        Layout::Overflow(Overflow::Hidden)
    };
    let row_style: Style = style! {
        Flex::Shrink(FlexFactor::None)
        Flex::AlignItems(AlignItems::Center)
    };
    let live_slot_label_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_muted_foreground())
    };
    let live_slot_box_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_SM))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
    };
    let live_slot_text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Color(palette.get_foreground())
    };
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_SM))
        Space::Gap(Length::Number(SPACE_XS))
        Paint::Background(palette.get_muted())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
    };
    let text_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_foreground())
    };
    let text_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    view! {
        EuvCard {
            title: DYNAMIC_PROXY_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: DYNAMIC_PROXY_CARD_SUB
            column {
                style: column_style
                text {
                    style: live_slot_label_style
                    { DYNAMIC_PROXY_LIVE_SLOT_LABEL }
                }
                slot {
                    id: SLOT_PROMO_BANNER
                    column {
                        style: live_slot_box_style
                        text {
                            style: live_slot_text_style
                            { DYNAMIC_SLOT_BANNER_FALLBACK }
                        }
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
                EuvInput {
                    value: server_sig
                    placeholder: DYNAMIC_PROXY_SERVER_PLACEHOLDER
                    trailing: view! {
                        row {
                            style: row_style
                            bind_children: connect_btn_slot
                        }
                    }
                    tokens: tokens
                }
                EuvInput {
                    value: proxy_sig
                    placeholder: DYNAMIC_PROXY_URL_PLACEHOLDER
                    trailing: view! {
                        EuvButton {
                            label: DYNAMIC_PROXY_BTN_PULL.to_string()
                            tokens: tokens
                            secondary()
                            small()
                            on_click: on_pull_now
                        }
                    }
                    tokens: tokens
                }
                EuvActionRow {
                    EuvButton {
                        label: DYNAMIC_PROXY_BTN_ROLLBACK.to_string()
                        tokens: tokens
                        outline()
                        on_click: on_rollback_hot
                    }
                }
            }
        }
    }
}

/// Mounts the interactive AI Dynamic UI Renderer Studio card exercising `EuvAiDynamicUi` across four live presets.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted studio card node.
pub(crate) fn mount_ai_dynamic_studio_card(tokens: ThemeTokens) -> NodeId {
    let preset_sig: Signal<usize> = Signal::new(0);
    let json_sig: Signal<String> = Signal::new(AI_STUDIO_PRESET_TODO_JSON.to_string());
    let stream_stage_sig: Signal<usize> = Signal::new(4);
    let host_log_sig: Signal<String> = Signal::new(AI_STUDIO_HOST_IDLE.to_string());
    let preset_options: Vec<String> = vec![
        AI_STUDIO_PRESET_TODO_LABEL.to_string(),
        AI_STUDIO_PRESET_DASHBOARD_LABEL.to_string(),
        AI_STUDIO_PRESET_WORKSPACE_LABEL.to_string(),
        AI_STUDIO_PRESET_STREAM_LABEL.to_string(),
        AI_STUDIO_PRESET_GAME_LABEL.to_string(),
        AI_STUDIO_PRESET_SCENE3D_LABEL.to_string(),
    ];
    let (preset_sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let idx: usize = preset_sig.get();
            let target_json: &str = match idx {
                0 => AI_STUDIO_PRESET_TODO_JSON,
                1 => AI_STUDIO_PRESET_DASHBOARD_JSON,
                2 => AI_STUDIO_PRESET_WORKSPACE_JSON,
                3 => AI_STUDIO_PRESET_STREAM_JSON,
                4 => AI_STUDIO_PRESET_GAME_OPENUI,
                _ => AI_STUDIO_PRESET_SCENE3D_OPENUI,
            };
            let _: bool = stream_stage_sig.set_if_changed(4);
            let _: bool = json_sig.set_if_changed(target_json.to_string());
        })
    });
    let apply_stream_stage = move |stage: usize| {
        let full: &str = AI_STUDIO_PRESET_STREAM_JSON;
        let clamped: usize = stage.clamp(1, 4);
        let _: bool = stream_stage_sig.set(clamped);
        if clamped >= 4 {
            let _: bool = json_sig.set(full.to_string());
            return;
        }
        let target_bytes: usize = (full.len() * (clamped + 1)) / 5;
        let mut safe_cut: usize = target_bytes.min(full.len());
        while safe_cut > 0 && !full.is_char_boundary(safe_cut) {
            safe_cut -= 1;
        }
        let _: bool = json_sig.set(full[..safe_cut].to_string());
    };
    let on_simulate = move |_: &Event| {
        let _: bool = preset_sig.set_if_changed(3);
        apply_stream_stage(1);
    };
    let on_next_chunk = move |_: &Event| {
        let next_stage: usize = (stream_stage_sig.get_untracked() + 1).min(4);
        apply_stream_stage(next_stage);
    };
    let on_complete = move |_: &Event| {
        apply_stream_stage(4);
    };
    let validator_slot = move || -> Vec<NodeId> {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let raw: String = json_sig.get();
        let (label, tone): (&str, EuvTone) = if AiDynamicSpec::parse(&raw).is_ok() {
            (AI_STUDIO_STATUS_VALID, EuvTone::Success)
        } else if AiDynamicSpec::parse_streaming(&raw).is_some() {
            (AI_STUDIO_STATUS_STREAMING, EuvTone::Primary)
        } else {
            (AI_STUDIO_STATUS_ERROR, EuvTone::Destructive)
        };
        vec![view! {
            EuvBadge {
                label: label.to_string()
                tone: tone
                tokens: live
            }
        }]
    };
    let editor_slot = move || -> Vec<NodeId> {
        if preset_sig.get() != 3 {
            return Vec::new();
        }
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let lbl_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pal.get_muted_foreground())
        };
        let editor_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(132.0))
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
        };
        let box_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        vec![view! {
            column {
                style: box_st
                EuvActionRow {
                    EuvButton {
                        label: AI_STUDIO_BTN_SIMULATE_STREAM.to_string()
                        tokens: live
                        small()
                        on_click: on_simulate
                    }
                    EuvButton {
                        label: AI_STUDIO_BTN_NEXT_CHUNK.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_next_chunk
                    }
                    EuvButton {
                        label: AI_STUDIO_BTN_COMPLETE_STREAM.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_complete
                    }
                }
                text {
                    style: lbl_st
                    { AI_STUDIO_EDITOR_LABEL }
                }
                EuvTextarea {
                    value: json_sig
                    placeholder: AI_STUDIO_JSON_PLACEHOLDER.to_string()
                    tokens: live
                    style: editor_st
                }
            }
        }]
    };
    let host_readout = move || -> String { host_log_sig.get() };
    let dynamic_surface: NodeId = EuvAiDynamicUi::from_json_signal(json_sig, tokens)
        .streaming_mode(true)
        .on_host_event(move |ev: AiDynamicHostEvent| {
            let msg: String = match ev {
                AiDynamicHostEvent::EmitAction { action, payload } => {
                    format!("Host Bridge: EmitAction({action}) payload={payload}")
                }
                AiDynamicHostEvent::OpenWebView { url, title } => {
                    format!("Host Bridge: OpenWebView({title}) -> {url}")
                }
                AiDynamicHostEvent::CloseWebView => AI_STUDIO_HOST_CLOSED.to_string(),
                AiDynamicHostEvent::CopyText { text } => {
                    format!("Host Bridge: CopyText({text})")
                }
                AiDynamicHostEvent::PlaySound { cue, volume, .. } => {
                    format!("Host Bridge: PlaySound({cue}, vol={volume:.2})")
                }
                AiDynamicHostEvent::PlayTone {
                    freq_hz,
                    duration_ms,
                    ..
                } => {
                    format!("Host Bridge: PlayTone({freq_hz:.0}Hz, {duration_ms}ms)")
                }
                AiDynamicHostEvent::SendPrompt { prompt } => {
                    format!("Host Bridge: SendPrompt({prompt})")
                }
                AiDynamicHostEvent::SendNotification { title, body } => {
                    let mut svc: PlatformServiceHub =
                        PlatformServiceHub::new(Context::current_platform());
                    let mut notif: SystemNotification = SystemNotification::new(
                        SHOWCASE_DYNAMIC_NOTIF_ID.to_string(),
                        title.clone(),
                        body.clone(),
                    );
                    let _: &mut SystemNotification =
                        notif.set_target_route(SHOWCASE_DYNAMIC_NOTIF_TARGET.to_string());
                    svc.send_notification(notif);
                    format!("Host Bridge: SendNotification({title}: {body})")
                }
                AiDynamicHostEvent::Haptic { style } => {
                    format!("Host Bridge: Haptic({style})")
                }
                AiDynamicHostEvent::RequestPermission {
                    permission,
                    rationale,
                } => {
                    format!("Host Bridge: RequestPermission({permission}) {rationale}")
                }
                AiDynamicHostEvent::HttpFetch {
                    method,
                    url,
                    target_key,
                    ..
                } => {
                    format!("Host Bridge: HttpFetch({method} {url} -> {target_key})")
                }
            };
            let _: bool = host_log_sig.set(msg);
        })
        .mount();
    let toolbar_row_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let badge_host_st: Style = style! {
        Width::Size(Length::FitContent)
        Flex::AlignItems(AlignItems::Center)
    };
    let editor_host_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
    };
    let body_col_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let host_log_st = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(pal.get_muted())
            Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_sm()))
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(pal.get_muted_foreground())
        }
    };
    let card_node: NodeId = view! {
        EuvCard {
            title: AI_STUDIO_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: AI_STUDIO_CARD_SUB
            column {
                style: body_col_st
                row {
                    style: toolbar_row_st
                    EuvSegmented {
                        options: preset_options
                        selected: preset_sig
                        tokens: tokens
                    }
                    row {
                        style: badge_host_st
                        bind_children: validator_slot
                    }
                }
                column {
                    style: editor_host_st
                    bind_children: editor_slot
                }
                { dynamic_surface }
                text {
                    bind_style: host_log_st
                    { host_readout }
                }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().mutate(move |tree: &mut SceneTree| {
        tree.attach_scope(card_node, preset_sync_scope);
    });
    card_node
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
pub(crate) fn mount_dynamic_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    state.ensure_wasm_registry_loaded();
    let ai_studio_card: NodeId = mount_ai_dynamic_studio_card(tokens);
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
            { ai_studio_card }
            { proxy_card }
            { slots_grid }
            { wasm_grid }
            { fault_card }
        }
    }
}
