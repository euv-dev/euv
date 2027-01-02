#!/usr/bin/env python3
"""Parallel batch automation orchestrator with build-once binaries and isolated OS lanes."""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from typing import Any

DEFAULT_WORKSPACE = Path(__file__).resolve().parents[2]
DEFAULT_SUITES_DIR = Path(__file__).resolve().parent / "automation_suites"
SUITE_SCHEMA_VERSION = "euv-automation-suite/v1"
BATCH_SCHEMA_VERSION = "euv-automation-batch/v1"
WASM_MAGIC = b"\x00asm"
CANONICAL_PACKAGE_ORDER = (
    "euv-automation",
    "euv-core",
    "euv-ui",
    "euv-showcase",
)
LIBTEST_CASE_RE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)\b", re.MULTILINE)
LIBTEST_SUMMARY_RE = re.compile(
    r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
    re.MULTILINE,
)


def utc_now_iso() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def elapsed_ms(start_perf: float) -> float:
    return round((time.perf_counter() - start_perf) * 1000.0, 3)


def kill_process_tree(proc: subprocess.Popen[str]) -> None:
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
            res = subprocess.run(
                ["taskkill", "/PID", str(proc.pid), "/T", "/F"],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=2,
                check=False,
            )
            if res.returncode == 0:
                return
        except (OSError, subprocess.TimeoutExpired):
            pass
    if proc.poll() is None:
        try:
            proc.kill()
        except ProcessLookupError:
            pass


class ProcessTracker:
    """Thread-safe registry for cancelling running child process groups under --fail-fast."""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._procs: set[subprocess.Popen[str]] = set()
        self._cancelled = False
        self._cancel_reason: str | None = None

    @property
    def cancelled(self) -> bool:
        with self._lock:
            return self._cancelled

    @property
    def cancel_reason(self) -> str | None:
        with self._lock:
            return self._cancel_reason

    def register(self, proc: subprocess.Popen[str]) -> bool:
        with self._lock:
            if self._cancelled:
                should_kill = True
            else:
                self._procs.add(proc)
                should_kill = False
        if should_kill:
            kill_process_tree(proc)
            return False
        return True

    def unregister(self, proc: subprocess.Popen[str]) -> None:
        with self._lock:
            self._procs.discard(proc)

    def cancel_all(self, reason: str) -> None:
        with self._lock:
            if self._cancelled:
                return
            self._cancelled = True
            self._cancel_reason = reason
            active = list(self._procs)
        for proc in active:
            kill_process_tree(proc)


def run_process_isolated(
    argv: list[str],
    cwd: Path,
    env: dict[str, str],
    timeout_sec: float,
    tracker: ProcessTracker | None = None,
) -> tuple[int, str, str, bool]:
    """Run a command in its own process group and kill the entire group on timeout or cancel."""
    options: dict[str, Any] = {
        "cwd": str(cwd),
        "stdout": subprocess.PIPE,
        "stderr": subprocess.PIPE,
        "encoding": "utf-8",
        "errors": "replace",
        "env": env,
    }
    if os.name == "posix":
        options["start_new_session"] = True
    else:
        options["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP

    proc = subprocess.Popen(argv, **options)
    if tracker is not None and not tracker.register(proc):
        try:
            stdout, stderr = proc.communicate(timeout=1.0)
        except subprocess.TimeoutExpired:
            kill_process_tree(proc)
            stdout, stderr = "", ""
        return 130, stdout, stderr, False
    try:
        try:
            stdout, stderr = proc.communicate(timeout=timeout_sec)
            timed_out = False
        except subprocess.TimeoutExpired as exc:
            timed_out = True
            kill_process_tree(proc)
            try:
                stdout, stderr = proc.communicate(timeout=1.0)
            except subprocess.TimeoutExpired:
                stdout = (
                    exc.output.decode("utf-8", "replace")
                    if isinstance(exc.output, bytes)
                    else (exc.output or "")
                )
                stderr = (
                    exc.stderr.decode("utf-8", "replace")
                    if isinstance(exc.stderr, bytes)
                    else (exc.stderr or "")
                )
            return 124, stdout, stderr, timed_out
        if os.name == "posix":
            kill_process_tree(proc)
        return int(proc.returncode), stdout, stderr, timed_out
    finally:
        if tracker is not None:
            tracker.unregister(proc)


def load_suite_manifests(suites_dir: Path) -> list[dict[str, Any]]:
    if not suites_dir.is_dir():
        raise ValueError(f"suites directory not found: {suites_dir}")
    manifests: list[dict[str, Any]] = []
    seen_suites: set[str] = set()
    seen_lanes: set[str] = set()
    for path in sorted(suites_dir.glob("*.json")):
        raw = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(raw, dict):
            raise ValueError(f"suite manifest must be a JSON object: {path}")
        if raw.get("schema_version") != SUITE_SCHEMA_VERSION:
            raise ValueError(
                f"{path.name}: expected schema_version {SUITE_SCHEMA_VERSION!r}, got {raw.get('schema_version')!r}"
            )
        suite_id = str(raw.get("id", "")).strip()
        if not suite_id or suite_id in seen_suites:
            raise ValueError(f"{path.name}: missing or duplicate suite id {suite_id!r}")
        seen_suites.add(suite_id)
        lanes = raw.get("lanes")
        if not isinstance(lanes, list) or not lanes:
            raise ValueError(f"{path.name}: suite must declare a non-empty lanes list")
        for lane in lanes:
            lane_id = str(lane.get("id", "")).strip()
            if not lane_id or lane_id in seen_lanes:
                raise ValueError(f"{path.name}: missing or duplicate lane id {lane_id!r}")
            seen_lanes.add(lane_id)
            if not lane.get("package") or not lane.get("crate"):
                raise ValueError(f"{path.name}: lane {lane_id!r} missing package or crate")
            filters = lane.get("filters")
            if not isinstance(filters, list) or not filters:
                raise ValueError(f"{path.name}: lane {lane_id!r} must have non-empty filters")
        raw["_source_path"] = str(path)
        manifests.append(raw)
    if not manifests:
        raise ValueError(f"no suite manifests found in {suites_dir}")
    return manifests


def select_suites(
    manifests: list[dict[str, Any]],
    tier: str,
    explicit_suites: list[str],
    with_guest_wasm: bool,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    requested: list[str] = []
    for item in explicit_suites:
        for part in item.split(","):
            cleaned = part.strip()
            if cleaned:
                requested.append(cleaned)
    by_id = {m["id"]: m for m in manifests}
    if requested:
        unknown = [name for name in requested if name not in by_id]
        if unknown:
            raise ValueError(f"unknown suite id(s): {', '.join(unknown)}")
        candidates = [by_id[name] for name in dict.fromkeys(requested)]
    else:
        candidates = [m for m in manifests if tier in m.get("tiers", [])]

    active: list[dict[str, Any]] = []
    skipped: list[dict[str, Any]] = []
    for suite in candidates:
        if suite.get("requires_guest_wasm") and not with_guest_wasm:
            skipped.append(
                {
                    "id": suite["id"],
                    "status": "skipped",
                    "reason": "--with-guest-wasm not enabled",
                    "lane_count": len(suite["lanes"]),
                }
            )
            continue
        active.append(suite)
    return active, skipped


def ordered_packages_for_lanes(lanes: list[dict[str, Any]]) -> list[str]:
    needed = {lane["package"] for lane in lanes}
    ordered = [pkg for pkg in CANONICAL_PACKAGE_ORDER if pkg in needed]
    extras = sorted(needed - set(ordered))
    return ordered + extras


def build_test_binaries(
    workspace: Path,
    profile: str,
    packages: list[str],
    env: dict[str, str],
    timeout_sec: int,
) -> dict[str, dict[str, Any]]:
    cmd = [
        "cargo",
        "test",
        "--no-run",
        "--profile",
        profile,
        "--all-features",
    ]
    for pkg in packages:
        cmd.extend(["-p", pkg])
    cmd.extend(["--lib", "--message-format=json"])

    rc, stdout, stderr, timed_out = run_process_isolated(cmd, workspace, env, timeout_sec)
    expected_crates = {pkg.replace("-", "_") for pkg in packages}
    artifacts: dict[str, dict[str, Any]] = {}
    compiler_errors: list[str] = []
    for line in stdout.splitlines():
        if not line.startswith("{"):
            continue
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if row.get("reason") == "compiler-message" and row.get("message", {}).get("level") == "error":
            compiler_errors.append(row["message"].get("rendered") or row["message"].get("message", ""))
        if row.get("reason") != "compiler-artifact":
            continue
        if not row.get("executable") or not row.get("profile", {}).get("test"):
            continue
        crate_name = row.get("target", {}).get("name")
        if crate_name not in expected_crates:
            continue
        exe_path = Path(row["executable"])
        if not exe_path.is_file():
            raise RuntimeError(f"missing built test executable for {crate_name}: {exe_path}")
        artifacts[crate_name] = {
            "executable": str(exe_path),
            "cwd": str(Path(row["manifest_path"]).parent) if row.get("manifest_path") else str(workspace),
            "fresh": bool(row.get("fresh", False)),
        }
    if timed_out:
        raise RuntimeError(f"build-once cargo test --no-run timed out after {timeout_sec}s")
    if rc != 0:
        detail = ("\n".join(compiler_errors) + "\n" + stderr)[-4000:]
        raise RuntimeError(f"build-once cargo test --no-run failed (exit {rc}):\n{detail}")
    missing = sorted(expected_crates - set(artifacts))
    if missing:
        raise RuntimeError(
            f"build-once cargo test --no-run missed test binaries for: {', '.join(missing)}"
        )
    return artifacts


def ensure_real_guest_wasm(
    workspace: Path,
    work_dir: Path,
    env: dict[str, str],
    explicit_wasm: Path | None,
    explicit_euv_bin: Path | None,
    profile: str,
    timeout_sec: int,
) -> Path:
    candidate = explicit_wasm
    if candidate is None and env.get("EUV_REAL_GUEST_WASM_V1"):
        candidate = Path(env["EUV_REAL_GUEST_WASM_V1"])
    if candidate is not None:
        if not candidate.is_file():
            raise RuntimeError(f"prebuilt guest wasm not found: {candidate}")
        header = candidate.read_bytes()[:4]
        if header != WASM_MAGIC:
            raise RuntimeError(f"prebuilt guest wasm lacks WASM magic header: {candidate}")
        return candidate.resolve()

    resolved_target_dir: Path | None = None
    if explicit_euv_bin is not None:
        euv_bin = explicit_euv_bin.resolve()
        if not euv_bin.is_file():
            raise RuntimeError(f"--euv-bin not found: {euv_bin}")
    else:
        build_rc, build_out, build_err, build_to = run_process_isolated(
            [
                "cargo",
                "build",
                "--profile",
                profile,
                "-p",
                "euv-cli",
                "--bin",
                "euv",
                "--message-format=json",
            ],
            workspace,
            env,
            timeout_sec,
        )
        if build_to or build_rc != 0:
            raise RuntimeError(f"failed building euv-cli for guest wasm (exit {build_rc}): {build_err[-2000:]}")
        euv_bin_found: Path | None = None
        for line in build_out.splitlines():
            if not line.startswith("{"):
                continue
            try:
                row = json.loads(line)
            except json.JSONDecodeError:
                continue
            if (
                row.get("reason") == "compiler-artifact"
                and row.get("target", {}).get("name") == "euv"
                and row.get("executable")
            ):
                candidate_exe = Path(row["executable"]).resolve()
                if candidate_exe.is_file():
                    euv_bin_found = candidate_exe
        if euv_bin_found is not None:
            euv_bin = euv_bin_found
            resolved_target_dir = euv_bin.parent.parent
        else:
            bin_name = "euv.exe" if os.name == "nt" else "euv"
            local_target = (workspace / "target").resolve()
            env_target = Path(env.get("CARGO_TARGET_DIR", str(local_target))).resolve()
            local_bin = (local_target / profile / bin_name).resolve()
            env_bin = (env_target / profile / bin_name).resolve()
            if local_bin.is_file():
                euv_bin = local_bin
                resolved_target_dir = local_target
            elif env_bin.is_file():
                euv_bin = env_bin
                resolved_target_dir = env_target
            else:
                raise RuntimeError(f"built euv binary missing at {env_bin} (and {local_bin})")

    out_wasm = (work_dir / "showcase-v1.wasm").resolve()
    out_wasm.parent.mkdir(parents=True, exist_ok=True)
    guest_env = dict(env)
    guest_env["EUV_BUILD_VERSION"] = "0.99.1"
    if resolved_target_dir is not None:
        guest_env["CARGO_TARGET_DIR"] = str(resolved_target_dir)
    rc, stdout, stderr, timed_out = run_process_isolated(
        [
            str(euv_bin),
            "update",
            "build-guest",
            "--package",
            "euv-showcase",
            "--path",
            str(workspace),
            "--out",
            str(out_wasm),
            "--version",
            "0.99.1",
            "--skip-wasm-opt",
            "--json",
        ],
        workspace,
        guest_env,
        timeout_sec,
    )
    if timed_out or rc != 0 or not out_wasm.is_file():
        raise RuntimeError(
            f"failed building showcase guest wasm (exit {rc}, timeout={timed_out}):\n"
            f"{stdout[-1500:]}\n{stderr[-1500:]}"
        )
    if out_wasm.read_bytes()[:4] != WASM_MAGIC:
        raise RuntimeError(f"compiled guest wasm lacks WASM magic header: {out_wasm}")
    return out_wasm


def parse_libtest_output(stdout: str, exit_code: int) -> dict[str, Any]:
    cases = LIBTEST_CASE_RE.findall(stdout)
    passed_names = [name for name, status in cases if status == "ok"]
    failed_names = [name for name, status in cases if status == "FAILED"]
    ignored_names = [name for name, status in cases if status == "ignored"]
    summaries = LIBTEST_SUMMARY_RE.findall(stdout)

    if summaries:
        summary_passed = sum(int(p) for _, p, _, _ in summaries)
        summary_failed = sum(int(f) for _, _, f, _ in summaries)
        summary_ignored = sum(int(i) for _, _, _, i in summaries)
    else:
        summary_passed = len(passed_names)
        summary_failed = len(failed_names)
        summary_ignored = len(ignored_names)

    error_reason: str | None = None
    if exit_code != 0:
        error_reason = f"test process exited with code {exit_code}"
    elif summary_failed > 0 or failed_names:
        error_reason = f"{max(summary_failed, len(failed_names))} test(s) failed"
    elif summary_ignored > 0 or ignored_names:
        error_reason = f"ignored tests are not allowed ({max(summary_ignored, len(ignored_names))} ignored)"
    elif summary_passed == 0:
        error_reason = "zero tests executed (passed == 0)"

    return {
        "passed": error_reason is None,
        "tests_passed": summary_passed,
        "tests_failed": max(summary_failed, len(failed_names)),
        "tests_ignored": max(summary_ignored, len(ignored_names)),
        "failed_cases": failed_names,
        "ignored_cases": ignored_names,
        "error": error_reason,
    }


def run_single_lane(
    suite_id: str,
    lane: dict[str, Any],
    artifact: dict[str, Any],
    base_env: dict[str, str],
    guest_wasm_v1: Path | None,
    default_timeout: int,
    fail_fast: bool,
    tracker: ProcessTracker,
) -> dict[str, Any]:
    lane_id = lane["id"]
    if tracker.cancelled:
        return {
            "id": lane_id,
            "suite_id": suite_id,
            "package": lane["package"],
            "crate": lane["crate"],
            "status": "cancelled",
            "passed": False,
            "exit_code": None,
            "elapsed_ms": 0.0,
            "tests_passed": 0,
            "tests_failed": 0,
            "tests_ignored": 0,
            "error": tracker.cancel_reason or "cancelled by --fail-fast",
        }

    start = time.perf_counter()
    timeout_sec = int(lane.get("timeout_sec") or default_timeout)
    cmd = [artifact["executable"], "--color", "never", "--test-threads=1"]
    if lane.get("exact"):
        cmd.append("--exact")
    cmd.extend(lane["filters"])

    with tempfile.TemporaryDirectory(prefix=f"euv-batch-{lane_id}-") as temp_dir:
        lane_home = Path(temp_dir) / "home"
        xdg_config = lane_home / ".config"
        xdg_data = lane_home / ".local" / "share"
        xdg_config.mkdir(parents=True, exist_ok=True)
        xdg_data.mkdir(parents=True, exist_ok=True)
        lane_env = dict(base_env)
        lane_env.update(
            {
                "CARGO_INCREMENTAL": "0",
                "CARGO_TERM_COLOR": "never",
                "RUST_TEST_THREADS": "1",
                "TMPDIR": temp_dir,
                "TEMP": temp_dir,
                "TMP": temp_dir,
                "HOME": str(lane_home),
                "EUV_AGENT_HOME": str(lane_home),
                "XDG_CONFIG_HOME": str(xdg_config),
                "XDG_DATA_HOME": str(xdg_data),
                "USERPROFILE": str(lane_home),
                "APPDATA": str(xdg_config),
                "LOCALAPPDATA": str(xdg_data),
            }
        )
        if guest_wasm_v1 is not None:
            lane_env["EUV_REAL_GUEST_WASM_V1"] = str(guest_wasm_v1)
            lane_env["EUV_REQUIRE_REAL_GUEST_WASM"] = "1"

        rc, stdout, stderr, timed_out = run_process_isolated(
            cmd,
            Path(artifact["cwd"]),
            lane_env,
            timeout_sec,
            tracker=tracker,
        )

    duration = elapsed_ms(start)
    if tracker.cancelled and rc == 130:
        return {
            "id": lane_id,
            "suite_id": suite_id,
            "package": lane["package"],
            "crate": lane["crate"],
            "status": "cancelled",
            "passed": False,
            "exit_code": rc,
            "elapsed_ms": duration,
            "tests_passed": 0,
            "tests_failed": 0,
            "tests_ignored": 0,
            "error": tracker.cancel_reason or "cancelled by --fail-fast",
        }

    if timed_out:
        error_msg = f"lane timed out after {timeout_sec}s"
        if fail_fast:
            tracker.cancel_all(f"fail-fast triggered by lane {lane_id}: {error_msg}")
        return {
            "id": lane_id,
            "suite_id": suite_id,
            "package": lane["package"],
            "crate": lane["crate"],
            "status": "failed",
            "passed": False,
            "exit_code": 124,
            "elapsed_ms": duration,
            "tests_passed": 0,
            "tests_failed": 0,
            "tests_ignored": 0,
            "error": error_msg,
            "output_tail": (stdout + "\n" + stderr)[-3000:],
        }

    parsed = parse_libtest_output(stdout, rc)
    passed = parsed["passed"]
    result: dict[str, Any] = {
        "id": lane_id,
        "suite_id": suite_id,
        "package": lane["package"],
        "crate": lane["crate"],
        "status": "passed" if passed else "failed",
        "passed": passed,
        "exit_code": rc,
        "elapsed_ms": duration,
        "tests_passed": parsed["tests_passed"],
        "tests_failed": parsed["tests_failed"],
        "tests_ignored": parsed["tests_ignored"],
        "failed_cases": parsed["failed_cases"],
    }
    if not passed:
        result["error"] = parsed["error"]
        result["output_tail"] = (stdout + "\n" + stderr)[-3000:]
        if fail_fast:
            tracker.cancel_all(f"fail-fast triggered by lane {lane_id}: {parsed['error']}")
    return result


def write_json_atomic(path: Path, payload: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path: Path | None = None
    try:
        with tempfile.NamedTemporaryFile(
            dir=str(path.parent), mode="w", encoding="utf-8", delete=False
        ) as handle:
            tmp_path = Path(handle.name)
            json.dump(payload, handle, indent=2, ensure_ascii=False)
            handle.write("\n")
        os.replace(tmp_path, path)
    finally:
        if tmp_path is not None:
            tmp_path.unlink(missing_ok=True)


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--workspace", type=Path, default=DEFAULT_WORKSPACE)
    parser.add_argument("--suites-dir", type=Path, default=DEFAULT_SUITES_DIR)
    parser.add_argument("--tier", choices=("quick", "gate", "full"), default="gate")
    parser.add_argument("--suite", action="append", default=[], help="Explicit suite id(s) to run.")
    parser.add_argument("--with-guest-wasm", action="store_true", default=False)
    parser.add_argument("--guest-wasm-v1", type=Path, default=None)
    parser.add_argument("--euv-bin", type=Path, default=None)
    parser.add_argument("--profile", default="cli-fast")
    parser.add_argument("--target-dir", type=Path, default=None)
    parser.add_argument("--max-workers", type=int, default=0)
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--fail-fast", action="store_true", default=False)
    parser.add_argument("--json-out", type=Path, default=None)
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    workspace = args.workspace.resolve()
    suites_dir = args.suites_dir.resolve()
    start_total = time.perf_counter()

    base_env = os.environ.copy()
    base_env["CARGO_INCREMENTAL"] = "0"
    base_env["RUST_TEST_THREADS"] = "1"
    if args.target_dir is not None:
        base_env["CARGO_TARGET_DIR"] = str(args.target_dir.resolve())

    report: dict[str, Any] = {
        "schema_version": BATCH_SCHEMA_VERSION,
        "tier": args.tier,
        "with_guest_wasm": bool(args.with_guest_wasm),
        "fail_fast": bool(args.fail_fast),
        "timestamp_utc": utc_now_iso(),
        "workspace": str(workspace),
        "elapsed_ms": 0.0,
        "build_ms": 0.0,
        "guest_wasm_build_ms": 0.0,
        "guest_wasm_v1": None,
        "passed": False,
        "totals": {
            "lanes_total": 0,
            "lanes_passed": 0,
            "lanes_failed": 0,
            "lanes_skipped": 0,
            "lanes_cancelled": 0,
            "tests_passed": 0,
            "tests_failed": 0,
        },
        "suites": [],
        "lanes": [],
    }

    temp_root = Path(tempfile.mkdtemp(prefix="euv-automation-batch-"))
    try:
        manifests = load_suite_manifests(suites_dir)
        active_suites, skipped_suites = select_suites(
            manifests, args.tier, args.suite, args.with_guest_wasm
        )
        lane_specs: list[tuple[str, dict[str, Any]]] = [
            (suite["id"], lane) for suite in active_suites for lane in suite["lanes"]
        ]
        if not lane_specs:
            raise RuntimeError("no automation lanes selected for execution")

        guest_wasm_v1: Path | None = None
        if args.with_guest_wasm:
            guest_start = time.perf_counter()
            guest_wasm_v1 = ensure_real_guest_wasm(
                workspace,
                temp_root / "guest-wasm",
                base_env,
                args.guest_wasm_v1,
                args.euv_bin,
                args.profile,
                args.timeout,
            )
            report["guest_wasm_build_ms"] = elapsed_ms(guest_start)
            report["guest_wasm_v1"] = str(guest_wasm_v1)

        packages = ordered_packages_for_lanes([lane for _, lane in lane_specs])
        build_start = time.perf_counter()
        artifacts = build_test_binaries(workspace, args.profile, packages, base_env, args.timeout)
        report["build_ms"] = elapsed_ms(build_start)

        worker_count = (
            args.max_workers
            if args.max_workers > 0
            else min(len(lane_specs), max(1, os.cpu_count() or 4))
        )
        tracker = ProcessTracker()
        lane_results_by_id: dict[str, dict[str, Any]] = {}
        with ThreadPoolExecutor(max_workers=worker_count) as pool:
            future_map = {
                pool.submit(
                    run_single_lane,
                    suite_id,
                    lane,
                    artifacts[lane["crate"]],
                    base_env,
                    guest_wasm_v1,
                    args.timeout,
                    args.fail_fast,
                    tracker,
                ): lane["id"]
                for suite_id, lane in lane_specs
            }
            for fut in as_completed(future_map):
                lid = future_map[fut]
                lane_results_by_id[lid] = fut.result()

        ordered_results = [lane_results_by_id[lane["id"]] for _, lane in lane_specs]
        report["lanes"] = ordered_results

        suite_summaries: list[dict[str, Any]] = []
        for suite in active_suites:
            s_lanes = [lane_results_by_id[lane["id"]] for lane in suite["lanes"]]
            s_passed = all(item["passed"] for item in s_lanes)
            suite_summaries.append(
                {
                    "id": suite["id"],
                    "status": "passed" if s_passed else "failed",
                    "lanes_passed": sum(1 for item in s_lanes if item["status"] == "passed"),
                    "lanes_total": len(s_lanes),
                    "tests_passed": sum(item["tests_passed"] for item in s_lanes),
                }
            )
        suite_summaries.extend(skipped_suites)
        report["suites"] = suite_summaries

        lanes_passed = sum(1 for r in ordered_results if r["status"] == "passed")
        lanes_failed = sum(1 for r in ordered_results if r["status"] == "failed")
        lanes_cancelled = sum(1 for r in ordered_results if r["status"] == "cancelled")
        tests_passed = sum(r["tests_passed"] for r in ordered_results)
        tests_failed = sum(r["tests_failed"] for r in ordered_results)
        report["totals"] = {
            "lanes_total": len(ordered_results),
            "lanes_passed": lanes_passed,
            "lanes_failed": lanes_failed,
            "lanes_skipped": sum(s.get("lane_count", 0) for s in skipped_suites),
            "lanes_cancelled": lanes_cancelled,
            "tests_passed": tests_passed,
            "tests_failed": tests_failed,
        }
        report["passed"] = (
            lanes_total_ok := len(ordered_results) > 0
            and lanes_failed == 0
            and lanes_cancelled == 0
            and tests_passed > 0
        )
        _ = lanes_total_ok
    except BaseException as exc:  # noqa: BLE001
        report["passed"] = False
        report["error"] = str(exc)
    finally:
        report["elapsed_ms"] = elapsed_ms(start_total)
        if args.json_out is not None:
            write_json_atomic(args.json_out, report)
        shutil.rmtree(temp_root, ignore_errors=True)

    for lane_res in report["lanes"]:
        print(
            f"[batch:{lane_res['id']}] status={lane_res['status']} "
            f"passed={lane_res['tests_passed']} failed={lane_res['tests_failed']} "
            f"elapsed={lane_res['elapsed_ms']:.0f}ms",
            flush=True,
        )
        if not lane_res["passed"] and lane_res.get("error"):
            print(f"  FAIL ({lane_res['id']}): {lane_res['error']}", file=sys.stderr, flush=True)
    if report.get("error"):
        print(f"automation_batch ERROR: {report['error']}", file=sys.stderr, flush=True)
    print(
        f"automation_batch {'PASS' if report['passed'] else 'FAIL'}: "
        f"lanes={report['totals']['lanes_passed']}/{report['totals']['lanes_total']} "
        f"tests={report['totals']['tests_passed']} elapsed={report['elapsed_ms']:.0f}ms",
        flush=True,
    )
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
