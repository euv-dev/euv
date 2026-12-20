#!/usr/bin/env python3
"""Verify dependency-cache policy and release-workflow invariance."""
from __future__ import annotations

import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
PROJECT = "euv"
ACTION = ROOT / ".github/actions/cache-cargo/action.yml"
RUST_CACHE_SHA = "d1527c8f67ef9af357290475d4af4b0fab8f12e0"
WEB_RUSTFLAGS = (
    '-C target-feature=+bulk-memory --cfg getrandom_backend="wasm_js" '
    '-C target-feature=+simd128'
    if PROJECT == "euv"
    else '-C target-feature=+bulk-memory -C target-feature=+simd128 --cfg getrandom_backend="wasm_js"'
)


def read_action() -> str:
    return ACTION.read_text(encoding="utf-8")


def run_block(text: str) -> str:
    match = re.search(r"(?m)^      run: \|\n((?:^        .*\n|^\n)+)", text)
    if not match:
        raise AssertionError("cache action has no shell run block")
    return "\n".join(line[8:] if line.startswith("        ") else line for line in match[1].splitlines()) + "\n"


def workflow_steps(text: str) -> list[str]:
    return re.split(r"(?m)^      - ", text)[1:]


def cache_steps(text: str) -> list[str]:
    return [step for step in workflow_steps(text) if "uses: ./" in step and "/cache-cargo" in step]


def git(repo: Path, *args: str) -> str:
    return subprocess.check_output(["git", "-C", str(repo), *args], text=True, stderr=subprocess.STDOUT).strip()


def init_repo(repo: Path) -> None:
    repo.mkdir(parents=True)
    git(repo.parent, "init", "-q", "-b", "master", repo.name)
    git(repo, "config", "user.name", "Cache Test")
    git(repo, "config", "user.email", "cache-test@example.invalid")
    (repo / "Cargo.toml").write_text('[workspace]\nmembers = []\nresolver = "3"\n', encoding="utf-8")
    (repo / "Cargo.lock").write_text("version = 4\n", encoding="utf-8")
    if repo.name == "euv-agent":
        git(repo, "add", "Cargo.toml", "Cargo.lock")
    else:
        (repo / "Cargo.lock").unlink()
        (repo / ".gitignore").write_text("Cargo.lock\n", encoding="utf-8")
        git(repo, "add", "Cargo.toml", ".gitignore")
    git(repo, "commit", "-qm", "fixture")


class CacheActionTests(unittest.TestCase):
    def test_only_lane_is_required_and_remote_action_is_immutable(self):
        text = read_action()
        inputs = re.search(r"(?ms)^inputs:\n(.*?)(?=^[a-z-]+:)", text)
        self.assertIsNotNone(inputs, "cache action must declare inputs")
        assert inputs is not None
        required = re.findall(r"(?m)^  ([a-z0-9-]+):\n(?:    .*\n)*?    required: true$", inputs[1])
        self.assertEqual(required, ["lane"])
        self.assertIn(f"uses: Swatinem/rust-cache@{RUST_CACHE_SHA}", text)
        self.assertNotRegex(text, r"Swatinem/rust-cache@(?:v\d|main|master)")

    def test_cache_is_dependency_only_and_does_not_save_failed_or_pr_builds(self):
        text = read_action()
        expected = {
            "cache-bin": "false",
            "cache-targets": "true",
            "cache-all-crates": "false",
            "cache-workspace-crates": "false",
            "cache-on-failure": "false",
            "add-job-id-key": "false",
            "save-if": "${{ github.ref == 'refs/heads/master' }}",
        }
        for key, value in expected.items():
            self.assertRegex(text, rf"(?m)^        {re.escape(key)}: [\"']?{re.escape(value)}[\"']?$")
        for forbidden in ("cache-directories:", "~/.cargo/bin", "cargo install", "crate-cli", "dist/", "coverage"):
            self.assertNotIn(forbidden, text)

    def test_source_identity_is_clean_and_keys_external_path_dependencies(self):
        text = read_action()
        for required in (
            "git status --porcelain --untracked-files=all",
            "git ls-files --error-unmatch Cargo.toml",
            "git ls-files --stage -z",
            "**/Cargo.toml",
            "git hash-object --stdin",
            "GITHUB_OUTPUT",
        ):
            self.assertIn(required, text)
        self.assertIn("workspaces: ${{ steps.source.outputs.workspace }} -> target", text)
        self.assertIn("steps.source.outputs.key", text)

    def test_cache_source_gate_fails_closed(self):
        script = run_block(read_action())
        with tempfile.TemporaryDirectory(prefix="cache-cargo-test-") as temp:
            base = Path(temp)
            workspace = base / "workspace"
            repo = workspace / PROJECT
            init_repo(repo)
            action_dir = repo / ".github/actions/cache-cargo"
            action_dir.mkdir(parents=True)
            (action_dir / "action.yml").write_text("name: fixture\n", encoding="utf-8")
            git(repo, "add", ".github/actions/cache-cargo/action.yml")
            git(repo, "commit", "-qm", "action fixture")
            siblings: list[Path] = []
            if PROJECT == "euv-agent":
                for name in ("euv", "hyperlane"):
                    sibling = workspace / name
                    init_repo(sibling)
                    siblings.append(sibling)
            output = base / "output.txt"

            def invoke(lane: str = "native-release") -> subprocess.CompletedProcess[str]:
                output.write_text("", encoding="utf-8")
                env = os.environ.copy()
                env.update(
                    GITHUB_ACTION_PATH=str(action_dir),
                    GITHUB_WORKSPACE=str(workspace),
                    GITHUB_OUTPUT=str(output),
                    RUNNER_OS="Linux",
                    LANE=lane,
                )
                return subprocess.run(["bash", "-c", script], cwd=workspace, env=env, text=True, capture_output=True)

            clean = invoke()
            self.assertEqual(clean.returncode, 0, clean.stdout + clean.stderr)
            key = output.read_text(encoding="utf-8")
            self.assertIn("key=native-release-", key)
            self.assertIn("workspace=" + ("euv-agent" if siblings else ".") + "\n", key)
            if siblings:
                self.assertIn(git(siblings[1], "rev-parse", "HEAD"), key)
                self.assertNotIn(git(repo, "rev-parse", "HEAD"), key, "workspace source must not bust dependency caches")

            if not siblings:
                member = repo / "ui"
                member.mkdir()
                (member / "Cargo.toml").write_text('[package]\nname = "ui"\nversion = "0.1.0"\n', encoding="utf-8")
                git(repo, "add", "ui/Cargo.toml")
                git(repo, "commit", "-qm", "manifest fixture")
                self.assertEqual(invoke().returncode, 0)
                with_member = output.read_text(encoding="utf-8")
                self.assertNotEqual(with_member, key)
                (repo / "Cargo.toml").write_text(
                    '[workspace]\nmembers = ["ui"]\nresolver = "3"\n\n'
                    '[workspace.package]\nversion = "0.73.34"\n\n'
                    '[workspace.dependencies]\neuv-ui = { path = "ui", version = "0.73.34" }\nserde = "1.0.0"\n',
                    encoding="utf-8",
                )
                git(repo, "add", "Cargo.toml")
                git(repo, "commit", "-qm", "version baseline")
                self.assertEqual(invoke().returncode, 0)
                v1_key = output.read_text(encoding="utf-8")
                (repo / "Cargo.toml").write_text(
                    '[workspace]\nmembers = ["ui"]\nresolver = "3"\n\n'
                    '[workspace.package]\nversion = "0.73.35"\n\n'
                    '[workspace.dependencies]\neuv-ui = { path = "ui", version = "0.73.35" }\nserde = "1.0.0"\n',
                    encoding="utf-8",
                )
                git(repo, "add", "Cargo.toml")
                git(repo, "commit", "-qm", "version bump only")
                self.assertEqual(invoke().returncode, 0)
                self.assertEqual(output.read_text(encoding="utf-8"), v1_key, "workspace version bump must preserve dependency cache key")
                (repo / "Cargo.toml").write_text(
                    '[workspace]\nmembers = ["ui"]\nresolver = "3"\n\n'
                    '[workspace.package]\nversion = "0.73.35"\n\n'
                    '[workspace.dependencies]\neuv-ui = { path = "ui", version = "0.73.35" }\nserde = "1.0.1"\n',
                    encoding="utf-8",
                )
                git(repo, "add", "Cargo.toml")
                git(repo, "commit", "-qm", "external dep bump")
                self.assertEqual(invoke().returncode, 0)
                self.assertNotEqual(output.read_text(encoding="utf-8"), v1_key, "external dependency change must bust cache key")
            original_action = action_dir
            action_dir = repo / "nested/.github/actions/cache-cargo"
            action_dir.mkdir(parents=True)
            (repo / "nested/Cargo.toml").write_text('[package]\nname = "nested"\nversion = "1.0.0"\n', encoding="utf-8")
            git(repo, "add", "nested/Cargo.toml")
            git(repo, "commit", "-qm", "nested manifest")
            self.assertNotEqual(invoke().returncode, 0, "nested workspace must not reuse the parent's key")
            self.assertEqual(output.read_text(encoding="utf-8"), "")
            action_dir = original_action
            self.assertEqual(invoke().returncode, 0)
            self.assertNotEqual(invoke("bad lane").returncode, 0)
            self.assertNotEqual(invoke("").returncode, 0)
            manifest = repo / "Cargo.toml"
            original = manifest.read_text(encoding="utf-8")
            manifest.write_text(original + "\n# dirty source\n", encoding="utf-8")
            self.assertNotEqual(invoke().returncode, 0, "dirty tracked source must fail closed")
            manifest.write_text(original, encoding="utf-8")
            untracked = repo / "src"
            untracked.mkdir()
            (untracked / "lib.rs").write_text("// untracked source\n", encoding="utf-8")
            self.assertNotEqual(invoke().returncode, 0, "untracked source must fail closed")
            (untracked / "lib.rs").unlink()
            untracked.rmdir()
            if siblings:
                hyperlane = siblings[1]
                hyperlane.rename(workspace / "hyperlane-missing")
                self.assertNotEqual(invoke().returncode, 0, "missing path dependency must fail closed")


class CacheWorkflowTests(unittest.TestCase):
    def test_every_build_job_caches_after_toolchain_and_before_packaging(self):
        clients = (ROOT / ".github/workflows/build-clients.yml").read_text(encoding="utf-8")
        apk = (ROOT / ".github/workflows/build-apk.yml").read_text(encoding="utf-8")
        self.assertEqual(len(cache_steps(clients)), 4)
        self.assertEqual(len(cache_steps(apk)), 1)
        for workflow in (clients, apk):
            for step in cache_steps(workflow):
                self.assertIn("with:\n          lane:", step)
        for workflow in (clients, apk):
            for step in cache_steps(workflow):
                position = workflow.index(step)
                self.assertIn("dtolnay/rust-toolchain@stable", workflow[:position])
                self.assertIn("id: package", workflow[position:])
        android = cache_steps(apk)[0]
        self.assertIn("configure android sdk and ndk toolchain", apk[:apk.index(android)].lower())
        expected_uses = "./.github/actions/cache-cargo" if PROJECT == "euv" else "./euv-agent/.github/actions/cache-cargo"
        for workflow in (clients, apk):
            for step in cache_steps(workflow):
                self.assertIn(f"uses: {expected_uses}", step)

    def test_lanes_separate_profiles_targets_and_android_abis(self):
        clients = (ROOT / ".github/workflows/build-clients.yml").read_text(encoding="utf-8")
        apk = (ROOT / ".github/workflows/build-apk.yml").read_text(encoding="utf-8")
        lane_matches = [re.search(r"lane: (.+)", step) for step in cache_steps(clients)]
        assert all(lane_matches)
        lanes = [match[1].strip() for match in lane_matches if match is not None]
        self.assertTrue(any("matrix.target" in lane and "release" in lane for lane in lanes))
        self.assertTrue(any("wasm32-unknown-unknown" in lane and "release" in lane for lane in lanes))
        self.assertIn("clients-native-macos-${{ matrix.arch }}-release", lanes)
        self.assertIn("clients-ios-${{ matrix.variant }}-release", lanes)
        android_lane_match = re.search(r"lane: (.+)", cache_steps(apk)[0])
        assert android_lane_match is not None
        android_lane = android_lane_match[1]
        for token in ("matrix.abi", "matrix.target", "release"):
            self.assertIn(token, android_lane)
        self.assertEqual(len(set(lanes)), len(lanes), "matrix lanes must not share cache keys")

    def test_web_flags_are_part_of_the_cache_identity(self):
        clients = (ROOT / ".github/workflows/build-clients.yml").read_text(encoding="utf-8")
        web = next(step for step in cache_steps(clients) if "wasm32-unknown-unknown" in step)
        self.assertIn(f"RUSTFLAGS: '{WEB_RUSTFLAGS}'", web)
        self.assertIn("CARGO_PROFILE_RELEASE_PANIC: abort", web)
        pages = (ROOT / ".github/workflows/pages.yml").read_text(encoding="utf-8")
        pages_cache = cache_steps(pages)
        self.assertEqual(len(pages_cache), 1)
        self.assertIn("lane: pages-web-wasm32-unknown-unknown-release", pages_cache[0])
        self.assertIn(f"RUSTFLAGS: '{WEB_RUSTFLAGS}'", pages_cache[0])
        self.assertIn("CARGO_PROFILE_RELEASE_PANIC: abort", pages_cache[0])

    def test_release_commands_artifacts_matrices_and_checks_are_retained(self):
        clients = (ROOT / ".github/workflows/build-clients.yml").read_text(encoding="utf-8")
        apk = (ROOT / ".github/workflows/build-apk.yml").read_text(encoding="utf-8")
        for workflow in (clients, apk):
            self.assertNotIn("--features devtools", workflow)
            self.assertNotIn("--all-features", workflow)
            self.assertIn("--release", workflow)
            self.assertIn("if-no-files-found: error", workflow)
            self.assertIn("steps.package.outputs.version", workflow)
        self.assertEqual(
            re.findall(r"(?m)^            target: (\S+)$", clients),
            [
                "x86_64-unknown-linux-gnu",
                "aarch64-unknown-linux-gnu",
                "x86_64-pc-windows-msvc",
                "aarch64-pc-windows-msvc",
                "aarch64-apple-darwin",
                "x86_64-apple-darwin",
                "aarch64-apple-ios-sim",
                "aarch64-apple-ios",
                "x86_64-apple-ios",
            ],
        )
        for apple_target in (
            "aarch64-apple-darwin",
            "x86_64-apple-darwin",
            "aarch64-apple-ios-sim",
            "aarch64-apple-ios",
            "x86_64-apple-ios",
        ):
            self.assertIn(apple_target, clients)
        for wf_name in ("build-clients.yml", "rust.yml"):
            wf_text = (ROOT / f".github/workflows/{wf_name}").read_text(encoding="utf-8")
            self.assertEqual(len(re.findall(r"(?m)^\s+runs-on: macos-latest$", wf_text)), 2, wf_name)
            self.assertNotIn("os: macos-latest", wf_text, wf_name)
        self.assertEqual(re.findall(r"(?m)^          - abi: (\S+)$", apk), ["arm64-v8a", "armeabi-v7a", "x86_64"])
        for check in (
            "cargo build --release --target",
            "--headless --software",
            "--render hardware",
            "--no-launch",
            "plutil -extract CFBundleShortVersionString",
            "aapt2 dump badging",
            "--abi",
        ):
            self.assertIn(check, clients + apk)
        if PROJECT == "euv":
            self.assertIn("cargo build --profile cli-fast -p euv-cli", clients)
            self.assertIn("cargo build --profile cli-fast -p euv-cli", apk)
            self.assertIn("libeuv_example.rlib", clients)
        else:
            self.assertIn("cargo build --release --target \"${{ matrix.target }}\" -p euv-agent-app --bin euv-agent", clients)
            self.assertIn("libeuv_agent_app.rlib", clients)
            self.assertIn("python3 scripts/build-ios-sim-app.py", clients)
            self.assertIn("python3 scripts/build-android-apk.py", apk)


if __name__ == "__main__":
    unittest.main()
