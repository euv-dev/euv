#!/usr/bin/env python3
"""Run complete UI libtest inventories in bounded processes under native crate coverage.

Cargo owns the build, environment, reporting and final verdict. Its synchronous
host runner finishes all work before Cargo can advance to the next executable.
"""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time


TARGETS = re.compile(r"(euv_example|euv_agent_app)-[0-9a-f]+")
SERIAL = ("hitch", "budget_compliant", "cached_water", "::perf::", "instant_responsive", "latency")
SWEEPS = ("all_26_pages", "all_showcase", "all_23_routes", "responsive_five_widths", "all_viewports", "multi_viewport")


def schedule(names):
    serial, sweeps, other = [], [], []
    for name in names:
        if any(key in name for key in SERIAL):
            serial.append(name)
        elif any(key in name for key in SWEEPS):
            sweeps.append(name)
        else:
            other.append(name)
    sweeps.sort(key=lambda name: "all_26_pages" not in name)
    cases = sweeps + other
    count = min(4, len(cases))
    return serial, [cases[i::count] for i in range(count)]


def run_binary(argv):
    exe, *args = argv
    match = TARGETS.fullmatch(Path(exe).name)
    if not match or args not in ([], ["--test-threads=1"]):
        os.execvp(exe, argv)
    import ui_verify as ui
    start = time.monotonic()
    deadline = ui.Deadline(3600)
    cwd = Path.cwd()
    for sig in (signal.SIGTERM, signal.SIGINT):
        signal.signal(sig, lambda number, frame: deadline.cancel(f"signal {number}"))
    listing = ui.invoke([exe, "--list"], cwd, 60, deadline=deadline)
    if listing.returncode:
        print(listing.stderr, file=sys.stderr)
        return 1
    rows = listing.stdout.strip().splitlines()
    names = ui.inventory(listing.stdout)
    if not re.fullmatch(rf"{len(names)} tests?, 0 benchmarks", rows[-1]):
        raise ValueError(f"unexpected libtest inventory for {exe}: {rows[-1]}")
    serial, batches = schedule(names)

    def run(cases):
        return ui.test_batch(exe, cwd, match[1], "coverage", cases, 3600, deadline)

    reports = [run(serial)] if serial else []
    if batches:
        with ThreadPoolExecutor(max_workers=len(batches)) as pool:
            reports.extend(pool.map(run, batches))
    result = ui.combine(reports)
    passed = result["passed"] and sorted(result["cases"]) == sorted(names) and not deadline.reason()
    print(f"coverage: {match[1]} {result['ok']}/{len(names)} in {time.monotonic() - start:.3f}s", file=sys.stderr)
    if not passed:
        print(deadline.reason() or result.get("error", "invalid case inventory"), file=sys.stderr)
    return 0 if passed else 1


def checked_counts(row, prefix=""):
    if not isinstance(row, dict):
        raise ValueError(f"missing {prefix}counts")
    covered, total = row.get(prefix + "covered"), row.get(prefix + "total")
    if type(covered) is not int or type(total) is not int or not 0 <= covered <= total:
        raise ValueError(f"invalid {prefix}counts")
    return covered, total


def validate_report(report):
    if not isinstance(report, dict) or report.get("passed") is not True or report.get("failed_gates") != []:
        raise ValueError("missing or inconsistent native coverage verdict")
    files = report.get("files")
    if not isinstance(files, list) or not files:
        raise ValueError("empty coverage file inventory")
    for metric in ("lines", "branches"):
        full = checked_counts(report.get("full_" + metric))
        changed = checked_counts(report.get("inc_" + metric))
        if not full[1] or changed[1] > full[1] or changed[0] > full[0]:
            raise ValueError(f"empty or inconsistent coverage totals for {metric}")
        counts = [checked_counts(row, metric + "_") for row in files]
        if full != (sum(n for n, _ in counts), sum(n for _, n in counts)):
            raise ValueError(f"coverage file counts do not match totals for {metric}")


def run_coverage(argv):
    options = argv[:argv.index("--")] if "--" in argv else argv
    positions = [i for i, arg in enumerate(options) if arg == "--json-out" or arg.startswith("--json-out=")]
    if not positions:
        os.execvp(argv[0], argv)
    if len(positions) != 1:
        raise ValueError("expected one --json-out path")
    index = positions[0]
    inline = options[index].startswith("--json-out=")
    end = index + (1 if inline else 2)
    if end > len(options):
        raise ValueError("missing --json-out path")
    path = options[index].partition("=")[2] if inline else options[index + 1]
    if not path or path.startswith("-"):
        raise ValueError("invalid --json-out path")
    output = Path(path)
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent, prefix=".coverage-") as temp:
        fresh = Path(temp) / "report.json"
        pending = Path(temp) / "pending.json"
        pending.write_text(json.dumps({"passed": False, "failed_gates": ["coverage incomplete"]}), encoding="utf-8")
        pending.replace(output)
        command = [*argv[:index], "--json-out", str(fresh), *argv[end:]]
        code = subprocess.run(command, check=False).returncode
        try:
            report = json.loads(fresh.read_text(encoding="utf-8"))
            if code and isinstance(report, dict) and report.get("passed") is False:
                fresh.replace(output)
                return code
            if code:
                return code
            validate_report(report)
        except (OSError, ValueError) as exc:
            print(f"invalid coverage report: {exc}", file=sys.stderr)
            return code or 1
        fresh.replace(output)
        return 0


def main(argv):
    if argv[:1] == ["--run"] and len(argv) >= 2:
        return run_binary(argv[1:])
    if argv[:2] != ["crate", "coverage"]:
        raise ValueError("expected crate coverage with the native gate arguments")
    runner = Path(__file__).resolve()
    if os.name == "posix" and not re.search(r"\s", str(runner) + sys.executable):
        version = subprocess.check_output(["rustc", "+stable", "-vV"], text=True, timeout=20)
        host = next(line[6:] for line in version.splitlines() if line.startswith("host: "))
        key = "CARGO_TARGET_" + host.upper().replace("-", "_") + "_RUNNER"
        os.environ.setdefault(key, f"{sys.executable} -B {runner} --run")
    return run_coverage(argv)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
