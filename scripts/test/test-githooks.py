#!/usr/bin/env python3
"""Unit tests verifying euv's .githooks enforce every pre-publish CI gate."""
from __future__ import annotations

import os
from pathlib import Path
import re
import stat
import subprocess
import tempfile
import unittest

REPO_ROOT = Path(__file__).resolve().parents[2]
PRE_COMMIT_HOOK = REPO_ROOT / ".githooks" / "pre-commit"
COMMIT_MSG_HOOK = REPO_ROOT / ".githooks" / "commit-msg"
RUST_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "rust.yml"

REQUIRED_TARGETS = (
    "aarch64-apple-darwin",
    "aarch64-apple-ios",
    "aarch64-apple-ios-sim",
    "aarch64-linux-android",
    "wasm32-unknown-unknown",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
)


def make_executable(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


class EuvGitHooksTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="euv-githooks-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.bin_dir = self.root / "fake-bin"
        self.bin_dir.mkdir()
        self.log_file = self.root / "commands.log"

        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env["PYTHONDONTWRITEBYTECODE"] = "1"
        self.env["PATH"] = f"{self.bin_dir}{os.pathsep}{self.env.get('PATH', '')}"
        self.env["STUB_LOG"] = str(self.log_file)
        self.env["GLOBAL_PRE_COMMIT_ACTIVE"] = "1"
        self.env.pop("FAIL_PATTERN", None)
        self.env.pop("MISSING_TARGET", None)
        self.env.pop("EUV_GITHOOKS_SELF_TEST_ACTIVE", None)
        self.env.pop("EUV_SKIP_TESTS", None)
        self.env.pop("CARGO_TARGET_DIR", None)

        self._install_stub("crate")
        self._install_cargo_stub()
        self._install_rustup_stub()

        self.git("init", "--initial-branch=master")
        self.write("Cargo.toml", '[workspace]\nmembers = ["core"]\n')
        self.write("core/Cargo.toml", '[package]\nname = "euv-core"\nversion = "0.58.0"\n')
        self.write("core/src/lib.rs", "//! core\n")
        self.write("README.md", "# Euv Fixture\n")
        self.write(".github/workflows/rust.yml", "name: rust\n")
        make_executable(
            self.repo / "scripts/bench/stress-bench.sh",
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "printf 'stress-bench.sh\\n' >> \"$STUB_LOG\"\n"
            "if [[ \"${FAIL_PATTERN:-}\" == 'stress-bench.sh' ]]; then exit 1; fi\n",
        )
        make_executable(
            self.repo / "scripts/test/test-githooks.py",
            "#!/usr/bin/env python3\n"
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('test-githooks.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'test-githooks.py':\n"
            "    sys.exit(1)\n",
        )
        self.git("add", ".")
        tree = self.git("write-tree")
        commit = self.git(
            "-c",
            "user.name=Fixture Bot",
            "-c",
            "user.email=fixture@example.invalid",
            "commit-tree",
            tree,
            input_text="chore: baseline fixture\n",
        )
        self.git("update-ref", "HEAD", commit)

    def _install_stub(self, name: str) -> None:
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            f"CMD=\"{name} $*\"\n"
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then\n"
            "    echo \"stub failure: $CMD\" >&2\n"
            "    exit 1\n"
            "fi\n"
            "exit 0\n"
        )
        make_executable(self.bin_dir / name, script)

    def _install_cargo_stub(self) -> None:
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "CMD=\"cargo $*\"\n"
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then\n"
            "    echo \"stub failure: $CMD\" >&2\n"
            "    exit 1\n"
            "fi\n"
            "if [[ \"$CMD\" == *\"build --profile cli-fast -p euv-cli\"* ]]; then\n"
            "    TGT=\"${CARGO_TARGET_DIR:-target}\"\n"
            "    mkdir -p \"$TGT/cli-fast\"\n"
            "    cat <<'EOF' > \"$TGT/cli-fast/euv\"\n"
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "SUB=\"euv-cli-fast $*\"\n"
            "printf '%s\\n' \"$SUB\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$SUB\" == *\"${FAIL_PATTERN}\"* ]]; then\n"
            "    echo \"stub failure: $SUB\" >&2\n"
            "    exit 1\n"
            "fi\n"
            "exit 0\n"
            "EOF\n"
            "    chmod +x \"$TGT/cli-fast/euv\"\n"
            "fi\n"
            "if [[ \"$CMD\" == *\"-p euv-performance -- --json\"* ]]; then\n"
            "    printf '{\"benchmarks\":[{\"name\":\"smoke\"}]}\\n'\n"
            "fi\n"
            "exit 0\n"
        )
        make_executable(self.bin_dir / "cargo", script)

    def _install_rustup_stub(self) -> None:
        targets_block = "\n".join(REQUIRED_TARGETS)
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            f"for t in {' '.join(REQUIRED_TARGETS)}; do\n"
            "    if [[ \"${MISSING_TARGET:-}\" != \"$t\" ]]; then\n"
            "        printf '%s\\n' \"$t\"\n"
            "    fi\n"
            "done\n"
        )
        _ = targets_block
        make_executable(self.bin_dir / "rustup", script)

    def git(self, *args: str, input_text: str | None = None) -> str:
        proc = subprocess.run(
            ["git", *args],
            cwd=self.repo,
            env=self.env,
            input=input_text,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=True,
        )
        return proc.stdout.strip()

    def write(self, rel_path: str, content: str) -> Path:
        path = self.repo / rel_path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        return path

    def run_pre_commit(self, extra_env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
        if self.log_file.exists():
            self.log_file.unlink()
        env = dict(self.env)
        if extra_env:
            env.update(extra_env)
        return subprocess.run(
            ["bash", str(PRE_COMMIT_HOOK)],
            cwd=self.repo,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )

    def run_commit_msg(
        self,
        message: str,
        extra_env: dict[str, str] | None = None,
    ) -> subprocess.CompletedProcess[str]:
        self.assertTrue(COMMIT_MSG_HOOK.is_file(), f"missing commit-msg hook: {COMMIT_MSG_HOOK}")
        msg_file = self.root / "COMMIT_EDITMSG"
        msg_file.write_text(message, encoding="utf-8")
        env = dict(self.env)
        if extra_env:
            env.update(extra_env)
        return subprocess.run(
            ["bash", str(COMMIT_MSG_HOOK), str(msg_file)],
            cwd=self.repo,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )

    def logged_commands(self) -> list[str]:
        if not self.log_file.exists():
            return []
        return self.log_file.read_text(encoding="utf-8").splitlines()

    def test_pre_commit_executes_every_pre_publish_ci_gate_and_leaves_tree_clean(self) -> None:
        self.write("core/src/lib.rs", "//! core updated\n")
        self.git("add", "core/src/lib.rs")

        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        cmds = self.logged_commands()

        expected_fragments = (
            "crate fmt --check",
            "cargo run -p euv-cli -- fmt --check",
            "cargo fmt --all -- --check",
            "test-githooks.py",
            "cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings",
            "cargo clippy --all-features --workspace --all-targets -- -D warnings",
            "cargo clippy --manifest-path performance/Cargo.toml --all-targets --no-default-features -- -D warnings",
            "cargo test --all-features --workspace",
            "crate coverage",
            "--line-threshold 78",
            "--branch-threshold 58",
            "--inc-line-threshold 90",
            "--inc-branch-threshold 70",
            "--show-missed",
            "cargo build --profile cli-fast -p euv-cli",
            "euv-cli-fast check --target macos,ios,ios-sim,android,web,windows,linux -p euv-core -p euv -p euv-ui --deny-warnings",
            "cargo run -p euv-example -- --headless --software",
            "cargo run -p euv-docs -- --headless",
            "euv-cli-fast doctor",
            "euv-cli-fast build --target all --plan",
            "stress-bench.sh",
            "cargo run --release -p euv-performance -- --json",
        )
        for fragment in expected_fragments:
            self.assertTrue(
                any(fragment in cmd for cmd in cmds),
                f"missing pre-publish CI gate `{fragment}` in:\n" + "\n".join(cmds),
            )

        # Ensure coverage / stress-report temp files do not pollute repo dist/.
        self.assertFalse((self.repo / "dist").exists(), "hook must not leave untracked dist/ artifacts")

    def test_pre_commit_blocks_on_each_failing_pre_publish_ci_gate(self) -> None:
        self.write("core/src/lib.rs", "//! core updated\n")
        self.git("add", "core/src/lib.rs")

        for pattern in (
            "crate fmt --check",
            "cargo run -p euv-cli -- fmt --check",
            "cargo fmt --all -- --check",
            "test-githooks.py",
            "cargo clippy -p euv-ui --no-default-features",
            "cargo clippy --all-features --workspace",
            "cargo clippy --manifest-path performance/Cargo.toml",
            "cargo test --all-features --workspace",
            "crate coverage",
            "euv-cli-fast check --target macos,ios,ios-sim,android,web,windows,linux",
            "cargo run -p euv-example -- --headless --software",
            "cargo run -p euv-docs -- --headless",
            "euv-cli-fast doctor",
            "euv-cli-fast build --target all --plan",
            "stress-bench.sh",
            "cargo run --release -p euv-performance -- --json",
        ):
            with self.subTest(fail_pattern=pattern):
                res = self.run_pre_commit({"FAIL_PATTERN": pattern})
                self.assertNotEqual(res.returncode, 0, f"hook failed to block on `{pattern}`")

    def test_pre_commit_blocks_when_required_target_is_missing(self) -> None:
        self.write("core/src/lib.rs", "//! core updated\n")
        self.git("add", "core/src/lib.rs")

        res = self.run_pre_commit({"MISSING_TARGET": "wasm32-unknown-unknown"})
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("wasm32-unknown-unknown", res.stderr + res.stdout)

    def test_pre_commit_cannot_be_silently_bypassed_via_skip_tests_env(self) -> None:
        self.write("core/src/lib.rs", "//! core updated\n")
        self.git("add", "core/src/lib.rs")

        res = self.run_pre_commit({"EUV_SKIP_TESTS": "1", "FAIL_PATTERN": "cargo test"})
        self.assertNotEqual(res.returncode, 0, "EUV_SKIP_TESTS=1 must not bypass pre-publish CI tests")

    def test_pre_commit_skips_ci_gates_for_readme_only_and_triggers_for_hooks_and_workflows(self) -> None:
        self.write("README.md", "# Docs tweak\n")
        self.git("add", "README.md")
        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertFalse(
            any("cargo test" in cmd for cmd in self.logged_commands()),
            "README-only change should not trigger full Rust CI build",
        )

        self.write(".github/workflows/rust.yml", "name: rust\n# updated\n")
        self.git("add", ".github/workflows/rust.yml")
        res_wf = self.run_pre_commit()
        self.assertEqual(res_wf.returncode, 0, res_wf.stdout + res_wf.stderr)
        self.assertTrue(any("crate coverage" in cmd for cmd in self.logged_commands()))

    def test_pre_commit_covers_every_publish_needs_job_in_rust_workflow(self) -> None:
        workflow_text = RUST_WORKFLOW.read_text(encoding="utf-8")
        hook_text = PRE_COMMIT_HOOK.read_text(encoding="utf-8")
        match = re.search(
            r"^\s*publish:\s*\n(?:.*\n)*?\s*needs:\s*\[([^\]]+)\]",
            workflow_text,
            re.MULTILINE,
        )
        self.assertIsNotNone(match, "failed to locate publish.needs in .github/workflows/rust.yml")
        needs_jobs = [item.strip() for item in match.group(1).split(",") if item.strip()]
        expected_job_markers = {
            "check": "crate fmt --check",
            "tests": "cargo test --all-features --workspace",
            "coverage": "crate coverage",
            "clippy": "cargo clippy --all-features --workspace --all-targets -- -D warnings",
            "build": "scripts/bench/stress-bench.sh",
        }
        self.assertIn(
            "crate coverage",
            workflow_text,
            ".github/workflows/rust.yml coverage job must invoke crate coverage CLI",
        )
        self.assertIn(
            "cargo install --force crate-cli",
            workflow_text,
            ".github/workflows/rust.yml must install latest crate-cli via cargo install --force crate-cli",
        )
        self.assertNotIn(
            "cache crate-cli",
            workflow_text.lower(),
            ".github/workflows/rust.yml must not cache crate-cli binaries",
        )
        for threshold in (
            "--line-threshold 78",
            "--branch-threshold 58",
            "--inc-line-threshold 90",
            "--inc-branch-threshold 70",
        ):
            self.assertIn(
                threshold,
                workflow_text,
                f".github/workflows/rust.yml missing coverage threshold `{threshold}`",
            )
            self.assertIn(
                threshold,
                hook_text,
                f".githooks/pre-commit missing coverage threshold `{threshold}`",
            )
        for wf in sorted((REPO_ROOT / ".github" / "workflows").glob("*.yml")):
            for idx, line in enumerate(wf.read_text(encoding="utf-8").splitlines(), 1):
                name_match = re.match(r"^\s*(?:-\s+)?name:\s*(.+)$", line)
                if name_match:
                    val = name_match.group(1).strip()
                    self.assertEqual(
                        val,
                        val.lower(),
                        f"uppercase workflow/job/step name in {wf.name}:{idx}: {val!r}",
                    )
        self.assertNotIn(
            "coverage-gate.sh",
            workflow_text,
            ".github/workflows/rust.yml must not depend on legacy coverage-gate.sh",
        )
        self.assertFalse(
            (REPO_ROOT / "scripts/test/coverage-gate.sh").exists(),
            "legacy standalone scripts/test/coverage-gate.sh must be removed",
        )
        self.assertFalse(
            (REPO_ROOT / "scripts/test/coverage-gate.py").exists(),
            "legacy standalone scripts/test/coverage-gate.py must be removed",
        )
        for job in needs_jobs:
            if job == "setup":
                continue
            self.assertIn(job, expected_job_markers, f"unmapped publish.needs job `{job}`")
            self.assertIn(
                expected_job_markers[job],
                hook_text,
                f"pre-commit hook missing marker `{expected_job_markers[job]}` for CI job `{job}`",
            )

    def test_commit_msg_enforces_english_conventional_commits(self) -> None:
        empty_home = self.root / "empty-home"
        empty_home.mkdir(exist_ok=True)
        for label, extra_env in (
            ("host-default", None),
            ("ci-fallback", {"HOME": str(empty_home)}),
        ):
            with self.subTest(mode=label):
                ok = self.run_commit_msg(
                    "test(hooks): verify full pre-publish CI gates\n",
                    extra_env=extra_env,
                )
                self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)

                non_english = self.run_commit_msg(
                    "feat(hooks): 补全提交前校验\n",
                    extra_env=extra_env,
                )
                self.assertNotEqual(non_english.returncode, 0)

                overlong = self.run_commit_msg(
                    "feat(hooks): " + ("x" * 70) + "\n",
                    extra_env=extra_env,
                )
                self.assertNotEqual(overlong.returncode, 0)

    def test_inherited_parent_git_env_never_corrupts_parent_repo(self) -> None:
        parent_dir = self.root / "sentinel-parent"
        parent_dir.mkdir()
        clean_env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        subprocess.run(
            ["git", "init", "--initial-branch=master"],
            cwd=parent_dir,
            env=clean_env,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        (parent_dir / "sentinel.txt").write_text("keep-me\n", encoding="utf-8")
        subprocess.run(
            ["git", "add", "sentinel.txt"],
            cwd=parent_dir,
            env=clean_env,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        before_tree = subprocess.run(
            ["git", "write-tree"],
            cwd=parent_dir,
            env=clean_env,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        ).stdout.strip()

        poisoned_env = dict(clean_env)
        poisoned_env["GIT_DIR"] = str(parent_dir / ".git")
        poisoned_env["GIT_INDEX_FILE"] = str(parent_dir / ".git" / "index")
        poisoned_env["GIT_WORK_TREE"] = str(parent_dir)
        res = subprocess.run(
            [
                "python3",
                str(REPO_ROOT / "scripts/test/test-githooks.py"),
                "EuvGitHooksTests.test_commit_msg_enforces_english_conventional_commits",
            ],
            cwd=REPO_ROOT,
            env=poisoned_env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        bare_val = subprocess.run(
            ["git", "config", "--get", "core.bare"],
            cwd=parent_dir,
            env=clean_env,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        ).stdout.strip()
        self.assertEqual(bare_val, "false")
        after_tree = subprocess.run(
            ["git", "write-tree"],
            cwd=parent_dir,
            env=clean_env,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        ).stdout.strip()
        self.assertEqual(after_tree, before_tree)

    def test_pre_commit_honors_custom_cargo_target_dir(self) -> None:
        custom_target = self.root / "shared-target"
        self.write("core/src/lib.rs", "//! core custom target\n")
        self.git("add", "core/src/lib.rs")

        res = self.run_pre_commit({"CARGO_TARGET_DIR": str(custom_target)})
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertTrue((custom_target / "cli-fast" / "euv").is_file())
        self.assertFalse((self.repo / "target").exists())

    def test_fixture_bootstrap_succeeds_without_global_git_identity(self) -> None:
        empty_home = self.root / "no-gitconfig-home"
        empty_home.mkdir()
        ci_env = dict(self.env)
        ci_env["HOME"] = str(empty_home)
        ci_env["GIT_CONFIG_NOSYSTEM"] = "1"
        res = subprocess.run(
            [
                "python3",
                str(REPO_ROOT / "scripts/test/test-githooks.py"),
                "EuvGitHooksTests.test_pre_commit_covers_every_publish_needs_job_in_rust_workflow",
            ],
            cwd=REPO_ROOT,
            env=ci_env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
