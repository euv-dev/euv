#!/usr/bin/env python3
"""Unit tests verifying euv's .githooks enforce every pre-publish CI gate."""
from __future__ import annotations

from contextlib import redirect_stdout
from io import StringIO
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib
import unittest
from unittest.mock import patch

REPO_ROOT = Path(__file__).resolve().parents[2]
PRE_COMMIT_HOOK = REPO_ROOT / ".githooks" / "pre-commit"
COMMIT_MSG_HOOK = REPO_ROOT / ".githooks" / "commit-msg"
CI_PARITY_GUARD = REPO_ROOT / "scripts" / "test" / "ci-parity-guard.py"
E2E_ALL_SCRIPT = REPO_ROOT / "scripts" / "test" / "e2e-all.sh"
RUST_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "rust.yml"

REQUIRED_TARGETS = (
    "aarch64-apple-darwin",
    "aarch64-apple-ios",
    "aarch64-apple-ios-sim",
    "aarch64-linux-android",
    "armv7-linux-androideabi",
    "wasm32-unknown-unknown",
    "x86_64-linux-android",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
)


def make_executable(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


class StressParityTests(unittest.TestCase):
    benchmark = "game3d_cinematic_max_rt_125pct"
    scenarios = ("stress_game3d_240hz_stability", "stress_game3d_480hz_city_hud_pacing")

    def verdict(self, cores, ci, *, benchmark_ms=50.0, p99_us=40_000.0, allocations=0.0):
        verify = runpy.run_path(str(REPO_ROOT / "scripts/bench/run-stress-report.py"))["verify_all_gates"]
        metric = {"name": self.benchmark, "ns_per_op": benchmark_ms * 1e6,
                  "ops_per_sec": 1000.0 / benchmark_ms, "detail": "test"}
        latency = {"iterations": 120, "p50_us": 1000.0, "p95_us": 2000.0, "p99_us": p99_us,
                   "over_4_17ms_count": 0, "over_6_94ms_count": 0, "over_16_67ms_count": 0,
                   "mean_allocs_per_frame": allocations}
        payload = {"entries": [{"name": name, "latency": latency, "detail": "parity=true"}
                               for name in self.scenarios]}
        with patch.dict(os.environ), patch.object(os, "cpu_count", return_value=cores), redirect_stdout(StringIO()):
            if ci is None:
                os.environ.pop("CI", None)
            else:
                os.environ["CI"] = ci
            failures = verify([metric], payload, True, True)
        return {failure.partition(":")[0] for failure in failures
                if failure.startswith(tuple(name + ":" for name in (self.benchmark, *self.scenarios)))}

    def test_ci_flag_never_relaxes_local_frame_budgets(self):
        for cores in (8, 18, None, 0):
            for ci in (None, "true", "false"):
                with self.subTest(cores=cores, ci=ci):
                    self.assertEqual(self.verdict(cores, ci), {self.benchmark, *self.scenarios})
                    self.assertEqual(self.verdict(cores, ci, benchmark_ms=4.0, p99_us=4000), set())

    def test_small_hosts_have_the_same_limits_locally_and_in_ci(self):
        for ci in (None, "true", "false"):
            with self.subTest(ci=ci):
                self.assertEqual(self.verdict(4, ci), set())
                self.assertEqual(self.verdict(4, ci, benchmark_ms=90.1, p99_us=75_001),
                                 {self.benchmark, *self.scenarios})
                self.assertEqual(self.verdict(4, ci, allocations=1.0), set(self.scenarios))

    def test_small_host_cpu_rt_median_of_three_dampens_single_spike_without_masking_faults(self):
        mod = runpy.run_path(str(REPO_ROOT / "scripts/bench/run-stress-report.py"))
        agg = mod["aggregate_small_host_cpu_rt_stress_runs"]

        def make_payload(p95: float, p99: float, allocs: float = 0.0, parity: bool = True) -> dict:
            return {
                "entries": [
                    {
                        "name": "stress_game3d_240hz_stability",
                        "latency": {
                            "p50_us": 42_000.0,
                            "p95_us": p95,
                            "p99_us": p99,
                            "mean_allocs_per_frame": allocs,
                            "over_4_17ms_count": 0,
                            "over_6_94ms_count": 0,
                            "over_16_67ms_count": 0,
                        },
                        "detail": "parity=true" if parity else "parity=false",
                    },
                    {
                        "name": "stress_scroll_240hz_stability",
                        "latency": {"p50_us": 100.0, "p95_us": 200.0, "p99_us": 300.0, "mean_allocs_per_frame": 0.0},
                        "detail": "layout_nodes=0",
                    },
                ]
            }

        spiked = agg([make_payload(55_500.0, 57_500.0), make_payload(43_200.0, 45_000.0), make_payload(43_800.0, 46_000.0)])
        self.assertEqual(spiked["entries"][0]["latency"]["p95_us"], 43_800.0)
        self.assertEqual(spiked["entries"][0]["detail"], "parity=true")
        regressed = agg([make_payload(60_000.0, 62_000.0), make_payload(58_000.0, 61_000.0), make_payload(44_000.0, 46_000.0)])
        self.assertEqual(regressed["entries"][0]["latency"]["p95_us"], 58_000.0)
        leaked = agg([make_payload(43_000.0, 45_000.0), make_payload(43_000.0, 45_000.0, allocs=1.0), make_payload(43_000.0, 45_000.0)])
        self.assertEqual(leaked["entries"][0]["latency"]["mean_allocs_per_frame"], 1.0)
        bad_parity = agg([make_payload(43_000.0, 45_000.0), make_payload(43_000.0, 45_000.0, parity=False), make_payload(43_000.0, 45_000.0)])
        self.assertEqual(bad_parity["entries"][0]["detail"], "parity=false")


class PackageVersionTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="euv-package-version-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.manifest = self.root / "Cargo.toml"
        self.reader = runpy.run_path(str(REPO_ROOT / "scripts/package_version.py"))["read_workspace_version"]
        for location in (self.root, self.root / "ui"):
            (location / "src").mkdir(parents=True)
            (location / "src/lib.rs").touch()

    def workspace(self, version: str = "3.12.9", member: str = "version.workspace = true") -> None:
        self.manifest.write_text(
            '[package]\nname = "euv"\nversion.workspace = true\n[workspace]\nmembers = ["ui"]\n'
            f'[workspace.package]\nversion = "{version}"\n', encoding="utf-8",
        )
        (self.root / "ui/Cargo.toml").write_text(
            f'[package]\nname = "euv-ui"\n{member}\n', encoding="utf-8",
        )

    def test_version_cli_rejects_stale_ambiguous_or_empty_overrides_without_writes(self) -> None:
        self.workspace()
        root = self.manifest.parent
        script = root / "scripts" / "package_version.py"
        script.parent.mkdir()
        script.write_bytes((REPO_ROOT / "scripts" / "package_version.py").read_bytes())
        lock = root / "Cargo.lock"
        version = "3.12.9"

        def resolve(*options):
            return subprocess.run(
                [sys.executable, "-B", str(script), *options], cwd=root, timeout=20,
                capture_output=True, text=True, env=dict(os.environ, CARGO_NET_OFFLINE="true"),
            )

        for options in ((), ("--version", version), (f"--version={version}",)):
            result = resolve(*options)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.strip(), version)
            self.assertFalse(lock.exists())
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, timeout=20, check=True)
        before = lock.read_bytes()
        for options in (
            ("--version", "9.9.9"), ("--version=",), ("--version", "  "), ("--version",),
            ("--ver", version), ("--version", "9.9.9", "--version", version),
        ):
            with self.subTest(options=options):
                result = resolve(*options)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")
                self.assertTrue(result.stderr.strip())
                self.assertEqual(lock.read_bytes(), before)
        self.assertFalse((root / "dist").exists())

    def test_inherited_version_and_stale_override(self) -> None:
        self.workspace()
        self.assertEqual(self.reader(self.manifest), "3.12.9")
        self.assertEqual(self.reader(self.manifest, "3.12.9"), "3.12.9")
        with self.assertRaisesRegex(ValueError, "does not match"):
            self.reader(self.manifest, "3.12.8")

    def test_rejects_mixed_versions_and_non_numeric_mobile_versions(self) -> None:
        for version, member in (("3.12.9", 'version = "3.12.8"'), ("3.12.9-rc.1", "version.workspace = true")):
            with self.subTest(version=version, member=member):
                self.workspace(version, member)
                with self.assertRaisesRegex(ValueError, "one numeric project version"):
                    self.reader(self.manifest)

    def test_missing_manifest_version_rejects_cargo_synthesized_default(self) -> None:
        self.manifest.write_text(
            '[package]\nname = "euv"\nedition = "2024"\n[workspace]\nmembers = ["ui"]\n',
            encoding="utf-8",
        )
        (self.root / "ui/Cargo.toml").write_text(
            '[package]\nname = "euv-ui"\nedition = "2024"\n', encoding="utf-8"
        )
        with self.assertRaisesRegex(ValueError, "one numeric project version"):
            self.reader(self.manifest)

    def test_rejects_an_explicit_empty_packaging_version(self) -> None:
        self.workspace()
        for expected in ("", "   "):
            with self.subTest(expected=expected), self.assertRaisesRegex(ValueError, "does not match"):
                self.reader(self.manifest, expected)

    def test_never_uses_a_fallback_for_unreadable_metadata(self) -> None:
        for text in (None, "[package"):
            with self.subTest(text=text):
                if text is not None:
                    self.manifest.write_text(text, encoding="utf-8")
                with self.assertRaisesRegex(ValueError, "Cannot read"):
                    self.reader(self.manifest, "3.12.9")

    def test_web_inventory_version_is_checked_before_any_manifest_write(self) -> None:
        self.workspace()
        self.manifest.write_text(self.manifest.read_text(encoding="utf-8").replace(
            'members = ["ui"]', 'members = ["ui", "showcase"]'), encoding="utf-8")
        showcase = self.root / "showcase"
        (showcase / "src").mkdir(parents=True)
        (showcase / "src/lib.rs").touch()
        (showcase / "Cargo.toml").write_text(
            '[package]\nname = "euv-showcase"\nversion.workspace = true\n', encoding="utf-8",
        )
        script = self.root / "scripts/build/write-release-manifest.py"
        script.parent.mkdir(parents=True)
        shutil.copyfile(REPO_ROOT / "scripts/build" / script.name, script)
        shutil.copyfile(REPO_ROOT / "scripts/package_version.py", script.parents[1] / "package_version.py")
        dist = self.root / "web"
        dist.mkdir()
        (dist / "index.html").write_text("<main>showcase</main>", encoding="utf-8")
        output = dist / "euv-release.json"
        command = [sys.executable, "-B", str(script), "--dist", str(dist)]
        subprocess.run(command, cwd=self.root, capture_output=True, check=True)
        expected = output.read_bytes()
        self.assertEqual(json.loads(expected)["version"], "3.12.9")
        subprocess.run([*command, "--version", "3.12.9"], cwd=self.root, capture_output=True, check=True)
        self.assertEqual(output.read_bytes(), expected)
        for version in ("3.12.8", "", "3.12.9-rc.1"):
            with self.subTest(version=version):
                result = subprocess.run([*command, "--version", version], cwd=self.root, capture_output=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(output.read_bytes(), expected)
        (self.root / "ui/Cargo.toml").write_text(
            '[package]\nname = "euv-ui"\nversion = "3.12.8"\n', encoding="utf-8",
        )
        self.assertNotEqual(subprocess.run(command, cwd=self.root, capture_output=True).returncode, 0)
        self.assertEqual(output.read_bytes(), expected)

    def test_windows_native_version_uses_the_configured_interpreter(self) -> None:
        workflow = (RUST_WORKFLOW.parent / "build-clients.yml").read_text(encoding="utf-8")
        native = workflow.split("  build-native:", 1)[1].split("  build-web-wasm:", 1)[0]
        self.assertIn("windows-latest", native)
        self.assertIn("actions/setup-python@", native)
        self.assertIn("python -B scripts/package_version.py", native)
        self.assertLess(native.index("actions/setup-python@"), native.index("python -B scripts/package_version.py"))

    def test_both_hook_scripts_are_checked_independently(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        for script in (PRE_COMMIT_HOOK, COMMIT_MSG_HOOK):
            self.assertIn(f"bash -n .githooks/{script.name}", workflow)
            subprocess.run(["bash", "-n", str(script)], check=True)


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
        host_cargo_bin = str(Path.home() / ".cargo" / "bin")
        host_local_bin = str(Path.home() / ".local" / "bin")
        self.env["PATH"] = os.pathsep.join(
            [str(self.bin_dir)]
            + [
                part
                for part in self.env.get("PATH", "").split(os.pathsep)
                if part and part not in {host_cargo_bin, host_local_bin}
            ]
        )
        self.env["STUB_LOG"] = str(self.log_file)
        self.env["HOME"] = str(self.root / "home")
        self.env["TMPDIR"] = str(self.root)
        Path(self.env["HOME"]).mkdir()
        self.env["GLOBAL_PRE_COMMIT_ACTIVE"] = "1"
        self.env.pop("FAIL_PATTERN", None)
        self.env.pop("MISSING_TARGET", None)
        self.env.pop("EUV_GITHOOKS_SELF_TEST_ACTIVE", None)
        self.env.pop("EUV_SKIP_TESTS", None)
        self.env.pop("CARGO_TARGET_DIR", None)
        self.env.pop("STUB_COV_JSON", None)
        self.env.pop("FAIL_WORKTREE_MARKER", None)
        self.env.pop("FAIL_STAGED_MARKER", None)
        self.env.pop("FORMAT_MARKER", None)
        self.env.pop("FORMAT_PATH", None)

        self._install_crate_stub()
        self._install_cargo_stub()
        self._install_rustup_stub()

        self.git("init", "--initial-branch=master")
        self.write("Cargo.toml", '[workspace]\nmembers = ["core"]\n[profile.cli-fast]\ninherits = "dev"\n')
        shutil.copyfile(REPO_ROOT / "scripts/test/workspace_tests.py", self.write("scripts/test/workspace_tests.py", ""))
        self.write("core/Cargo.toml", '[package]\nname = "euv-core"\nversion = "0.58.0"\n')
        self.write("core/src/lib.rs", "//! core\n")
        self.write("README.md", "# Euv Fixture\n")
        self.write(".github/workflows/rust.yml", "name: rust\n")
        make_executable(
            self.repo / "scripts/bench/stress-bench.sh",
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "printf 'stress-bench.sh %s\\n' \"$*\" >> \"$STUB_LOG\"\n"
            "if [[ \"${FAIL_PATTERN:-}\" == 'stress-bench.sh' ]]; then exit 1; fi\n"
            "prev=\"\"\n"
            "for arg in \"$@\"; do\n"
            "    if [[ \"$prev\" == \"--json-out\" ]]; then\n"
            "        mkdir -p \"$(dirname \"$arg\")\"\n"
            "        printf '{\"metrics\":[{\"name\":\"smoke\"}]}\\n' > \"$arg\"\n"
            "    fi\n"
            "    prev=\"$arg\"\n"
            "done\n",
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
        make_executable(
            self.repo / "scripts/test/test-ui-verify.py",
            "#!/usr/bin/env python3\n"
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('test-ui-verify.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'test-ui-verify.py':\n"
            "    sys.exit(1)\n",
        )
        make_executable(
            self.repo / "scripts/test/test-hot-update-e2e.py",
            "#!/usr/bin/env python3\n"
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('test-hot-update-e2e.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'test-hot-update-e2e.py':\n"
            "    sys.exit(1)\n",
        )
        make_executable(
            self.repo / "scripts/test/test-automation-batch.py",
            "#!/usr/bin/env python3\n"
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('test-automation-batch.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'test-automation-batch.py':\n"
            "    sys.exit(1)\n",
        )
        make_executable(
            self.repo / "scripts/test/test-ui-stress-coverage.py",
            "#!/usr/bin/env python3\n"
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('test-ui-stress-coverage.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'test-ui-stress-coverage.py':\n"
            "    sys.exit(1)\n",
        )
        make_executable(
            self.repo / "scripts/bench/ci-perf-ratchet.py",
            "#!/usr/bin/env python3\n"
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('ci-perf-ratchet.py ' + ' '.join(sys.argv[1:]) + '\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'ci-perf-ratchet.py':\n"
            "    sys.exit(1)\n",
        )
        self.write(
            "benchmarks/observability/baselines/ci-perf-baseline.json",
            '{"schema_version":"ci-perf-baseline/v2","platforms":{}}\n',
        )
        self.write(
            "scripts/test/coverage_runner.py",
            "import os, sys\n"
            "assert sys.argv[1:3] == ['crate', 'coverage']\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('coverage_runner.py\\n')\n"
            "os.execvp(sys.argv[1], sys.argv[1:])\n",
        )
        self.write(
            "scripts/test/ui_verify.py",
            "import os, sys\n"
            "assert sys.argv[1:4] == ['showcase', '--suite', 'quick']\n"
            "assert sys.argv[4] == '--json-out' and sys.argv[5].endswith('.json')\n"
            "assert sys.argv[6:] == ['--timeout', '900']\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('ui_verify.py showcase --suite quick\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'ui_verify.py showcase --suite quick':\n"
            "    sys.exit(1)\n",
        )
        self.write(
            "scripts/test/automation_batch.py",
            "import os, sys\n"
            "assert sys.argv[1:5] == ['--tier', 'gate', '--with-guest-wasm', '--fail-fast']\n"
            "assert sys.argv[5] == '--json-out' and sys.argv[6].endswith('.json')\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('automation_batch.py --tier gate --with-guest-wasm --fail-fast\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'automation_batch.py --tier gate --with-guest-wasm --fail-fast':\n"
            "    sys.exit(1)\n",
        )
        self.write(
            "scripts/package_version.py",
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('package_version.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'package_version.py':\n"
            "    sys.exit(1)\n",
        )
        for fixture in ("test-cache-cargo.py", "test-staged-snapshot.py", "test-workspace-tests.py", "test-coverage-runner.py"):
            self.write(
                "scripts/test/" + fixture,
                "import os, sys\n"
                "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
                f"    fh.write({fixture!r} + '\\n')\n"
                f"if os.environ.get('FAIL_PATTERN') == {fixture!r}:\n"
                "    sys.exit(1)\n",
            )
        shutil.copy2(CI_PARITY_GUARD, self.repo / "scripts/test/ci-parity-guard.py")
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

    def _install_crate_stub(self) -> None:
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "CMD=\"crate $*\"\n"
            'if [[ "${CHECK_INCREMENTAL:-}" == 1 && "${CARGO_INCREMENTAL:-}" != 0 ]]; then echo "incremental compilation enabled" >&2; exit 91; fi\n'
            'if [[ "$1" == coverage ]]; then echo "crate test threads: ${RUST_TEST_THREADS:-unset}" >> "$STUB_LOG"; fi\n'
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then\n"
            "    echo \"stub failure: $CMD\" >&2\n"
            "    exit 1\n"
            "fi\n"
            "if [[ \"$CMD\" == crate\\ coverage* && \"${RUSTUP_TOOLCHAIN:-}\" != \"nightly\" ]]; then exit 1; fi\n"
            "if [[ \"$CMD\" == cargo\\ * && \"${RUSTUP_TOOLCHAIN:-}\" != \"stable\" ]]; then exit 1; fi\n"
            "if [[ -f core/src/lib.rs ]]; then\n"
            "    if [[ -n \"${FAIL_WORKTREE_MARKER:-}\" ]] && grep -Fq -- \"$FAIL_WORKTREE_MARKER\" core/src/lib.rs; then exit 1; fi\n"
            "    if [[ -n \"${FAIL_STAGED_MARKER:-}\" ]] && grep -Fq -- \"$FAIL_STAGED_MARKER\" core/src/lib.rs; then exit 1; fi\n"
            "fi\n"
            "if [[ \"${FORMAT_MARKER:-0}\" == \"1\" && \"$*\" == \"fmt\" && -n \"${FORMAT_PATH:-}\" && -f \"$FORMAT_PATH\" ]]; then\n"
            "    if ! grep -Fq '// formatted-by-hook' \"$FORMAT_PATH\"; then\n"
            "        printf '// formatted-by-hook\\n' >> \"$FORMAT_PATH\"\n"
            "    fi\n"
            "fi\n"
            "prev=\"\"\n"
            "for arg in \"$@\"; do\n"
            "    if [[ \"$prev\" == \"--json-out\" ]]; then\n"
            "        mkdir -p \"$(dirname \"$arg\")\"\n"
            "        if [[ -n \"${STUB_COV_JSON:-}\" ]]; then\n"
            "            printf '%s\\n' \"$STUB_COV_JSON\" > \"$arg\"\n"
            "        else\n"
            "            printf '%s\\n' '{\"inc_lines\":{\"covered\":95,\"total\":100,\"percent\":95.0},\"files\":[]}' > \"$arg\"\n"
            "        fi\n"
            "    fi\n"
            "    prev=\"$arg\"\n"
            "done\n"
            "exit 0\n"
        )
        make_executable(self.bin_dir / "crate", script)

    def _install_cargo_stub(self) -> None:
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "CMD=\"cargo $*\"\n"
            'if [[ "${CHECK_INCREMENTAL:-}" == 1 && "${CARGO_INCREMENTAL:-}" != 0 ]]; then echo "incremental compilation enabled" >&2; exit 91; fi\n'
            'if [[ "$1" == test ]]; then echo "cargo test threads: ${RUST_TEST_THREADS:-unset}" >> "$STUB_LOG"; fi\n'
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then\n"
            "    echo \"stub failure: $CMD\" >&2\n"
            "    exit 1\n"
            "fi\n"
            "if [[ \"$CMD\" == crate\\ coverage* && \"${RUSTUP_TOOLCHAIN:-}\" != \"nightly\" ]]; then exit 1; fi\n"
            "if [[ \"$CMD\" == cargo\\ * && \"${RUSTUP_TOOLCHAIN:-}\" != \"stable\" ]]; then exit 1; fi\n"
            "if [[ -f core/src/lib.rs ]]; then\n"
            "    if [[ -n \"${FAIL_WORKTREE_MARKER:-}\" ]] && grep -Fq -- \"$FAIL_WORKTREE_MARKER\" core/src/lib.rs; then exit 1; fi\n"
            "    if [[ -n \"${FAIL_STAGED_MARKER:-}\" ]] && grep -Fq -- \"$FAIL_STAGED_MARKER\" core/src/lib.rs; then exit 1; fi\n"
            "fi\n"
            "if [[ \"$*\" == *\"--target armv7-linux-androideabi\"* || \"$*\" == *\"--target aarch64-linux-android\"* || \"$*\" == *\"--target x86_64-linux-android\"* ]]; then\n"
            "    if [[ \"${RUSTFLAGS:-}\" != \"-D warnings\" ]]; then exit 1; fi\n"
            "fi\n"
            "if [[ \"${FORMAT_MARKER:-0}\" == \"1\" && \"$*\" == \"fmt --all\" && -n \"${FORMAT_PATH:-}\" && -f \"$FORMAT_PATH\" ]]; then\n"
            "    if ! grep -Fq '// formatted-by-hook' \"$FORMAT_PATH\"; then\n"
            "        printf '// formatted-by-hook\\n' >> \"$FORMAT_PATH\"\n"
            "    fi\n"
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
            "if [[ \"$CMD\" == *\"-p euv-benchmarks -- --json\"* ]]; then\n"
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

    def staged_content(self, rel_path: str) -> str:
        return self.git("show", f":{rel_path}")

    def commit_fixture(self, message: str = "chore: extend fixture") -> None:
        tree = self.git("write-tree")
        commit = self.git(
            "-c",
            "user.name=Fixture Bot",
            "-c",
            "user.email=fixture@example.invalid",
            "commit-tree",
            tree,
            "-p",
            "HEAD",
            input_text=message + "\n",
        )
        self.git("update-ref", "HEAD", commit)

    def test_distribution_jobs_bind_to_the_verified_commit(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        for name in (
            "package-android",
            "package-native",
            "package-web-wasm",
            "package-apple",
            "publish",
            "release",
        ):
            job = re.split(r"^  [a-z0-9-]+:$", workflow.split(f"\n  {name}:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
            self.assertIn("ref: ${{ github.sha }}", job, name)
            self.assertNotIn("ref: ${{ github.ref }}", job, name)
        publish = workflow.split("\n  publish:\n", 1)[1].split("\n  release:\n", 1)[0]
        self.assertNotIn("git commit", publish)
        self.assertNotIn("git push", publish)
        self.assertIn("git diff --exit-code HEAD", publish)

    def test_release_never_replaces_an_existing_version(self) -> None:
        repo = "euv"
        remote = str(self.root / "upstream.git")
        self.git("init", "--bare", remote)
        self.git("remote", "add", "origin", remote)
        head = self.git("rev-parse", "HEAD")
        assets = [
            "EuvShowcase-1.2.3-android-arm64.apk",
            "EuvShowcase-1.2.3-android-armeabi-v7a.apk",
            "EuvShowcase-1.2.3-android-x86_64.apk",
            "EuvShowcase-1.2.3-ios-sim.tar.gz",
            "EuvShowcase-1.2.3-ios-arm64.tar.gz",
            "EuvShowcase-1.2.3-ios-sim-x86_64.tar.gz",
            "EuvShowcase-1.2.3-macos-arm64.dmg",
            "EuvShowcase-1.2.3-macos-x86_64.dmg",
            "EuvShowcase-1.2.3-windows-x86_64-setup.exe",
            "EuvShowcase-1.2.3-windows-aarch64-setup.exe",
            "euv-showcase-1.2.3-linux-amd64.deb",
            "euv-showcase-1.2.3-linux-arm64.deb",
            f"{repo}-1.2.3-macos-arm64.tar.gz",
            f"{repo}-1.2.3-macos-x86_64.tar.gz",
            f"{repo}-1.2.3-windows-x86_64.zip",
            f"{repo}-1.2.3-windows-aarch64.zip",
            f"{repo}-1.2.3-linux-x86_64.tar.gz",
            f"{repo}-1.2.3-linux-aarch64.tar.gz",
            f"{repo}-1.2.3-web-wasm.tar.gz",
            f"{repo}-1.2.3-dynamic.wasm",
            f"{repo}-1.2.3-guest.wasm",
            f"{repo}-1.2.3-guest.wasm.gz",
            f"{repo}-1.2.3.tar.gz",
        ]
        uploaded_assets = [*assets, "SHA256SUMS.txt"]
        for asset in assets:
            self.write(f"release-assets/{asset}", "fixture")
        release = RUST_WORKFLOW.read_text(encoding="utf-8").split("\n  release:\n", 1)[1]
        script = release.rsplit("        run: |\n", 1)[1]
        script = "\n".join(line.removeprefix("          ") for line in script.splitlines())
        script = script.replace("${{ github.event.repository.name }}", repo).replace("${{ github.repository }}", f"test/{repo}")
        script = script.replace("${{ needs.setup.outputs.version }}", "1.2.3").replace("${{ needs.setup.outputs.tag }}", "v1.2.3")
        self.assertNotIn("git push", script)
        make_executable(
            self.bin_dir / "gh",
            '#!/bin/sh\n'
            'printf "%s\\n" "$*" >> "$STUB_LOG"\n'
            'if [ "$1" = "release" ] && [ "$2" = "create" ]; then\n'
            '  tag="$3"\n'
            '  shift 3\n'
            '  target=""\n'
            '  while [ "$#" -gt 0 ]; do\n'
            '    if [ "$1" = "--target" ]; then\n'
            '      target="$2"\n'
            '      shift 2\n'
            '      continue\n'
            '    fi\n'
            '    shift\n'
            '  done\n'
            '  if [ -n "$target" ]; then\n'
            '    git push --no-follow-tags origin "$target:refs/tags/$tag" >/dev/null 2>&1 || exit 1\n'
            '  fi\n'
            'fi\n',
        )

        def publish(sha: str) -> subprocess.CompletedProcess[str]:
            self.log_file.unlink(missing_ok=True)
            env = dict(self.env, GITHUB_SHA=sha, GIT_ALLOW_PROTOCOL="file")
            return subprocess.run(["bash", "-c", script], cwd=self.repo, env=env, capture_output=True, text=True, timeout=10)

        missing = self.repo / "release-assets" / assets[0]
        missing.unlink()
        self.assertNotEqual(publish(head).returncode, 0)
        self.assertEqual(self.git("ls-remote", "origin", "refs/tags/v1.2.3"), "")
        self.assertEqual(self.logged_commands(), [])
        missing.write_text("fixture", encoding="utf-8")
        result = publish(head)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git("ls-remote", "origin", "refs/tags/v1.2.3"), f"{head}\trefs/tags/v1.2.3")
        commands = self.logged_commands()
        self.assertEqual(len(commands), 1)
        self.assertTrue(commands[0].startswith("release create v1.2.3 "))
        tokens = commands[0].split()
        self.assertIn("--target", tokens)
        self.assertEqual(tokens[tokens.index("--target") + 1], head)
        self.assertCountEqual([arg for arg in tokens if arg.startswith("release-assets/")],
                              [f"release-assets/{asset}" for asset in uploaded_assets])
        self.commit_fixture()
        for sha in (head, self.git("rev-parse", "HEAD")):
            with self.subTest(sha=sha):
                self.assertNotEqual(publish(sha).returncode, 0)
                self.assertEqual(self.logged_commands(), [])
                self.assertEqual(self.git("ls-remote", "origin", "refs/tags/v1.2.3"), f"{head}\trefs/tags/v1.2.3")

    def hook_sources(self) -> str:
        return "\n".join(
            path.read_text(encoding="utf-8")
            for path in [PRE_COMMIT_HOOK, *sorted((REPO_ROOT / ".githooks").glob("*.py"))]
        )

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

    def test_staged_and_remote_timing_checks_use_identical_parallelism(self) -> None:
        self.write("core/src/lib.rs", "//! Timing-sensitive route tests\n")
        self.git("add", "core/src/lib.rs")
        result = self.run_pre_commit({"RUST_TEST_THREADS": "18"})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        commands = self.logged_commands()
        self.assertIn("cargo test threads: 1", commands)
        self.assertIn("crate test threads: 1", commands)
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8").split("\njobs:", 1)[0]
        self.assertRegex(workflow, r"(?m)^  RUST_TEST_THREADS: (['\"])1\1$")

    def test_workspace_profiles_explicitly_disable_incremental_compilation(self) -> None:
        with (REPO_ROOT / "Cargo.toml").open("rb") as manifest:
            profiles = tomllib.load(manifest)["profile"]
        required = {"dev", "release", "test", "bench", "coverage", "cli-fast"}
        self.assertFalse(required.difference(profiles))
        for name, profile in profiles.items():
            with self.subTest(profile=name):
                self.assertIs(profile.get("incremental"), False)

    def test_pre_commit_disables_incremental_even_when_shell_forces_it(self) -> None:
        self.write("core/src/lib.rs", "//! changed module\n")
        self.git("add", "core/src/lib.rs")
        result = self.run_pre_commit({"CARGO_INCREMENTAL": "1", "CHECK_INCREMENTAL": "1"})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertTrue(any(cmd.startswith("cargo ") for cmd in self.logged_commands()))
        for name in ("rust.yml", "build-apk.yml", "build-clients.yml", "pages.yml"):
            with self.subTest(workflow=name):
                header = (RUST_WORKFLOW.parent / name).read_text(encoding="utf-8").split("\njobs:", 1)[0]
                self.assertRegex(header, r"(?m)^  CARGO_INCREMENTAL: (['\"])0\1$")

    def test_pre_commit_executes_every_pre_publish_ci_gate_and_leaves_tree_clean(self) -> None:
        self.write("core/src/lib.rs", "//! core updated\n")
        self.git("add", "core/src/lib.rs")

        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        cmds = self.logged_commands()
        self.assertIn("coverage_runner.py", cmds)
        self.assertIn("python3 -B scripts/test/coverage_runner.py crate coverage", RUST_WORKFLOW.read_text(encoding="utf-8"))

        expected_fragments = (
            "crate fmt --check",
            "euv-cli-fast fmt --check",
            "cargo fmt --all -- --check",
            "package_version.py",
            "test-githooks.py",
            "test-ui-verify.py",
            "test-hot-update-e2e.py",
            "test-automation-batch.py",
            "ui_verify.py showcase --suite quick",
            "automation_batch.py --tier gate --with-guest-wasm --fail-fast",
            "cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings",
            "cargo clippy --all-features --workspace --all-targets -- -D warnings",
            "cargo clippy --manifest-path benchmarks/Cargo.toml --all-targets --no-default-features -- -D warnings",
            "cargo test --profile cli-fast --all-features --workspace --exclude euv-benchmarks -- --nocapture --test-threads=1 tests::video_worker_wake::",
            "cargo test --profile cli-fast --all-features -p euv-benchmarks -- --nocapture --test-threads=1",
            "cargo test --profile cli-fast --all-features --workspace --exclude euv-benchmarks -- --nocapture --test-threads=",
            "--skip tests::video_worker_wake::",
            "crate coverage",
            "--line-threshold 78",
            "--branch-threshold 58",
            "--inc-line-threshold 90",
            "--inc-branch-threshold 70",
            "--show-missed",
            "cargo build --profile cli-fast -p euv-cli",
            "euv-cli-fast check --target macos,ios,ios-sim,android,web,windows,linux -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --deny-warnings",
            "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --lib --target armv7-linux-androideabi",
            "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --lib --target x86_64-linux-android",
            "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv-ui --all-features --lib --tests --target x86_64-pc-windows-msvc",
            *(
                ("cargo clippy --target x86_64-unknown-linux-gnu -p euv-core -p euv-reactive -p euv-binding -p euv-ui --all-features --lib --tests -- -D warnings",)
                if not sys.platform.startswith("linux")
                else ("cargo check -p euv-core -p euv-reactive -p euv-binding -p euv-ui --all-features --lib --tests --target x86_64-unknown-linux-gnu",)
            ),
            "cargo run --profile cli-fast -p euv-showcase -- --headless --software",
            "cargo run --profile cli-fast -p euv-docs -- --headless",
            "euv-cli-fast doctor",
            "euv-cli-fast build --target all --plan",
            "stress-bench.sh --json-out",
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
            "euv-cli-fast fmt --check",
            "cargo fmt --all -- --check",
            "package_version.py",
            "test-githooks.py",
            "test-ui-verify.py",
            "test-hot-update-e2e.py",
            "test-automation-batch.py",
            "ui_verify.py showcase --suite quick",
            "automation_batch.py --tier gate --with-guest-wasm --fail-fast",
            "cargo clippy -p euv-ui --no-default-features",
            "cargo clippy --all-features --workspace",
            "cargo clippy --manifest-path benchmarks/Cargo.toml",
            "--test-threads=1 tests::video_worker_wake::",
            "--all-features -p euv-benchmarks -- --nocapture",
            "--skip tests::video_worker_wake::",
            "crate coverage",
            "euv-cli-fast check --target macos,ios,ios-sim,android,web,windows,linux",
            "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --lib --target armv7-linux-androideabi",
            "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --lib --target x86_64-linux-android",
            "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv-ui --all-features --lib --tests --target x86_64-pc-windows-msvc",
            *(
                ("cargo clippy --target x86_64-unknown-linux-gnu",)
                if not sys.platform.startswith("linux")
                else ("cargo check -p euv-core -p euv-reactive -p euv-binding -p euv-ui --all-features --lib --tests --target x86_64-unknown-linux-gnu",)
            ),
            "cargo run --profile cli-fast -p euv-showcase -- --headless --software",
            "cargo run --profile cli-fast -p euv-docs -- --headless",
            "euv-cli-fast doctor",
            "euv-cli-fast build --target all --plan",
            "stress-bench.sh",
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

    def test_timings_report_the_first_failure_without_hiding_its_status(self) -> None:
        self.write("core/src/lib.rs", "//! measure checks\n")
        self.git("add", "core/src/lib.rs")
        result = self.run_pre_commit({"FAIL_PATTERN": "package_version.py"})
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertRegex(result.stdout, r"gate-time ci check [0-9]+ms exit=0")
        self.assertRegex(result.stdout, r"gate-time package versions [0-9]+ms exit=1")
        self.assertNotIn("all staged CI gates passed", result.stdout)
        self.assertNotIn("gate-time ci coverage", result.stdout)

    def test_speed_gates_never_reuse_verdicts_or_omit_fixtures(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        self.write("core/src/lib.rs", "//! gate change\n")
        self.git("add", "core/src/lib.rs")
        for fixture in ("test-cache-cargo.py", "test-staged-snapshot.py", "test-workspace-tests.py", "test-coverage-runner.py"):
            with self.subTest(fixture=fixture):
                self.assertIn(f"scripts/test/{fixture}", workflow)
                failed = self.run_pre_commit({"FAIL_PATTERN": fixture})
                self.assertNotEqual(failed.returncode, 0, fixture)
                self.assertIn(fixture, self.logged_commands())

    def test_repeated_commits_reuse_the_source_path_but_not_a_pass(self) -> None:
        self.write("core/src/lib.rs", "//! revision one\n")
        self.git("add", "core/src/lib.rs")
        probe = self.repo / "scripts/package_version.py"
        probe.write_text(
            "from pathlib import Path\nimport os\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('snapshot=' + str(Path.cwd()) + '\\n')\n"
            "assert 'unwanted' not in Path('core/src/lib.rs').read_text()\n"
            "assert not Path('old-local-output').exists()\n"
            "Path('old-local-output').write_text('remove before reuse')\n",
            encoding="utf-8",
        )
        self.git("add", "scripts/package_version.py")
        first = self.run_pre_commit()
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
        snapshots = [row for row in self.logged_commands() if row.startswith("snapshot=")]
        self.write("core/src/lib.rs", "//! revision two\n")
        self.git("add", "core/src/lib.rs")
        self.write("core/src/lib.rs", "//! unwanted local edit\n")
        second = self.run_pre_commit({"FAIL_PATTERN": "crate coverage"})
        self.assertNotEqual(second.returncode, 0)
        snapshots.extend(row for row in self.logged_commands() if row.startswith("snapshot="))
        self.assertTrue(any(cmd.startswith("crate coverage") for cmd in self.logged_commands()), second.stderr)
        self.assertEqual(len(snapshots), 2, first.stdout + second.stdout)
        self.assertEqual(snapshots[0], snapshots[1])
        self.assertEqual(self.git("show", ":core/src/lib.rs"), "//! revision two")
        self.assertIn("unwanted", (self.repo / "core/src/lib.rs").read_text())
        self.assertFalse((self.repo / "old-local-output").exists())

    def test_rust_build_cache_is_scoped_and_not_used_to_skip_checks(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        lanes = {
            "check": "ci-format",
            "tests": "ci-tests",
            "coverage": "ci-coverage",
            "clippy": "ci-clippy",
            "platform-checks": "ci-platforms-${{ matrix.group }}",
            "smoke": "ci-smoke",
            "stress": "ci-stress",
            "automation-batch": "ci-automation-batch",
        }
        for key, lane in lanes.items():
            section = workflow.split(f"\n  {key}:\n", 1)[1]
            job = re.split(r"^  [a-z0-9-]+:$", section, maxsplit=1, flags=re.MULTILINE)[0]
            marker = "uses: ./.github/actions/cache-cargo"
            self.assertEqual(job.count(marker), 1, key)
            self.assertLess(job.index("rust-toolchain@"), job.index(marker))
            self.assertIn(f"lane: {lane}", job)
            if key not in ("check", "coverage"):
                self.assertNotIn("cache-hit", job)
        self.assertIn("cargo install --force crate-cli", workflow)

    def test_independent_build_lanes_rejoin_before_publishing(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        def job(name):
            return re.split(r"^  [a-z0-9-]+:$", workflow.split(f"\n  {name}:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        for name in ("platform-checks", "smoke", "stress", "automation-batch", "tests", "coverage"):
            self.assertIn(f"\n  {name}:\n", workflow)
            self.assertIn("needs: [check, clippy]", job(name))
        for wf in sorted((REPO_ROOT / ".github" / "workflows").glob("*.yml")):
            wf_text = wf.read_text(encoding="utf-8")
            self.assertNotIn("fail-fast: false", wf_text, f"{wf.name} must enable fail-fast: true")
        self.assertIn("cli_targets: macos,ios,ios-sim,android,web", job("platform-checks"))
        self.assertIn("cli_targets: windows,linux", job("platform-checks"))
        self.assertIn("--all-features --lib --tests", job("platform-checks"))
        self.assertIn("cargo run --profile cli-fast -p euv-cli -- fmt --check", job("check"))
        self.assertIn("cargo run --profile cli-fast -p euv-showcase -- --headless --software", job("smoke"))
        self.assertIn("cargo run --profile cli-fast -p euv-docs -- --headless", job("smoke"))
        self.assertIn("euv doctor", job("smoke"))
        self.assertIn("euv build --target all --plan", job("smoke"))
        self.assertIn("bash scripts/bench/stress-bench.sh --json-out dist/bench/stress-report.json", job("stress"))
        self.assertIn("python3 scripts/test/test-ui-stress-coverage.py", job("stress"))
        self.assertIn("python3 scripts/bench/ci-perf-ratchet.py --self-test", job("stress"))
        self.assertIn(
            "python3 scripts/bench/ci-perf-ratchet.py --current dist/bench/stress-report.json --baseline benchmarks/observability/baselines/ci-perf-baseline.json",
            job("stress"),
        )
        self.assertIn(
            "python3 -B scripts/test/automation_batch.py --tier gate --with-guest-wasm --fail-fast --json-out dist/automation/batch-report.json",
            job("automation-batch"),
        )
        self.assertIn("needs: [platform-checks, smoke, stress, automation-batch]", job("build"))
        self.assertIn("if: always()", job("build"))
        for key in ("platform-checks", "smoke", "stress", "automation-batch"):
            self.assertIn(f"needs.{key}.result", job("build"))
        self.assertIn("needs.build.result == 'success'", job("publish"))

    def test_pre_commit_covers_every_publish_needs_job_in_rust_workflow(self) -> None:
        workflow_text = RUST_WORKFLOW.read_text(encoding="utf-8")
        hook_text = self.hook_sources()
        match = re.search(
            r"^\s*publish:\s*\n(?:.*\n)*?\s*needs:\s*\[([^\]]+)\]",
            workflow_text,
            re.MULTILINE,
        )
        self.assertIsNotNone(match, "failed to locate publish.needs in .github/workflows/rust.yml")
        needs_jobs = [item.strip() for item in match.group(1).split(",") if item.strip()]
        expected_job_markers = {
            "check": '"crate", "fmt", "--check"',
            "tests": '"scripts/test/workspace_tests.py", "cli-fast"',
            "coverage": '"crate", "coverage"',
            "clippy": '"cargo", "clippy", "--all-features", "--workspace", "--all-targets", "--", "-D", "warnings"',
            "build": '"stress-bench.sh"',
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
        self.assertIn(
            "https://index.crates.io/cr/at/crate-cli",
            workflow_text,
            ".github/workflows/rust.yml must key crate-cli cache by live latest crates.io version",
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
        self.assertIn("scripts/test/test-githooks.py", workflow_text)
        self.assertIn("scripts/test/test-ui-verify.py", workflow_text)
        self.assertIn("scripts/test/test-hot-update-e2e.py", workflow_text)
        self.assertIn("scripts/test/test-automation-batch.py", workflow_text)
        self.assertIn("scripts/test/test-hot-update-e2e.py", hook_text)
        self.assertIn("scripts/test/test-automation-batch.py", hook_text)
        self.assertIn("python3 -B scripts/test/automation_batch.py --tier gate --with-guest-wasm --fail-fast", workflow_text)
        self.assertIn('"scripts/test/automation_batch.py"', hook_text)
        self.assertIn("python3 -B scripts/test/ui_verify.py showcase --suite quick --json-out", workflow_text)
        self.assertIn("path: target/ui/quick.json", workflow_text)
        self.assertIn("--json-out target/ui/quick.json --timeout 900", workflow_text)
        self.assertIn("timeout-minutes: 20\n        run: python3 -B scripts/test/ui_verify.py", workflow_text)
        self.assertIn("python3 -B scripts/package_version.py", workflow_text)
        self.assertIn("package_version.py", hook_text)
        self.assertIn("bash -n .githooks/pre-commit", workflow_text)
        self.assertIn("bash -n .githooks/commit-msg", workflow_text)
        self.assertIn("python3 -B scripts/test/workspace_tests.py cli-fast", workflow_text)
        self.assertIn('"scripts/test/workspace_tests.py", "cli-fast"', hook_text)
        self.assertIn(
            "for target in armv7-linux-androideabi x86_64-linux-android",
            workflow_text,
        )
        self.assertIn(
            'RUSTFLAGS="-D warnings" cargo check -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --lib --target "$target"',
            workflow_text,
        )
        self.assertIn(
            '"cargo", "check", "-p", "euv-core", "-p", "euv-reactive", "-p", "euv-binding", "-p", "euv", "-p", "euv-ui", "--lib", "--target", target',
            hook_text,
        )
        self.assertIn("armv7-linux-androideabi", workflow_text)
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
            if job == "setup" or job.startswith("package-"):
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
        configured_home = self.root / "configured-home"
        verifier = configured_home / ".agents" / "skills" / "git-standards" / "scripts" / "verify_english_only.py"
        verifier.parent.mkdir(parents=True)
        verifier.write_text(
            "import sys\n"
            "from pathlib import Path\n"
            "lines = Path(sys.argv[2]).read_text(encoding='utf-8').splitlines()\n"
            "subject = lines[0] if lines else ''\n"
            "sys.exit(1 if len(subject) > 72 or any(ord(ch) > 127 for ch in subject) else 0)\n",
            encoding="utf-8",
        )
        for label, extra_env in (
            ("fallback", {"HOME": str(empty_home)}),
            ("configured", {"HOME": str(configured_home)}),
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
                sys.executable,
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

    def test_pre_commit_uses_the_active_commit_index(self) -> None:
        alternate = str(self.root / "index.commit")
        original = self.git("write-tree")
        self.write("core/src/lib.rs", "//! staged violation\n")
        self.env["GIT_INDEX_FILE"] = alternate
        self.git("read-tree", "HEAD")
        self.git("add", "core/src/lib.rs")
        self.write("core/src/lib.rs", "//! clean worktree\n")
        result = self.run_pre_commit({"FAIL_STAGED_MARKER": "staged violation"})
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("staged violation", self.staged_content("core/src/lib.rs"))
        del self.env["GIT_INDEX_FILE"]
        self.assertEqual(self.git("write-tree"), original)

    def test_pre_commit_checks_packaging_inputs_in_isolation(self) -> None:
        for path in ["scripts/package_version.py", "scripts/build-android-apk.py", ".github/actions/tools/action.yml"]:
            with self.subTest(path=path):
                self.write(path, "raise SystemExit(1)\n")
                self.git("add", path)
                blocked = self.run_pre_commit({"FAIL_PATTERN": "cargo fmt"})
                self.assertNotEqual(blocked.returncode, 0, blocked.stdout + blocked.stderr)
                self.git("restore", "--staged", "--", path)

    def test_pre_commit_checks_staged_snapshot_instead_of_unstaged_worktree(self) -> None:
        self.write("core/src/lib.rs", "//! core staged compliant\n")
        self.git("add", "core/src/lib.rs")
        worktree_only = "//! core staged compliant\n// worktree-only violation\n"
        self.write("core/src/lib.rs", worktree_only)

        allowed = self.run_pre_commit({"FAIL_WORKTREE_MARKER": "worktree-only violation"})
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)
        self.assertEqual((self.repo / "core/src/lib.rs").read_text(encoding="utf-8"), worktree_only)

        self.write("core/src/lib.rs", "//! core staged violation\n")
        self.git("add", "core/src/lib.rs")
        self.write("core/src/lib.rs", "//! core worktree compliant\n")
        blocked = self.run_pre_commit({"FAIL_STAGED_MARKER": "staged violation"})
        self.assertNotEqual(blocked.returncode, 0, "staged violation hidden by a clean worktree must block")
        self.assertEqual((self.repo / "core/src/lib.rs").read_text(encoding="utf-8"), "//! core worktree compliant\n")

    def test_pre_commit_partial_staging_preserves_user_worktree_and_untracked_files(self) -> None:
        self.write("core/src/lib.rs", "//! core\n// staged hunk\n")
        self.git("add", "core/src/lib.rs")
        partial = "//! core\n// staged hunk\n// unstaged user hunk\n"
        self.write("core/src/lib.rs", partial)
        dirty_readme = "# docs user edit\n"
        self.write("README.md", dirty_readme)
        untracked = self.write("scratch/untracked.rs", "// untracked user file\n")

        res = self.run_pre_commit({"FORMAT_MARKER": "1", "FORMAT_PATH": "core/src/lib.rs"})
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        staged = self.staged_content("core/src/lib.rs")
        self.assertIn("// staged hunk", staged)
        self.assertIn("// formatted-by-hook", staged)
        self.assertNotIn("// unstaged user hunk", staged)
        self.assertEqual((self.repo / "core/src/lib.rs").read_text(encoding="utf-8"), partial)
        self.assertEqual((self.repo / "README.md").read_text(encoding="utf-8"), dirty_readme)
        self.assertEqual(untracked.read_text(encoding="utf-8"), "// untracked user file\n")
        self.assertNotIn("README.md", self.git("diff", "--cached", "--name-only"))
        self.assertIn("scratch/untracked.rs", self.git("ls-files", "--others", "--exclude-standard"))

    def test_pre_commit_formats_clean_staged_file_in_index_and_worktree(self) -> None:
        self.write("core/src/lib.rs", "//! core needs formatting\n")
        self.git("add", "core/src/lib.rs")
        res = self.run_pre_commit({"FORMAT_MARKER": "1", "FORMAT_PATH": "core/src/lib.rs"})
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertIn("// formatted-by-hook", self.staged_content("core/src/lib.rs"))
        self.assertIn("// formatted-by-hook", (self.repo / "core/src/lib.rs").read_text(encoding="utf-8"))
        self.assertEqual(self.git("diff", "--name-only"), "")

    def test_pre_commit_staged_deletion_runs_gates_without_resurrecting_untracked_copy(self) -> None:
        self.write("core/src/deleted.rs", "// deleted from index\n")
        self.git("add", "core/src/deleted.rs")
        self.commit_fixture()
        self.git("rm", "--cached", "core/src/deleted.rs")

        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertTrue(any("cargo test --profile cli-fast --all-features --workspace" in cmd for cmd in self.logged_commands()))
        self.assertNotIn("core/src/deleted.rs", self.git("ls-files"))
        self.assertEqual((self.repo / "core/src/deleted.rs").read_text(encoding="utf-8"), "// deleted from index\n")
        self.assertIn("core/src/deleted.rs", self.git("ls-files", "--others", "--exclude-standard"))

    def test_pre_commit_ignores_untracked_rust_files(self) -> None:
        untracked = self.write("core/src/untracked.rs", "// not staged\n")
        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertFalse(any("cargo test" in cmd for cmd in self.logged_commands()))
        self.assertEqual(untracked.read_text(encoding="utf-8"), "// not staged\n")
        self.assertIn("core/src/untracked.rs", self.git("ls-files", "--others", "--exclude-standard"))

    def test_pre_commit_checks_32_bit_android_target_and_blocks_when_missing(self) -> None:
        self.write("core/src/lib.rs", "//! core android check\n")
        self.git("add", "core/src/lib.rs")
        allowed = self.run_pre_commit()
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)
        expected = "cargo check -p euv-core -p euv-reactive -p euv-binding -p euv -p euv-ui --lib --target armv7-linux-androideabi"
        self.assertTrue(any(expected in cmd for cmd in self.logged_commands()), self.logged_commands())

        blocked = self.run_pre_commit({"MISSING_TARGET": "armv7-linux-androideabi"})
        self.assertNotEqual(blocked.returncode, 0)
        self.assertIn("armv7-linux-androideabi", blocked.stdout + blocked.stderr)

    def test_pre_commit_requires_the_same_crate_tool_as_ci(self) -> None:
        self.write("core/src/lib.rs", "//! core tool check\n")
        self.git("add", "core/src/lib.rs")
        (self.bin_dir / "crate").unlink()
        for tool in ("bash", "dirname", "git", "grep", "cat"):
            resolved = shutil.which(tool)
            if resolved is None:
                self.fail(f"missing fixture dependency: {tool}")
            (self.bin_dir / tool).symlink_to(resolved)
        self.assertIsNone(shutil.which("crate", path=str(self.bin_dir)))
        blocked = self.run_pre_commit({"PATH": str(self.bin_dir), "EUV_HOOK_PYTHON": sys.executable})
        self.assertNotEqual(blocked.returncode, 0)
        self.assertIn("cargo install --force crate-cli", blocked.stdout + blocked.stderr)

    def test_fixture_bootstrap_succeeds_without_global_git_identity(self) -> None:
        empty_home = self.root / "no-gitconfig-home"
        empty_home.mkdir()
        ci_env = dict(self.env)
        ci_env["HOME"] = str(empty_home)
        ci_env["GIT_CONFIG_NOSYSTEM"] = "1"
        res = subprocess.run(
            [
                sys.executable,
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

    def test_pre_commit_blocks_unguarded_linux_create_window_and_allows_safe_variants(self) -> None:
        self.write(
            "core/tests/platform/fn.rs",
            '#[cfg(target_os = "linux")]\n'
            "#[test]\n"
            "fn bad_linux_test() {\n"
            "    let mut linux = LinuxPlatform::new();\n"
            "    let _ = linux.create_window(&cfg).expect(\"boom on headless ci\");\n"
            "}\n",
        )
        self.git("add", "core/tests/platform/fn.rs")
        blocked = self.run_pre_commit()
        self.assertNotEqual(blocked.returncode, 0, "hook must block unguarded Linux create_window test")
        self.assertIn("create_window", blocked.stderr + blocked.stdout)

        self.write(
            "core/tests/platform/fn.rs",
            '#[cfg(target_os = "linux")]\n'
            "#[test]\n"
            "fn safe_linux_test() {\n"
            '    if env::var_os("DISPLAY").is_none() && env::var_os("WAYLAND_DISPLAY").is_none() {\n'
            "        return;\n"
            "    }\n"
            "    let mut linux = LinuxPlatform::new();\n"
            "    let _ = linux.create_window(&cfg);\n"
            "}\n"
            '#[cfg(target_os = "linux")]\n'
            "#[test]\n"
            "fn safe_headless_linux_test() {\n"
            "    let mut headless = HeadlessPlatform::new();\n"
            "    let _ = headless.create_window(&cfg);\n"
            "}\n",
        )
        self.git("add", "core/tests/platform/fn.rs")
        allowed = self.run_pre_commit()
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)

    def test_pre_commit_blocks_arm64_only_simd_without_x86_64_parity(self) -> None:
        self.write(
            "core/src/game/engine3d/renderer/impl.rs",
            '#[cfg(target_arch = "aarch64")]\n'
            "unsafe fn shade_fast_4x_neon() {}\n",
        )
        self.git("add", "core/src/game/engine3d/renderer/impl.rs")
        blocked = self.run_pre_commit()
        self.assertNotEqual(blocked.returncode, 0, "hook must block ARM64-only SIMD without x86_64 parity")
        self.assertIn("x86_64", blocked.stderr + blocked.stdout)

        self.write(
            "core/src/game/engine3d/renderer/impl.rs",
            '#[cfg(target_arch = "aarch64")]\n'
            "unsafe fn shade_fast_4x_neon() {}\n"
            '#[cfg(target_arch = "x86_64")]\n'
            "unsafe fn shade_fast_4x_sse2() {}\n",
        )
        self.git("add", "core/src/game/engine3d/renderer/impl.rs")
        allowed = self.run_pre_commit()
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)

    def test_ci_parity_guard_blocks_linux_coverage_drift_on_non_linux_host(self) -> None:
        linux_body = "\n".join(f"fn linux_helper_{i}() -> u32 {{ {i} }}" for i in range(1, 21)) + "\n"
        self.write("core/src/platform/linux/fn.rs", linux_body)
        self.git("add", "core/src/platform/linux/fn.rs")

        cov_path = self.root / "cov.json"
        cov_path.write_text(
            json.dumps({"inc_lines": {"covered": 91, "total": 100, "percent": 91.0}, "files": []}),
            encoding="utf-8",
        )
        blocked_no_tests = subprocess.run(
            [
                "python3",
                str(CI_PARITY_GUARD),
                "--repo",
                str(self.repo),
                "--base-ref",
                "HEAD",
                "--cov-json",
                str(cov_path),
                "--host-os",
                "darwin",
                "--check",
                "cross-os-coverage",
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )
        self.assertNotEqual(blocked_no_tests.returncode, 0, "must block untested Linux-only logic on macOS")
        self.assertIn("core/src/platform/linux/", blocked_no_tests.stderr)

        # Add matching Linux tests; projected coverage with 91/100 + 16/20 = 107/120 (89.17%) still < 90% -> blocked!
        linux_test_body = (
            '#[cfg(target_os = "linux")]\n'
            "#[test]\n"
            "fn linux_helpers_test() {\n"
            + "\n".join(f"    assert_eq!(linux_helper_{i}(), {i});" for i in range(1, 16))
            + "\n}\n"
        )
        self.write("core/tests/platform/fn.rs", linux_test_body)
        self.git("add", "core/tests/platform/fn.rs")
        blocked_low_proj = subprocess.run(
            [
                "python3",
                str(CI_PARITY_GUARD),
                "--repo",
                str(self.repo),
                "--base-ref",
                "HEAD",
                "--cov-json",
                str(cov_path),
                "--host-os",
                "darwin",
                "--check",
                "cross-os-coverage",
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )
        self.assertNotEqual(blocked_low_proj.returncode, 0, "must block when projected Linux inc coverage < 90%")
        self.assertIn("projected Ubuntu Linux CI", blocked_low_proj.stderr)

        # With higher macOS headroom (188/200 = 94%), projected (188 + 16) / (200 + 20) = 92.7% >= 90% -> PASS!
        cov_path.write_text(
            json.dumps({"inc_lines": {"covered": 188, "total": 200, "percent": 94.0}, "files": []}),
            encoding="utf-8",
        )
        allowed = subprocess.run(
            [
                "python3",
                str(CI_PARITY_GUARD),
                "--repo",
                str(self.repo),
                "--base-ref",
                "HEAD",
                "--cov-json",
                str(cov_path),
                "--host-os",
                "darwin",
                "--check",
                "cross-os-coverage",
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)

        # Tiny non-macOS incremental branch denominator (<= 4 and < 100%) emits a warning without false-failing.
        cov_path.write_text(
            json.dumps({
                "inc_lines": {"covered": 190, "total": 200, "percent": 95.0},
                "inc_branches": {"covered": 3, "total": 4},
                "files": [
                    {"path": "core/src/platform/macos/fn.rs", "inc_branches": {"covered": 2, "total": 2}},
                ],
            }),
            encoding="utf-8",
        )
        warned = subprocess.run(
            [
                "python3",
                "-B",
                str(CI_PARITY_GUARD),
                "--repo",
                str(self.repo),
                "--base-ref",
                "HEAD",
                "--cov-json",
                str(cov_path),
                "--host-os",
                "darwin",
                "--check",
                "cross-os-coverage",
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )
        self.assertEqual(warned.returncode, 0, warned.stdout + warned.stderr)
        self.assertIn("WARNING", warned.stderr)
        self.assertIn("1/2", warned.stderr)

    def test_ci_workflows_declare_timeouts_retries_and_pages_artifact_poll(self) -> None:
        rust_wf = RUST_WORKFLOW.read_text(encoding="utf-8")
        jobs_block = rust_wf.split("\njobs:\n", 1)[1]
        job_names = re.findall(r"(?m)^  ([a-z0-9-]+):$", jobs_block)
        self.assertIn("package-apple", job_names)
        self.assertNotIn("package-macos", job_names)
        self.assertNotIn("package-ios", job_names)
        self.assertNotIn("package-ios-sim", job_names)
        self.assertNotIn("package-ios-targets", job_names)
        self.assertEqual(rust_wf.count("runs-on: macos-15"), 1)
        self.assertNotIn("runs-on: macos-15-intel", rust_wf)
        self.assertNotIn("runs-on: macos-latest", rust_wf)
        pkg_apple = re.split(r"^  [a-z0-9-]+:$", jobs_block.split("  package-apple:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        self.assertNotIn("matrix:", pkg_apple)
        clients_wf = (RUST_WORKFLOW.parent / "build-clients.yml").read_text(encoding="utf-8")
        self.assertEqual(clients_wf.count("runs-on: macos-15"), 1)
        self.assertNotIn("runs-on: macos-15-intel", clients_wf)
        self.assertNotIn("runs-on: macos-latest", clients_wf)
        self.assertIn("CARGO_PROFILE_RELEASE_OPT_LEVEL: '1'", clients_wf)
        self.assertIn("CARGO_PROFILE_RELEASE_LTO: 'false'", clients_wf)
        build_apple_job = re.split(r"^  [a-z0-9-]+:$", clients_wf.split("  build-apple:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        self.assertIn("CARGO_PROFILE_RELEASE_LTO: thin", build_apple_job)
        for name in job_names:
            body = re.split(r"^  [a-z0-9-]+:$", jobs_block.split(f"  {name}:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
            self.assertIn("\n    timeout-minutes:", body, f"rust.yml job {name} missing timeout-minutes")
        self.assertIn("for attempt in 1 2 3; do", rust_wf)
        self.assertIn("retry checkout after transient failure", rust_wf)
        self.assertIn("scripts/test/test-githooks.py", rust_wf)
        pages_wf = (RUST_WORKFLOW.parent / "pages.yml").read_text(encoding="utf-8")
        self.assertIn("wait for github pages artifact index visibility", pages_wf)
        self.assertIn("retry deploy to github pages", pages_wf)
        self.assertIn("--retry 5 --retry-delay 3 --retry-all-errors", pages_wf)

    def test_e2e_all_enforces_cross_os_tests_parity_guard_and_stress_matrix(self) -> None:
        e2e_text = E2E_ALL_SCRIPT.read_text(encoding="utf-8")
        self.assertIn("scripts/test/ci-parity-guard.py", e2e_text)
        self.assertIn("--all-features --lib --tests --target", e2e_text)
        self.assertIn("x86_64-unknown-linux-gnu", e2e_text)
        self.assertIn("x86_64-pc-windows-msvc", e2e_text)
        self.assertIn("--stress-matrix", e2e_text)

    def test_package_web_wasm_builds_and_uploads_full_app_guest_wasm(self) -> None:
        rust_wf = RUST_WORKFLOW.read_text(encoding="utf-8")
        pkg_web = rust_wf.split("\n  package-web-wasm:\n", 1)[1].split("\n  package-apple:\n", 1)[0]
        self.assertIn("update build-guest", pkg_web)
        self.assertIn("--package euv-showcase", pkg_web)
        self.assertIn("-guest.wasm", pkg_web)
        self.assertIn("-guest.wasm.gz", pkg_web)

    def test_android_apk_aapt2_minsdk_check_matches_build_tools_35(self) -> None:
        rust_wf = RUST_WORKFLOW.read_text(encoding="utf-8")
        apk_wf = (RUST_WORKFLOW.parent / "build-apk.yml").read_text(encoding="utf-8")
        for label, text in (("rust.yml", rust_wf), ("build-apk.yml", apk_wf)):
            self.assertIn("^(minSdkVersion|sdkVersion):'24'$", text, label)
            self.assertNotIn('grep -F "sdkVersion:\'24\'"', text, label)


if __name__ == "__main__":
    unittest.main(verbosity=2)
