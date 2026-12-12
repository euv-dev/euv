#!/usr/bin/env python3
"""Run complete UI libtest inventories in bounded processes under native crate coverage.

Cargo owns the build, environment, reporting and final verdict. Its synchronous
host runner finishes all work before Cargo can advance to the next executable.
"""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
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
    os.execvp(argv[0], argv)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
