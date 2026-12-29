#!/usr/bin/env python3
"""Structural and semantic validator for EUV Observability Report v1 JSON artifacts.

Enforces schemas/report-v1.schema.json and metrics/catalog-v1.json so invalid
units, missing required metrics, fake zeros on unmeasured scopes, broken
evidence links, and fraudulent pass verdicts are rejected with exact field paths
and non-zero exit codes before final report publication.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

OBSERVABILITY_ROOT = Path(__file__).resolve().parent.parent
SCHEMA_PATH = OBSERVABILITY_ROOT / "schemas" / "report-v1.schema.json"
CATALOG_PATH = OBSERVABILITY_ROOT / "metrics" / "catalog-v1.json"
FIXTURES_DIR = OBSERVABILITY_ROOT / "fixtures"

VALID_PLATFORMS = {
    "web",
    "android",
    "ios",
    "ipados",
    "windows",
    "macos",
    "linux",
    "harmonyos",
    "wearable",
    "miniapp",
    "quickapp",
    "terminal",
}
VALID_STATUSES = {"pass", "fail", "inconclusive", "unsupported"}
VALID_COVERAGE_STATUSES = {"measured", "missing", "unsupported", "not_applicable"}
VALID_METRIC_STATUSES = {
    "measured",
    "proxy",
    "unobservable",
    "unmeasured",
    "unsupported",
    "not_applicable",
    "permission_denied",
    "insufficient_samples",
}
VALID_TIMING_SOURCES = {
    "compositor_measured",
    "submission_proxy",
    "unobservable",
}
VALID_UPLOAD_STRATEGIES = {
    "direct_gpu",
    "multi_rect",
    "merged_bbox",
    "full_frame",
    "none",
}
VALID_UNITS = {
    "bytes",
    "count",
    "ms",
    "us",
    "percent",
    "hz",
    "bytes_per_sec",
    "ratio",
    "celsius",
}
VALID_STATISTICS = {
    "value",
    "p50",
    "p95",
    "p99",
    "max",
    "mean",
    "min",
    "rate",
    "live_count",
    "total",
    "slope",
}
VALID_THRESHOLD_RULES = {
    "max",
    "min",
    "max_slope_per_cycle",
    "max_destroyed_owner_count",
    "max_after_drain",
    "exact",
}
VALID_FINDING_CLASSES = {
    "expected_retained",
    "unexpected_leak",
    "budget_violation",
    "unattributed_growth",
}
VALID_EXECUTION_KINDS = {
    "real_device",
    "emulator",
    "simulator",
    "headless",
    "pty",
    "cli_pipe",
}
REQUIRED_TOP_KEYS = {
    "schema_version",
    "target",
    "build",
    "tools",
    "workload",
    "status",
    "coverage",
    "metrics",
    "findings",
    "evidence",
}
ALLOWED_TOP_KEYS = REQUIRED_TOP_KEYS | {"generated_at", "adaptive_router"}


class ValidationError:
    """Structured validation diagnostic tied to a JSONPath and responsible platform."""

    def __init__(self, code: str, path: str, message: str, platform: str = "unknown") -> None:
        self.code = code
        self.path = path
        self.message = message
        self.platform = platform

    def format(self) -> str:
        return f"[{self.code}] platform={self.platform} path={self.path}: {self.message}"


def _is_number(val: Any) -> bool:
    return isinstance(val, (int, float)) and not isinstance(val, bool)


def _is_non_empty_str(val: Any) -> bool:
    return isinstance(val, str) and len(val.strip()) > 0


def load_catalog() -> dict[str, dict[str, Any]]:
    raw = json.loads(CATALOG_PATH.read_text(encoding="utf-8"))
    return {entry["id"]: entry for entry in raw["metrics"]}


def validate_schema_file() -> list[str]:
    errors: list[str] = []
    if not SCHEMA_PATH.is_file():
        return [f"Missing schema file: {SCHEMA_PATH}"]
    if not CATALOG_PATH.is_file():
        return [f"Missing catalog file: {CATALOG_PATH}"]
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    schema_platforms = set(schema["properties"]["target"]["properties"]["platform"]["enum"])
    if schema_platforms != VALID_PLATFORMS:
        errors.append(
            f"Schema platforms mismatch: {sorted(schema_platforms)} != {sorted(VALID_PLATFORMS)}"
        )
    catalog = json.loads(CATALOG_PATH.read_text(encoding="utf-8"))
    if set(catalog["platforms"]) != VALID_PLATFORMS:
        errors.append("Catalog platforms mismatch schema platforms")
    if len(catalog["families"]) != 6:
        errors.append(f"Expected 6 metric families, found {len(catalog['families'])}")
    return errors


def _validate_structure(report: Any, errors: list[ValidationError]) -> str:
    if not isinstance(report, dict):
        errors.append(ValidationError("STRUCT_ROOT", "$", "Report root must be a JSON object"))
        return "unknown"
    target = report.get("target")
    platform = (
        target.get("platform")
        if isinstance(target, dict) and isinstance(target.get("platform"), str)
        else "unknown"
    )

    for key in sorted(REQUIRED_TOP_KEYS):
        if key not in report:
            errors.append(
                ValidationError("STRUCT_MISSING", f"$.{key}", f"Missing required field '{key}'", platform)
            )
    for key in sorted(set(report.keys()) - ALLOWED_TOP_KEYS):
        errors.append(
            ValidationError("STRUCT_EXTRA", f"$.{key}", f"Unexpected top-level field '{key}'", platform)
        )

    if report.get("schema_version") != "1.0":
        errors.append(
            ValidationError(
                "STRUCT_VERSION",
                "$.schema_version",
                f"Expected schema_version '1.0', got {report.get('schema_version')!r}",
                platform,
            )
        )

    if isinstance(target, dict):
        for req in ("platform", "os", "device", "backend", "mode"):
            if not _is_non_empty_str(target.get(req)):
                errors.append(
                    ValidationError(
                        "STRUCT_TARGET",
                        f"$.target.{req}",
                        f"Target field '{req}' must be a non-empty string",
                        platform,
                    )
                )
        if target.get("platform") not in VALID_PLATFORMS:
            errors.append(
                ValidationError(
                    "STRUCT_PLATFORM",
                    "$.target.platform",
                    f"Unsupported platform {target.get('platform')!r}",
                    platform,
                )
            )
        exec_kind = target.get("execution_kind")
        if exec_kind is not None and exec_kind not in VALID_EXECUTION_KINDS:
            errors.append(
                ValidationError(
                    "STRUCT_EXEC_KIND",
                    "$.target.execution_kind",
                    f"Invalid execution_kind {exec_kind!r}",
                    platform,
                )
            )
    elif "target" in report:
        errors.append(ValidationError("STRUCT_TARGET", "$.target", "target must be an object", platform))

    build = report.get("build")
    if isinstance(build, dict):
        for req in ("commit", "profile"):
            if not _is_non_empty_str(build.get(req)):
                errors.append(
                    ValidationError(
                        "STRUCT_BUILD",
                        f"$.build.{req}",
                        f"Build field '{req}' must be a non-empty string",
                        platform,
                    )
                )
    elif "build" in report:
        errors.append(ValidationError("STRUCT_BUILD", "$.build", "build must be an object", platform))

    tools = report.get("tools")
    if not isinstance(tools, list) or len(tools) == 0:
        errors.append(
            ValidationError("STRUCT_TOOLS", "$.tools", "tools must be a non-empty array", platform)
        )
    else:
        for idx, tool in enumerate(tools):
            if not isinstance(tool, dict):
                errors.append(
                    ValidationError("STRUCT_TOOLS", f"$.tools[{idx}]", "tool entry must be an object", platform)
                )
                continue
            for req in ("name", "version", "scope"):
                if not _is_non_empty_str(tool.get(req)):
                    errors.append(
                        ValidationError(
                            "STRUCT_TOOLS",
                            f"$.tools[{idx}].{req}",
                            f"Tool field '{req}' must be a non-empty string",
                            platform,
                        )
                    )

    workload = report.get("workload")
    if isinstance(workload, dict):
        if not _is_non_empty_str(workload.get("fixture")):
            errors.append(
                ValidationError("STRUCT_WORKLOAD", "$.workload.fixture", "fixture must be non-empty", platform)
            )
        cycles = workload.get("cycles")
        if not isinstance(cycles, int) or isinstance(cycles, bool) or cycles < 0:
            errors.append(
                ValidationError("STRUCT_WORKLOAD", "$.workload.cycles", "cycles must be integer >= 0", platform)
            )
        if not _is_non_empty_str(workload.get("checkpoint")):
            errors.append(
                ValidationError("STRUCT_WORKLOAD", "$.workload.checkpoint", "checkpoint must be non-empty", platform)
            )
    elif "workload" in report:
        errors.append(
            ValidationError("STRUCT_WORKLOAD", "$.workload", "workload must be an object", platform)
        )

    if report.get("status") not in VALID_STATUSES:
        errors.append(
            ValidationError(
                "STRUCT_STATUS",
                "$.status",
                f"status must be one of {sorted(VALID_STATUSES)}, got {report.get('status')!r}",
                platform,
            )
        )

    coverage = report.get("coverage")
    if not isinstance(coverage, list) or len(coverage) == 0:
        errors.append(
            ValidationError("STRUCT_COVERAGE", "$.coverage", "coverage must be a non-empty array", platform)
        )
    else:
        for idx, cov in enumerate(coverage):
            if not isinstance(cov, dict):
                errors.append(
                    ValidationError("STRUCT_COVERAGE", f"$.coverage[{idx}]", "coverage item must be object", platform)
                )
                continue
            if not _is_non_empty_str(cov.get("scope")):
                errors.append(
                    ValidationError("STRUCT_COVERAGE", f"$.coverage[{idx}].scope", "scope must be non-empty", platform)
                )
            if not isinstance(cov.get("required"), bool):
                errors.append(
                    ValidationError("STRUCT_COVERAGE", f"$.coverage[{idx}].required", "required must be boolean", platform)
                )
            if cov.get("status") not in VALID_COVERAGE_STATUSES:
                errors.append(
                    ValidationError(
                        "STRUCT_COVERAGE",
                        f"$.coverage[{idx}].status",
                        f"Invalid coverage status {cov.get('status')!r}",
                        platform,
                    )
                )
            if "reason" not in cov or (cov.get("reason") is not None and not isinstance(cov.get("reason"), str)):
                errors.append(
                    ValidationError("STRUCT_COVERAGE", f"$.coverage[{idx}].reason", "reason must be string or null", platform)
                )

    for arr_key in ("metrics", "findings", "evidence"):
        if arr_key in report and not isinstance(report[arr_key], list):
            errors.append(
                ValidationError("STRUCT_ARRAY", f"$.{arr_key}", f"{arr_key} must be an array", platform)
            )

    return platform


def _check_threshold(metric: dict[str, Any], path: str, platform: str, errors: list[ValidationError]) -> bool:
    """Returns True if threshold passed (or absent/unmeasured), False if violated."""
    threshold = metric.get("threshold")
    if threshold is None:
        return True
    if not isinstance(threshold, dict):
        errors.append(ValidationError("STRUCT_THRESHOLD", f"{path}.threshold", "threshold must be object or null", platform))
        return False
    for req in ("rule", "value", "unit", "budget_version"):
        if req not in threshold:
            errors.append(ValidationError("STRUCT_THRESHOLD", f"{path}.threshold.{req}", f"Missing '{req}'", platform))
            return False
    rule = threshold.get("rule")
    tval = threshold.get("value")
    tunit = threshold.get("unit")
    if rule not in VALID_THRESHOLD_RULES:
        errors.append(ValidationError("STRUCT_THRESHOLD", f"{path}.threshold.rule", f"Invalid rule {rule!r}", platform))
        return False
    if tunit != metric.get("unit"):
        errors.append(
            ValidationError(
                "SEM_THRESHOLD_UNIT",
                f"{path}.threshold.unit",
                f"Threshold unit {tunit!r} does not match metric unit {metric.get('unit')!r}",
                platform,
            )
        )
        return False
    if tval is None:
        return True
    if not _is_number(tval):
        errors.append(ValidationError("STRUCT_THRESHOLD", f"{path}.threshold.value", "threshold value must be number or null", platform))
        return False

    if rule == "max":
        actual = metric.get("value")
        return actual is None or actual <= tval
    if rule == "min":
        actual = metric.get("value")
        return actual is None or actual >= tval
    if rule == "exact":
        actual = metric.get("value")
        return actual is None or actual == tval
    if rule == "max_slope_per_cycle":
        actual = metric.get("slope_per_cycle")
        return actual is None or actual <= tval
    if rule in ("max_destroyed_owner_count", "max_after_drain"):
        actual = metric.get("after_drain")
        return actual is None or actual <= tval
    return True


def validate_report_data(report: Any, catalog: dict[str, dict[str, Any]]) -> list[ValidationError]:
    errors: list[ValidationError] = []
    platform = _validate_structure(report, errors)
    if not isinstance(report, dict):
        return errors

    # Index evidence IDs
    evidence_ids: set[str] = set()
    for idx, ev in enumerate(report.get("evidence", [])):
        if not isinstance(ev, dict):
            errors.append(ValidationError("STRUCT_EVIDENCE", f"$.evidence[{idx}]", "evidence item must be object", platform))
            continue
        ev_id = ev.get("id")
        artifact = ev.get("artifact")
        if not _is_non_empty_str(ev_id):
            errors.append(ValidationError("STRUCT_EVIDENCE", f"$.evidence[{idx}].id", "evidence id must be non-empty", platform))
        elif ev_id in evidence_ids:
            errors.append(ValidationError("SEM_DUP_EVIDENCE", f"$.evidence[{idx}].id", f"duplicate evidence id '{ev_id}'", platform))
        else:
            evidence_ids.add(ev_id)
        if not _is_non_empty_str(artifact):
            errors.append(ValidationError("STRUCT_EVIDENCE", f"$.evidence[{idx}].artifact", "evidence artifact must be non-empty", platform))

    # Index coverage scopes
    coverage_by_scope: dict[str, dict[str, Any]] = {}
    missing_required_scopes: list[str] = []
    for idx, cov in enumerate(report.get("coverage", [])):
        if not isinstance(cov, dict) or not _is_non_empty_str(cov.get("scope")):
            continue
        scope = cov["scope"]
        cov_status = cov.get("status")
        if scope in coverage_by_scope:
            errors.append(ValidationError("SEM_DUP_SCOPE", f"$.coverage[{idx}].scope", f"duplicate coverage scope '{scope}'", platform))
        coverage_by_scope[scope] = cov
        if cov_status in ("missing", "unsupported", "not_applicable") and not _is_non_empty_str(cov.get("reason")):
            errors.append(
                ValidationError(
                    "SEM_MISSING_REASON",
                    f"$.coverage[{idx}].reason",
                    f"coverage status '{cov_status}' requires a non-empty reason",
                    platform,
                )
            )
        if cov.get("required") is True and cov_status in ("missing", "unsupported"):
            missing_required_scopes.append(scope)

    # Validate metrics against catalog & coverage
    measured_metric_ids: set[str] = set()
    measured_values_by_id: dict[str, float] = {}
    threshold_failures: list[str] = []
    for idx, metric in enumerate(report.get("metrics", [])):
        mpath = f"$.metrics[{idx}]"
        if not isinstance(metric, dict):
            errors.append(ValidationError("STRUCT_METRIC", mpath, "metric entry must be object", platform))
            continue
        for req in ("id", "scope", "unit", "window", "statistic", "threshold"):
            if req not in metric:
                errors.append(ValidationError("STRUCT_METRIC", f"{mpath}.{req}", f"Missing required metric field '{req}'", platform))
        mid = metric.get("id")
        mscope = metric.get("scope")
        munit = metric.get("unit")
        mstat = metric.get("statistic")
        if munit not in VALID_UNITS:
            errors.append(ValidationError("STRUCT_UNIT", f"{mpath}.unit", f"Invalid unit {munit!r}", platform))
        if mstat not in VALID_STATISTICS:
            errors.append(ValidationError("STRUCT_STAT", f"{mpath}.statistic", f"Invalid statistic {mstat!r}", platform))

        # Check metric status vs scope coverage
        cov_entry = coverage_by_scope.get(mscope) if isinstance(mscope, str) else None
        inferred_status = "measured"
        if cov_entry is not None and cov_entry.get("status") != "measured":
            inferred_status = "unmeasured"
        mstatus = metric.get("status", inferred_status)
        if mstatus not in VALID_METRIC_STATUSES:
            errors.append(ValidationError("STRUCT_METRIC_STATUS", f"{mpath}.status", f"Invalid metric status {mstatus!r}", platform))

        timing_source = metric.get("timing_source")
        if timing_source is not None and timing_source not in VALID_TIMING_SOURCES:
            errors.append(ValidationError("STRUCT_TIMING_SOURCE", f"{mpath}.timing_source", f"Invalid timing_source {timing_source!r}", platform))
        upload_strategy = metric.get("upload_strategy")
        if upload_strategy is not None and upload_strategy not in VALID_UPLOAD_STRATEGIES:
            errors.append(ValidationError("STRUCT_UPLOAD_STRATEGY", f"{mpath}.upload_strategy", f"Invalid upload_strategy {upload_strategy!r}", platform))

        numeric_fields = ("value", "baseline", "after_drain", "slope_per_cycle")
        present_numbers = {
            k: metric.get(k) for k in numeric_fields if metric.get(k) is not None
        }
        for k, v in present_numbers.items():
            if not _is_number(v):
                errors.append(ValidationError("STRUCT_NUMBER", f"{mpath}.{k}", f"Field '{k}' must be a number or null", platform))

        # Fake-zero check: if scope is unmeasured/missing/unsupported/not_applicable OR metric status is not measured/proxy,
        # numeric fields MUST all be null!
        scope_unmeasured = cov_entry is not None and cov_entry.get("status") != "measured"
        has_numeric_status = mstatus in ("measured", "proxy")
        if mstatus == "proxy" and timing_source == "compositor_measured":
            errors.append(
                ValidationError(
                    "SEM_PROXY_TIMING_CONFLICT",
                    f"{mpath}.timing_source",
                    f"Proxy metric '{mid}' cannot claim timing_source='compositor_measured'",
                    platform,
                )
            )
        if mstatus == "unobservable" and not _is_non_empty_str(metric.get("reason")):
            errors.append(
                ValidationError(
                    "SEM_UNOBSERVABLE_REASON",
                    f"{mpath}.reason",
                    f"Unobservable metric '{mid}' must include a non-empty reason",
                    platform,
                )
            )
        if scope_unmeasured or not has_numeric_status:
            if present_numbers:
                errors.append(
                    ValidationError(
                        "SEM_FAKE_ZERO",
                        mpath,
                        f"Unmeasured or unobservable metric '{mid}' in scope '{mscope}' must use null values, found {present_numbers}",
                        platform,
                    )
                )
        else:
            if not present_numbers:
                errors.append(
                    ValidationError(
                        "SEM_MEASURED_NULL",
                        mpath,
                        f"Measured or proxy metric '{mid}' must provide at least one numeric value",
                        platform,
                    )
                )

        # Catalog check (exact ID or platform.<platform>.* extension)
        cat_entry = catalog.get(mid) if isinstance(mid, str) else None
        if cat_entry is None:
            ext_prefix = f"platform.{platform}."
            if not (isinstance(mid, str) and mid.startswith(ext_prefix) and len(mid) > len(ext_prefix)):
                errors.append(
                    ValidationError(
                        "SEM_UNKNOWN_METRIC",
                        f"{mpath}.id",
                        f"Metric '{mid}' not in catalog and does not match extension prefix '{ext_prefix}*'",
                        platform,
                    )
                )
        else:
            if munit != cat_entry["unit"]:
                errors.append(
                    ValidationError(
                        "SEM_WRONG_UNIT",
                        f"{mpath}.unit",
                        f"Metric '{mid}' expects unit '{cat_entry['unit']}', got {munit!r}",
                        platform,
                    )
                )
            if platform in VALID_PLATFORMS and platform not in cat_entry["applicable_platforms"] and mstatus == "measured":
                errors.append(
                    ValidationError(
                        "SEM_PLATFORM_INAPPLICABLE",
                        mpath,
                        f"Metric '{mid}' is not applicable to platform '{platform}'",
                        platform,
                    )
                )
            if mstatus == "measured" and not scope_unmeasured:
                if cat_entry["kind"] == "leak":
                    if metric.get("baseline") is None or metric.get("after_drain") is None:
                        errors.append(
                            ValidationError(
                                "SEM_LEAK_FIELDS",
                                mpath,
                                f"Measured leak metric '{mid}' requires non-null baseline and after_drain",
                                platform,
                            )
                        )
                elif metric.get("value") is None:
                    errors.append(
                        ValidationError(
                            "SEM_COMMON_VALUE",
                            f"{mpath}.value",
                            f"Measured common metric '{mid}' requires non-null value",
                            platform,
                        )
                    )
            non_neg = cat_entry.get("non_negative", True)
            max_val = cat_entry.get("max_value")
            for k, v in present_numbers.items():
                if not _is_number(v):
                    continue
                if k != "slope_per_cycle" and non_neg and v < 0:
                    errors.append(
                        ValidationError(
                            "SEM_NEGATIVE_VALUE",
                            f"{mpath}.{k}",
                            f"Metric '{mid}' cannot have negative {k}={v}",
                            platform,
                        )
                    )
                if k != "slope_per_cycle" and max_val is not None and v > max_val:
                    errors.append(
                        ValidationError(
                            "SEM_OUT_OF_RANGE",
                            f"{mpath}.{k}",
                            f"Metric '{mid}' {k}={v} exceeds max {max_val}",
                            platform,
                        )
                    )

        # Validate metric evidence_refs
        for ref_idx, ref in enumerate(metric.get("evidence_refs", [])):
            if ref not in evidence_ids:
                errors.append(
                    ValidationError(
                        "SEM_BROKEN_EVIDENCE_REF",
                        f"{mpath}.evidence_refs[{ref_idx}]",
                        f"Evidence reference '{ref}' does not exist in $.evidence",
                        platform,
                    )
                )

        if mstatus == "measured" and not scope_unmeasured:
            if isinstance(mid, str):
                measured_metric_ids.add(mid)
                if _is_number(metric.get("value")):
                    measured_values_by_id[mid] = float(metric["value"])
            if not _check_threshold(metric, mpath, platform, errors):
                threshold_failures.append(str(mid))

    # Layout invariant: layout.changed_passes <= layout.passes
    if "layout.changed_passes" in measured_values_by_id and "layout.passes" in measured_values_by_id:
        if measured_values_by_id["layout.changed_passes"] > measured_values_by_id["layout.passes"]:
            errors.append(
                ValidationError(
                    "SEM_LAYOUT_INVARIANT",
                    "$.metrics",
                    (
                        f"layout.changed_passes ({measured_values_by_id['layout.changed_passes']}) "
                        f"exceeds layout.passes ({measured_values_by_id['layout.passes']})"
                    ),
                    platform,
                )
            )

    # Validate findings
    blocking_findings: list[str] = []
    for idx, finding in enumerate(report.get("findings", [])):
        fpath = f"$.findings[{idx}]"
        if not isinstance(finding, dict):
            errors.append(ValidationError("STRUCT_FINDING", fpath, "finding must be object", platform))
            continue
        fclass = finding.get("classification")
        if fclass not in VALID_FINDING_CLASSES:
            errors.append(ValidationError("STRUCT_FINDING", f"{fpath}.classification", f"Invalid finding class {fclass!r}", platform))
        refs = finding.get("evidence_refs")
        if not isinstance(refs, list):
            errors.append(ValidationError("STRUCT_FINDING", f"{fpath}.evidence_refs", "evidence_refs must be array", platform))
        else:
            for ridx, ref in enumerate(refs):
                if ref not in evidence_ids:
                    errors.append(
                        ValidationError(
                            "SEM_BROKEN_EVIDENCE_REF",
                            f"{fpath}.evidence_refs[{ridx}]",
                            f"Evidence reference '{ref}' does not exist in $.evidence",
                            platform,
                        )
                    )
            if fclass == "unexpected_leak":
                if not _is_non_empty_str(finding.get("owner")):
                    errors.append(
                        ValidationError(
                            "SEM_LEAK_OWNER",
                            f"{fpath}.owner",
                            "unexpected_leak finding requires non-empty owner attribution",
                            platform,
                        )
                    )
                if len(refs) == 0:
                    errors.append(
                        ValidationError(
                            "SEM_LEAK_EVIDENCE",
                            f"{fpath}.evidence_refs",
                            "unexpected_leak finding requires at least one evidence_ref",
                            platform,
                        )
                    )
        if fclass in ("unexpected_leak", "budget_violation", "unattributed_growth"):
            blocking_findings.append(str(fclass))

    # Required catalog metrics check for measured scopes when status == "pass"
    status = report.get("status")
    if status == "pass":
        if missing_required_scopes:
            errors.append(
                ValidationError(
                    "SEM_PASS_MISSING_COVERAGE",
                    "$.status",
                    f"Cannot report 'pass' while required coverage scopes are missing/unsupported: {missing_required_scopes}",
                    platform,
                )
            )
        if blocking_findings:
            errors.append(
                ValidationError(
                    "SEM_PASS_WITH_FINDING",
                    "$.status",
                    f"Cannot report 'pass' with blocking findings: {blocking_findings}",
                    platform,
                )
            )
        if threshold_failures:
            errors.append(
                ValidationError(
                    "SEM_PASS_THRESHOLD_FAIL",
                    "$.status",
                    f"Cannot report 'pass' while thresholds failed for metrics: {threshold_failures}",
                    platform,
                )
            )
        measured_scopes = {
            s for s, c in coverage_by_scope.items() if c.get("status") == "measured"
        }
        for mid, cat_entry in catalog.items():
            if cat_entry.get("tier") != "required":
                continue
            if platform not in cat_entry.get("applicable_platforms", []):
                continue
            if any(sc in measured_scopes for sc in cat_entry.get("scopes", [])):
                if mid not in measured_metric_ids:
                    errors.append(
                        ValidationError(
                            "SEM_MISSING_REQUIRED_METRIC",
                            "$.metrics",
                            f"Status 'pass' missing required metric '{mid}' for measured scope(s) {cat_entry['scopes']}",
                            platform,
                        )
                    )

    return errors


def validate_file(path: Path, catalog: dict[str, dict[str, Any]]) -> list[ValidationError]:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001
        return [ValidationError("JSON_PARSE", "$", f"Failed to parse JSON {path}: {exc}")]
    return validate_report_data(data, catalog)


def run_self_test() -> int:
    schema_errs = validate_schema_file()
    if schema_errs:
        for err in schema_errs:
            print(f"SCHEMA ERROR: {err}", file=sys.stderr)
        return 1
    catalog = load_catalog()

    expected_invalid = {
        "invalid_wrong_unit.json": "SEM_WRONG_UNIT",
        "invalid_fake_zero_unmeasured.json": "SEM_FAKE_ZERO",
        "invalid_fake_zero_unobservable.json": "SEM_FAKE_ZERO",
        "invalid_pass_with_missing_coverage.json": "SEM_PASS_MISSING_COVERAGE",
        "invalid_broken_evidence_ref.json": "SEM_BROKEN_EVIDENCE_REF",
        "invalid_missing_required_metric.json": "SEM_MISSING_REQUIRED_METRIC",
        "invalid_pass_with_leak_finding.json": "SEM_PASS_WITH_FINDING",
    }
    valid_files = sorted(FIXTURES_DIR.glob("valid_*.json"))
    invalid_files = sorted(FIXTURES_DIR.glob("invalid_*.json"))
    if not valid_files or not invalid_files:
        print(f"SELF-TEST ERROR: Expected valid_*.json and invalid_*.json in {FIXTURES_DIR}", file=sys.stderr)
        return 1

    failures = 0
    for vf in valid_files:
        errs = validate_file(vf, catalog)
        if errs:
            failures += 1
            print(f"FAIL expected VALID fixture {vf.name} to pass, got:", file=sys.stderr)
            for e in errs:
                print(f"  {e.format()}", file=sys.stderr)
        else:
            print(f"PASS valid fixture: {vf.name}")

    for inv in invalid_files:
        errs = validate_file(inv, catalog)
        want_code = expected_invalid.get(inv.name)
        codes = [e.code for e in errs]
        if not errs:
            failures += 1
            print(f"FAIL expected INVALID fixture {inv.name} to be rejected, but it passed!", file=sys.stderr)
        elif want_code is not None and want_code not in codes:
            failures += 1
            print(
                f"FAIL expected INVALID fixture {inv.name} to emit {want_code}, got {codes}",
                file=sys.stderr,
            )
        else:
            print(f"PASS rejected invalid fixture: {inv.name} ({', '.join(codes)})")

    if failures > 0:
        print(f"SELF-TEST FAILED with {failures} failure(s)", file=sys.stderr)
        return 1
    print(f"SELF-TEST OK: {len(valid_files)} valid + {len(invalid_files)} invalid fixtures verified.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate EUV Observability Report v1 JSON files.")
    parser.add_argument("--self-test", action="store_true", help="Run built-in positive/negative fixture suite.")
    parser.add_argument("files", nargs="*", help="JSON report file path(s) to validate.")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    if not args.files:
        parser.print_help(sys.stderr)
        return 2

    schema_errs = validate_schema_file()
    if schema_errs:
        for err in schema_errs:
            print(f"SCHEMA ERROR: {err}", file=sys.stderr)
        return 1

    catalog = load_catalog()
    total_errors = 0
    for raw_path in args.files:
        path = Path(raw_path)
        errs = validate_file(path, catalog)
        if errs:
            total_errors += len(errs)
            print(f"INVALID {path}:", file=sys.stderr)
            for err in errs:
                print(f"  {err.format()}", file=sys.stderr)
        else:
            print(f"VALID {path}")
    return 1 if total_errors > 0 else 0


if __name__ == "__main__":
    raise SystemExit(main())
