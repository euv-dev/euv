#!/usr/bin/env python3
"""Verify real Showcase, shared UI, automation and Agent library tests in parallel."""
from __future__ import annotations

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
WORKSPACES = {
    "showcase": ("cli-fast", ("euv-showcase", "euv-ui", "euv-automation")),
    "agent": ("fast", ("euv-agent-app",)),
}
# Exact libtest names, never substring filters. Matrix adds to quick; full runs all.
QUICK = {
    "euv_agent_app": (
        "tests::i18n::r#fn::live_ui_locale_switch_updates_shell_sidebar_and_settings_without_restart",
        "tests::ui_anomaly::r#fn::composer_toolbar_controls_render_in_one_row_with_unified_visual_spec",
        "tests::ui_anomaly::r#fn::send_dispatch_queue_interrupt_and_regenerate_message_work_deterministically",
        "tests::ux_duo_voice_call::r#fn::composer_configure_model_first_click_opens_models_modal_and_cycles_when_multiple",
        "tests::ux_duo_voice_call::r#fn::keyboard_dismiss_bottom_clearance_is_monotonic_without_upward_flash",
        "tests::ux_parity::r#fn::composer_more_tray_defaults_collapsed_and_preserves_secondary_actions",
        "tests::ux_parity::r#fn::drawer_drag_expand_collapse_and_cancel_gestures",
        "tests::ux_parity::r#fn::mobile_ultra_narrow_phone_omits_bottom_navigation_without_anomalies",
        "tests::ux_parity::r#fn::topbar_icon_buttons_and_theme_toggle_zero_remount_parity",
        "tests::ui_anomaly::r#fn::headless_smoke_renders_deterministic_frame_hash",
        "tests::ui_anomaly::r#fn::hovering_overlay_tabs_and_surfaces_keeps_backdrop_mask_pixels_invariant",
        "tests::ux_parity::r#fn::system_back_covers_all_overlay_sheet_inspector_and_mobile_pane_tiers",
        "tests::ux_duo_voice_call::r#fn::staged_attachment_remove_controls_are_named_and_keyboard_operable",
        "tests::ux_duo_voice_call::r#fn::voice_model_download_ignores_repeated_pointer_activation_while_busy",
        "tests::ux_duo_voice_call::r#fn::voice_model_download_failure_allows_retry_and_success_hides_control",
        "tests::ux_duo_voice_call::r#fn::voice_model_download_batch_waits_for_every_worker_and_ignores_stale_generation",
        "tests::ux_duo_voice_call::r#fn::dropped_voice_download_worker_releases_busy_and_preserves_other_workers",
        "tests::wave9::r#fn::wave9_navigation_settings_models_real_interaction_smoke",
        "tests::chat_ux_topology::r#fn::mounted_topology_tracks_real_subagent_streams_swarm_a2a_and_trailing_calls",
    ),
    "euv_showcase": (
        "tests::showcase::components::r#fn::controls_page_interactions_switch_tabs_loading_and_steps",
        "tests::showcase::components::r#fn::forms_page_interactions_toggle_switch_pin_and_validation",
        "tests::showcase::e2e::r#fn::narrow_desktop_keeps_both_navigation_bars_interactive_while_scrolling",
        "tests::showcase::e2e::r#fn::showcase_topbar_palette_dropdown_and_settings_scheme_dropdown_pass_auditor",
        "tests::showcase::platform_web::r#fn::viewport_resize_flushes_effects_and_signals_redraw_immediately_without_input",
        "tests::showcase::platform_web::r#fn::command_palette_search_surround_matches_modal_in_light_and_dark",
        "tests::showcase::platform_web::r#fn::web_keyboard_modifier_text_input_gating_respects_ctrl_meta_and_ime",
        "tests::showcase::components::r#fn::data_page_interactions_sort_datatable_and_scroll_100k_virtual_list",
        "tests::showcase::e2e::r#fn::showcase_bottom_nav_resize_zero_pill_drift_and_page_scroll_chaining",
        "tests::showcase::e2e::r#fn::theme_toggle_and_scheme_cycle_preserve_scroll_and_do_not_remount_pages",
        "tests::showcase::e2e::r#fn::twitter_bottom_nav_swipe_routing_live_fps_drawer_drag_and_dropdown_width_work",
        "tests::showcase::platform_web::r#fn::showcase_history_back_forward_updates_ui_and_clears_overlays_and_fullscreen",
        "tests::showcase::e2e::r#fn::compact_route_menu_theme_scroll_focus_and_resize_regression_flow",
        "tests::fullscreen_verification::r#fn::fullscreen_enter_realistic_close_and_os_parity_across_routes_normal_and_reduced_motion",
        "tests::showcase::fullscreen_parity::r#fn::all_showcase_fullscreen_pages_share_unified_icon_only_buttons_across_themes_and_viewports",
        "tests::error_boundary::r#fn::showcase_updater_phases_actions_topbar_click_and_fallback_route",
    ),
    "euv_ui": (
        "tests::chrome_policy::r#fn::router_route_switch_clears_text_input_focus_and_hides_ime",
        "tests::components::r#fn::compact_desktop_routes_glide_vertically_without_sliding",
        "tests::forms_kit::r#fn::all_34_themes_enforce_wcag_contrast_and_hover_invariance_across_forms_kit",
        "tests::forms_kit::r#fn::disabled_suggestion_panels_are_hidden_and_not_focusable_with_initial_matches",
        "tests::forms_kit::r#fn::disabled_autocomplete_and_mention_are_skipped_by_tab_focus",
        "tests::forms_kit::r#fn::select_and_dropdown_arrow_navigation_keeps_scrollable_parent_stationary",
        "tests::layout_data_kit::r#fn::stat_grid_constrains_card_content_and_reflows_on_resize",
        "tests::markdown_fixes::r#fn::input_and_textarea_keep_semantic_focus_ring_and_stable_border_on_focus_click_hover",
        "tests::markdown_fixes::r#fn::markdown_and_streaming_md_mixed_cjk_english_symbols_and_emoji_never_overlap",
        "tests::round2_button::r#fn::reactive_disabled_updates_activation_focus_and_accessibility",
        "tests::theme::r#fn::all_thirty_four_palettes_pass_wcag_contrast_and_share_canonical_geometry",
        "tests::touch_selection_ui_consistency::r#fn::focused_caret_tracks_live_scheme_and_mode_without_remount",
        "tests::theme::r#fn::interaction_roles_unify_hover_press_active_across_all_34_themes_without_border_mutation",
        "tests::fullscreen_btn::r#fn::fullscreen_button_colors_are_wcag_compliant_and_hover_invariant_across_all_34_themes",
        "tests::theme::r#fn::kitchen_sink_scene_tree_wcag_contrast_and_invariance_across_switches_and_triggers",
        "tests::cross_component_consistency::r#fn::combobox_external_selection_updates_active_visible_option",
        "tests::cross_component_consistency::r#fn::combobox_trigger_pointer_activation_from_focused_input_closes_without_reopening",
        "tests::cross_component_consistency::r#fn::combobox_option_hover_does_not_keep_popup_open_after_tab_blur",
        "tests::cross_component_consistency::r#fn::combobox_option_pointer_release_selects_after_input_blur",
        "tests::cross_component_consistency::r#fn::combobox_pointer_cancel_does_not_select_and_later_tab_blur_closes",
        "tests::cross_component_consistency::r#fn::combobox_escape_from_pointer_focused_option_closes_without_selecting",
        "tests::cross_component_consistency::r#fn::combobox_mixed_pointer_and_keyboard_filter_navigation_selects_visible_option",
        "tests::cross_component_consistency::r#fn::combobox_trigger_and_popup_follow_live_theme_without_geometry_drift",
        "tests::cross_component_consistency::r#fn::date_picker_trigger_and_calendar_follow_live_theme_without_geometry_drift",
        "tests::cross_component_consistency::r#fn::disabled_text_inputs_are_skipped_by_tab_and_reject_pointer_text_and_keys",
        "tests::cross_component_consistency::r#fn::dropdown_keyboard_open_navigate_select_and_escape_match_pointer_state",
        "tests::cross_component_consistency::r#fn::field_labels_and_static_errors_follow_live_theme_without_geometry_drift",
        "tests::cross_component_consistency::r#fn::floating_menus_keep_logical_geometry_across_narrow_resize_and_hidpi",
        "tests::cross_component_consistency::r#fn::input_group_chrome_and_addons_follow_live_theme_without_geometry_drift",
        "tests::cross_component_consistency::r#fn::modal_and_sheet_keep_live_theme_and_geometry_across_hidpi_resize",
        "tests::cross_component_consistency::r#fn::select_and_combobox_triggers_expose_consistent_button_semantics",
        "tests::cross_component_consistency::r#fn::select_keyboard_open_navigate_select_and_escape_match_pointer_state",
    ),
    "euv_automation": (
        "tests::anomaly::r#fn::painted_text_overlap_detector_catches_mixed_cjk_overflow_and_respects_shields_and_layers",
        "tests::anomaly::r#fn::rule3_safe_area_collision_catches_top_and_bottom_scroll_traps_and_passes_padded_layout",
        "tests::anomaly::r#fn::rule5_contrast_floor_composites_semi_transparent_ancestors_and_enforces_wcag_levels",
        "tests::anomaly::r#fn::rule8_reactive_render_coherency_catches_stale_click_and_passes_repainting_button",
        "tests::automation::r#fn::ai_schema_v1_protocol_describes_snapshots_queries_hit_tests_and_executes_actions",
        "tests::verify_protocol::r#fn::display_snapshot_intersects_nested_scroll_and_hidden_clip_bounds",
        "tests::verify_protocol::r#fn::measured_value_serializes_truthful_tagged_json_without_fake_zeros",
        "tests::verify_protocol::r#fn::headless_verify_protocol_all_suites_pass_truthfully_under_ten_seconds",
        "tests::verify_protocol::r#fn::independent_visual_reference_matches_live_probe_and_reports_metrics",
        "tests::e2e::r#fn::all_14_platforms_ai_protocol_introspection_actions_uri_and_ui_parity_pass",
        "tests::anomaly::r#fn::fullscreen_state_parity_catches_desync_and_passes_matched_portal_and_window_state",
        "tests::anomaly::r#fn::occluded_portal_control_and_realistic_click_catch_occluder_and_pass_clear_button",
    ),
}
MATRIX = {
    "euv_agent_app": (
        "tests::chat_ux_topology::r#fn::background_stream_call_batches_stay_isolated_and_composer_focus_nonce_advances",
        "tests::chrome_auto_hide::r#fn::scroll_to_hide_chrome_hides_topbar_and_composer_and_passes_audit_across_viewports",
        "tests::history_multiselect::r#fn::long_press_enters_multi_select_and_suppresses_trailing_click_while_quick_tap_opens_thread",
        "tests::history_multiselect::r#fn::system_back_exits_history_multi_select_before_dismissing_history_drawer",
        "tests::overlay_layering::r#fn::audio_route_labels_mini_pill_clamp_and_responsive_drawer_drag_snapback_and_tablet_swipe",
        "tests::overlay_layering::r#fn::code_viewer_opens_above_files_drawer_without_closing_or_reopening_it",
        "tests::overlay_layering::r#fn::crash_proofing_extreme_viewports_safe_clamp_reentrant_toggles_and_utf8_safety",
        "tests::overlay_layering::r#fn::unified_sidebar_scroll_and_mobile_files_bottom_sheet_geometry_and_audit",
        "tests::ui_anomaly::r#fn::desktop_tablet_and_mobile_single_page_codex_workspace_pass_ui_anomaly_auditor",
        "tests::ui_anomaly::r#fn::full_feature_and_display_audit_across_all_views_commands_overlays_and_viewports",
        "tests::ui_anomaly::r#fn::inline_dynamic_ui_without_delete_and_streaming_markdown_deltas",
        "tests::ui_anomaly::r#fn::llm_tool_approval_surfaces_gate_resolves_cleanly_and_populates_composer_and_hover_tokens",
        "tests::ui_anomaly::r#fn::right_code_editor_pane_scrolls_horizontally_and_shows_reachable_scrollbar_on_wide_tall_file",
        "tests::ui_anomaly::r#fn::wave7_multi_viewport_light_dark_zero_anomalies_drawers_and_swipe_gestures",
        "tests::ux_duo_voice_call::r#fn::concurrent_mini_pills_hover_isolate_actions_drag_and_follow_live_theme_and_title",
        "tests::ux_duo_voice_call::r#fn::mini_pill_remount_restores_saved_position_and_empty_badge_uses_fallback",
        "tests::ux_duo_voice_call::r#fn::voice_call_mini_pill_drag_clamps_to_safe_area_suppresses_restore_and_persists",
        "tests::ux_duo_voice_call::r#fn::voice_call_redesign_controls_minimize_background_switch_restore_and_end_work_first_click",
        "tests::ux_parity::r#fn::composer_permanent_nodes_attach_sheet_and_ptt_hold_threshold",
        "tests::ux_parity::r#fn::composer_toolbar_hover_press_cancel_export_share_and_settings_reset",
        "tests::ux_parity::r#fn::mobile_omits_bottom_navigation_and_stays_clean",
        "tests::ux_parity::r#fn::narrow_desktop_keeps_sidebars_drawer_driven",
        "tests::ux_parity::r#fn::settings_decluttered_three_tabs_and_output_level_persisted",
        "tests::ux_parity::r#fn::streaming_reasoning_preserves_scroll_offset_across_continuous_updates",
        "tests::ux_parity::r#fn::wide_desktop_hides_mobile_bottom_nav_and_keeps_explorer_collapsed",
        "tests::wave10::r#fn::wave10_all_viewports_wave10_surfaces_light_dark_ui_consistency_audit",
        "tests::privacy_export::r#fn::export_modal_renders_code_block_preview_and_keeps_modal_open_on_share",
        "tests::ui_anomaly::r#fn::wave8_chat_collapsed_code_empty_bubble_hidden_order_pretty_json_and_thinking",
        "tests::wave11::r#fn::wave11_all_viewports_pair_ui_light_dark_consistency_audit",
        "tests::wave9::r#fn::wave9_all_viewports_all_screens_light_dark_ui_consistency_audit",
        "tests::ux_duo_voice_call::r#fn::voice_call_keyboard_tab_activates_end_and_mini_mute",
        "tests::ux_duo_voice_call::r#fn::voice_call_logo_and_orb_follow_compact_normal_compact_resize",
        "tests::ux_duo_voice_call::r#fn::narrow_voice_call_long_cjk_caption_and_controls_remain_clean_at_2x_and_3x",
        "tests::ui_anomaly::r#fn::code_block_fullscreen_persists_across_resize_and_safe_area_events",
    ),
    "euv_showcase": (
        "tests::inline_playability::r#fn::inline_quick_action_buttons_exist_and_work",
        "tests::showcase::components::r#fn::lab_page_bind_children_rebuilds_use_live_theme_after_mode_switch",
        "tests::showcase::e2e::r#fn::eight_ui_bugs_touch_fling_hover_markdown_overlap_calendar_drawer_palette_and_charts",
        "tests::showcase::e2e::r#fn::fast_wheel_scroll_scrollbar_slider_drag_animations_touch_scroll_and_game_keys_work_e2e",
        "tests::showcase::e2e::r#fn::instant_responsive_resize_adapts_shell_and_all_ten_pages_without_horizontal_overflow",
        "tests::showcase::e2e::r#fn::multitouch_lifecycle_stale_cleanup_and_smooth_scroll_inertia_never_freeze",
        "tests::showcase::e2e::r#fn::real_interactive_e2e_clicking_navigates_all_nine_routes_and_exercises_every_feature",
        "tests::showcase::e2e::r#fn::render_page_has_zero_graphic_over_text_overlaps_and_strict_blur_zorder_below_chrome",
        "tests::showcase::e2e::r#fn::settings_adaptive_render_diagnostics_and_toggle_pass_ui_anomaly_auditor",
        "tests::showcase::e2e::r#fn::showcase_topbar_theme_reactivity_twitter_chrome_autohide_and_tables",
        "tests::showcase::e2e::r#fn::showcase_wide_native_mobile_and_web_chrome_auto_hide_contract",
        "tests::showcase::e2e::r#fn::ui_anomaly_auditor_passes_all_23_routes_light_dark_desktop_mobile_and_dynamic_states",
        "tests::fullscreen_verification::r#fn::static_fullscreen_modals_settle_idle_without_continuous_dirty_frames_or_excessive_blur",
        "tests::showcase::fullscreen_parity::r#fn::inline_game_routes_anchor_fullscreen_button_inside_viewport_and_clear_stale_input_focus",
        "tests::error_boundary::r#fn::showcase_updater_hides_downloads_when_up_to_date_and_reuses_ready_installer",
        "tests::error_boundary::r#fn::showcase_wasm_hot_update_restores_persisted_module_and_routes_slot_interact",
        "tests::showcase::redesign::r#fn::all_26_pages_and_mixed_cjk_english_symbols_hidpi_2x_painted_text_zero_overlap",
        "tests::showcase::redesign::r#fn::all_26_pages_four_viewports_light_dark_ui_consistency_and_anomaly_audit",
        "tests::showcase::redesign::r#fn::redesign_all_routes_mount_cleanly_with_zero_overflow_across_viewports",
        "tests::showcase::redesign::r#fn::redesign_overview_and_studios_adapt_to_wide_and_compact_viewports",
        "tests::showcase::redesign::r#fn::redesign_topbar_action_controls_share_uniform_32px_height",
        "tests::showcase::redesign::r#fn::redesign_wcag_contrast_across_all_routes_light_and_dark",
        "tests::showcase::redesign::r#fn::narrow_phone_postures_keep_every_route_clipped_and_shell_controls_reachable",
    ),
    "euv_ui": (
        "tests::chrome_policy::r#fn::frozen_route_reentry_does_not_restore_input_focus_or_pop_ime",
        "tests::components::r#fn::router_page_switch_prewarms_and_preserves_scroll_focus_timeline_and_retained_layers",
        "tests::layout_data_kit::r#fn::layout_data_kit_all_thirty_four_themes_pass_wcag_and_hover_invariance",
        "tests::layout_data_kit::r#fn::responsive_grid_keeps_order_and_avoids_orphans_when_three_columns_fit",
        "tests::layout_data_kit::r#fn::responsive_grid_only_mounts_rows_reachable_by_its_breakpoints",
        "tests::markdown_fixes::r#fn::markdown_image_click_opens_centered_lightbox_with_zoom_pan_double_click_and_dismiss",
        "tests::round2_forms::r#fn::focused_control_rings_track_theme_updates_across_all_schemes",
        "tests::round2_forms::r#fn::focused_input_has_visible_semantic_ring_with_three_to_one_contrast_in_light_and_dark",
        "tests::round2_forms::r#fn::focused_textarea_has_visible_semantic_ring_with_three_to_one_contrast_in_light_and_dark",
        "tests::streaming_md::r#fn::rich_text_toolbar_formats_markdown_and_keeps_hover_invariant_buttons_across_34_themes",
        "tests::theme::r#fn::multi_hop_theme_switch_preserves_radii_layout_contrast_and_live_form_controls",
        "tests::theme::r#fn::segmented_pill_dark_mode_elevated_contrast_and_external_signal_transition_sync",
    ),
    "euv_automation": (
        "tests::anomaly::r#fn::anomaly_auditor_handles_zero_and_subpixel_viewports_without_panicking",
        "tests::anomaly::r#fn::audit_backdrop_blur_layering_detects_blur_after_chrome_and_accepts_blur_before_chrome",
        "tests::anomaly::r#fn::automator_unified_audit_and_json_serialization_on_canonical_dashboard",
        "tests::anomaly::r#fn::rule1_edge_flush_inset_catches_flush_and_protruding_children_and_passes_inset_card",
        "tests::anomaly::r#fn::rule2_clipped_overflow_catches_non_scroll_hidden_overflow_and_allows_scroll_view",
        "tests::anomaly::r#fn::rule4_sibling_overlap_catches_in_flow_overlap_and_exempts_absolute_overlay",
        "tests::anomaly::r#fn::rule6_sibling_control_height_parity_catches_uneven_toolbar_and_passes_uniform_bar",
        "tests::anomaly::r#fn::rule7_scroll_trap_static_and_active_behavioral_chaining_probe",
        "tests::anomaly::r#fn::rule9_catches_opaque_line_backdrop_blur_and_canvas_graphic_text_overlaps",
        "tests::anomaly::r#fn::rule9_display_list_z_order_catches_circle_and_gradient_occluders",
        "tests::anomaly::r#fn::rule9_display_list_z_order_catches_occluded_text_and_passes_layered_chart",
        "tests::anomaly::r#fn::standalone_scene_tree_audit_and_portal_z_order_isolation_produce_zero_false_positives",
        "tests::verify_protocol::r#fn::display_snapshot_dark_theme_contrast_matches_anomaly_auditor",
        "tests::verify_protocol::r#fn::display_snapshot_serializes_all_current_a11y_roles_distinctly",
        "tests::verify_protocol::r#fn::evaluate_against_baseline_catches_latency_alloc_visual_and_ui_regressions",
        "tests::verify_protocol::r#fn::live_ui_anomaly_counts_replace_headless_counts_without_double_counting",
        "tests::verify_protocol::r#fn::live_verify_keeps_unobservable_gpu_and_console_metrics_unobservable",
        "tests::verify_protocol::r#fn::live_verify_protocol_preserves_caller_signals_effects_and_scopes",
        "tests::verify_protocol::r#fn::live_verify_request_config_honors_viewports_and_fail_fast",
        "tests::verify_protocol::r#fn::steady_state_alloc_delta_is_zero_without_new_allocations",
        "tests::anomaly::r#fn::excessive_backdrop_blur_inspects_portal_slice_and_flags_large_overlay_blur_only",
        "tests::anomaly::r#fn::audit_idle_settle_flags_continuous_dirty_frames_and_passes_static_surface",
        "tests::verify_protocol::r#fn::verify_protocol_fullscreen_metrics_catch_injected_parity_blur_and_idle_regressions",
    ),
}


def _kill_process_tree(proc):
    import signal

    if os.name == "posix":
        try:
            os.killpg(proc.pid, signal.SIGKILL)
            return
        except ProcessLookupError:
            return
        except OSError:
            pass
    else:
        try:
            result = subprocess.run(
                ["taskkill", "/PID", str(proc.pid), "/T", "/F"],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                timeout=1, check=False,
            )
            if result.returncode == 0:
                return
        except (OSError, subprocess.TimeoutExpired):
            pass
    if proc.poll() is None:
        try:
            proc.kill()
        except ProcessLookupError:
            pass


def _close_pipes(proc):
    for stream in (proc.stdout, proc.stderr):
        if stream is not None:
            try:
                stream.close()
            except OSError:
                pass


def invoke(argv, cwd, timeout, *, deadline=None, env=None):
    options = {
        "cwd": cwd, "stdout": subprocess.PIPE, "stderr": subprocess.PIPE,
        "encoding": "utf-8", "errors": "replace",
        "env": {**os.environ, **(env or {}), "CARGO_TERM_COLOR": "never"},
    }
    if os.name == "posix":
        proc = subprocess.Popen(argv, **options, start_new_session=True)
    else:
        proc = subprocess.Popen(argv, **options, creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)
    if deadline is not None:
        deadline.register(proc)
    try:
        try:
            # Process startup itself can consume part of the shared budget.
            if deadline is not None:
                timeout = min(timeout, deadline.remaining())
            stdout, stderr = proc.communicate(timeout=timeout)
        except BaseException as exc:
            stdout = getattr(exc, "output", None) or b""
            stderr = getattr(exc, "stderr", None) or b""
            _kill_process_tree(proc)
            try:
                stdout, stderr = proc.communicate(timeout=0.5)
            except subprocess.TimeoutExpired:
                _close_pipes(proc)
                try:
                    proc.wait(timeout=0.5)
                except subprocess.TimeoutExpired:
                    pass
            if isinstance(exc, subprocess.TimeoutExpired):
                if deadline is not None:
                    deadline.expire()
                raise subprocess.TimeoutExpired(argv, timeout, output=stdout, stderr=stderr) from None
            raise
        else:
            # A finished root may leave background descendants in its group.
            if os.name == "posix":
                _kill_process_tree(proc)
            return subprocess.CompletedProcess(argv, proc.returncode, stdout, stderr)
    finally:
        if deadline is not None:
            deadline.unregister(proc)


class Deadline:
    def __init__(self, seconds):
        import threading

        self.seconds = seconds
        self._end = time.monotonic() + seconds
        self._lock = threading.Lock()
        self._processes = set()
        self.expired = False
        self.cancelled = None

    def remaining(self):
        with self._lock:
            remaining = self._end - time.monotonic()
            if remaining <= 0:
                self.expired = True
            if remaining <= 0 or self.cancelled is not None:
                raise subprocess.TimeoutExpired(["ui_verify"], max(0, remaining))
            return remaining

    def expire(self):
        with self._lock:
            self.expired = True

    def reason(self):
        with self._lock:
            if time.monotonic() >= self._end:
                self.expired = True
            return self.cancelled or ("overall timeout exceeded" if self.expired else None)

    def register(self, proc):
        with self._lock:
            self._processes.add(proc)
            abort = self.expired or self.cancelled is not None
        if abort:
            _kill_process_tree(proc)

    def unregister(self, proc):
        with self._lock:
            self._processes.discard(proc)

    def cancel(self, reason):
        with self._lock:
            self.cancelled = reason
            processes = list(self._processes)
        for proc in processes:
            _kill_process_tree(proc)


def _remaining(deadline, timeout):
    return deadline.remaining() if deadline is not None else timeout


def elapsed(start):
    return round((time.perf_counter() - start) * 1000, 3)


def inventory(output):
    names = [line[:-6] for line in output.splitlines() if line.endswith(": test")]
    if not names or len(names) != len(set(names)):
        raise ValueError("empty or duplicate libtest inventory")
    return names


def selection(crate, lane, names):
    selected = list(QUICK[crate])
    if lane != "quick":
        selected.extend(MATRIX[crate])
    if not selected or len(selected) != len(set(selected)):
        raise ValueError(f"empty or duplicate {crate} selection")
    missing = sorted(set(selected) - set(names))
    if missing:
        raise ValueError(f"{crate} missing expected tests: {', '.join(missing)}")
    return list(names) if lane == "full" else selected


def results(names, output, exit_code):
    rows = re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored)\b", output, flags=re.M)
    ok = [name for name, status in rows if status == "ok"]
    summary = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; 0 ignored;", output, flags=re.M)
    passed = bool(names) and exit_code == 0 and len(rows) == len(names) and summary == [str(len(names))] and Counter(ok) == Counter(names)
    return {
        "passed": passed, "exit_code": exit_code, "expected": len(names), "ok": len(ok),
        "failed": [name for name, status in rows if status == "FAILED"],
        "ignored": [name for name, status in rows if status == "ignored"],
        "missing": sorted(set(names) - {name for name, _ in rows}),
        "unexpected": sorted({name for name, _ in rows} - set(names)),
        "cases": names,
    }


def cargo_test_command(packages):
    # Agent tracks Cargo.lock; a changed sibling must not rewrite it during verification.
    return ["cargo", "test", "--locked"] if "euv-agent-app" in packages else ["cargo", "test"]


def replay(crate, report):
    profile = "fast" if crate == "euv_agent_app" else "cli-fast"
    package = crate.replace("_", "-")
    return [
        [*cargo_test_command((package,)), "--profile", profile, "-p", package, "--lib", "--", "--exact", name,
         "--test-threads=1", "--nocapture"]
        for name in report["failed"]
    ]


def build(root, profile, packages, timeout, deadline=None):
    # Cargo rechecks fingerprints on every run; never glob a stale executable.
    args = [*cargo_test_command(packages), "--no-run", "--profile", profile]
    if "euv-agent-app" not in packages:
        args.append("--all-features")
    args.extend(["--lib", "--message-format=json"])
    for package in packages:
        args.extend(["-p", package])
    proc = invoke(args, root, _remaining(deadline, timeout), deadline=deadline)
    artifacts = {}
    errors = []
    for line in proc.stdout.splitlines():
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row.get("reason") == "compiler-message" and row["message"]["level"] == "error":
            errors.append(row["message"].get("rendered") or row["message"]["message"])
        if row.get("reason") != "compiler-artifact" or not row.get("executable") or not row["profile"]["test"]:
            continue
        name = row["target"]["name"]
        if name not in {pkg.replace("-", "_") for pkg in packages}:
            continue
        if name in artifacts or not Path(row["executable"]).is_file():
            raise ValueError(f"ambiguous or missing test executable: {name}")
        artifacts[name] = row
    if proc.returncode:
        raise ValueError(("\n".join(errors) + "\n" + proc.stderr)[-5000:])
    if len(artifacts) != len(packages):
        raise ValueError(f"missing Cargo test artifacts: expected {packages}, found {sorted(artifacts)}")
    return artifacts


def batches(crate, lane, names):
    if crate != "euv_agent_app" or lane == "full" or len(names) < 2:
        return [names]
    if lane == "quick":
        return [names[::2], names[1::2]]
    # Expensive viewport sweeps take the same process-local UI lock. Each
    # process owns a separate runtime and PID-scoped test workspaces.
    sweeps = [name for name in names if "all_viewports" in name or "full_feature_and_display" in name
              or "wave7_multi_viewport" in name]
    ordinary = [name for name in names if name not in sweeps]
    count = min(4, len(names))
    return [(sweeps + ordinary)[i::count] for i in range(count)]


def combine(parts):
    merged = {key: [value for part in parts for value in part[key]]
              for key in ("cases", "failed", "missing", "unexpected", "ignored")}
    names = merged["cases"]
    merged.update({
        "passed": bool(names) and len(names) == len(set(names)) and all(p["passed"] for p in parts),
        "expected": len(names), "ok": sum(p["ok"] for p in parts),
        "exit_code": next((p["exit_code"] for p in parts if p["exit_code"] != 0), 0) if parts else None,
        "batches": [{"elapsed_ms": p.get("elapsed_ms"), "count": p["expected"], "passed": p["passed"]} for p in parts],
    })
    if not merged["passed"]:
        merged["error"] = "\n".join(p.get("error", "") for p in parts if not p["passed"]) or "invalid test partition"
    return merged


def test_batch(exe, cwd, crate, lane, names, timeout, deadline=None):
    threads = 1 if crate == "euv_agent_app" or lane == "coverage" else 4
    cmd = [exe, "--color", "never", f"--test-threads={threads}"]
    if lane != "full":
        cmd.extend(["--exact", *names])
    start = time.perf_counter()
    try:
        with tempfile.TemporaryDirectory(prefix="euv-ui-batch-") as temp_dir:
            batch_home = Path(temp_dir) / "home"
            xdg_config = batch_home / ".config"
            xdg_data = batch_home / ".local" / "share"
            xdg_config.mkdir(parents=True, exist_ok=True)
            xdg_data.mkdir(parents=True, exist_ok=True)
            proc = invoke(
                cmd, cwd, _remaining(deadline, timeout), deadline=deadline,
                env={
                    "TMPDIR": temp_dir,
                    "TEMP": temp_dir,
                    "TMP": temp_dir,
                    "HOME": str(batch_home),
                    "EUV_AGENT_HOME": str(batch_home),
                    "XDG_CONFIG_HOME": str(xdg_config),
                    "XDG_DATA_HOME": str(xdg_data),
                    "USERPROFILE": str(batch_home),
                    "APPDATA": str(xdg_config),
                    "LOCALAPPDATA": str(xdg_data),
                },
            )
            data = results(names, proc.stdout, proc.returncode)
            if not data["passed"]:
                header_lines = []
                if data["failed"]:
                    header_lines.append("failed tests: " + ", ".join(data["failed"]))
                if data["missing"]:
                    header_lines.append("missing tests: " + ", ".join(data["missing"]))
                if data["ignored"]:
                    header_lines.append("ignored tests are not allowed: " + ", ".join(data["ignored"]))
                failures_idx = proc.stdout.find("\nfailures:\n")
                if failures_idx != -1:
                    header_lines.append(proc.stdout[failures_idx + 1 : failures_idx + 2001])
                tail = (proc.stdout + "\n" + proc.stderr)[-5000:]
                detail = ("\n".join(header_lines) + "\n" + tail) if header_lines else tail
                data["error"] = detail
    except subprocess.TimeoutExpired as exc:
        data = results(names, "", 124)
        partial = "\n".join(
            value.decode("utf-8", "replace") if isinstance(value, bytes) else value or ""
            for value in (exc.output, exc.stderr)
        )
        data["error"] = (str(exc) + "\n" + partial)[-5000:]
    except OSError as exc:
        data = results(names, "", 1)
        data["error"] = str(exc)
    data["elapsed_ms"] = elapsed(start)
    return data


def test_crate(crate, artifact, lane, timeout, deadline=None):
    start = time.perf_counter()
    record = {"passed": False, "cargo_fresh": artifact["fresh"]}
    try:
        exe = artifact["executable"]
        cwd = Path(artifact["manifest_path"]).parent
        listing = invoke([exe, "--list", "--format", "terse"], cwd, _remaining(deadline, timeout), deadline=deadline)
        if listing.returncode:
            raise ValueError(f"cannot list {crate} tests: {listing.stderr[-2000:]}")
        available = inventory(listing.stdout)
        record["available"] = len(available)
        names = selection(crate, lane, available)
        groups = batches(crate, lane, names)
        if len(groups) == 1:
            parts = [test_batch(exe, cwd, crate, lane, names, timeout, deadline)]
        else:
            with ThreadPoolExecutor(max_workers=len(groups)) as pool:
                tasks = [pool.submit(test_batch, exe, cwd, crate, lane, group, timeout, deadline) for group in groups]
                parts = [task.result() for task in tasks]
        record.update(combine(parts))
        if Counter(record["cases"]) != Counter(names):
            record.update(passed=False, error="partition does not cover the requested cases")
        if not record["passed"]:
            record["replay_argv"] = replay(crate, record)
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        record["error"] = str(exc)
    record["elapsed_ms"] = elapsed(start)
    return record


def workspace(key, root, lane, timeout, deadline=None):
    profile, packages = WORKSPACES[key]
    start = time.perf_counter()
    report = {"profile": profile, "passed": False, "crates": {}}
    try:
        if not (root / "Cargo.toml").is_file():
            raise ValueError(f"workspace not found: {root / 'Cargo.toml'}")
        build_start = time.perf_counter()
        try:
            artifacts = build(root, profile, packages, timeout, deadline)
        finally:
            report["build_ms"] = elapsed(build_start)
        run_start = time.perf_counter()
        with ThreadPoolExecutor(max_workers=len(packages)) as pool:
            tasks = {crate: pool.submit(test_crate, crate, row, lane, timeout, deadline) for crate, row in artifacts.items()}
            report["crates"] = {crate: task.result() for crate, task in tasks.items()}
        report["test_ms"] = elapsed(run_start)
        report["passed"] = bool(report["crates"]) and all(r["passed"] for r in report["crates"].values())
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as exc:
        report["error"] = str(exc)
    report["elapsed_ms"] = elapsed(start)
    return report


def write_report(path, report):
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, mode="w", encoding="utf-8", delete=False) as out:
            tmp = Path(out.name)
            json.dump(report, out, indent=2, ensure_ascii=False)
            out.write("\n")
        os.replace(tmp, path)
    finally:
        if tmp is not None:
            tmp.unlink(missing_ok=True)


def main():
    import signal
    import uuid

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=("showcase", "agent", "both"), nargs="?", default="both")
    parser.add_argument("--suite", choices=("quick", "matrix", "full"), default="quick")
    parser.add_argument("--agent-root", type=Path, default=ROOT.parent / "euv-agent")
    parser.add_argument("--json-out", type=Path, help="write a separate euv-ui-check/v1 report, including failures")
    parser.add_argument("--timeout", type=int, default=900, help="overall time limit in seconds")
    args = parser.parse_args()
    if args.timeout < 1:
        parser.error("--timeout must be positive")
    roots = {"showcase": ROOT, "agent": args.agent_root.resolve()}
    if args.target != "both":
        roots = {args.target: roots[args.target]}
    start = time.perf_counter()
    deadline = Deadline(args.timeout)
    report = {
        "schema_version": "euv-ui-check/v1", "suite": args.suite, "target": args.target,
        "execution_mode": "headless_libtest", "timestamp_utc": datetime.now(timezone.utc).isoformat(),
        "run_id": uuid.uuid4().hex, "status": "running", "passed": False,
        "elapsed_ms": 0, "workspaces": {},
    }
    workspaces = {}
    futures = {}
    interruption = None
    previous_handlers = {}

    class Interrupted(BaseException):
        def __init__(self, signum):
            self.signum = signum
            super().__init__(signal.Signals(signum).name)

    def handle_signal(signum, frame):
        for watched in previous_handlers:
            signal.signal(watched, signal.SIG_IGN)
        raise Interrupted(signum)

    try:
        for signum in (signal.SIGINT, signal.SIGTERM):
            previous_handlers[signum] = signal.signal(signum, handle_signal)
        if args.json_out:
            # Replace any stale green before the first child can run.
            write_report(args.json_out, report)
        with ThreadPoolExecutor(max_workers=len(roots)) as pool:
            try:
                futures = {key: pool.submit(workspace, key, root, args.suite, args.timeout, deadline) for key, root in roots.items()}
                for key, future in futures.items():
                    try:
                        workspaces[key] = future.result()
                    except Exception as exc:
                        workspaces[key] = {"passed": False, "error": f"{type(exc).__name__}: {exc}"}
            except BaseException:
                # Cancel before executor shutdown waits for its workers.
                deadline.cancel("interrupted")
                raise
        reason = deadline.reason()
        report["passed"] = reason is None and bool(workspaces) and all(w["passed"] for w in workspaces.values())
        report["status"] = "completed" if report["passed"] else "failed"
        if reason is not None:
            report["error"] = reason
    except BaseException as exc:
        interruption = exc
        deadline.cancel(f"interrupted by {exc}")
        for key, future in futures.items():
            if key not in workspaces:
                try:
                    workspaces[key] = future.result()
                except BaseException as nested:
                    workspaces[key] = {"passed": False, "error": f"{type(nested).__name__}: {nested}"}
        report["passed"] = False
        report["status"] = "interrupted" if isinstance(exc, Interrupted) else "failed"
        report["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        report["workspaces"] = workspaces
        report["elapsed_ms"] = elapsed(start)
        try:
            if args.json_out:
                write_report(args.json_out, report)
        finally:
            for signum, previous in previous_handlers.items():
                signal.signal(signum, previous)

    for key, w in workspaces.items():
        if "error" in w:
            print(f"{key} FAIL: {w['error']}", file=sys.stderr)
            continue
        print(f"{key}: Cargo {w['build_ms']:.0f} ms, tests {w['test_ms']:.0f} ms")
        for crate, info in w["crates"].items():
            print(f"  {crate}: {info.get('ok', 0)}/{info.get('expected', '?')} ({info['elapsed_ms']:.0f} ms)")
            if not info["passed"]:
                print(f"{crate} FAIL: {info.get('error', '')}", file=sys.stderr)
                for command in info.get("replay_argv", []):
                    print(f"  Replay in {roots[key]}: {subprocess.list2cmdline(command)}", file=sys.stderr)
    print(f"{args.suite} {'PASS' if report['passed'] else 'FAIL'}: {report['elapsed_ms']:.0f} ms")
    if isinstance(interruption, Interrupted):
        return 128 + interruption.signum
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
