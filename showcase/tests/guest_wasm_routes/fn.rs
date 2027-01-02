use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn resolve_real_guest_wasm_v1_bytes() -> Option<Vec<u8>> {
    let required: bool = env::var("EUV_REQUIRE_REAL_GUEST_WASM")
        .ok()
        .is_some_and(|val: String| val.trim() == "1");
    let v1_path: String = match env::var("EUV_REAL_GUEST_WASM_V1") {
        Ok(path_val) if !path_val.trim().is_empty() => path_val,
        _ => {
            assert!(
                !required,
                "EUV_REQUIRE_REAL_GUEST_WASM=1 requires EUV_REAL_GUEST_WASM_V1 to point to a compiled showcase guest .wasm binary"
            );
            return None;
        }
    };
    let bytes: Vec<u8> = fs::read(&v1_path).expect("read real compiled guest v1 wasm");
    assert!(
        bytes.starts_with(b"\0asm"),
        "EUV_REAL_GUEST_WASM_V1 at {v1_path} must start with WebAssembly magic header"
    );
    Some(bytes)
}

#[cfg(not(target_arch = "wasm32"))]
fn all_thirty_showcase_routes() -> [&'static str; 30] {
    [
        ROUTE_OVERVIEW,
        ROUTE_MARKDOWN,
        ROUTE_REACTIVE,
        ROUTE_RENDER,
        ROUTE_WINDOW,
        ROUTE_FORMS,
        ROUTE_THEMES,
        ROUTE_DATA,
        ROUTE_GAME,
        ROUTE_BLENDER,
        ROUTE_WATER,
        ROUTE_MEDIA,
        ROUTE_LAB,
        ROUTE_CONTROLS,
        ROUTE_DISPLAY,
        ROUTE_MERMAID,
        ROUTE_SYSTEM,
        ROUTE_AUTOMATION,
        ROUTE_OVERLAYS,
        ROUTE_DYNAMIC,
        ROUTE_DYNAMIC_PANEL,
        ROUTE_PROMO_LIVE,
        ROUTE_SETTINGS,
        ROUTE_AI_STUDIO,
        ROUTE_KIT_GALLERY,
        ROUTE_ERROR_BOUNDARY,
        ROUTE_A11Y,
        ROUTE_CHARTS,
        ROUTE_STRESS,
        ROUTE_GAME_3D,
    ]
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn real_guest_wasm_all_30_routes_isolated_within_fuel_and_memory_budgets() {
    let Some(v1_bytes) = resolve_real_guest_wasm_v1_bytes() else {
        return;
    };
    let empty_quarantine: HashSet<String> = HashSet::new();
    let default_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let staged: StagedGuestModule = StagedGuestModule::compile(
        v1_bytes,
        "0.99.1".to_string(),
        None,
        None,
        None,
        &empty_quarantine,
        &default_cfg,
    )
    .expect("compile real guest wasm once");
    let max_call_budget: u64 = default_cfg
        .get_init_fuel()
        .max(default_cfg.get_event_fuel())
        .max(default_cfg.get_tick_fuel())
        .max(default_cfg.get_render_fuel());
    let mem_budget_bytes: usize = 192 * 1024 * 1024;
    let init_payload: GuestHostInit = GuestHostInit::default();
    let routes: [&str; 30] = all_thirty_showcase_routes();
    let mut failures: Vec<String> = Vec::new();
    for route in routes {
        let mut rt: GuestAppRuntime = GuestAppRuntime::instantiate(
            &staged,
            default_cfg.clone(),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("instantiate real guest runtime");
        if let Err(err) = rt.init(&init_payload) {
            failures.push(format!("{route}: init failed: {err}"));
            continue;
        }
        let init_tele: GuestCallTelemetry = rt.telemetry();
        if init_tele.get_last_fuel_used().saturating_mul(100)
            > init_tele.get_last_fuel_budget().saturating_mul(85)
        {
            failures.push(format!(
                "{route}: init fuel {} exceeded 85% of budget {}",
                init_tele.get_last_fuel_used(),
                init_tele.get_last_fuel_budget()
            ));
            continue;
        }
        let nav_ev: GuestHostEvent = GuestHostEvent::Custom {
            channel: GUEST_CHANNEL_NAVIGATE.to_string(),
            payload: route.as_bytes().to_vec(),
        };
        if let Err(err) = rt.handle_event(&nav_ev) {
            failures.push(format!("{route}: handle_event failed: {err}"));
            continue;
        }
        let nav_tele: GuestCallTelemetry = rt.telemetry();
        if nav_tele.get_last_fuel_used().saturating_mul(100)
            > nav_tele.get_last_fuel_budget().saturating_mul(85)
        {
            failures.push(format!(
                "{route}: handle_event fuel {} exceeded 85% of budget {}",
                nav_tele.get_last_fuel_used(),
                nav_tele.get_last_fuel_budget()
            ));
            continue;
        }
        let mut dl: DisplayList = DisplayList::default();
        let mut route_failed: bool = false;
        for frame_idx in 0..8usize {
            let now_ns: u64 = ((frame_idx as u64) + 1) * 16_666_667;
            if let Err(err) = rt.tick(now_ns, 16_666_667) {
                failures.push(format!("{route} (frame {frame_idx} tick): {err}"));
                route_failed = true;
                break;
            }
            let tick_tele: GuestCallTelemetry = rt.telemetry();
            if tick_tele.get_last_fuel_used().saturating_mul(100)
                > tick_tele.get_last_fuel_budget().saturating_mul(85)
            {
                failures.push(format!(
                    "{route} (frame {frame_idx} tick): fuel {} exceeded 85% of budget {}",
                    tick_tele.get_last_fuel_used(),
                    tick_tele.get_last_fuel_budget()
                ));
                route_failed = true;
                break;
            }
            if let Err(err) = rt.render_into(Size::new(1280.0, 800.0), 2.0, &mut dl) {
                failures.push(format!("{route} (frame {frame_idx} render): {err}"));
                route_failed = true;
                break;
            }
            let render_tele: GuestCallTelemetry = rt.telemetry();
            if render_tele.get_last_fuel_used().saturating_mul(100)
                > render_tele.get_last_fuel_budget().saturating_mul(85)
            {
                failures.push(format!(
                    "{route} (frame {frame_idx} render): fuel {} exceeded 85% of budget {}",
                    render_tele.get_last_fuel_used(),
                    render_tele.get_last_fuel_budget()
                ));
                route_failed = true;
                break;
            }
        }
        if route_failed {
            continue;
        }
        if dl.get_commands().is_empty() {
            failures.push(format!("{route}: rendered empty DisplayList"));
            continue;
        }
        let final_tele: GuestCallTelemetry = rt.telemetry();
        if final_tele.get_peak_fuel_used().saturating_mul(100) > max_call_budget.saturating_mul(85)
        {
            failures.push(format!(
                "{route}: peak fuel {} exceeded 85% of max call budget {max_call_budget}",
                final_tele.get_peak_fuel_used()
            ));
        }
        if final_tele.get_peak_linear_memory_bytes() > mem_budget_bytes {
            failures.push(format!(
                "{route}: peak linear memory {} exceeded 192 MiB ({mem_budget_bytes})",
                final_tele.get_peak_linear_memory_bytes()
            ));
        }
        if final_tele.get_linear_memory_bytes() > final_tele.get_memory_limit_bytes() {
            failures.push(format!(
                "{route}: linear memory {} exceeded configured limit {}",
                final_tele.get_linear_memory_bytes(),
                final_tele.get_memory_limit_bytes()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "real guest WASM isolated 30-route sweep failed:\n{}",
        failures.join("\n")
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn real_guest_wasm_sequential_30_route_soak_bounded_memory() {
    let Some(v1_bytes) = resolve_real_guest_wasm_v1_bytes() else {
        return;
    };
    let empty_quarantine: HashSet<String> = HashSet::new();
    let default_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let staged: StagedGuestModule = StagedGuestModule::compile(
        v1_bytes,
        "0.99.1".to_string(),
        None,
        None,
        None,
        &empty_quarantine,
        &default_cfg,
    )
    .expect("compile real guest wasm once for soak");
    let soak_mem_budget_bytes: usize = 224 * 1024 * 1024;
    let init_payload: GuestHostInit = GuestHostInit::default();
    let mut rt: GuestAppRuntime = GuestAppRuntime::instantiate(
        &staged,
        default_cfg.clone(),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("instantiate long-lived guest runtime");
    rt.init(&init_payload)
        .expect("init long-lived guest runtime");
    let mut dl: DisplayList = DisplayList::default();
    let mut tick_counter: u64 = 0;
    for route in all_thirty_showcase_routes() {
        let nav_ev: GuestHostEvent = GuestHostEvent::Custom {
            channel: GUEST_CHANNEL_NAVIGATE.to_string(),
            payload: route.as_bytes().to_vec(),
        };
        let _: u32 = rt
            .handle_event(&nav_ev)
            .unwrap_or_else(|err: GuestRuntimeError| panic!("{route}: handle_event failed: {err}"));
        for _ in 0..4usize {
            tick_counter += 1;
            let now_ns: u64 = tick_counter * 16_666_667;
            let _: GuestTickOutcome = rt
                .tick(now_ns, 16_666_667)
                .unwrap_or_else(|err: GuestRuntimeError| panic!("{route}: tick failed: {err}"));
            let _: bool = rt
                .render_into(Size::new(1280.0, 800.0), 2.0, &mut dl)
                .unwrap_or_else(|err: GuestRuntimeError| panic!("{route}: render failed: {err}"));
        }
        assert!(
            !dl.get_commands().is_empty(),
            "{route}: sequential soak rendered empty DisplayList"
        );
        let tele: GuestCallTelemetry = rt.telemetry();
        assert!(
            tele.get_linear_memory_bytes() <= soak_mem_budget_bytes,
            "{route}: soak linear memory {} exceeded 224 MiB ({soak_mem_budget_bytes})",
            tele.get_linear_memory_bytes()
        );
        assert!(
            tele.get_peak_linear_memory_bytes() <= soak_mem_budget_bytes,
            "{route}: soak peak linear memory {} exceeded 224 MiB ({soak_mem_budget_bytes})",
            tele.get_peak_linear_memory_bytes()
        );
    }
    let envelope: GuestSwapEnvelope = rt
        .snapshot_state()
        .expect("snapshot guest state after 30-route soak");
    let mut restored_rt: GuestAppRuntime =
        GuestAppRuntime::instantiate(&staged, default_cfg, Box::new(NoopGuestHostBridge::new()))
            .expect("instantiate restored guest runtime");
    restored_rt
        .init(&init_payload)
        .expect("init restored guest runtime");
    restored_rt
        .restore_state(&envelope)
        .expect("restore guest state envelope");
    restored_rt.reset_peak_telemetry();
    let mut restored_dl: DisplayList = DisplayList::default();
    for step in 1..=2u64 {
        let _: GuestTickOutcome = restored_rt
            .tick(step * 16_666_667, 16_666_667)
            .expect("restored guest tick");
        let _: bool = restored_rt
            .render_into(Size::new(1280.0, 800.0), 2.0, &mut restored_dl)
            .expect("restored guest render");
    }
    assert!(!restored_dl.get_commands().is_empty());
    let restored_tele: GuestCallTelemetry = restored_rt.telemetry();
    assert!(restored_tele.get_peak_linear_memory_bytes() <= soak_mem_budget_bytes);
}
