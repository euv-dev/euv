#!/usr/bin/env python3
"""Run the staged tree through the same gates as the rust PR workflow."""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import time

ANDROID_TARGETS = (
    "aarch64-linux-android",
    "armv7-linux-androideabi",
    "x86_64-linux-android",
)
EXTRA_ANDROID_TARGETS = (
    "armv7-linux-androideabi",
    "x86_64-linux-android",
)
EUV_TARGETS = (
    "aarch64-apple-darwin",
    "aarch64-apple-ios",
    "aarch64-apple-ios-sim",
    *ANDROID_TARGETS,
    "wasm32-unknown-unknown",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
)
COVERAGE_THRESHOLDS = (
    "--line-threshold 78",
    "--branch-threshold 58",
    "--inc-line-threshold 90",
    "--inc-branch-threshold 70",
)


class GateFailure(RuntimeError):
    def __init__(self, message: str, returncode: int = 1) -> None:
        super().__init__(message)
        self.returncode = returncode


def clean_env() -> dict[str, str]:
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    path_parts = [part for part in env.get("PATH", "").split(os.pathsep) if part]
    for extra in (str(Path.home() / ".cargo" / "bin"), str(Path.home() / ".local" / "bin")):
        if extra not in path_parts:
            path_parts.append(extra)
    env["PATH"] = os.pathsep.join(path_parts)
    env["RUSTUP_TOOLCHAIN"] = "stable"
    # Isolate wall-clock probes from other workspace tests, as on the CI runners.
    env["RUST_TEST_THREADS"] = "1"
    return env


def git(repo: Path, env: dict[str, str], *args: str, check: bool = True) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        ["git", "-C", str(repo), *args],
        cwd=str(repo),
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=check,
    )


def git_text(repo: Path, env: dict[str, str], *args: str) -> str:
    return git(repo, env, *args).stdout.decode("utf-8", "surrogateescape").strip()


def git_paths(repo: Path, env: dict[str, str], *args: str) -> list[str]:
    raw = git(repo, env, *args).stdout
    return [os.fsdecode(part) for part in raw.split(b"\0") if part]


def run_gate(label: str, argv: list[str], cwd: Path, env: dict[str, str]) -> None:
    print(f"pre-commit ({label}): {shlex.join(argv)}", flush=True)
    started = time.monotonic_ns()
    result = subprocess.run(argv, cwd=str(cwd), env=env, check=False)
    elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
    print(f"gate-time {label} {elapsed_ms}ms exit={result.returncode}", flush=True)
    if result.returncode != 0:
        raise GateFailure(f"gate failed: {label}", result.returncode)


def python_gate(label: str, script: str, cwd: Path, env: dict[str, str]) -> None:
    run_gate(label, [sys.executable, "-B", script], cwd, env)


def run_gates_parallel(
    tasks: list[tuple[str, list[str], Path, dict[str, str]]],
) -> None:
    if len(tasks) <= 1:
        for label, argv, cwd, env in tasks:
            run_gate(label, argv, cwd, env)
        return

    def execute(item: tuple[str, list[str], Path, dict[str, str]]) -> tuple[str, list[str], int, int]:
        label, argv, cwd, env = item
        started = time.monotonic_ns()
        result = subprocess.run(argv, cwd=str(cwd), env=env, check=False)
        elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
        return label, argv, result.returncode, elapsed_ms

    for label, argv, _, _ in tasks:
        print(f"pre-commit ({label}): {shlex.join(argv)}", flush=True)
    with ThreadPoolExecutor(max_workers=min(len(tasks), os.cpu_count() or 1)) as pool:
        outcomes = list(pool.map(execute, tasks))
    first_failure: tuple[str, int] | None = None
    for label, _, returncode, elapsed_ms in outcomes:
        print(f"gate-time {label} {elapsed_ms}ms exit={returncode}", flush=True)
        if returncode != 0 and first_failure is None:
            first_failure = (label, returncode)
    if first_failure is not None:
        raise GateFailure(f"gate failed: {first_failure[0]}", first_failure[1])


def ensure_cli_binary(snapshot: Path, env: dict[str, str]) -> Path:
    run_gate("ci build", ["cargo", "build", "--profile", "cli-fast", "-p", "euv-cli"], snapshot, env)
    exe_suffix = ".exe" if os.name == "nt" else ""
    return Path(env["CARGO_TARGET_DIR"]) / "cli-fast" / f"euv{exe_suffix}"


def is_relevant(path: str) -> bool:
    return (
        path.endswith((".rs", ".toml", ".lock"))
        or path.startswith(".githooks/")
        or path.startswith(("scripts/", ".github/actions/", ".github/workflows/"))
        or path.endswith((".tmpl", ".wgsl", ".glsl", ".hlsl", ".metal"))
    )


def is_format_source(path: str) -> bool:
    return path.endswith((".rs", ".toml"))


def resolve_base(repo: Path, env: dict[str, str]) -> str:
    for candidate in ("origin/master", "HEAD~1", "HEAD"):
        resolved = git(repo, env, "rev-parse", "--verify", "--quiet", candidate, check=False)
        if resolved.returncode == 0:
            return resolved.stdout.decode().strip()
    raise GateFailure("cannot resolve a coverage base ref")


def index_modes(repo: Path, env: dict[str, str]) -> dict[str, str]:
    modes: dict[str, str] = {}
    for record in git(repo, env, "ls-files", "--stage", "-z").stdout.split(b"\0"):
        if not record:
            continue
        header, path = record.split(b"\t", 1)
        mode = header.split()[0].decode()
        modes[os.fsdecode(path)] = mode
    return modes


def format_and_stage(repo: Path, snapshot: Path, env: dict[str, str], staged: list[str], dirty: set[str], original_tree: str, index_env: dict[str, str], cli: Path) -> str:
    format_scope = {path for path in staged if is_format_source(path)}
    if not format_scope:
        return original_tree

    if shutil.which("crate", path=env["PATH"]) is None:
        raise GateFailure("'crate' not found on PATH. Install with: cargo install --force crate-cli")
    print("pre-commit (euv): formatting staged snapshot (crate fmt + euv fmt, double-pass) ...", flush=True)
    for _ in range(2):
        run_gate("euv format", ["crate", "fmt"], snapshot, env)
        run_gate("euv format", [str(cli), "fmt"], snapshot, env)
    run_gate("euv format", ["cargo", "fmt", "--all"], snapshot, env)
    modified = set(git_paths(snapshot, env, "diff", "--name-only", "-z"))
    to_stage = sorted(modified & format_scope)
    if not to_stage:
        print("pre-commit: staged snapshot already formatted", flush=True)
        return original_tree
    if git_text(repo, index_env, "write-tree") != original_tree:
        raise GateFailure("index changed while the hook was running; rerun the commit")

    modes = index_modes(repo, index_env)
    for path in to_stage:
        source = snapshot / path
        if not source.is_file() or source.is_symlink():
            raise GateFailure(f"formatter removed staged file: {path}")
        oid = git_text(repo, index_env, "hash-object", "-w", "--path", path, str(source))
        destination = repo / path
        update_worktree = (
            path not in dirty
            and destination.is_file()
            and not destination.is_symlink()
            and git(repo, index_env, "diff", "--quiet", "--", path, check=False).returncode == 0
        )
        git(repo, index_env, "update-index", "--add", "--cacheinfo", modes[path], oid, path)
        if update_worktree:
            destination.write_bytes(source.read_bytes())
        print(f"pre-commit: staged formatted {path}", flush=True)
    return git_text(repo, index_env, "write-tree")


def require_targets(env: dict[str, str]) -> None:
    required = EUV_TARGETS
    result = subprocess.run(
        ["rustup", "target", "list", "--installed", "--toolchain", "stable"],
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise GateFailure(result.stderr or "cannot list installed stable Rust targets", result.returncode)
    installed = set(result.stdout.splitlines())
    missing = [target for target in required if target not in installed]
    if missing:
        raise GateFailure(
            "missing stable Rust target(s): " + ", ".join(missing)
            + ". Install with: rustup target add --toolchain stable " + " ".join(missing)
        )


def run_global_rust_gates(snapshot: Path, env: dict[str, str]) -> None:
    if env.get("GLOBAL_PRE_COMMIT_ACTIVE") == "1":
        return
    scripts = Path.home() / ".agents" / "skills" / "rust-standards" / "scripts"
    staged = git_paths(
        snapshot,
        env,
        "diff",
        "--cached",
        "--name-only",
        "--diff-filter=ACMR",
        "-z",
        "--",
        ":(exclude)target/*",
        ":(exclude)*.lock",
    )
    staged = [path for path in staged if path.endswith((".rs", ".toml"))]
    if not staged or not scripts.is_dir():
        return
    dep_check = Path.home() / ".git-hooks" / "dep_order_check.py"
    if not dep_check.is_file():
        dep_check = scripts.parent / "references" / "hooks" / "dep_order_check.py"
    if any(path.endswith(".toml") for path in staged) and dep_check.is_file():
        run_gate("rust dependency order", [sys.executable, "-B", str(dep_check), str(snapshot), str(scripts)], snapshot, env)
    staged_gate = scripts / "staged_file_gate.py"
    if staged_gate.is_file():
        run_gate("rust staged standards", [sys.executable, "-B", str(staged_gate), str(snapshot), "--staged"], snapshot, env)


def run_euv_gates(snapshot: Path, env: dict[str, str], base: str, artifacts: Path, cli: Path) -> None:
    print("pre-commit (euv): [ci check] verifying formatting ...", flush=True)
    run_gate("ci check", ["crate", "fmt", "--check"], snapshot, env)
    run_gate("ci check", [str(cli), "fmt", "--check"], snapshot, env)
    run_gate("ci check", ["cargo", "fmt", "--all", "--", "--check"], snapshot, env)
    python_gate("package versions", "scripts/package_version.py", snapshot, env)

    print("pre-commit (euv): [ci clippy] running clippy (-D warnings) ...", flush=True)
    run_gate("ci clippy", ["cargo", "clippy", "-p", "euv-ui", "--no-default-features", "--all-targets", "--", "-D", "warnings"], snapshot, env)
    run_gate("ci clippy", ["cargo", "clippy", "--all-features", "--workspace", "--all-targets", "--", "-D", "warnings"], snapshot, env)
    run_gate("ci clippy", ["cargo", "clippy", "--manifest-path", "benchmarks/Cargo.toml", "--all-targets", "--no-default-features", "--", "-D", "warnings"], snapshot, env)

    print("pre-commit (euv): [ci build] checking platform targets ...", flush=True)
    run_gate("ci build", [str(cli), "check", "--target", "macos,ios,ios-sim,android,web,windows,linux", "-p", "euv-core", "-p", "euv-reactive", "-p", "euv-binding", "-p", "euv", "-p", "euv-ui", "--deny-warnings"], snapshot, env)
    for target in EXTRA_ANDROID_TARGETS:
        android_env = dict(env)
        android_env["RUSTFLAGS"] = "-D warnings"
        run_gate("ci android", ["cargo", "check", "-p", "euv-core", "-p", "euv-reactive", "-p", "euv-binding", "-p", "euv", "-p", "euv-ui", "--lib", "--target", target], snapshot, android_env)
    desktop_test_targets = (
        ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc")
        if sys.platform.startswith("linux")
        else ("x86_64-pc-windows-msvc",)
    )
    for target in desktop_test_targets:
        test_target_env = dict(env)
        test_target_env["RUSTFLAGS"] = "-D warnings"
        run_gate("ci test targets", ["cargo", "check", "-p", "euv-core", "-p", "euv-reactive", "-p", "euv-binding", "-p", "euv-ui", "--all-features", "--lib", "--tests", "--target", target], snapshot, test_target_env)
    if not sys.platform.startswith("linux"):
        run_gate("ci linux clippy", ["cargo", "clippy", "--target", "x86_64-unknown-linux-gnu", "-p", "euv-core", "-p", "euv-reactive", "-p", "euv-binding", "-p", "euv-ui", "--all-features", "--lib", "--tests", "--", "-D", "warnings"], snapshot, env)

    print("pre-commit (euv): [ci build] running headless smoke, cli checks, and stress benchmarks ...", flush=True)
    run_gate("ci smoke", ["cargo", "run", "--profile", "cli-fast", "-p", "euv-showcase", "--", "--headless", "--software"], snapshot, env)
    run_gate("ci smoke", ["cargo", "run", "--profile", "cli-fast", "-p", "euv-docs", "--", "--headless"], snapshot, env)
    run_gate("ci doctor", [str(cli), "doctor"], snapshot, env)
    run_gate("ci build plan", [str(cli), "build", "--target", "all", "--plan"], snapshot, env)
    stress_json = artifacts / "stress-report.json"
    run_gate(
        "ci stress",
        ["bash", str(snapshot / "scripts" / "bench" / "stress-bench.sh"), "--json-out", str(stress_json)],
        snapshot,
        env,
    )
    if not stress_json.is_file() or not json.loads(stress_json.read_text(encoding="utf-8")):
        raise GateFailure("stress-report.json payload is empty")
    run_gate(
        "ci perf ratchet",
        [
            sys.executable,
            "-B",
            str(snapshot / "scripts" / "bench" / "ci-perf-ratchet.py"),
            "--current",
            str(stress_json),
            "--baseline",
            str(snapshot / "benchmarks" / "observability" / "baselines" / "ci-perf-baseline.json"),
        ],
        snapshot,
        env,
    )

    print("pre-commit (euv): [ci tests] verifying hook fixtures ...", flush=True)
    test_env = dict(env)
    test_env["EUV_GITHOOKS_SELF_TEST_ACTIVE"] = "1"
    fixture_tasks: list[tuple[str, list[str], Path, dict[str, str]]] = [
        ("hook fixtures", [sys.executable, "-B", "scripts/test/test-githooks.py"], snapshot, test_env),
        *[
            (fixture, [sys.executable, "-B", f"scripts/test/{fixture}"], snapshot, test_env)
            for fixture in (
                "test-cache-cargo.py",
                "test-staged-snapshot.py",
                "test-workspace-tests.py",
                "test-coverage-runner.py",
            )
        ],
        ("UI verification fixtures", [sys.executable, "-B", "scripts/test/test-ui-verify.py"], snapshot, test_env),
        ("hot-update e2e fixtures", [sys.executable, "-B", "scripts/test/test-hot-update-e2e.py"], snapshot, test_env),
        ("automation batch fixtures", [sys.executable, "-B", "scripts/test/test-automation-batch.py"], snapshot, test_env),
        ("UI stress coverage", [sys.executable, "-B", "scripts/test/test-ui-stress-coverage.py"], snapshot, test_env),
        ("perf ratchet self-test", [sys.executable, "-B", "scripts/bench/ci-perf-ratchet.py", "--self-test"], snapshot, test_env),
    ]
    parity_guard = snapshot / "scripts" / "test" / "ci-parity-guard.py"
    if parity_guard.is_file():
        for check in ("headless-linux-tests", "simd-parity"):
            fixture_tasks.append(
                (
                    "ci parity",
                    [sys.executable, "-B", str(parity_guard), "--repo", str(snapshot), "--base-ref", base, "--staged", "--check", check],
                    snapshot,
                    env,
                )
            )
    run_gates_parallel(fixture_tasks)
    run_gate(
        "UI interactions",
        [sys.executable, "-B", "scripts/test/ui_verify.py", "showcase", "--suite", "quick", "--json-out", str(artifacts / "quick.json"), "--timeout", "900"],
        snapshot, env,
    )
    run_gate(
        "automation batch",
        [
            sys.executable,
            "-B",
            "scripts/test/automation_batch.py",
            "--tier",
            "gate",
            "--with-guest-wasm",
            "--fail-fast",
            "--json-out",
            str(artifacts / "automation-batch.json"),
        ],
        snapshot,
        env,
    )

    print("pre-commit (euv): [ci tests] running workspace tests ...", flush=True)
    run_gate("ci tests", [sys.executable, "-B", "scripts/test/workspace_tests.py", "cli-fast"], snapshot, env)

    print(f"pre-commit (euv): [ci coverage] running crate coverage (base: {base}) ...", flush=True)
    coverage_env = dict(env)
    coverage_env["RUSTUP_TOOLCHAIN"] = "nightly"
    coverage_json = artifacts / "coverage.json"
    coverage_argv = [
        sys.executable, "-B", "scripts/test/coverage_runner.py",
        "crate", "coverage", "--profile", "coverage",
        *[argument for threshold in COVERAGE_THRESHOLDS for argument in shlex.split(threshold)],
        "--base-ref", base, "--json-out", str(coverage_json), "--show-missed",
    ]
    run_gate("ci coverage", coverage_argv, snapshot, coverage_env)
    if parity_guard.is_file():
        run_gate(
            "ci coverage parity",
            [sys.executable, "-B", str(parity_guard), "--repo", str(snapshot), "--base-ref", base, "--cov-json", str(coverage_json), "--inc-line-threshold", "90", "--check", "cross-os-coverage"],
            snapshot,
            env,
        )


def main() -> int:
    flavor = "euv"
    started = time.monotonic_ns()
    env = clean_env()
    root = Path(git_text(Path.cwd(), env, "rev-parse", "--show-toplevel")).resolve()
    # git commit --only and -a can use a temporary index. Never export it
    # to the isolated checkout, its formatters, or a nested fixture repo.
    index_env = env.copy()
    if os.environ.get("GIT_INDEX_FILE"):
        index_env["GIT_INDEX_FILE"] = str(Path(os.environ["GIT_INDEX_FILE"]).absolute())
    staged = [
        path
        for path in git_paths(root, index_env, "diff", "--cached", "--name-only", "--no-renames", "--diff-filter=ACDMRT", "-z", "--", ":(exclude)target/*")
        if is_relevant(path)
    ]
    if not staged:
        return 0

    original_tree = git_text(root, index_env, "write-tree")
    head = git_text(root, env, "rev-parse", "--verify", "HEAD")
    base = resolve_base(root, env)
    dirty = set(git_paths(root, index_env, "diff", "--name-only", "-z"))
    target_dir = Path(env.get("CARGO_TARGET_DIR", str(root / "target")))
    if not target_dir.is_absolute():
        target_dir = root / target_dir
    env["CARGO_TARGET_DIR"] = str(target_dir)
    require_targets(env)

    from staged_snapshot import SnapshotError, create_snapshot

    checkout_started = time.monotonic_ns()
    try:
        temporary, snapshot = create_snapshot(root, env, original_tree, head, flavor)
    except (OSError, SnapshotError) as exc:
        raise GateFailure(f"cannot isolate staged sources: {exc}") from exc
    print(f"gate-time snapshot {(time.monotonic_ns() - checkout_started) // 1_000_000}ms exit=0", flush=True)
    try:
        artifacts = Path(temporary.name) / "artifacts"
        artifacts.mkdir()
        if shutil.which("crate", path=env["PATH"]) is None:
            raise GateFailure("'crate' not found on PATH. Install with: cargo install --force crate-cli")
        cli = ensure_cli_binary(snapshot, env)
        new_tree = format_and_stage(root, snapshot, env, staged, dirty, original_tree, index_env, cli)
        if new_tree != original_tree:
            git(snapshot, env, "read-tree", "--reset", "-u", new_tree)
        run_global_rust_gates(snapshot, env)
        run_euv_gates(snapshot, env, base, artifacts, cli)
        if git_text(root, index_env, "write-tree") != new_tree:
            raise GateFailure("the index changed during validation; rerun the commit")
    finally:
        temporary.cleanup()
    elapsed_ms = (time.monotonic_ns() - started) // 1_000_000
    print(f"pre-commit ({flavor}): all staged CI gates passed in {elapsed_ms}ms", flush=True)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except GateFailure as error:
        print(f"pre-commit: {error}", file=sys.stderr, flush=True)
        raise SystemExit(error.returncode)
    except subprocess.CalledProcessError as error:
        print(f"pre-commit: git command failed: {shlex.join(error.cmd)}", file=sys.stderr, flush=True)
        raise SystemExit(error.returncode or 1)
