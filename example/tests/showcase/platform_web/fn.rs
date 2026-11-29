use super::*;

#[test]
fn normalize_web_hash_route_handles_edge_cases_and_dynamic_routes() {
    reset_reactive_runtime();
    assert_eq!(normalize_web_hash_route(""), ROUTE_OVERVIEW);
    assert_eq!(normalize_web_hash_route("#"), ROUTE_OVERVIEW);
    assert_eq!(normalize_web_hash_route("#/"), ROUTE_OVERVIEW);
    assert_eq!(normalize_web_hash_route("   ###///  "), ROUTE_OVERVIEW);
    assert_eq!(normalize_web_hash_route("#/charts"), ROUTE_CHARTS);
    assert_eq!(normalize_web_hash_route("#/charts?x=1&y=2"), ROUTE_CHARTS);
    assert_eq!(normalize_web_hash_route("#/charts#legend"), ROUTE_CHARTS);
    assert_eq!(normalize_web_hash_route("#///charts///"), ROUTE_CHARTS);
    assert_eq!(normalize_web_hash_route("charts"), ROUTE_CHARTS);
    assert_eq!(
        normalize_web_hash_route("#/settings?tab=perf"),
        ROUTE_SETTINGS
    );
    assert_eq!(normalize_web_hash_route("#/unknown"), ROUTE_OVERVIEW);
    assert_eq!(
        normalize_web_hash_route("#/unknown/nested?q=1"),
        ROUTE_OVERVIEW
    );
    let hub: DynamicUpdateHub = DynamicUpdateHub::new();
    let mut update: DynamicPageUpdate = DynamicPageUpdate::new(
        ROUTE_PROMO_LIVE.to_string(),
        "Promo Live".to_string(),
        1,
        DynamicNodeSpec::text("live".to_string()),
    );
    let _: &mut DynamicPageUpdate = update.sign();
    let _: u64 = hub.apply_page(update).unwrap();
    assert_eq!(
        resolve_web_hash_route("#/promo-live?utm=nav", Some(&hub)),
        ROUTE_PROMO_LIVE
    );
    assert_eq!(
        resolve_web_hash_route("#/still-unknown", Some(&hub)),
        ROUTE_OVERVIEW
    );
    reset_reactive_runtime();
}

fn push_showcase_route_entry(
    state: &ShowcaseState,
    history_stack: &mut Vec<String>,
    history_idx: &mut usize,
    target: &str,
    app_ref: &mut App,
) -> u64 {
    let _: bool = state.get_route().set_if_changed(target.to_string());
    history_stack.truncate(*history_idx + 1);
    history_stack.push(format!("#{target}"));
    *history_idx = history_stack.len() - 1;
    app_ref.step_frame().unwrap().get_frame_hash()
}

#[test]
fn showcase_history_back_forward_updates_ui_and_clears_overlays_and_fullscreen() {
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let frame_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_home.get_frame_hash(), 0);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    let mut history_stack: Vec<String> = vec![String::new()];
    let mut history_idx: usize = 0;
    let hash_charts: u64 = push_showcase_route_entry(
        &state,
        &mut history_stack,
        &mut history_idx,
        ROUTE_CHARTS,
        &mut app,
    );
    let hash_themes: u64 = push_showcase_route_entry(
        &state,
        &mut history_stack,
        &mut history_idx,
        ROUTE_THEMES,
        &mut app,
    );
    let hash_overlays: u64 = push_showcase_route_entry(
        &state,
        &mut history_stack,
        &mut history_idx,
        ROUTE_OVERLAYS,
        &mut app,
    );
    assert_ne!(hash_charts, hash_themes);
    assert_ne!(hash_themes, hash_overlays);
    assert_eq!(history_stack.len(), 4);
    let _: bool = state.get_cmd_palette_open().set_if_changed(true);
    let _: bool = state.get_modal_open().set_if_changed(true);
    enter_fullscreen();
    app.set_immersive_fullscreen(true);
    assert!(is_fullscreen_active());
    assert!(app.is_immersive_fullscreen());
    history_idx -= 1;
    let back_1: String =
        apply_showcase_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(back_1, ROUTE_THEMES);
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
    assert!(!state.get_cmd_palette_open().get_untracked());
    assert!(!is_fullscreen_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(history_stack.len(), 4);
    let frame_back_themes: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_back_themes.get_frame_hash(), 0);
    assert_ne!(frame_back_themes.get_frame_hash(), hash_overlays);
    history_idx -= 1;
    let back_2: String =
        apply_showcase_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(back_2, ROUTE_CHARTS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_CHARTS);
    let frame_back_charts: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_back_charts.get_frame_hash(),
        frame_back_themes.get_frame_hash()
    );
    history_idx -= 1;
    let back_3: String =
        apply_showcase_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(back_3, ROUTE_OVERVIEW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    let frame_back_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_back_home.get_frame_hash(),
        frame_back_charts.get_frame_hash()
    );
    history_idx += 1;
    let fwd_1: String = apply_showcase_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(fwd_1, ROUTE_CHARTS);
    let frame_fwd_charts: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_fwd_charts.get_frame_hash(),
        frame_back_home.get_frame_hash()
    );
    history_idx += 1;
    let fwd_2: String = apply_showcase_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(fwd_2, ROUTE_THEMES);
    let frame_fwd_themes: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_fwd_themes.get_frame_hash(),
        frame_fwd_charts.get_frame_hash()
    );
    reset_reactive_runtime();
}

#[test]
fn web_keyboard_modifier_text_input_gating_respects_ctrl_meta_and_ime() {
    let none: Modifiers = Modifiers::default();
    let shift: Modifiers = Modifiers::new(true, false, false, false);
    let ctrl: Modifiers = Modifiers::new(false, true, false, false);
    let meta: Modifiers = Modifiers::new(false, false, false, true);
    assert!(web_should_dispatch_text_input(false, none, "a"));
    assert!(web_should_dispatch_text_input(false, shift, "A"));
    assert!(!web_should_dispatch_text_input(false, ctrl, "c"));
    assert!(!web_should_dispatch_text_input(false, meta, "k"));
    assert!(!web_should_dispatch_text_input(false, ctrl, "a"));
    assert!(!web_should_dispatch_text_input(false, meta, "v"));
    assert!(!web_should_dispatch_text_input(true, none, "a"));
    assert!(!web_should_dispatch_text_input(false, none, "Enter"));
}
