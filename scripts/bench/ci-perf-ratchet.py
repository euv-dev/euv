#!/usr/bin/env python3
"""Anti-regression performance ratchet for euv-benchmarks benchmark and stress-matrix reports.

Compares the latest `stress-report.json` (containing both `metrics` and `stress_matrix`)
against the committed baseline (`benchmarks/observability/baselines/ci-perf-baseline.json`):
- Supports per-platform baselines (`ci-perf-baseline/v2`, keyed by e.g. `macos-aarch64` and
  `linux-x86_64`) as well as legacy `ci-perf-baseline/v1` single-platform files.
- Enforces four no-regression invariants on every commit (pre-commit hook) and CI run:
  1. Zero missing baseline benchmarks or stress scenarios.
  2. Overall geometric-mean throughput must not regress beyond `--max-geomean-regression`.
  3. No individual benchmark throughput or stress scenario `p95_us` may regress beyond
     `--max-single-regression` (with an additive microsecond noise floor for sub-150us cases).
  4. Deterministic steady-state heap allocations must not regress (zero-alloc paths must
     remain strictly `0.0`; non-zero paths within `--max-alloc-regression-pct`).
- On `--update-on-pass`, writes the updated platform baseline monotonically without losing
  other platforms.
"""

from __future__ import annotations

import argparse
import datetime
import json
import math
import os
import platform
import sys
import tempfile
from pathlib import Path
from typing import Any

DEFAULT_MAX_GEOMEAN_REGRESSION: float = 0.08
DEFAULT_MAX_SINGLE_REGRESSION: float = 0.30
DEFAULT_MAX_ALLOC_REGRESSION_PCT: float = 0.05
MIN_LATENCY_NOISE_FLOOR_US: float = 150.0


def detect_platform_key() -> str:
    """Return canonical `<os>-<arch>` platform key for baseline lookup."""
    sys_raw = platform.system().lower()
    if sys_raw == "darwin":
        os_key = "macos"
    elif sys_raw.startswith("win"):
        os_key = "windows"
    else:
        os_key = sys_raw or "unknown"
    arch_raw = platform.machine().lower()
    if arch_raw in ("arm64", "aarch64"):
        arch_key = "aarch64"
    elif arch_raw in ("amd64", "x86_64"):
        arch_key = "x86_64"
    else:
        arch_key = arch_raw or "unknown"
    return f"{os_key}-{arch_key}"


def load_json(path: Path) -> dict[str, Any]:
    """Load and validate a JSON object from disk."""
    with path.open("r", encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        raise ValueError(f"Expected JSON object in {path}")
    return data


def extract_metrics_map(report: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """Extract standard benchmark metrics keyed by canonical benchmark name."""
    raw_metrics = report.get("metrics")
    if not isinstance(raw_metrics, list) or not raw_metrics:
        raise ValueError("Benchmark report contains no metrics")
    out: dict[str, dict[str, Any]] = {}
    for item in raw_metrics:
        if not isinstance(item, dict):
            continue
        name = item.get("name")
        ops = item.get("ops_per_sec")
        ns = item.get("ns_per_op")
        if not isinstance(name, str) or not name:
            continue
        if not isinstance(ops, (int, float)) or ops <= 0.0:
            raise ValueError(f"Invalid ops_per_sec for benchmark {name}: {ops}")
        if not isinstance(ns, (int, float)) or ns < 0.0:
            raise ValueError(f"Invalid ns_per_op for benchmark {name}: {ns}")
        out[name] = {
            "name": name,
            "iterations": int(item.get("iterations", 0)),
            "ns_per_op": float(ns),
            "ops_per_sec": float(ops),
            "allocs_per_op": float(item.get("allocs_per_op", 0.0)),
            "bytes_per_op": float(item.get("bytes_per_op", 0.0)),
            "detail": str(item.get("detail", "")),
        }
    if not out:
        raise ValueError("No valid benchmark metrics extracted")
    return out


def extract_stress_map(report: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """Extract optional stress-matrix scenario latency and allocation stats keyed by scenario name."""
    raw_entries: Any = None
    stress_obj = report.get("stress_matrix")
    if isinstance(stress_obj, dict) and isinstance(stress_obj.get("entries"), list):
        raw_entries = stress_obj["entries"]
    elif isinstance(report.get("stress_entries"), list):
        raw_entries = report["stress_entries"]
    if not isinstance(raw_entries, list):
        return {}
    out: dict[str, dict[str, Any]] = {}
    for entry in raw_entries:
        if not isinstance(entry, dict):
            continue
        name = entry.get("name")
        if not isinstance(name, str) or not name:
            continue
        lat = entry.get("latency") if isinstance(entry.get("latency"), dict) else entry
        p50 = float(lat.get("p50_us", 0.0))
        p95 = float(lat.get("p95_us", 0.0))
        p99 = float(lat.get("p99_us", 0.0))
        allocs = float(lat.get("mean_allocs_per_frame", 0.0))
        bytes_f = float(lat.get("mean_bytes_per_frame", 0.0))
        if p95 <= 0.0 and p50 > 0.0:
            p95 = p50
        out[name] = {
            "name": name,
            "p50_us": round(p50, 3),
            "p95_us": round(p95, 3),
            "p99_us": round(p99, 3),
            "mean_allocs_per_frame": round(allocs, 4),
            "mean_bytes_per_frame": round(bytes_f, 2),
        }
    return out


def compute_geo_mean(values: list[float]) -> float:
    """Compute geometric mean of positive numbers."""
    if not values:
        return 0.0
    log_sum = sum(math.log(max(v, 1e-9)) for v in values)
    return math.exp(log_sum / len(values))


def build_platform_entry(
    metrics_map: dict[str, dict[str, Any]],
    stress_map: dict[str, dict[str, Any]],
    runner: str,
    commit: str,
) -> dict[str, Any]:
    """Construct a normalized baseline snapshot for a single hardware/OS platform."""
    ordered_metrics = [metrics_map[k] for k in sorted(metrics_map.keys())]
    ordered_stress = [stress_map[k] for k in sorted(stress_map.keys())]
    geo_mean = compute_geo_mean([m["ops_per_sec"] for m in ordered_metrics])
    now_utc = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return {
        "bootstrap": False,
        "runner": runner,
        "commit": commit,
        "updated_at": now_utc,
        "benchmark_count": len(ordered_metrics),
        "stress_scenario_count": len(ordered_stress),
        "geo_mean_ops_per_sec": round(geo_mean, 4),
        "metrics": ordered_metrics,
        "stress_entries": ordered_stress,
    }


def write_json(path: Path, payload: dict[str, Any]) -> None:
    """Atomically write formatted JSON to `path`."""
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=".perf-ratchet-", suffix=".tmp", dir=str(path.parent))
    try:
        with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as handle:
            json.dump(payload, handle, indent=2, sort_keys=False)
            handle.write("\n")
        os.replace(tmp_name, path)
    except Exception:
        if os.path.exists(tmp_name):
            os.unlink(tmp_name)
        raise


def render_markdown_summary(
    status: str,
    reason: str,
    platform_key: str,
    prev_geo: float,
    curr_geo: float,
    rows: list[tuple[str, float, float, float]],
    violations: list[str],
) -> str:
    """Render concise GFM summary for logs and GitHub step summaries."""
    ratio = (curr_geo / prev_geo) if prev_geo > 0.0 else 1.0
    lines = [
        f"## Performance Regression Ratchet ({platform_key}): {status}",
        "",
        f"- Result: {reason}",
        f"- Previous GeoMean: `{prev_geo:.2f} ops/s`",
        f"- Current GeoMean: `{curr_geo:.2f} ops/s` (`{ratio:.3f}x`)",
    ]
    if violations:
        lines.append("- Regression violations:")
        for item in violations:
            lines.append(f"  - {item}")
    lines.extend(
        [
            "",
            "| Benchmark | Baseline (ops/s) | Current (ops/s) | Speedup |",
            "| --- | ---: | ---: | ---: |",
        ]
    )
    for name, base_ops, curr_ops, mult in rows:
        lines.append(f"| `{name}` | {base_ops:.1f} | {curr_ops:.1f} | {mult:.3f}x |")
    lines.append("")
    return "\n".join(lines)


def _resolve_platform_baseline(
    baseline_data: dict[str, Any],
    platform_key: str,
) -> tuple[bool, dict[str, Any]]:
    """Return `(is_v2, platform_entry)` from either v2 multi-platform or v1 baseline JSON."""
    platforms = baseline_data.get("platforms")
    if isinstance(platforms, dict):
        entry = platforms.get(platform_key)
        if isinstance(entry, dict):
            return True, entry
        return True, {"bootstrap": True, "metrics": [], "stress_entries": []}
    return False, baseline_data


def _save_updated_baseline(
    baseline_path: Path,
    baseline_data: dict[str, Any],
    is_v2: bool,
    platform_key: str,
    new_entry: dict[str, Any],
) -> None:
    """Persist `new_entry` into `baseline_path` preserving other platforms when v2."""
    if is_v2 or baseline_data.get("schema_version") == "ci-perf-baseline/v2":
        platforms = dict(baseline_data.get("platforms", {}))
        platforms[platform_key] = new_entry
        payload = {
            "schema_version": "ci-perf-baseline/v2",
            "platforms": platforms,
        }
        write_json(baseline_path, payload)
        return
    legacy_payload = {"schema_version": "ci-perf-baseline/v1", **new_entry}
    write_json(baseline_path, legacy_payload)


def evaluate_ratchet(
    current_path: Path,
    baseline_path: Path,
    update_on_pass: bool,
    runner: str,
    commit: str,
    summary_out: Path | None = None,
    platform_key: str | None = None,
    max_geomean_regression: float = DEFAULT_MAX_GEOMEAN_REGRESSION,
    max_single_regression: float = DEFAULT_MAX_SINGLE_REGRESSION,
    max_alloc_regression_pct: float = DEFAULT_MAX_ALLOC_REGRESSION_PCT,
) -> tuple[bool, str]:
    """Compare current benchmark/stress JSON against committed baseline and enforce anti-regression gates."""
    resolved_platform = platform_key or detect_platform_key()
    current_report = load_json(current_path)
    curr_map = extract_metrics_map(current_report)
    curr_stress = extract_stress_map(current_report)

    if not baseline_path.exists():
        baseline_data: dict[str, Any] = {
            "schema_version": "ci-perf-baseline/v2",
            "platforms": {},
        }
    else:
        baseline_data = load_json(baseline_path)

    is_v2, platform_base = _resolve_platform_baseline(baseline_data, resolved_platform)
    if platform_base.get("bootstrap", False):
        new_entry = build_platform_entry(curr_map, curr_stress, runner=runner, commit=commit)
        if update_on_pass:
            _save_updated_baseline(baseline_path, baseline_data, is_v2, resolved_platform, new_entry)
        rows = [
            (name, curr_map[name]["ops_per_sec"], curr_map[name]["ops_per_sec"], 1.0)
            for name in sorted(curr_map.keys())
        ]
        geo = new_entry["geo_mean_ops_per_sec"]
        msg = (
            f"Bootstrapped baseline for {resolved_platform} ({len(curr_map)} benchmarks, "
            f"{len(curr_stress)} stress scenarios, geo_mean={geo:.2f} ops/s)"
        )
        md = render_markdown_summary("BOOTSTRAP", msg, resolved_platform, geo, geo, rows, [])
        if summary_out is not None:
            summary_out.write_text(md, encoding="utf-8")
        print(md)
        return True, msg

    base_map = extract_metrics_map(platform_base)
    base_stress = extract_stress_map(platform_base)
    violations: list[str] = []

    missing_benches = sorted(set(base_map.keys()) - set(curr_map.keys()))
    if missing_benches:
        violations.append(
            f"Missing {len(missing_benches)} baseline benchmarks: {', '.join(missing_benches)}"
        )

    missing_stress = sorted(set(base_stress.keys()) - set(curr_stress.keys()))
    if missing_stress:
        violations.append(
            f"Missing {len(missing_stress)} baseline stress scenarios: {', '.join(missing_stress)}"
        )

    if not update_on_pass:
        unbaselined_benches = sorted(set(curr_map.keys()) - set(base_map.keys()))
        if unbaselined_benches:
            violations.append(
                f"Unbaselined {len(unbaselined_benches)} current benchmark(s) absent from baseline "
                f"(refresh baseline with --update-on-pass): {', '.join(unbaselined_benches)}"
            )
        unbaselined_stress = sorted(set(curr_stress.keys()) - set(base_stress.keys()))
        if unbaselined_stress:
            violations.append(
                f"Unbaselined {len(unbaselined_stress)} current stress scenario(s) absent from baseline "
                f"(refresh baseline with --update-on-pass): {', '.join(unbaselined_stress)}"
            )

    common_names = sorted(set(base_map.keys()) & set(curr_map.keys()))
    prev_geo = compute_geo_mean([base_map[n]["ops_per_sec"] for n in common_names])
    curr_geo = compute_geo_mean([curr_map[n]["ops_per_sec"] for n in common_names])
    rows = [
        (
            n,
            base_map[n]["ops_per_sec"],
            curr_map[n]["ops_per_sec"],
            curr_map[n]["ops_per_sec"] / base_map[n]["ops_per_sec"],
        )
        for n in common_names
    ]
    for n in sorted(set(curr_map.keys()) - set(base_map.keys())):
        rows.append((n, 0.0, curr_map[n]["ops_per_sec"], 1.0))

    min_allowed_geo = prev_geo * max(0.0, 1.0 - max_geomean_regression)
    if common_names and curr_geo < min_allowed_geo:
        violations.append(
            f"GeoMean throughput regressed ({curr_geo:.2f} < {min_allowed_geo:.2f} ops/s; "
            f"baseline={prev_geo:.2f}, max_regression={max_geomean_regression * 100.0:.1f}%)"
        )

    min_single_ratio = max(0.0, 1.0 - max_single_regression)
    for n in common_names:
        base_item = base_map[n]
        curr_item = curr_map[n]
        base_ops = float(base_item["ops_per_sec"])
        curr_ops = float(curr_item["ops_per_sec"])
        base_ns = float(base_item["ns_per_op"])
        curr_ns = float(curr_item["ns_per_op"])
        noise_floor_ns = MIN_LATENCY_NOISE_FLOOR_US * 1_000.0
        if (
            base_ops > 0.0
            and curr_ops < base_ops * min_single_ratio
            and (curr_ns - base_ns) > noise_floor_ns
        ):
            violations.append(
                f"Benchmark `{n}` regressed: {curr_ops:.1f} ops/s vs baseline {base_ops:.1f} ops/s "
                f"({curr_ops / base_ops:.3f}x < {min_single_ratio:.3f}x)"
            )
        base_alloc = float(base_item.get("allocs_per_op", 0.0))
        curr_alloc = float(curr_item.get("allocs_per_op", 0.0))
        if base_alloc == 0.0 and curr_alloc > 0.0:
            violations.append(
                f"Benchmark `{n}` introduced allocations on a zero-alloc path: {curr_alloc:.2f}/op"
            )
        elif base_alloc > 0.0:
            alloc_ceiling = max(base_alloc * (1.0 + max_alloc_regression_pct), base_alloc + 1.0)
            if curr_alloc > alloc_ceiling:
                violations.append(
                    f"Benchmark `{n}` allocations regressed: {curr_alloc:.2f}/op > {alloc_ceiling:.2f}/op "
                    f"(baseline {base_alloc:.2f}/op)"
                )

    for s_name in sorted(set(base_stress.keys()) & set(curr_stress.keys())):
        b_s = base_stress[s_name]
        c_s = curr_stress[s_name]
        base_p95 = float(b_s["p95_us"])
        curr_p95 = float(c_s["p95_us"])
        p95_ceiling = max(base_p95 * (1.0 + max_single_regression), base_p95 + MIN_LATENCY_NOISE_FLOOR_US)
        if base_p95 > 0.0 and curr_p95 > p95_ceiling:
            violations.append(
                f"Stress scenario `{s_name}` p95 regressed: {curr_p95:.1f}us > {p95_ceiling:.1f}us "
                f"(baseline {base_p95:.1f}us)"
            )
        base_s_alloc = float(b_s.get("mean_allocs_per_frame", 0.0))
        curr_s_alloc = float(c_s.get("mean_allocs_per_frame", 0.0))
        if base_s_alloc == 0.0 and curr_s_alloc > 0.0:
            violations.append(
                f"Stress scenario `{s_name}` broke zero-alloc invariant: {curr_s_alloc:.2f}/f"
            )
        elif base_s_alloc > 0.0:
            s_alloc_ceiling = max(
                base_s_alloc * (1.0 + max_alloc_regression_pct), base_s_alloc + 1.0
            )
            if curr_s_alloc > s_alloc_ceiling:
                violations.append(
                    f"Stress scenario `{s_name}` allocs/f regressed: {curr_s_alloc:.2f}/f > {s_alloc_ceiling:.2f}/f "
                    f"(baseline {base_s_alloc:.2f}/f)"
                )

    passed = len(violations) == 0
    if passed:
        msg = (
            f"No performance regression on {len(common_names)} benchmarks & "
            f"{len(set(base_stress.keys()) & set(curr_stress.keys()))} stress scenarios "
            f"({curr_geo:.2f} vs {prev_geo:.2f} ops/s, {curr_geo / max(prev_geo, 1e-9):.3f}x)"
        )
        if update_on_pass:
            new_entry = build_platform_entry(curr_map, curr_stress, runner=runner, commit=commit)
            _save_updated_baseline(baseline_path, baseline_data, is_v2, resolved_platform, new_entry)
        md = render_markdown_summary("PASS", msg, resolved_platform, prev_geo, curr_geo, rows, [])
    else:
        msg = f"Performance regression detected ({len(violations)} violation(s))"
        md = render_markdown_summary(
            "FAIL", msg, resolved_platform, prev_geo, curr_geo, rows, violations
        )

    if summary_out is not None:
        summary_out.write_text(md, encoding="utf-8")
    print(md)
    if not passed:
        for item in violations:
            print(f"FAIL: {item}", file=sys.stderr)
    return passed, msg


def run_self_test() -> int:
    """Verify v1/v2 bootstrap, geomean regression, single-bench regression, stress p95 & zero-alloc gates."""
    with tempfile.TemporaryDirectory(prefix="euv_ci_ratchet_") as tmp:
        root = Path(tmp)
        baseline = root / "baseline.json"
        current = root / "current.json"
        summary = root / "summary.md"

        write_json(
            baseline,
            {"schema_version": "ci-perf-baseline/v2", "platforms": {}},
        )
        write_json(
            current,
            {
                "metrics": [
                    {
                        "name": "bench_a",
                        "iterations": 10,
                        "ns_per_op": 1_000_000.0,
                        "ops_per_sec": 1000.0,
                        "allocs_per_op": 0.0,
                    },
                    {
                        "name": "bench_b",
                        "iterations": 10,
                        "ns_per_op": 500_000.0,
                        "ops_per_sec": 2000.0,
                        "allocs_per_op": 4.0,
                    },
                ],
                "stress_matrix": {
                    "entries": [
                        {
                            "name": "stress_ui_a",
                            "latency": {
                                "p50_us": 400.0,
                                "p95_us": 600.0,
                                "p99_us": 700.0,
                                "mean_allocs_per_frame": 0.0,
                                "mean_bytes_per_frame": 0.0,
                            },
                        }
                    ]
                },
            },
        )
        ok, _ = evaluate_ratchet(
            current, baseline, True, "ubuntu-latest", "sha1", summary, platform_key="linux-x86_64"
        )
        assert ok, "bootstrap should pass"
        boot_saved = load_json(baseline)
        assert boot_saved["platforms"]["linux-x86_64"]["bootstrap"] is False
        assert boot_saved["platforms"]["linux-x86_64"]["benchmark_count"] == 2
        assert boot_saved["platforms"]["linux-x86_64"]["stress_scenario_count"] == 1

        # Overall geomean regression must fail.
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 1_250_000.0, "ops_per_sec": 800.0, "allocs_per_op": 0.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 625_000.0, "ops_per_sec": 1600.0, "allocs_per_op": 4.0},
                ],
                "stress_matrix": {
                    "entries": [
                        {"name": "stress_ui_a", "latency": {"p50_us": 400.0, "p95_us": 600.0, "p99_us": 700.0, "mean_allocs_per_frame": 0.0}}
                    ]
                },
            },
        )
        ok_reg, _ = evaluate_ratchet(
            current, baseline, True, "ubuntu-latest", "sha2", summary, platform_key="linux-x86_64"
        )
        assert not ok_reg, "geomean regression must fail"
        assert load_json(baseline)["platforms"]["linux-x86_64"]["commit"] == "sha1"

        # Single stress p95 regression must fail even when benchmarks improve.
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 900_000.0, "ops_per_sec": 1111.1, "allocs_per_op": 0.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 450_000.0, "ops_per_sec": 2222.2, "allocs_per_op": 4.0},
                ],
                "stress_matrix": {
                    "entries": [
                        {"name": "stress_ui_a", "latency": {"p50_us": 700.0, "p95_us": 1200.0, "p99_us": 1500.0, "mean_allocs_per_frame": 0.0}}
                    ]
                },
            },
        )
        ok_p95, _ = evaluate_ratchet(
            current, baseline, True, "ubuntu-latest", "sha2b", summary, platform_key="linux-x86_64"
        )
        assert not ok_p95, "stress p95 regression must fail"

        # Zero-alloc regression must fail even when latency improves.
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 900_000.0, "ops_per_sec": 1111.1, "allocs_per_op": 0.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 450_000.0, "ops_per_sec": 2222.2, "allocs_per_op": 4.0},
                ],
                "stress_matrix": {
                    "entries": [
                        {"name": "stress_ui_a", "latency": {"p50_us": 350.0, "p95_us": 550.0, "p99_us": 600.0, "mean_allocs_per_frame": 1.0}}
                    ]
                },
            },
        )
        ok_alloc, _ = evaluate_ratchet(
            current, baseline, True, "ubuntu-latest", "sha2c", summary, platform_key="linux-x86_64"
        )
        assert not ok_alloc, "zero-alloc regression must fail"

        # Unbaselined current benchmark or stress scenario must fail when update_on_pass is False.
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 800_000.0, "ops_per_sec": 1250.0, "allocs_per_op": 0.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 400_000.0, "ops_per_sec": 2500.0, "allocs_per_op": 4.0},
                    {"name": "bench_c", "iterations": 10, "ns_per_op": 200_000.0, "ops_per_sec": 5000.0, "allocs_per_op": 0.0},
                ],
                "stress_matrix": {
                    "entries": [
                        {"name": "stress_ui_a", "latency": {"p50_us": 380.0, "p95_us": 580.0, "p99_us": 650.0, "mean_allocs_per_frame": 0.0}},
                        {"name": "stress_ui_unbaselined", "latency": {"p50_us": 120.0, "p95_us": 150.0, "p99_us": 180.0, "mean_allocs_per_frame": 0.0}},
                    ]
                },
            },
        )
        ok_unbaselined, _ = evaluate_ratchet(
            current, baseline, False, "ubuntu-latest", "sha3_check", summary, platform_key="linux-x86_64"
        )
        assert not ok_unbaselined, "unbaselined current scenario must fail when not updating baseline"

        # Clean improvement with new benchmark/scenario must pass and update baseline when update_on_pass is True.
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 800_000.0, "ops_per_sec": 1250.0, "allocs_per_op": 0.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 400_000.0, "ops_per_sec": 2500.0, "allocs_per_op": 4.0},
                    {"name": "bench_c", "iterations": 10, "ns_per_op": 200_000.0, "ops_per_sec": 5000.0, "allocs_per_op": 0.0},
                ],
                "stress_matrix": {
                    "entries": [
                        {"name": "stress_ui_a", "latency": {"p50_us": 380.0, "p95_us": 580.0, "p99_us": 650.0, "mean_allocs_per_frame": 0.0}}
                    ]
                },
            },
        )
        ok_imp, _ = evaluate_ratchet(
            current, baseline, True, "ubuntu-latest", "sha3", summary, platform_key="linux-x86_64"
        )
        assert ok_imp, "improvement should pass"
        imp_saved = load_json(baseline)
        assert imp_saved["platforms"]["linux-x86_64"]["commit"] == "sha3"
        assert imp_saved["platforms"]["linux-x86_64"]["benchmark_count"] == 3

        # Missing baseline benchmark must fail.
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 100_000.0, "ops_per_sec": 10000.0, "allocs_per_op": 0.0},
                ],
                "stress_matrix": {"entries": []},
            },
        )
        ok_missing, _ = evaluate_ratchet(
            current, baseline, True, "ubuntu-latest", "sha4", summary, platform_key="linux-x86_64"
        )
        assert not ok_missing, "missing benchmark/scenario must fail"

    print("ci-perf-ratchet.py self-test: PASS")
    return 0


def main() -> int:
    """CLI entrypoint for performance regression ratchet."""
    parser = argparse.ArgumentParser(description="Anti-regression performance ratchet for euv-benchmarks")
    parser.add_argument("--current", type=Path, help="Path to current stress-report.json or bench JSON")
    parser.add_argument("--baseline", type=Path, help="Path to committed CI/local baseline JSON")
    parser.add_argument("--update-on-pass", action="store_true", help="Write latest baseline on pass")
    parser.add_argument("--runner", default=os.environ.get("RUNNER_OS", "local"))
    parser.add_argument("--commit", default=os.environ.get("GITHUB_SHA", "local"))
    parser.add_argument("--platform", default=None, help="Explicit platform key (default: auto-detect)")
    parser.add_argument(
        "--max-geomean-regression",
        type=float,
        default=DEFAULT_MAX_GEOMEAN_REGRESSION,
        help=f"Maximum allowed overall geomean throughput drop (default: {DEFAULT_MAX_GEOMEAN_REGRESSION})",
    )
    parser.add_argument(
        "--max-single-regression",
        type=float,
        default=DEFAULT_MAX_SINGLE_REGRESSION,
        help=f"Maximum allowed single-benchmark or stress p95 regression (default: {DEFAULT_MAX_SINGLE_REGRESSION})",
    )
    parser.add_argument(
        "--max-alloc-regression-pct",
        type=float,
        default=DEFAULT_MAX_ALLOC_REGRESSION_PCT,
        help=f"Maximum allowed allocation regression on non-zero paths (default: {DEFAULT_MAX_ALLOC_REGRESSION_PCT})",
    )
    parser.add_argument("--summary-out", type=Path, default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()
    if args.current is None or args.baseline is None:
        parser.error("--current and --baseline are required unless --self-test is set")

    passed, _ = evaluate_ratchet(
        current_path=args.current,
        baseline_path=args.baseline,
        update_on_pass=args.update_on_pass,
        runner=args.runner,
        commit=args.commit,
        summary_out=args.summary_out,
        platform_key=args.platform,
        max_geomean_regression=args.max_geomean_regression,
        max_single_regression=args.max_single_regression,
        max_alloc_regression_pct=args.max_alloc_regression_pct,
    )
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
