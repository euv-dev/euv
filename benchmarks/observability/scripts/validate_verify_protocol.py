#!/usr/bin/env python3
"""Schema, truthfulness, and non-regression validator for EuvVerifyProtocol v1.

Validates `euv-verify-protocol/v1` JSON reports (and optional
`euv-verify-baseline/v1` baseline files) with zero third-party dependencies so
fake zeros, unobservable required metrics, missing suites, UI/interaction
violations, performance regressions (>5%), visual quality regressions, and
fraudulent pass verdicts fail deterministically with exact field paths.
"""

from __future__ import annotations

import argparse
import copy
import json
import math
import re
import sys
from pathlib import Path
from typing import Any

REPORT_SCHEMA_VERSION = "euv-verify-protocol/v1"
BASELINE_SCHEMA_VERSION = "euv-verify-baseline/v1"
VALIDATOR_VERSION = "1.1.0"

VALID_EXECUTION_MODES = {"headless_cpu", "live_bridge"}
VALID_SUITE_FILTERS = {"all", "ui", "interaction", "perf", "visual", "3d", "dynamic_ui"}
VALID_VERDICTS = {"pass", "fail"}
VALID_SUITE_STATUSES = {"pass", "fail", "skipped"}
VALID_SEVERITIES = {"error", "warning"}
VALID_SUITES = (
    "ui_consistency",
    "interaction_logic",
    "perf_non_regression",
    "visual_quality",
)

REQUIRED_REPORT_KEYS = {
    "schema_version",
    "verifier_version",
    "commit_sha",
    "platform",
    "execution_mode",
    "suite_filter",
    "timestamp_utc",
    "elapsed_ms",
    "verdict",
    "suites",
    "failures",
}

REQUIRED_FAILURE_KEYS = {
    "suite",
    "rule_id",
    "severity",
    "expected",
    "actual",
    "route",
    "diagnostic_artifact",
}

SUITE_METRIC_TYPES: dict[str, dict[str, str]] = {
    "ui_consistency": {
        "anomaly_error_count": "u64",
        "anomaly_warning_count": "u64",
        "overlap_count": "u64",
        "clipping_overflow_count": "u64",
        "blur_zorder_violation_count": "u64",
        "theme_pairs_checked": "u64",
        "min_wcag_contrast_ratio": "f64",
        "single_fullscreen_button_violations": "u64",
        "orphan_input_button_violations": "u64",
        "interior_blank_void_count": "u64",
    },
    "interaction_logic": {
        "hover_invariance_violations": "u64",
        "route_pre_reveal_violations": "u64",
        "smooth_scroll_continuity_violations": "u64",
        "scrollbar_grab_max_jump_px": "f64",
        "webview_frame0_native_dispatches": "u64",
        "portal_pointer_move_max_rgb_drift": "f64",
        "boost_3d_dropout_count": "u64",
        "npc_3d_deadlock_count": "u64",
        "fullscreen_parity_violations": "u64",
        "fullscreen_close_click_failures": "u64",
    },
    "perf_non_regression": {
        "frame_latency_p50_ms": "f64",
        "frame_latency_p95_ms": "f64",
        "frame_latency_p99_ms": "f64",
        "cold_ttff_ms": "f64",
        "steady_state_alloc_count": "u64",
        "idle_live_fps": "f64",
        "idle_present_fps": "f64",
        "idle_redraw_count": "u64",
        "idle_cpu_percent": "f64",
        "idle_rss_bytes": "u64",
        "long_scroll_latency_p95_ms": "f64",
        "soak_frames_completed": "u64",
        "soak_live_node_drift": "u64",
        "soak_latency_p95_ms": "f64",
        "fullscreen_open_p95_ms": "f64",
        "fullscreen_idle_redraw_count": "u64",
        "fullscreen_full_viewport_blur_count": "u64",
    },
    "visual_quality": {
        "hidpi_sharpness_score": "f64",
        "wcag_contrast_floor": "f64",
        "temporal_3d_flicker_variance": "f64",
        "reference_ssim": "f64",
        "reference_psnr_db": "f64",
        "gpu_validation_errors": "u64",
        "console_errors": "u64",
        "stale_ghost_pixel_count": "u64",
    },
}

LIVE_ONLY_METRICS: dict[str, set[str]] = {
    "ui_consistency": set(),
    "interaction_logic": set(),
    "perf_non_regression": {"idle_cpu_percent", "idle_rss_bytes"},
    "visual_quality": {"gpu_validation_errors", "console_errors"},
}

LIVE_OPTIONAL_METRICS: dict[str, set[str]] = {
    "ui_consistency": set(),
    "interaction_logic": set(),
    "perf_non_regression": set(),
    "visual_quality": {"stale_ghost_pixel_count"},
}

THREE_D_METRICS: set[str] = {
    "boost_3d_dropout_count",
    "npc_3d_deadlock_count",
    "temporal_3d_flicker_variance",
}

SUITE_FILTER_REQUIREMENTS: dict[str, set[str]] = {
    "all": set(VALID_SUITES),
    "ui": {"ui_consistency"},
    "interaction": {"interaction_logic"},
    "perf": {"perf_non_regression"},
    "visual": {"visual_quality"},
    "3d": {"interaction_logic", "visual_quality"},
    "dynamic_ui": {"ui_consistency"},
}

DEFAULT_TOLERANCES: dict[str, float | int] = {
    "latency_regression_pct": 5.0,
    "max_steady_state_allocs": 0,
    "min_wcag_contrast_ratio": 4.5,
    "min_hidpi_sharpness_score": 10.0,
    "max_sharpness_drop_pct": 5.0,
    "max_temporal_3d_flicker_variance": 1.5,
    "min_reference_ssim": 0.99,
    "min_reference_psnr_db": 40.0,
    "max_scrollbar_grab_jump_px": 0.001,
    "max_idle_fps": 0.0,
    "max_idle_cpu_percent": 1.0,
    "max_idle_rss_bytes": 536870912,
    "max_long_scroll_latency_p95_ms": 16.67,
    "min_soak_frames": 120,
    "max_soak_latency_p95_ms": 16.67,
}

REQUIRED_BASELINE_METRICS = {
    "frame_latency_p50_ms",
    "frame_latency_p95_ms",
    "frame_latency_p99_ms",
    "cold_ttff_ms",
    "hidpi_sharpness_score",
    "wcag_contrast_floor",
    "temporal_3d_flicker_variance",
    "reference_ssim",
    "reference_psnr_db",
}

RFC3339_RE = re.compile(
    r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$"
)


def _is_u64(value: Any) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def _is_finite_number(value: Any) -> bool:
    return (
        isinstance(value, (int, float))
        and not isinstance(value, bool)
        and math.isfinite(float(value))
    )


def _is_nonempty_str(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def validate_baseline(baseline: Any) -> list[str]:
    """Validate an `euv-verify-baseline/v1` JSON object."""
    errors: list[str] = []
    if not isinstance(baseline, dict):
        return ["baseline: expected JSON object"]

    expected_keys = {
        "schema_version",
        "recorded_commit",
        "recorded_platform",
        "recorded_profile",
        "recorded_at_utc",
        "tolerances",
        "metrics",
    }
    missing = sorted(expected_keys - set(baseline.keys()))
    extra = sorted(set(baseline.keys()) - expected_keys)
    if missing:
        errors.append(f"baseline: missing keys {missing}")
    if extra:
        errors.append(f"baseline: unexpected keys {extra}")

    if baseline.get("schema_version") != BASELINE_SCHEMA_VERSION:
        errors.append(
            f"baseline.schema_version: expected {BASELINE_SCHEMA_VERSION!r}, "
            f"got {baseline.get('schema_version')!r}"
        )
    for field in ("recorded_commit", "recorded_platform", "recorded_profile"):
        if not _is_nonempty_str(baseline.get(field)):
            errors.append(f"baseline.{field}: must be a non-empty string")
    ts = baseline.get("recorded_at_utc")
    if not isinstance(ts, str) or not RFC3339_RE.match(ts):
        errors.append("baseline.recorded_at_utc: must be RFC3339 UTC timestamp")

    tolerances = baseline.get("tolerances")
    if not isinstance(tolerances, dict):
        errors.append("baseline.tolerances: must be an object")
    else:
        missing_tol = sorted(set(DEFAULT_TOLERANCES.keys()) - set(tolerances.keys()))
        extra_tol = sorted(set(tolerances.keys()) - set(DEFAULT_TOLERANCES.keys()))
        if missing_tol:
            errors.append(f"baseline.tolerances: missing keys {missing_tol}")
        if extra_tol:
            errors.append(f"baseline.tolerances: unexpected keys {extra_tol}")
        for key, val in tolerances.items():
            if key in ("max_steady_state_allocs", "max_idle_rss_bytes", "min_soak_frames"):
                if not _is_u64(val):
                    errors.append(f"baseline.tolerances.{key}: must be u64")
            elif not _is_finite_number(val) or float(val) < 0.0:
                errors.append(f"baseline.tolerances.{key}: must be non-negative number")

    metrics = baseline.get("metrics")
    if not isinstance(metrics, dict):
        errors.append("baseline.metrics: must be an object")
    else:
        missing_m = sorted(REQUIRED_BASELINE_METRICS - set(metrics.keys()))
        extra_m = sorted(set(metrics.keys()) - REQUIRED_BASELINE_METRICS)
        if missing_m:
            errors.append(f"baseline.metrics: missing keys {missing_m}")
        if extra_m:
            errors.append(f"baseline.metrics: unexpected keys {extra_m}")
        for key, val in metrics.items():
            if not _is_finite_number(val):
                errors.append(f"baseline.metrics.{key}: must be finite number")
                continue
            fval = float(val)
            if key in (
                "frame_latency_p50_ms",
                "frame_latency_p95_ms",
                "frame_latency_p99_ms",
                "cold_ttff_ms",
                "hidpi_sharpness_score",
            ) and fval <= 0.0:
                errors.append(
                    f"baseline.metrics.{key}: must be > 0.0 (fake zero rejected)"
                )
    return errors


def _validate_measured_value(
    obj: Any,
    kind: str,
    field_path: str,
    allow_unobservable: bool,
    errors: list[str],
) -> tuple[str | None, float | int | None]:
    if not isinstance(obj, dict):
        errors.append(f"{field_path}: expected MeasuredValue object")
        return None, None

    status = obj.get("status")
    keys = set(obj.keys())
    if status == "measured":
        if keys != {"status", "value"}:
            errors.append(
                f"{field_path}: measured value must contain exactly ['status', 'value'], "
                f"got {sorted(keys)}"
            )
            return "measured", None
        val = obj["value"]
        if kind == "u64":
            if not _is_u64(val):
                errors.append(f"{field_path}.value: expected non-negative integer u64")
                return "measured", None
            return "measured", int(val)
        if not _is_finite_number(val):
            errors.append(f"{field_path}.value: expected finite f64 number")
            return "measured", None
        return "measured", float(val)

    if status == "unobservable":
        if "value" in obj:
            errors.append(
                f"{field_path}: unobservable metric MUST NOT carry 'value' "
                "(fake zero forbidden)"
            )
        if keys != {"status", "reason"}:
            errors.append(
                f"{field_path}: unobservable value must contain exactly "
                f"['status', 'reason'], got {sorted(keys)}"
            )
        if not _is_nonempty_str(obj.get("reason")):
            errors.append(f"{field_path}.reason: must be a non-empty string")
        if not allow_unobservable:
            errors.append(
                f"{field_path}: required metric cannot be unobservable in this execution mode"
            )
        return "unobservable", None

    errors.append(
        f"{field_path}.status: expected 'measured' or 'unobservable', got {status!r}"
    )
    return None, None


def validate_report(
    report: Any,
    baseline: dict[str, Any] | None = None,
) -> list[str]:
    """Validate a `VerifyProtocolReportV1` JSON object and optional baseline."""
    errors: list[str] = []
    tolerances = dict(DEFAULT_TOLERANCES)
    baseline_metrics: dict[str, float] = {}

    if baseline is not None:
        base_errors = validate_baseline(baseline)
        if base_errors:
            errors.extend(base_errors)
        else:
            tolerances.update(baseline["tolerances"])
            baseline_metrics = {
                k: float(v) for k, v in baseline["metrics"].items()
            }

    if not isinstance(report, dict):
        return errors + ["report: expected JSON object"]

    missing_top = sorted(REQUIRED_REPORT_KEYS - set(report.keys()))
    extra_top = sorted(set(report.keys()) - REQUIRED_REPORT_KEYS)
    if missing_top:
        errors.append(f"report: missing required top-level keys {missing_top}")
    if extra_top:
        errors.append(f"report: unexpected top-level keys {extra_top}")

    if report.get("schema_version") != REPORT_SCHEMA_VERSION:
        errors.append(
            f"report.schema_version: expected {REPORT_SCHEMA_VERSION!r}, "
            f"got {report.get('schema_version')!r}"
        )
    if not _is_nonempty_str(report.get("verifier_version")):
        errors.append("report.verifier_version: must be a non-empty string")
    if not _is_nonempty_str(report.get("commit_sha")):
        errors.append("report.commit_sha: must be a non-empty string")
    if not _is_nonempty_str(report.get("platform")):
        errors.append("report.platform: must be a non-empty string")

    execution_mode = report.get("execution_mode")
    if execution_mode not in VALID_EXECUTION_MODES:
        errors.append(
            f"report.execution_mode: expected one of {sorted(VALID_EXECUTION_MODES)}, "
            f"got {execution_mode!r}"
        )

    suite_filter = report.get("suite_filter")
    if suite_filter not in VALID_SUITE_FILTERS:
        errors.append(
            f"report.suite_filter: expected one of {sorted(VALID_SUITE_FILTERS)}, "
            f"got {suite_filter!r}"
        )

    ts = report.get("timestamp_utc")
    if not isinstance(ts, str) or not RFC3339_RE.match(ts):
        errors.append("report.timestamp_utc: must be RFC3339 UTC timestamp")

    if not _is_u64(report.get("elapsed_ms")):
        errors.append("report.elapsed_ms: must be non-negative integer u64")

    verdict = report.get("verdict")
    if verdict not in VALID_VERDICTS:
        errors.append(
            f"report.verdict: expected one of {sorted(VALID_VERDICTS)}, got {verdict!r}"
        )

    failures = report.get("failures")
    error_failure_count = 0
    if not isinstance(failures, list):
        errors.append("report.failures: must be a list")
    else:
        for idx, item in enumerate(failures):
            prefix = f"report.failures[{idx}]"
            if not isinstance(item, dict):
                errors.append(f"{prefix}: must be an object")
                continue
            m_f = sorted(REQUIRED_FAILURE_KEYS - set(item.keys()))
            e_f = sorted(set(item.keys()) - REQUIRED_FAILURE_KEYS)
            if m_f:
                errors.append(f"{prefix}: missing keys {m_f}")
            if e_f:
                errors.append(f"{prefix}: unexpected keys {e_f}")
            if item.get("suite") not in VALID_SUITES:
                errors.append(f"{prefix}.suite: invalid suite {item.get('suite')!r}")
            for str_field in ("rule_id", "expected", "actual", "route"):
                if not _is_nonempty_str(item.get(str_field)):
                    errors.append(f"{prefix}.{str_field}: must be non-empty string")
            sev = item.get("severity")
            if sev not in VALID_SEVERITIES:
                errors.append(f"{prefix}.severity: invalid severity {sev!r}")
            elif sev == "error":
                error_failure_count += 1
            art = item.get("diagnostic_artifact")
            if art is not None and not _is_nonempty_str(art):
                errors.append(
                    f"{prefix}.diagnostic_artifact: must be null or non-empty string"
                )

    suites = report.get("suites")
    if not isinstance(suites, dict):
        errors.append("report.suites: must be an object")
        return errors

    missing_suites = sorted(set(VALID_SUITES) - set(suites.keys()))
    extra_suites = sorted(set(suites.keys()) - set(VALID_SUITES))
    if missing_suites:
        errors.append(f"report.suites: missing required suites {missing_suites}")
    if extra_suites:
        errors.append(f"report.suites: unexpected suites {extra_suites}")

    required_suites = SUITE_FILTER_REQUIREMENTS.get(str(suite_filter), set(VALID_SUITES))
    any_suite_failed = False

    for suite_name in VALID_SUITES:
        suite_obj = suites.get(suite_name)
        if not isinstance(suite_obj, dict):
            if suite_name in suites:
                errors.append(f"report.suites.{suite_name}: must be an object")
            continue

        metric_specs = SUITE_METRIC_TYPES[suite_name]
        expected_suite_keys = {"status", "elapsed_ms"} | set(metric_specs.keys())
        m_s = sorted(expected_suite_keys - set(suite_obj.keys()))
        e_s = sorted(set(suite_obj.keys()) - expected_suite_keys)
        if m_s:
            errors.append(f"report.suites.{suite_name}: missing keys {m_s}")
        if e_s:
            errors.append(f"report.suites.{suite_name}: unexpected keys {e_s}")

        s_status = suite_obj.get("status")
        if s_status not in VALID_SUITE_STATUSES:
            errors.append(
                f"report.suites.{suite_name}.status: invalid status {s_status!r}"
            )
        if not _is_u64(suite_obj.get("elapsed_ms")):
            errors.append(f"report.suites.{suite_name}.elapsed_ms: must be u64")

        if suite_name in required_suites and s_status == "skipped":
            errors.append(
                f"report.suites.{suite_name}.status: required suite cannot be 'skipped' "
                f"for suite_filter={suite_filter!r}"
            )
        if s_status == "fail":
            any_suite_failed = True

        measured: dict[str, float | int] = {}
        for metric_name, kind in metric_specs.items():
            if metric_name not in suite_obj:
                continue
            is_live_only = metric_name in LIVE_ONLY_METRICS[suite_name]
            is_live_optional = metric_name in LIVE_OPTIONAL_METRICS[suite_name]
            allow_unobs = (
                s_status == "skipped"
                or (is_live_only and execution_mode == "headless_cpu")
                or (is_live_optional and execution_mode == "live_bridge")
                or (suite_filter == "3d" and metric_name not in THREE_D_METRICS)
            )
            field_path = f"report.suites.{suite_name}.{metric_name}"
            m_status, m_val = _validate_measured_value(
                suite_obj[metric_name],
                kind,
                field_path,
                allow_unobservable=allow_unobs,
                errors=errors,
            )
            if (
                is_live_only
                and execution_mode == "headless_cpu"
                and m_status == "measured"
            ):
                errors.append(
                    f"{field_path}: live-only metric cannot claim 'measured' in "
                    "headless_cpu mode (fake zero forbidden)"
                )
            elif m_status == "measured" and m_val is not None:
                measured[metric_name] = m_val

        # Enforce threshold & baseline invariants whenever a suite claims "pass"
        # or overall verdict claims "pass".
        if s_status == "pass" or (verdict == "pass" and s_status != "skipped"):
            _check_suite_invariants(
                suite_name=suite_name,
                suite_filter=str(suite_filter),
                measured=measured,
                tolerances=tolerances,
                baseline_metrics=baseline_metrics,
                errors=errors,
            )

    if verdict == "pass":
        if any_suite_failed:
            errors.append("report.verdict: cannot be 'pass' when any suite failed")
        if error_failure_count > 0:
            errors.append(
                f"report.verdict: cannot be 'pass' with {error_failure_count} "
                "error-severity failure(s)"
            )

    return errors


def _check_suite_invariants(
    suite_name: str,
    suite_filter: str,
    measured: dict[str, float | int],
    tolerances: dict[str, float | int],
    baseline_metrics: dict[str, float],
    errors: list[str],
) -> None:
    prefix = f"report.suites.{suite_name}"

    if suite_name == "ui_consistency":
        for zero_field in (
            "anomaly_error_count",
            "overlap_count",
            "clipping_overflow_count",
            "blur_zorder_violation_count",
            "single_fullscreen_button_violations",
            "orphan_input_button_violations",
            "interior_blank_void_count",
        ):
            if zero_field in measured and measured[zero_field] != 0:
                errors.append(
                    f"{prefix}.{zero_field}: expected 0, got {measured[zero_field]}"
                )
        if "theme_pairs_checked" in measured:
            min_themes = 34 if suite_filter in ("all", "ui", "dynamic_ui") else 1
            if measured["theme_pairs_checked"] < min_themes:
                errors.append(
                    f"{prefix}.theme_pairs_checked: expected >= {min_themes}, "
                    f"got {measured['theme_pairs_checked']}"
                )
        if "min_wcag_contrast_ratio" in measured:
            floor = float(tolerances["min_wcag_contrast_ratio"])
            if float(measured["min_wcag_contrast_ratio"]) < floor:
                errors.append(
                    f"{prefix}.min_wcag_contrast_ratio: "
                    f"{measured['min_wcag_contrast_ratio']} < {floor}"
                )

    elif suite_name == "interaction_logic":
        for zero_field in (
            "hover_invariance_violations",
            "route_pre_reveal_violations",
            "smooth_scroll_continuity_violations",
            "webview_frame0_native_dispatches",
            "boost_3d_dropout_count",
            "npc_3d_deadlock_count",
            "fullscreen_parity_violations",
            "fullscreen_close_click_failures",
        ):
            if zero_field in measured and measured[zero_field] != 0:
                errors.append(
                    f"{prefix}.{zero_field}: expected 0, got {measured[zero_field]}"
                )
        if "scrollbar_grab_max_jump_px" in measured:
            max_jump = float(tolerances["max_scrollbar_grab_jump_px"])
            val = float(measured["scrollbar_grab_max_jump_px"])
            if val < 0.0 or val > max_jump:
                errors.append(
                    f"{prefix}.scrollbar_grab_max_jump_px: {val} exceeds [0.0, {max_jump}]"
                )
        if "portal_pointer_move_max_rgb_drift" in measured:
            drift = float(measured["portal_pointer_move_max_rgb_drift"])
            if drift != 0.0:
                errors.append(
                    f"{prefix}.portal_pointer_move_max_rgb_drift: expected 0.0, got {drift}"
                )

    elif suite_name == "perf_non_regression":
        lat_pct = float(tolerances["latency_regression_pct"])
        for lat_field in (
            "frame_latency_p50_ms",
            "frame_latency_p95_ms",
            "frame_latency_p99_ms",
            "cold_ttff_ms",
        ):
            if lat_field not in measured:
                continue
            val = float(measured[lat_field])
            if val <= 0.0:
                errors.append(
                    f"{prefix}.{lat_field}: must be > 0.0 (fake zero timing rejected)"
                )
            elif lat_field in baseline_metrics:
                limit = baseline_metrics[lat_field] * (1.0 + lat_pct / 100.0)
                if val > limit:
                    errors.append(
                        f"{prefix}.{lat_field}: regression {val:.4f}ms > "
                        f"limit {limit:.4f}ms (+{lat_pct}% over baseline "
                        f"{baseline_metrics[lat_field]:.4f}ms)"
                    )
        if (
            "frame_latency_p50_ms" in measured
            and "frame_latency_p95_ms" in measured
            and "frame_latency_p99_ms" in measured
        ):
            p50 = float(measured["frame_latency_p50_ms"])
            p95 = float(measured["frame_latency_p95_ms"])
            p99 = float(measured["frame_latency_p99_ms"])
            if not (p50 <= p95 <= p99):
                errors.append(
                    f"{prefix}: latency quantiles non-monotonic "
                    f"(p50={p50}, p95={p95}, p99={p99})"
                )
        if "steady_state_alloc_count" in measured:
            max_allocs = int(tolerances["max_steady_state_allocs"])
            if int(measured["steady_state_alloc_count"]) > max_allocs:
                errors.append(
                    f"{prefix}.steady_state_alloc_count: "
                    f"{measured['steady_state_alloc_count']} > {max_allocs}"
                )
        max_fps = float(tolerances["max_idle_fps"])
        for fps_field in ("idle_live_fps", "idle_present_fps"):
            if fps_field in measured:
                val = float(measured[fps_field])
                if val < 0.0 or val > max_fps:
                    errors.append(
                        f"{prefix}.{fps_field}: {val} outside [0.0, {max_fps}]"
                    )
        if "idle_redraw_count" in measured and measured["idle_redraw_count"] != 0:
            errors.append(
                f"{prefix}.idle_redraw_count: expected 0, got {measured['idle_redraw_count']}"
            )
        if "idle_cpu_percent" in measured:
            max_cpu = float(tolerances["max_idle_cpu_percent"])
            val = float(measured["idle_cpu_percent"])
            if val < 0.0 or val > max_cpu:
                errors.append(
                    f"{prefix}.idle_cpu_percent: {val}% outside [0.0, {max_cpu}]"
                )
        if "idle_rss_bytes" in measured:
            max_rss = int(tolerances["max_idle_rss_bytes"])
            val = int(measured["idle_rss_bytes"])
            if val <= 0 or val > max_rss:
                errors.append(
                    f"{prefix}.idle_rss_bytes: {val} outside [1, {max_rss}]"
                )
        for cap_field, tol_key in (
            ("long_scroll_latency_p95_ms", "max_long_scroll_latency_p95_ms"),
            ("soak_latency_p95_ms", "max_soak_latency_p95_ms"),
        ):
            if cap_field in measured:
                max_ms = float(tolerances[tol_key])
                val = float(measured[cap_field])
                if val <= 0.0:
                    errors.append(
                        f"{prefix}.{cap_field}: must be > 0.0 (fake zero timing rejected)"
                    )
                elif val > max_ms:
                    errors.append(
                        f"{prefix}.{cap_field}: {val:.4f}ms exceeds ceiling {max_ms:.4f}ms"
                    )
        if "soak_frames_completed" in measured:
            min_frames = int(tolerances["min_soak_frames"])
            val = int(measured["soak_frames_completed"])
            if val < min_frames:
                errors.append(
                    f"{prefix}.soak_frames_completed: {val} < minimum {min_frames}"
                )
        if "soak_live_node_drift" in measured and measured["soak_live_node_drift"] != 0:
            errors.append(
                f"{prefix}.soak_live_node_drift: expected 0, got {measured['soak_live_node_drift']}"
            )
        if "fullscreen_open_p95_ms" in measured:
            val = float(measured["fullscreen_open_p95_ms"])
            if val <= 0.0:
                errors.append(
                    f"{prefix}.fullscreen_open_p95_ms: must be > 0.0 (fake zero timing rejected)"
                )
        for fs_zero_field in (
            "fullscreen_idle_redraw_count",
            "fullscreen_full_viewport_blur_count",
        ):
            if fs_zero_field in measured and measured[fs_zero_field] != 0:
                errors.append(
                    f"{prefix}.{fs_zero_field}: expected 0, got {measured[fs_zero_field]}"
                )

    elif suite_name == "visual_quality":
        if "hidpi_sharpness_score" in measured:
            sharp = float(measured["hidpi_sharpness_score"])
            min_sharp = float(tolerances["min_hidpi_sharpness_score"])
            if sharp <= 0.0 or sharp < min_sharp:
                errors.append(
                    f"{prefix}.hidpi_sharpness_score: {sharp} < floor {min_sharp}"
                )
            if "hidpi_sharpness_score" in baseline_metrics:
                drop_pct = float(tolerances["max_sharpness_drop_pct"])
                base_sharp = baseline_metrics["hidpi_sharpness_score"]
                min_allowed = base_sharp * (1.0 - drop_pct / 100.0)
                if sharp < min_allowed:
                    errors.append(
                        f"{prefix}.hidpi_sharpness_score: regression {sharp:.4f} < "
                        f"limit {min_allowed:.4f} (-{drop_pct}% from baseline {base_sharp:.4f})"
                    )
        if "wcag_contrast_floor" in measured:
            floor = float(tolerances["min_wcag_contrast_ratio"])
            if float(measured["wcag_contrast_floor"]) < floor:
                errors.append(
                    f"{prefix}.wcag_contrast_floor: {measured['wcag_contrast_floor']} < {floor}"
                )
        if "temporal_3d_flicker_variance" in measured:
            max_flicker = float(tolerances["max_temporal_3d_flicker_variance"])
            val = float(measured["temporal_3d_flicker_variance"])
            if val < 0.0 or val > max_flicker:
                errors.append(
                    f"{prefix}.temporal_3d_flicker_variance: {val} > ceiling {max_flicker}"
                )
        if "reference_ssim" in measured:
            min_ssim = float(tolerances["min_reference_ssim"])
            val = float(measured["reference_ssim"])
            if val < min_ssim or val > 1.0:
                errors.append(
                    f"{prefix}.reference_ssim: {val} outside [{min_ssim}, 1.0]"
                )
        if "reference_psnr_db" in measured:
            min_psnr = float(tolerances["min_reference_psnr_db"])
            val = float(measured["reference_psnr_db"])
            if val < min_psnr:
                errors.append(
                    f"{prefix}.reference_psnr_db: {val} < floor {min_psnr}"
                )
        for err_field in ("gpu_validation_errors", "console_errors", "stale_ghost_pixel_count"):
            if err_field in measured and measured[err_field] != 0:
                errors.append(
                    f"{prefix}.{err_field}: expected 0, got {measured[err_field]}"
                )


def _sample_baseline() -> dict[str, Any]:
    return {
        "schema_version": BASELINE_SCHEMA_VERSION,
        "recorded_commit": "2c3980ce2831e35cc914e953d48a68914298db0e",
        "recorded_platform": "macos-aarch64",
        "recorded_profile": "release",
        "recorded_at_utc": "2026-12-05T09:00:00Z",
        "tolerances": copy.deepcopy(DEFAULT_TOLERANCES),
        "metrics": {
            "frame_latency_p50_ms": 1.25,
            "frame_latency_p95_ms": 2.40,
            "frame_latency_p99_ms": 3.10,
            "cold_ttff_ms": 18.50,
            "hidpi_sharpness_score": 42.0,
            "wcag_contrast_floor": 4.55,
            "temporal_3d_flicker_variance": 0.12,
            "reference_ssim": 0.998,
            "reference_psnr_db": 52.0,
        },
    }


def _m(val: float | int) -> dict[str, Any]:
    return {"status": "measured", "value": val}


def _u(reason: str) -> dict[str, Any]:
    return {"status": "unobservable", "reason": reason}


def _sample_report(execution_mode: str = "headless_cpu") -> dict[str, Any]:
    live = execution_mode == "live_bridge"
    return {
        "schema_version": REPORT_SCHEMA_VERSION,
        "verifier_version": VALIDATOR_VERSION,
        "commit_sha": "2c3980ce2831e35cc914e953d48a68914298db0e",
        "platform": "macos-aarch64",
        "execution_mode": execution_mode,
        "suite_filter": "all",
        "timestamp_utc": "2026-12-05T09:30:00Z",
        "elapsed_ms": 4280,
        "verdict": "pass",
        "suites": {
            "ui_consistency": {
                "status": "pass",
                "elapsed_ms": 920,
                "anomaly_error_count": _m(0),
                "anomaly_warning_count": _m(0),
                "overlap_count": _m(0),
                "clipping_overflow_count": _m(0),
                "blur_zorder_violation_count": _m(0),
                "theme_pairs_checked": _m(34),
                "min_wcag_contrast_ratio": _m(4.62),
                "single_fullscreen_button_violations": _m(0),
                "orphan_input_button_violations": _m(0),
                "interior_blank_void_count": _m(0),
            },
            "interaction_logic": {
                "status": "pass",
                "elapsed_ms": 1140,
                "hover_invariance_violations": _m(0),
                "route_pre_reveal_violations": _m(0),
                "smooth_scroll_continuity_violations": _m(0),
                "scrollbar_grab_max_jump_px": _m(0.0),
                "webview_frame0_native_dispatches": _m(0),
                "portal_pointer_move_max_rgb_drift": _m(0.0),
                "boost_3d_dropout_count": _m(0),
                "npc_3d_deadlock_count": _m(0),
                "fullscreen_parity_violations": _m(0),
                "fullscreen_close_click_failures": _m(0),
            },
            "perf_non_regression": {
                "status": "pass",
                "elapsed_ms": 1220,
                "frame_latency_p50_ms": _m(1.24),
                "frame_latency_p95_ms": _m(2.45),
                "frame_latency_p99_ms": _m(3.15),
                "cold_ttff_ms": _m(18.90),
                "steady_state_alloc_count": _m(0),
                "idle_live_fps": _m(0.0),
                "idle_present_fps": _m(0.0),
                "idle_redraw_count": _m(0),
                "idle_cpu_percent": (
                    _m(0.05) if live else _u("OS CPU sampler requires live_bridge mode")
                ),
                "idle_rss_bytes": (
                    _m(64 * 1024 * 1024)
                    if live
                    else _u("OS RSS sampler requires live_bridge mode")
                ),
                "long_scroll_latency_p95_ms": _m(2.10),
                "soak_frames_completed": _m(120),
                "soak_live_node_drift": _m(0),
                "soak_latency_p95_ms": _m(1.85),
                "fullscreen_open_p95_ms": _m(1.40),
                "fullscreen_idle_redraw_count": _m(0),
                "fullscreen_full_viewport_blur_count": _m(0),
            },
            "visual_quality": {
                "status": "pass",
                "elapsed_ms": 1000,
                "hidpi_sharpness_score": _m(41.8),
                "wcag_contrast_floor": _m(4.55),
                "temporal_3d_flicker_variance": _m(0.11),
                "reference_ssim": _m(0.997),
                "reference_psnr_db": _m(51.4),
                "gpu_validation_errors": (
                    _m(0) if live else _u("GPU validation layer requires live_bridge mode")
                ),
                "console_errors": (
                    _m(0) if live else _u("Browser/native console requires live_bridge mode")
                ),
                "stale_ghost_pixel_count": _m(0),
            },
        },
        "failures": [],
    }


def run_self_test() -> int:
    """Prove acceptance of truthful reports and rejection of regressions/fakes."""
    baseline = _sample_baseline()
    assert validate_baseline(baseline) == [], validate_baseline(baseline)
    assert validate_report(_sample_report("headless_cpu"), baseline) == []
    assert validate_report(_sample_report("live_bridge"), baseline) == []

    # 3d-filtered report with non-3D metrics unobservable and non-3D suites skipped
    rep_3d = _sample_report("headless_cpu")
    rep_3d["suite_filter"] = "3d"
    rep_3d["suites"]["ui_consistency"]["status"] = "skipped"
    rep_3d["suites"]["perf_non_regression"]["status"] = "skipped"
    for key in SUITE_METRIC_TYPES["interaction_logic"]:
        if key not in THREE_D_METRICS:
            rep_3d["suites"]["interaction_logic"][key] = _u("not exercised in 3d suite")
    for key in SUITE_METRIC_TYPES["visual_quality"]:
        if key not in THREE_D_METRICS:
            rep_3d["suites"]["visual_quality"][key] = _u("not exercised in 3d suite")
    assert validate_report(rep_3d, baseline) == [], validate_report(rep_3d, baseline)

    def expect_fail(label: str, mutate: Any, mode: str = "headless_cpu") -> None:
        rep = _sample_report(mode)
        mutate(rep)
        errs = validate_report(rep, baseline)
        if not errs:
            raise AssertionError(f"self-test expected failure for {label}, but passed")

    # 1. Fake zero attached to unobservable metric
    expect_fail(
        "fake_zero_on_unobservable",
        lambda r: r["suites"]["visual_quality"]["gpu_validation_errors"].update(
            {"value": 0}
        ),
    )
    # 2. Fake zero measured latency
    expect_fail(
        "fake_zero_measured_latency",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"frame_latency_p50_ms": _m(0.0)}
        ),
    )
    # 3. Unobservable required metric in pass suite
    expect_fail(
        "unobservable_required_metric",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"frame_latency_p95_ms": _u("skipped")}
        ),
    )
    # 4. Live-only metric unobservable in live_bridge mode
    expect_fail(
        "live_only_unobservable_in_live_mode",
        lambda r: r["suites"]["visual_quality"].update(
            {"gpu_validation_errors": _u("omitted")}
        ),
        mode="live_bridge",
    )
    # 5. Missing suite
    expect_fail("missing_suite", lambda r: r["suites"].pop("visual_quality"))
    # 6. Skipped required suite under suite_filter=all
    expect_fail(
        "skipped_required_suite",
        lambda r: r["suites"]["perf_non_regression"].update({"status": "skipped"}),
    )
    # 7. Performance regression > 5%
    expect_fail(
        "perf_latency_regression",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"frame_latency_p95_ms": _m(2.60)}
        ),
    )
    # 8. Steady-state allocation regression
    expect_fail(
        "steady_state_alloc_regression",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"steady_state_alloc_count": _m(1)}
        ),
    )
    # 9. Visual sharpness regression > 5%
    expect_fail(
        "visual_sharpness_regression",
        lambda r: r["suites"]["visual_quality"].update(
            {"hidpi_sharpness_score": _m(38.0)}
        ),
    )
    # 10. Visual SSIM regression
    expect_fail(
        "visual_ssim_regression",
        lambda r: r["suites"]["visual_quality"].update({"reference_ssim": _m(0.95)}),
    )
    # 11. UI consistency overlap violation
    expect_fail(
        "ui_overlap_violation",
        lambda r: r["suites"]["ui_consistency"].update({"overlap_count": _m(1)}),
    )
    # 12. Interaction portal pointer-move color drift
    expect_fail(
        "interaction_portal_drift",
        lambda r: r["suites"]["interaction_logic"].update(
            {"portal_pointer_move_max_rgb_drift": _m(1.5)}
        ),
    )
    # 13. Fraudulent pass verdict with error failure entry
    expect_fail(
        "fraudulent_pass_with_error",
        lambda r: r["failures"].append(
            {
                "suite": "ui_consistency",
                "rule_id": "ui.overlap",
                "severity": "error",
                "expected": "0",
                "actual": "1",
                "route": "/markdown",
                "diagnostic_artifact": "/tmp/fail-markdown.png",
            }
        ),
    )
    # 14. WebView Frame 0 native dispatch hitch violation
    expect_fail(
        "webview_frame0_dispatch_hitch",
        lambda r: r["suites"]["interaction_logic"].update(
            {"webview_frame0_native_dispatches": _m(1)}
        ),
    )
    # 15. Fake measured live-only metric in headless_cpu mode
    expect_fail(
        "fake_measured_live_only_in_headless",
        lambda r: r["suites"]["visual_quality"].update(
            {"gpu_validation_errors": _m(0)}
        ),
    )
    # 16. Stale ghost pixels in visual_quality suite
    expect_fail(
        "visual_stale_ghost_pixels",
        lambda r: r["suites"]["visual_quality"].update(
            {"stale_ghost_pixel_count": _m(12)}
        ),
    )
    # 17. Unobservable ghost pixel count in headless_cpu mode
    expect_fail(
        "headless_unobservable_ghost_pixels",
        lambda r: r["suites"]["visual_quality"].update(
            {"stale_ghost_pixel_count": _u("skipped")}
        ),
    )
    # 18. Orphan input action button violation
    expect_fail(
        "ui_orphan_input_button",
        lambda r: r["suites"]["ui_consistency"].update(
            {"orphan_input_button_violations": _m(1)}
        ),
    )
    # 19. Interior blank void violation
    expect_fail(
        "ui_interior_blank_void",
        lambda r: r["suites"]["ui_consistency"].update(
            {"interior_blank_void_count": _m(1)}
        ),
    )
    # 20. Fake measured idle_rss_bytes in headless_cpu mode
    expect_fail(
        "fake_measured_idle_rss_in_headless",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"idle_rss_bytes": _m(64 * 1024 * 1024)}
        ),
    )
    # 21. Fake zero idle_rss_bytes in live_bridge mode
    expect_fail(
        "live_idle_rss_zero",
        lambda r: r["suites"]["perf_non_regression"].update({"idle_rss_bytes": _m(0)}),
        mode="live_bridge",
    )
    # 22. Live idle_rss_bytes exceeds ceiling
    expect_fail(
        "live_idle_rss_exceeds_ceiling",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"idle_rss_bytes": _m(1024 * 1024 * 1024)}
        ),
        mode="live_bridge",
    )
    # 23. Long-scroll p95 exceeds ceiling
    expect_fail(
        "perf_long_scroll_exceeds_ceiling",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"long_scroll_latency_p95_ms": _m(25.0)}
        ),
    )
    # 24. Insufficient soak frames
    expect_fail(
        "perf_soak_frames_insufficient",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"soak_frames_completed": _m(10)}
        ),
    )
    # 25. Non-zero soak live node drift
    expect_fail(
        "perf_soak_live_node_drift",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"soak_live_node_drift": _m(2)}
        ),
    )
    # 26. Soak latency p95 exceeds ceiling
    expect_fail(
        "perf_soak_latency_exceeds_ceiling",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"soak_latency_p95_ms": _m(30.0)}
        ),
    )
    # 27. Missing verifier_version
    expect_fail("missing_verifier_version", lambda r: r.pop("verifier_version"))
    # 28. Fullscreen parity violation
    expect_fail(
        "interaction_fullscreen_parity_violation",
        lambda r: r["suites"]["interaction_logic"].update(
            {"fullscreen_parity_violations": _m(1)}
        ),
    )
    # 29. Fullscreen close click failure
    expect_fail(
        "interaction_fullscreen_close_click_failure",
        lambda r: r["suites"]["interaction_logic"].update(
            {"fullscreen_close_click_failures": _m(1)}
        ),
    )
    # 30. Fake zero fullscreen open latency
    expect_fail(
        "perf_fullscreen_open_p95_zero",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"fullscreen_open_p95_ms": _m(0.0)}
        ),
    )
    # 31. Fullscreen idle redraw churn
    expect_fail(
        "perf_fullscreen_idle_redraws",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"fullscreen_idle_redraw_count": _m(1)}
        ),
    )
    # 32. Fullscreen full-viewport blur count
    expect_fail(
        "perf_fullscreen_full_viewport_blur",
        lambda r: r["suites"]["perf_non_regression"].update(
            {"fullscreen_full_viewport_blur_count": _m(1)}
        ),
    )

    print("OK: validate_verify_protocol.py self-test passed (3 valid + 32 rejections)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Validate EuvVerifyProtocol v1 JSON reports against schema and baseline."
    )
    parser.add_argument(
        "report",
        nargs="?",
        help="Path to VerifyProtocolReportV1 JSON report",
    )
    parser.add_argument(
        "--baseline",
        help="Optional path to euv-verify-baseline/v1 JSON baseline",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in positive and negative validation self-tests",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()

    if not args.report:
        parser.error("report path is required unless --self-test is passed")

    try:
        report_data = json.loads(Path(args.report).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"ERROR: failed to read report {args.report}: {exc}", file=sys.stderr)
        return 2

    baseline_data = None
    if args.baseline:
        try:
            baseline_data = json.loads(Path(args.baseline).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            print(
                f"ERROR: failed to read baseline {args.baseline}: {exc}",
                file=sys.stderr,
            )
            return 2

    errors = validate_report(report_data, baseline_data)
    if errors:
        print(
            f"FAIL: {args.report} failed EuvVerifyProtocol v1 validation "
            f"({len(errors)} error(s)):",
            file=sys.stderr,
        )
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        f"PASS: {args.report} valid ({report_data['verdict']}, "
        f"mode={report_data['execution_mode']}, suite={report_data['suite_filter']})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
