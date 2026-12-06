#!/usr/bin/env python3
"""Deterministic full and incremental line + branch coverage gate for euv."""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

WORKSPACE_SRC_PREFIXES: tuple[str, ...] = (
    "src/",
    "core/src/",
    "macros/src/",
    "ui/src/",
    "cli/src/",
    "docs/src/",
    "automation/src/",
    "performance/src/",
    "example/src/",
)
HUNK_RE = re.compile(r"^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@")


def normalize_rel_path(path_str: str, repo_root: Path) -> str:
    """Normalize an absolute or relative path into a repo-relative POSIX path."""
    path_obj = Path(path_str)
    if path_obj.is_absolute():
        try:
            return path_obj.resolve().relative_to(repo_root.resolve()).as_posix()
        except ValueError:
            return path_obj.as_posix()
    return path_obj.as_posix().lstrip("./")


def is_tracked_source_file(rel_path: str) -> bool:
    """Return True when rel_path belongs to workspace library/binary production sources."""
    if not rel_path.endswith(".rs"):
        return False
    if "/tests/" in rel_path or rel_path.startswith("tests/"):
        return False
    return any(rel_path.startswith(prefix) for prefix in WORKSPACE_SRC_PREFIXES)


def collect_changed_lines(repo_root: Path, base_ref: str | None) -> dict[str, set[int]]:
    """Collect added or modified 1-based line numbers across Rust production sources."""
    changed: dict[str, set[int]] = {}
    diff_cmds: list[list[str]] = []
    resolved_base: str | None = base_ref
    if not resolved_base:
        env_base = os.environ.get("GITHUB_BASE_REF", "").strip()
        if env_base:
            resolved_base = f"origin/{env_base}"
        else:
            probe = subprocess.run(
                ["git", "rev-parse", "--verify", "--quiet", "origin/master"],
                cwd=repo_root,
                capture_output=True,
                text=True,
                check=False,
            )
            if probe.returncode == 0:
                resolved_base = "origin/master"
            else:
                resolved_base = "HEAD"

    if resolved_base and resolved_base != "HEAD":
        mb = subprocess.run(
            ["git", "merge-base", resolved_base, "HEAD"],
            cwd=repo_root,
            capture_output=True,
            text=True,
            check=False,
        )
        if mb.returncode == 0 and mb.stdout.strip():
            diff_cmds.append(
                ["git", "diff", "--unified=0", "--no-color", mb.stdout.strip(), "--", "*.rs"]
            )
        else:
            diff_cmds.append(
                ["git", "diff", "--unified=0", "--no-color", resolved_base, "--", "*.rs"]
            )
    else:
        diff_cmds.append(["git", "diff", "--unified=0", "--no-color", "HEAD", "--", "*.rs"])

    for cmd in diff_cmds:
        res = subprocess.run(cmd, cwd=repo_root, capture_output=True, text=True, check=False)
        if res.returncode != 0:
            continue
        cur_file: str | None = None
        for raw_line in res.stdout.splitlines():
            if raw_line.startswith("+++ b/"):
                candidate = raw_line[6:].strip()
                cur_file = candidate if is_tracked_source_file(candidate) else None
                continue
            if cur_file is None:
                continue
            match = HUNK_RE.match(raw_line)
            if match:
                start_line = int(match.group(1))
                count = int(match.group(2)) if match.group(2) is not None else 1
                if count > 0:
                    bucket = changed.setdefault(cur_file, set())
                    for line_no in range(start_line, start_line + count):
                        bucket.add(line_no)

    untracked = subprocess.run(
        ["git", "ls-files", "--others", "--exclude-standard", "--", "*.rs"],
        cwd=repo_root,
        capture_output=True,
        text=True,
        check=False,
    )
    if untracked.returncode == 0:
        for rel in untracked.stdout.splitlines():
            rel_clean = rel.strip()
            if not is_tracked_source_file(rel_clean):
                continue
            full_path = repo_root / rel_clean
            if full_path.is_file():
                line_total = len(full_path.read_text(encoding="utf-8", errors="ignore").splitlines())
                if line_total > 0:
                    changed.setdefault(rel_clean, set()).update(range(1, line_total + 1))

    return changed


def compute_line_counts_from_segments(segments: list[list[Any]]) -> dict[int, int]:
    """Derive instrumented 1-based line execution counts from llvm-cov segments."""
    line_counts: dict[int, int] = {}
    if not segments:
        return line_counts
    for idx, seg in enumerate(segments):
        if len(seg) < 6:
            continue
        start_line = int(seg[0])
        count = int(seg[2])
        has_count = bool(seg[3])
        is_gap = bool(seg[5])
        if not has_count or is_gap:
            continue
        if idx + 1 < len(segments) and len(segments[idx + 1]) >= 2:
            next_line = int(segments[idx + 1][0])
            next_col = int(segments[idx + 1][1])
            end_line = next_line if next_col > 1 else max(start_line, next_line - 1)
        else:
            end_line = start_line
        for line_no in range(start_line, end_line + 1):
            prev = line_counts.get(line_no)
            if prev is None or count > prev:
                line_counts[line_no] = count
    return line_counts


def pct(covered: int, total: int) -> float:
    """Compute percentage in [0.0, 100.0] returning 100.0 when total == 0."""
    if total <= 0:
        return 100.0
    return (covered * 100.0) / float(total)


def evaluate_coverage(
    cov_data: dict[str, Any],
    repo_root: Path,
    changed_lines: dict[str, set[int]],
    min_inc_line: float,
    min_inc_branch: float,
    min_full_line: float,
    min_full_branch: float,
) -> dict[str, Any]:
    """Evaluate full-workspace and incremental line/branch coverage from llvm-cov export JSON."""
    data_list = cov_data.get("data", [])
    files = data_list[0].get("files", []) if data_list else []

    full_lines_covered = 0
    full_lines_total = 0
    full_branches_covered = 0
    full_branches_total = 0

    inc_lines_covered = 0
    inc_lines_total = 0
    inc_branches_covered = 0
    inc_branches_total = 0

    uncovered_inc_lines: list[str] = []
    uncovered_inc_branches: list[str] = []
    per_crate: dict[str, dict[str, int]] = {}

    for entry in files:
        raw_name = entry.get("filename", "")
        rel_path = normalize_rel_path(raw_name, repo_root)
        if not is_tracked_source_file(rel_path):
            continue

        summary = entry.get("summary", {})
        line_sum = summary.get("lines", {})
        branch_sum = summary.get("branches", {})
        f_l_cov = int(line_sum.get("covered", 0))
        f_l_tot = int(line_sum.get("count", 0))
        f_b_cov = int(branch_sum.get("covered", 0))
        f_b_tot = int(branch_sum.get("count", 0))

        full_lines_covered += f_l_cov
        full_lines_total += f_l_tot
        full_branches_covered += f_b_cov
        full_branches_total += f_b_tot

        crate_key = rel_path.split("/", 1)[0] if "/" in rel_path else "root"
        bucket = per_crate.setdefault(
            crate_key,
            {"lines_covered": 0, "lines_total": 0, "branches_covered": 0, "branches_total": 0},
        )
        bucket["lines_covered"] += f_l_cov
        bucket["lines_total"] += f_l_tot
        bucket["branches_covered"] += f_b_cov
        bucket["branches_total"] += f_b_tot

        target_lines = changed_lines.get(rel_path)
        if not target_lines:
            continue

        line_counts = compute_line_counts_from_segments(entry.get("segments", []))
        for line_no in sorted(target_lines):
            if line_no not in line_counts:
                continue
            inc_lines_total += 1
            if line_counts[line_no] > 0:
                inc_lines_covered += 1
            else:
                uncovered_inc_lines.append(f"{rel_path}:{line_no}")

        span_counts: dict[tuple[int, int, int, int], list[int]] = {}
        for branch in entry.get("branches", []):
            if len(branch) < 9:
                continue
            b_line = int(branch[0])
            if b_line not in target_lines:
                continue
            span_key = (int(branch[0]), int(branch[1]), int(branch[2]), int(branch[3]))
            taken_cnt = int(branch[4])
            false_cnt = int(branch[5])
            prev = span_counts.get(span_key)
            if prev is None:
                span_counts[span_key] = [taken_cnt, false_cnt]
            else:
                prev[0] += taken_cnt
                prev[1] += false_cnt

        for span_key in sorted(span_counts.keys()):
            b_line = span_key[0]
            taken_cnt, false_cnt = span_counts[span_key]
            inc_branches_total += 2
            if taken_cnt > 0:
                inc_branches_covered += 1
            else:
                uncovered_inc_branches.append(f"{rel_path}:{b_line} (true-branch=0)")
            if false_cnt > 0:
                inc_branches_covered += 1
            else:
                uncovered_inc_branches.append(f"{rel_path}:{b_line} (false-branch=0)")

    full_line_pct = round(pct(full_lines_covered, full_lines_total), 2)
    full_branch_pct = round(pct(full_branches_covered, full_branches_total), 2)
    inc_line_pct = round(pct(inc_lines_covered, inc_lines_total), 2)
    inc_branch_pct = round(pct(inc_branches_covered, inc_branches_total), 2)

    failures: list[str] = []
    if inc_line_pct + 1e-9 < min_inc_line:
        failures.append(
            f"incremental line coverage {inc_line_pct:.2f}% ({inc_lines_covered}/{inc_lines_total}) < required {min_inc_line:.2f}%"
        )
    if inc_branch_pct + 1e-9 < min_inc_branch:
        failures.append(
            f"incremental branch coverage {inc_branch_pct:.2f}% ({inc_branches_covered}/{inc_branches_total}) < required {min_inc_branch:.2f}%"
        )
    if full_line_pct + 1e-9 < min_full_line:
        failures.append(
            f"full-workspace line coverage {full_line_pct:.2f}% ({full_lines_covered}/{full_lines_total}) < required {min_full_line:.2f}%"
        )
    if full_branch_pct + 1e-9 < min_full_branch:
        failures.append(
            f"full-workspace branch coverage {full_branch_pct:.2f}% ({full_branches_covered}/{full_branches_total}) < required {min_full_branch:.2f}%"
        )

    return {
        "schema_version": "euv-coverage-report/v1",
        "verdict": "pass" if not failures else "fail",
        "full": {
            "lines_covered": full_lines_covered,
            "lines_total": full_lines_total,
            "line_percent": full_line_pct,
            "branches_covered": full_branches_covered,
            "branches_total": full_branches_total,
            "branch_percent": full_branch_pct,
            "min_line_percent": min_full_line,
            "min_branch_percent": min_full_branch,
        },
        "incremental": {
            "lines_covered": inc_lines_covered,
            "lines_total": inc_lines_total,
            "line_percent": inc_line_pct,
            "branches_covered": inc_branches_covered,
            "branches_total": inc_branches_total,
            "branch_percent": inc_branch_pct,
            "min_line_percent": min_inc_line,
            "min_branch_percent": min_inc_branch,
            "uncovered_lines": uncovered_inc_lines[:100],
            "uncovered_branches": uncovered_inc_branches[:100],
            "uncovered_lines_total": len(uncovered_inc_lines),
            "uncovered_branches_total": len(uncovered_inc_branches),
        },
        "crates": {
            crate: {
                "line_percent": round(pct(vals["lines_covered"], vals["lines_total"]), 2),
                "branch_percent": round(pct(vals["branches_covered"], vals["branches_total"]), 2),
                **vals,
            }
            for crate, vals in sorted(per_crate.items())
        },
        "failures": failures,
    }


def run_self_test() -> int:
    """Execute deterministic self-tests for full and incremental line + branch enforcement."""
    root = Path("/tmp/euv-cov-selftest")
    sample_cov = {
        "data": [
            {
                "files": [
                    {
                        "filename": "/tmp/euv-cov-selftest/core/src/demo/fn.rs",
                        "summary": {
                            "lines": {"covered": 3, "count": 4},
                            "branches": {"covered": 2, "count": 2},
                        },
                        "segments": [
                            [10, 1, 5, True, True, False],
                            [11, 1, 5, True, True, False],
                            [12, 1, 0, True, True, False],
                            [13, 1, 2, True, True, False],
                        ],
                        "branches": [
                            [10, 5, 10, 20, 3, 0, 0, 0, 4],
                            [10, 5, 10, 20, 0, 2, 0, 0, 4],
                            [12, 5, 12, 20, 0, 1, 0, 0, 4],
                        ],
                    }
                ]
            }
        ]
    }
    pass_res = evaluate_coverage(
        sample_cov,
        root,
        {"core/src/demo/fn.rs": {10, 11}},
        100.0,
        100.0,
        75.0,
        100.0,
    )
    assert pass_res["verdict"] == "pass", pass_res
    fail_inc = evaluate_coverage(
        sample_cov,
        root,
        {"core/src/demo/fn.rs": {10, 12}},
        100.0,
        100.0,
        75.0,
        100.0,
    )
    assert fail_inc["verdict"] == "fail", fail_inc
    assert len(fail_inc["failures"]) == 2, fail_inc
    assert "core/src/demo/fn.rs:12" in fail_inc["incremental"]["uncovered_lines"]
    assert "core/src/demo/fn.rs:12 (true-branch=0)" in fail_inc["incremental"]["uncovered_branches"]
    fail_full = evaluate_coverage(
        sample_cov,
        root,
        {"core/src/demo/fn.rs": {10}},
        100.0,
        100.0,
        90.0,
        100.0,
    )
    assert fail_full["verdict"] == "fail", fail_full
    print("coverage-gate.py self-test: PASS")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Euv line + branch coverage gate")
    parser.add_argument("--self-test", action="store_true", help="Run built-in validator self-tests")
    parser.add_argument("--cov-json", type=Path, help="Path to cargo llvm-cov --json output")
    parser.add_argument("--repo-root", type=Path, default=Path("."), help="Repository root path")
    parser.add_argument("--base-ref", type=str, default=None, help="Git base ref for incremental diff")
    parser.add_argument("--baseline", type=Path, default=None, help="Optional baseline JSON path")
    parser.add_argument("--min-incremental-line", type=float, default=None)
    parser.add_argument("--min-incremental-branch", type=float, default=None)
    parser.add_argument("--min-full-line", type=float, default=None)
    parser.add_argument("--min-full-branch", type=float, default=None)
    parser.add_argument("--update-baseline", action="store_true", help="Write measured full coverage into baseline")
    parser.add_argument("--json-out", type=Path, default=None, help="Optional report output JSON path")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()
    if not args.cov_json or not args.cov_json.is_file():
        print("ERROR: --cov-json must point to an existing llvm-cov JSON file", file=sys.stderr)
        return 2

    baseline_cfg: dict[str, Any] = {}
    if args.baseline and args.baseline.is_file():
        baseline_cfg = json.loads(args.baseline.read_text(encoding="utf-8"))

    min_inc_line = (
        args.min_incremental_line
        if args.min_incremental_line is not None
        else float(baseline_cfg.get("min_incremental_line_percent", 100.0))
    )
    min_inc_branch = (
        args.min_incremental_branch
        if args.min_incremental_branch is not None
        else float(baseline_cfg.get("min_incremental_branch_percent", 100.0))
    )
    min_full_line = (
        args.min_full_line
        if args.min_full_line is not None
        else float(baseline_cfg.get("min_full_line_percent", 100.0))
    )
    min_full_branch = (
        args.min_full_branch
        if args.min_full_branch is not None
        else float(baseline_cfg.get("min_full_branch_percent", 100.0))
    )

    repo_root = args.repo_root.resolve()
    cov_data = json.loads(args.cov_json.read_text(encoding="utf-8"))
    changed_lines = collect_changed_lines(repo_root, args.base_ref)
    report = evaluate_coverage(
        cov_data,
        repo_root,
        changed_lines,
        min_inc_line,
        min_inc_branch,
        min_full_line,
        min_full_branch,
    )

    if args.update_baseline and args.baseline:
        new_baseline = {
            "schema_version": "euv-coverage-baseline/v1",
            "target_full_line_percent": 100.0,
            "target_full_branch_percent": 100.0,
            "min_incremental_line_percent": 100.0,
            "min_incremental_branch_percent": 100.0,
            "min_full_line_percent": report["full"]["line_percent"],
            "min_full_branch_percent": report["full"]["branch_percent"],
            "measured_full_lines_covered": report["full"]["lines_covered"],
            "measured_full_lines_total": report["full"]["lines_total"],
            "measured_full_branches_covered": report["full"]["branches_covered"],
            "measured_full_branches_total": report["full"]["branches_total"],
        }
        args.baseline.parent.mkdir(parents=True, exist_ok=True)
        args.baseline.write_text(json.dumps(new_baseline, indent=2) + "\n", encoding="utf-8")

    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    full = report["full"]
    inc = report["incremental"]
    print(
        f"[coverage-gate] full: lines={full['line_percent']:.2f}% "
        f"({full['lines_covered']}/{full['lines_total']}), "
        f"branches={full['branch_percent']:.2f}% "
        f"({full['branches_covered']}/{full['branches_total']})"
    )
    print(
        f"[coverage-gate] incremental: lines={inc['line_percent']:.2f}% "
        f"({inc['lines_covered']}/{inc['lines_total']}), "
        f"branches={inc['branch_percent']:.2f}% "
        f"({inc['branches_covered']}/{inc['branches_total']})"
    )
    if report["failures"]:
        for msg in report["failures"]:
            print(f"[coverage-gate] FAIL: {msg}", file=sys.stderr)
        for loc in inc["uncovered_lines"][:30]:
            print(f"  uncovered line: {loc}", file=sys.stderr)
        for loc in inc["uncovered_branches"][:30]:
            print(f"  uncovered branch: {loc}", file=sys.stderr)
        return 1
    print("[coverage-gate] PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
