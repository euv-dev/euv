#!/usr/bin/env python3
"""Fair CI-stage performance ratchet for euv-performance benchmark reports.

Compares the latest `euv-performance --json` report against the committed CI
baseline (`performance/observability/baselines/ci-perf-baseline.json`):
- On initial bootstrap (`"bootstrap": true`), records the first real CI runner
  baseline and exits 0.
- On subsequent CI runs, fails immediately (exit 1) if any baseline benchmark
  is missing or if overall geometric-mean throughput is lower than the previous
  recorded baseline.
- On pass with `--update-on-pass`, writes the latest benchmark measurements
  into the baseline file so the GitHub Actions workflow can commit and push it.
"""

from __future__ import annotations

import argparse
import datetime
import json
import math
import os
import sys
import tempfile
from pathlib import Path
from typing import Any


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as handle:
        data = json.load(handle)
    if not isinstance(data, dict):
        raise ValueError(f"Expected JSON object in {path}")
    return data


def extract_metrics_map(report: dict[str, Any]) -> dict[str, dict[str, Any]]:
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


def compute_geo_mean(values: list[float]) -> float:
    if not values:
        return 0.0
    log_sum = sum(math.log(max(v, 1e-9)) for v in values)
    return math.exp(log_sum / len(values))


def build_baseline_payload(
    metrics_map: dict[str, dict[str, Any]],
    runner: str,
    commit: str,
) -> dict[str, Any]:
    ordered = [metrics_map[k] for k in sorted(metrics_map.keys())]
    geo_mean = compute_geo_mean([m["ops_per_sec"] for m in ordered])
    now_utc = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return {
        "schema_version": "ci-perf-baseline/v1",
        "bootstrap": False,
        "runner": runner,
        "commit": commit,
        "updated_at": now_utc,
        "benchmark_count": len(ordered),
        "geo_mean_ops_per_sec": round(geo_mean, 4),
        "metrics": ordered,
    }


def write_json(path: Path, payload: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as handle:
        json.dump(payload, handle, indent=2, sort_keys=False)
        handle.write("\n")


def render_markdown_summary(
    status: str,
    reason: str,
    prev_geo: float,
    curr_geo: float,
    rows: list[tuple[str, float, float, float]],
) -> str:
    ratio = (curr_geo / prev_geo) if prev_geo > 0.0 else 1.0
    lines = [
        f"## CI Performance Ratchet: {status}",
        "",
        f"- Result: {reason}",
        f"- Previous GeoMean: `{prev_geo:.2f} ops/s`",
        f"- Current GeoMean: `{curr_geo:.2f} ops/s` (`{ratio:.3f}x`)",
        "",
        "| Benchmark | Baseline (ops/s) | Current (ops/s) | Speedup |",
        "| --- | ---: | ---: | ---: |",
    ]
    for name, base_ops, curr_ops, mult in rows:
        lines.append(f"| `{name}` | {base_ops:.1f} | {curr_ops:.1f} | {mult:.3f}x |")
    lines.append("")
    return "\n".join(lines)


def evaluate_ratchet(
    current_path: Path,
    baseline_path: Path,
    update_on_pass: bool,
    runner: str,
    commit: str,
    summary_out: Path | None = None,
) -> tuple[bool, str]:
    current_report = load_json(current_path)
    curr_map = extract_metrics_map(current_report)

    if not baseline_path.exists():
        baseline_data: dict[str, Any] = {"bootstrap": True, "metrics": []}
    else:
        baseline_data = load_json(baseline_path)

    if baseline_data.get("bootstrap", False):
        new_payload = build_baseline_payload(curr_map, runner=runner, commit=commit)
        if update_on_pass:
            write_json(baseline_path, new_payload)
        rows = [
            (name, curr_map[name]["ops_per_sec"], curr_map[name]["ops_per_sec"], 1.0)
            for name in sorted(curr_map.keys())
        ]
        geo = new_payload["geo_mean_ops_per_sec"]
        msg = (
            f"Bootstrapped initial CI baseline ({len(curr_map)} benchmarks, "
            f"geo_mean={geo:.2f} ops/s)"
        )
        md = render_markdown_summary("BOOTSTRAP", msg, geo, geo, rows)
        if summary_out is not None:
            summary_out.write_text(md, encoding="utf-8")
        print(md)
        return True, msg

    base_map = extract_metrics_map(baseline_data)
    missing = sorted(set(base_map.keys()) - set(curr_map.keys()))
    if missing:
        msg = f"Missing {len(missing)} baseline benchmarks: {', '.join(missing)}"
        print(f"FAIL: {msg}", file=sys.stderr)
        return False, msg

    common_names = sorted(base_map.keys())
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
    new_names = sorted(set(curr_map.keys()) - set(base_map.keys()))
    for n in new_names:
        rows.append((n, 0.0, curr_map[n]["ops_per_sec"], 1.0))

    passed = curr_geo >= prev_geo
    if passed:
        msg = (
            f"Performance improved/maintained on {len(common_names)} common benchmarks "
            f"({curr_geo:.2f} >= {prev_geo:.2f} ops/s, {curr_geo / prev_geo:.3f}x)"
        )
        if update_on_pass:
            new_payload = build_baseline_payload(curr_map, runner=runner, commit=commit)
            write_json(baseline_path, new_payload)
        md = render_markdown_summary("PASS", msg, prev_geo, curr_geo, rows)
    else:
        msg = (
            f"Performance regressed on {len(common_names)} common benchmarks "
            f"({curr_geo:.2f} < {prev_geo:.2f} ops/s, {curr_geo / prev_geo:.3f}x)"
        )
        md = render_markdown_summary("FAIL", msg, prev_geo, curr_geo, rows)

    if summary_out is not None:
        summary_out.write_text(md, encoding="utf-8")
    print(md)
    return passed, msg


def run_self_test() -> int:
    with tempfile.TemporaryDirectory(prefix="euv_ci_ratchet_") as tmp:
        root = Path(tmp)
        baseline = root / "baseline.json"
        current = root / "current.json"
        summary = root / "summary.md"

        write_json(baseline, {"schema_version": "ci-perf-baseline/v1", "bootstrap": True, "metrics": []})
        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 1000.0, "ops_per_sec": 1000.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 500.0, "ops_per_sec": 2000.0},
                ]
            },
        )
        ok, _ = evaluate_ratchet(current, baseline, True, "ubuntu-latest", "sha1", summary)
        assert ok, "bootstrap should pass"
        boot_saved = load_json(baseline)
        assert boot_saved["bootstrap"] is False
        assert boot_saved["benchmark_count"] == 2

        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 1200.0, "ops_per_sec": 833.3},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 600.0, "ops_per_sec": 1666.7},
                ]
            },
        )
        ok_reg, _ = evaluate_ratchet(current, baseline, True, "ubuntu-latest", "sha2", summary)
        assert not ok_reg, "regression must fail"
        assert load_json(baseline)["commit"] == "sha1", "failed run must not overwrite baseline"

        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 800.0, "ops_per_sec": 1250.0},
                    {"name": "bench_b", "iterations": 10, "ns_per_op": 400.0, "ops_per_sec": 2500.0},
                    {"name": "bench_c", "iterations": 10, "ns_per_op": 200.0, "ops_per_sec": 5000.0},
                ]
            },
        )
        ok_imp, _ = evaluate_ratchet(current, baseline, True, "ubuntu-latest", "sha3", summary)
        assert ok_imp, "improvement should pass"
        imp_saved = load_json(baseline)
        assert imp_saved["commit"] == "sha3"
        assert imp_saved["benchmark_count"] == 3

        write_json(
            current,
            {
                "metrics": [
                    {"name": "bench_a", "iterations": 10, "ns_per_op": 100.0, "ops_per_sec": 10000.0},
                ]
            },
        )
        ok_missing, _ = evaluate_ratchet(current, baseline, True, "ubuntu-latest", "sha4", summary)
        assert not ok_missing, "missing benchmark must fail"

    print("ci-perf-ratchet.py self-test: PASS")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="CI-stage performance ratchet for euv-performance")
    parser.add_argument("--current", type=Path, help="Path to current euv-performance JSON report")
    parser.add_argument("--baseline", type=Path, help="Path to committed CI baseline JSON")
    parser.add_argument("--update-on-pass", action="store_true", help="Write latest baseline on pass")
    parser.add_argument("--runner", default=os.environ.get("RUNNER_OS", "ubuntu-latest"))
    parser.add_argument("--commit", default=os.environ.get("GITHUB_SHA", "local"))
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
    )
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
