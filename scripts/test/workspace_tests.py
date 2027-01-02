#!/usr/bin/env python3
"""Run a complete Cargo workspace while keeping timing-sensitive tests serial.

Usage: python3.14 -B scripts/test/workspace_tests.py [cli-fast|fast] [--test-threads N] [--phase-timeout SECONDS]

The default flavor is detected from the workspace root's Cargo.toml.  Pass
``cli-fast`` or ``fast`` explicitly when a workspace defines both profiles.
Timing-sensitive phases run first and never overlap the parallel phase.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import os
from pathlib import Path
import shlex
import signal
import subprocess
import sys
try:
    import tomllib
except ModuleNotFoundError:
    tomllib = None


STRICT_TEST_FILTER = "tests::video_worker_wake::"
STRICT_BLENDER_BUDGET_FILTER = "test_blend_50k_triangle_performance_budget"
SHARED_GLOBAL_STATE_FILTERS = (
    "clipboard",
    "_copy",
    "_paste",
    "_cut",
    "webview_sheet",
    "external_url",
    "mobile_touch_selection_cross_node_paragraphs",
    "scoped_system_event_hooks",
    "eva_code_block_full_markdown_suite",
    "chat_message_thread_and_composer",
    "json_tree_parses_filters",
    "streaming_markdown_in_place_code_block",
    "idle_settle",
    "settle_idle",
    "fullscreen_verification::",
    "showcase_navbar_transitions_to_idle",
    "qa_round1_static_idle",
    "idle_signal_mutation",
    "runner_idle_has_pending_work",
    "window_min_size_toggle_maximize",
    "guest_display_list_ticks_caret_blink_maximize",
    "live_fetch_",
    "cli_update_push_watch",
    "hyperlane_",
    "proxy_hot_update",
    "cli_servers_increment",
    "cli_dev_server_",
    "hot_ota_",
    "blender_live_sync_",
    "updater_recovery::",
    "release_updater",
    "release_update_controller",
    "updater_http_handler",
    "updater_content_length",
    "red_bug4_",
    "red_bug7_",
    "red_bug9_",
    "guest_bridge_async_http",
    "notification_target_route",
    "showcase_updater_",
    "showcase_wasm_hot_update",
)
STRICT_TEST_FILTERS = (
    STRICT_TEST_FILTER,
    STRICT_BLENDER_BUDGET_FILTER,
    *SHARED_GLOBAL_STATE_FILTERS,
)
DEFAULT_PHASE_TIMEOUT_SECONDS = 900
TIMEOUT_EXIT_CODE = 124


@dataclass(frozen=True)
class Phase:
    name: str
    cargo_args: tuple[str, ...]
    test_args: tuple[str, ...]
    threads: int


@dataclass(frozen=True)
class Flavor:
    profile: str
    all_features: bool
    lib_only: bool
    parallel_excludes: tuple[str, ...]
    serial_phases: tuple[Phase, ...]


FLAVORS = {
    "cli-fast": Flavor(
        profile="cli-fast",
        all_features=True,
        lib_only=False,
        parallel_excludes=("euv-benchmarks",),
        serial_phases=(
            Phase(
                "video worker wake (serial)",
                ("--workspace", "--exclude", "euv-benchmarks"),
                STRICT_TEST_FILTERS,
                1,
            ),
            Phase(
                "performance benchmarks (serial)",
                ("-p", "euv-benchmarks"),
                (),
                1,
            ),
        ),
    ),
    "fast": Flavor(
        profile="fast",
        all_features=False,
        lib_only=True,
        parallel_excludes=("euv-agent-app", "euv-agent-runtime"),
        serial_phases=(
            Phase("agent app (serial)", ("-p", "euv-agent-app", "--lib"), (), 1),
            Phase("agent runtime (serial)", ("-p", "euv-agent-runtime", "--lib"), (), 1),
        ),
    ),
}


def _load_toml(path: Path) -> dict:
    if tomllib is None:
        raise ValueError("workspace_tests requires Python 3.11+ (missing stdlib tomllib)")
    with path.open("rb") as file:
        return tomllib.load(file)


def find_workspace_root(start: Path) -> Path:
    for candidate in (start, *start.parents):
        manifest = candidate / "Cargo.toml"
        if not manifest.is_file():
            continue
        data = _load_toml(manifest)
        if "workspace" in data:
            return candidate
    raise ValueError("no Cargo workspace found in the current directory or its parents")


def detect_flavor(root: Path) -> str:
    data = _load_toml(root / "Cargo.toml")
    profiles = data.get("profile", {})
    matches = [name for name in FLAVORS if name in profiles]
    if len(matches) == 1:
        return matches[0]
    if not matches:
        raise ValueError("cannot detect a supported profile; pass cli-fast or fast explicitly")
    raise ValueError("multiple supported profiles found; pass cli-fast or fast explicitly")


def cargo_command(flavor: Flavor, phase: Phase) -> list[str]:
    command = ["cargo", "test", "--profile", flavor.profile]
    if flavor.all_features:
        command.append("--all-features")
    command.extend(phase.cargo_args)
    command.extend(("--", "--nocapture", f"--test-threads={phase.threads}"))
    command.extend(phase.test_args)
    return command


def terminate_process_group(process: subprocess.Popen[bytes]) -> None:
    if os.name != "posix":
        try:
            subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                           capture_output=True, timeout=5, check=False)
        except (OSError, subprocess.TimeoutExpired):
            pass
        if process.poll() is None:
            process.kill()
        process.wait()
        return
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        process.wait(timeout=1)
    except subprocess.TimeoutExpired:
        pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait()


def run_phase(root: Path, command: list[str], threads: int, timeout: int) -> int:
    env = os.environ.copy()
    env["CARGO_INCREMENTAL"] = "0"
    env["RUST_TEST_THREADS"] = str(threads)
    print(f"\n==> {shlex.join(command)}", flush=True)
    if os.name == "posix":
        process = subprocess.Popen(command, cwd=root, env=env, start_new_session=True)
    else:
        process = subprocess.Popen(command, cwd=root, env=env, creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)

    def terminate(signum, _frame):
        raise SystemExit(128 + signum)

    previous = signal.signal(signal.SIGTERM, terminate)
    try:
        returncode = process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        terminate_process_group(process)
        return TIMEOUT_EXIT_CODE
    except KeyboardInterrupt:
        terminate_process_group(process)
        return 130
    except SystemExit:
        terminate_process_group(process)
        raise
    finally:
        signal.signal(signal.SIGTERM, previous)
    if returncode < 0:
        return 128 - returncode
    return returncode


def positive_int(value: str) -> int:
    try:
        number = int(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError("must be an integer") from error
    if number < 1:
        raise argparse.ArgumentTypeError("must be at least 1")
    return number


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("flavor", nargs="?", choices=tuple(FLAVORS), help="profile flavor (default: autodetect)")
    parser.add_argument(
        "--test-threads",
        type=positive_int,
        default=min(8, os.cpu_count() or 1),
        help="parallel libtest threads for ordinary tests (default: min(8, CPU count))",
    )
    parser.add_argument(
        "--phase-timeout",
        type=positive_int,
        default=DEFAULT_PHASE_TIMEOUT_SECONDS,
        help=f"per-phase timeout in seconds (default: {DEFAULT_PHASE_TIMEOUT_SECONDS})",
    )
    parser.add_argument("--dry-run", action="store_true", help="print Cargo commands without running them")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    toml_errors = (tomllib.TOMLDecodeError,) if tomllib is not None else ()
    try:
        root = find_workspace_root(Path.cwd())
        flavor_name = args.flavor or detect_flavor(root)
        manifest = _load_toml(root / "Cargo.toml")
        if flavor_name not in manifest.get("profile", {}):
            raise ValueError(f"workspace does not define profile {flavor_name!r}")
    except (OSError, ValueError, *toml_errors) as error:
        print(f"workspace_tests: {error}", file=sys.stderr)
        return 2

    flavor = FLAVORS[flavor_name]
    phases = list(flavor.serial_phases)
    parallel_args = ["--workspace"]
    for package in flavor.parallel_excludes:
        parallel_args.extend(("--exclude", package))
    if flavor.lib_only:
        parallel_args.append("--lib")
    # The same filter includes the strict suite in its serial phase and excludes
    # it here, so every selected test runs exactly once across the two phases.
    parallel_test_args = (
        ()
        if flavor.lib_only
        else tuple(arg for item in STRICT_TEST_FILTERS for arg in ("--skip", item))
    )
    phases.append(
        Phase(
            "remaining workspace tests (parallel)",
            tuple(parallel_args),
            parallel_test_args,
            args.test_threads,
        )
    )

    if args.dry_run:
        for phase in phases:
            print(shlex.join(cargo_command(flavor, phase)))
        return 0

    failures: list[tuple[str, int]] = []
    for phase in phases:
        returncode = run_phase(root, cargo_command(flavor, phase), phase.threads, args.phase_timeout)
        if returncode in (130, 143):
            return returncode
        if returncode:
            if returncode == TIMEOUT_EXIT_CODE:
                print(
                    f"workspace_tests: {phase.name} timed out after {args.phase_timeout}s",
                    file=sys.stderr,
                    flush=True,
                )
            else:
                print(
                    f"workspace_tests: {phase.name} failed with exit code {returncode}",
                    file=sys.stderr,
                    flush=True,
                )
            failures.append((phase.name, returncode))

    if failures:
        return failures[0][1]
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
