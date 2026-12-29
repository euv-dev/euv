#!/usr/bin/env python3
"""Exercise coverage scheduling through a real Rust test executable."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import textwrap
import unittest


RUNNER = Path(__file__).with_name("coverage_runner.py")


class CoverageReportTests(unittest.TestCase):
    def setUp(self):
        owner = tempfile.TemporaryDirectory()
        self.addCleanup(owner.cleanup)
        self.root = Path(owner.name)
        self.output = self.root / "coverage report.json"
        self.valid = {
            "passed": True, "failed_gates": [],
            "full_lines": {"covered": 9, "total": 10},
            "full_branches": {"covered": 3, "total": 4},
            "inc_lines": {"covered": 0, "total": 0},
            "inc_branches": {"covered": 0, "total": 0},
            "files": [{"path": "src/lib.rs", "lines_total": 10, "lines_covered": 9,
                       "branches_total": 4, "branches_covered": 3}],
        }
        cli = self.root / "crate"
        cli.write_text(
            '#!/usr/bin/env python3\n'
            'import os, pathlib, sys\n'
            'assert sys.argv[1] == "coverage"\n'
            'out = pathlib.Path(sys.argv[sys.argv.index("--json-out") + 1])\n'
            'if "REPORT" in os.environ:\n'
            '    out.write_text(os.environ["REPORT"], encoding="utf-8")\n'
            'raise SystemExit(int(os.environ["STATUS"]))\n',
            encoding="utf-8",
        )
        cli.chmod(0o755)

    def run_gate(self, report, status=0, *, inline=False):
        env = dict(os.environ, PATH=str(self.root) + os.pathsep + os.environ["PATH"], STATUS=str(status))
        env.pop("REPORT", None)
        if report is not None:
            env["REPORT"] = report if isinstance(report, str) else json.dumps(report)
        output = [f"--json-out={self.output}"] if inline else ["--json-out", str(self.output)]
        return subprocess.run(
            [sys.executable, "-B", str(RUNNER), "crate", "coverage", *output,
             "--", "--test-threads=1"], cwd=self.root, env=env, text=True, capture_output=True, timeout=30,
        )

    def test_nonempty_full_inventory_permits_no_incremental_regions(self):
        result = self.run_gate(self.valid)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.output.read_text()), self.valid)

    def test_report_acceptance_does_not_reuse_a_previous_success(self):
        for report in (None, "!", "[]", {}, dict(self.valid, files=[]),
                       dict(self.valid, passed=False), dict(self.valid, failed_gates=["line gate"])):
            with self.subTest(report=report):
                self.output.write_text(json.dumps(self.valid), encoding="utf-8")
                self.assertNotEqual(self.run_gate(report).returncode, 0)
                self.assertFalse(json.loads(self.output.read_text())["passed"])

    def test_totals_require_real_full_coverage_and_matching_file_counts(self):
        for key in ("full_lines", "full_branches"):
            for covered, total in ((0, 0), (1, True), (2, 1), (-1, 4), (1, 42)):
                with self.subTest(key=key, covered=covered, total=total):
                    result = self.run_gate({**self.valid, key: {"covered": covered, "total": total}})
                    self.assertNotEqual(result.returncode, 0)
                    self.assertFalse(json.loads(self.output.read_text())["passed"])

    def test_inline_report_path_uses_the_same_gate(self):
        self.assertEqual(self.run_gate(self.valid, inline=True).returncode, 0)
        self.assertEqual(json.loads(self.output.read_text()), self.valid)
        self.assertNotEqual(self.run_gate(dict(self.valid, files=[]), inline=True).returncode, 0)
        self.assertFalse(json.loads(self.output.read_text())["passed"])

    def test_native_failure_and_diagnostics_are_preserved(self):
        failure = dict(self.valid, passed=False, failed_gates=["branch gate"])
        self.assertEqual(self.run_gate(failure, 17).returncode, 17)
        self.assertEqual(json.loads(self.output.read_text()), failure)
        self.assertEqual(self.run_gate(None, 23).returncode, 23)
        self.assertFalse(json.loads(self.output.read_text())["passed"])


class CoverageRunnerTests(unittest.TestCase):
    def setUp(self):
        source = """
use std::{env, fs::write, path::PathBuf, process};
fn record(name: &str) {
    let root = PathBuf::from(env::var_os("RECORDS").unwrap());
    let output = root.join(name);
    assert!(!output.exists());
    write(output, process::id().to_string()).unwrap();
    assert_ne!(env::var("FAIL_CASE").ok().as_deref(), Some(name));
}
#[test] fn cached_water_reentry() { record("cached_water_reentry"); }
#[test] fn route() { record("route"); }
#[test] fn route_extended() { record("route_extended"); }
#[test] fn wave() { record("wave"); }
#[test] fn layout() { record("layout"); }
"""
        owner = tempfile.TemporaryDirectory()
        self.addCleanup(owner.cleanup)
        self.root = Path(owner.name)
        self.records = self.root / "records"
        self.records.mkdir()
        self.binary = self.root / "euv_showcase-1122334455667788"
        subprocess.run(["rustc", "--edition=2021", "--test", "-", "-o", str(self.binary)],
                       input=source, text=True, check=True, timeout=60)

    def run_fixture(self, *args, fail=""):
        return subprocess.run([sys.executable, "-B", str(RUNNER), "--run", str(self.binary), *args],
                              cwd=self.root, env=dict(os.environ, RECORDS=str(self.records), FAIL_CASE=fail),
                              capture_output=True, text=True, timeout=30)

    def test_every_name_once_and_timing_cases_isolated(self):
        result = self.run_fixture("--test-threads=1")
        self.assertEqual(result.returncode, 0, result.stderr)
        seen = {p.name: p.read_text() for p in self.records.iterdir()}
        self.assertEqual(set(seen), {"cached_water_reentry", "route", "route_extended", "wave", "layout"})
        self.assertNotIn(seen.pop("cached_water_reentry"), seen.values())
        self.assertGreater(len(set(seen.values())), 1)

    def test_failure_is_reported_after_all_other_batches(self):
        result = self.run_fixture(fail="route")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("route ... FAILED", result.stderr)
        self.assertEqual(len(list(self.records.iterdir())), 5)

    def test_filtered_command_stays_native(self):
        result = self.run_fixture("--exact", "route")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual([p.name for p in self.records.iterdir()], ["route"])

    def test_empty_ui_inventory_fails_for_both_clients(self):
        for name in ("euv_showcase", "euv_agent_app"):
            self.binary = self.root / (name + "-1122334455667788")
            subprocess.run(["rustc", "--edition=2021", "--test", "-", "-o", str(self.binary)],
                           input="", text=True, check=True, timeout=60)
            with self.subTest(name=name):
                result = self.run_fixture()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("empty", result.stderr.lower())

    def test_unrelated_binary_stays_native(self):
        self.binary = self.binary.rename(self.root / "other_crate-1122334455667788")
        result = self.run_fixture("--test-threads=1")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len({p.read_text() for p in self.records.iterdir()}), 1)

    def test_parallel_core_and_agent_runtime_binaries_isolate_serial_cases(self):
        for name in ("euv_core", "euv_agent_runtime", "euv_agent_protocol"):
            with self.subTest(name=name):
                for p in list(self.records.iterdir()):
                    p.unlink()
                target = self.root / (name + "-1122334455667788")
                self.binary = self.binary.rename(target)
                result = self.run_fixture("--test-threads=1")
                self.assertEqual(result.returncode, 0, result.stderr)
                seen = {p.name: p.read_text() for p in self.records.iterdir()}
                self.assertEqual(set(seen), {"cached_water_reentry", "route", "route_extended", "wave", "layout"})
                self.assertNotIn(seen.pop("cached_water_reentry"), seen.values())

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_parallel_binary_tolerates_glued_child_stdout_when_summary_matches(self):
        fake_cli = self.root / "euv_cli-1122334455667788"
        fake_cli.write_text(
            f"#!{sys.executable}\n"
            "import sys\n"
            "if '--list' in sys.argv:\n"
            "    print('tests::alpha: test')\n"
            "    print('tests::beta: test')\n"
            "    print('2 tests, 0 benchmarks')\n"
            "    raise SystemExit(0)\n"
            "sys.stdout.write('created: /tmp/MiniDesktop-1.2.3-macos-arm64.dmgtest tests::alpha ... ok\\n')\n"
            "sys.stdout.write('test tests::beta ... ok\\n')\n"
            "sys.stdout.write('\\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\\n')\n",
            encoding="utf-8",
        )
        fake_cli.chmod(0o755)
        result = subprocess.run(
            [sys.executable, "-B", str(RUNNER), "--run", str(fake_cli), "--test-threads=1"],
            cwd=self.root,
            capture_output=True,
            text=True,
            timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("coverage: euv_cli 2/2", result.stderr)

    def test_zero_test_parallel_binary_exits_zero(self):
        zero_bin = self.root / "euv_docs-1122334455667788"
        subprocess.run(
            ["rustc", "--edition=2021", "--test", "-", "-o", str(zero_bin)],
            input="",
            text=True,
            check=True,
            timeout=60,
        )
        result = subprocess.run(
            [sys.executable, "-B", str(RUNNER), "--run", str(zero_bin), "--test-threads=1"],
            cwd=self.root,
            capture_output=True,
            text=True,
            timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("coverage: euv_docs 0/0", result.stderr)

    def test_parallel_ui_binary_isolates_shared_clipboard_tests_in_serial_phase(self):
        ui_bin = self.root / "euv_ui-1122334455667788"
        code = textwrap.dedent("""
            fn record(name: &str) {
                let dir = std::env::var("RECORD_DIR").unwrap();
                let pid = std::process::id().to_string();
                let path = std::path::Path::new(&dir).join(name);
                std::fs::write(path, pid).unwrap();
            }
            #[test]
            fn euv_input_copy_cut_and_paste() { record("copy_cut_paste"); }
            #[test]
            fn code_block_preserves_copy_and_fullscreen() { record("preserves_copy"); }
            #[test]
            fn layout_widget() { record("layout_widget"); }
        """)
        subprocess.run(
            ["rustc", "--edition=2021", "--test", "-", "-o", str(ui_bin)],
            input=code,
            text=True,
            check=True,
            timeout=60,
        )
        for p in list(self.records.iterdir()):
            p.unlink()
        env = os.environ.copy()
        env["RECORD_DIR"] = str(self.records)
        result = subprocess.run(
            [sys.executable, "-B", str(RUNNER), "--run", str(ui_bin), "--test-threads=1"],
            cwd=self.root,
            env=env,
            capture_output=True,
            text=True,
            timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        seen = {p.name: p.read_text() for p in self.records.iterdir()}
        self.assertEqual(set(seen), {"copy_cut_paste", "preserves_copy", "layout_widget"})
        self.assertEqual(seen["copy_cut_paste"], seen["preserves_copy"])
        self.assertNotEqual(seen["copy_cut_paste"], seen["layout_widget"])

    def test_parallel_binding_binary_isolates_idle_settle_and_shares_workspace_filters(self):
        sys.path.insert(0, str(RUNNER.parent))
        try:
            import coverage_runner
            import workspace_tests
        finally:
            sys.path.pop(0)
        missing = set(workspace_tests.SHARED_GLOBAL_STATE_FILTERS) - set(coverage_runner.SERIAL)
        self.assertEqual(missing, set(), f"coverage_runner.SERIAL drifted from workspace_tests: {sorted(missing)}")

        binding_bin = self.root / "euv_binding-1122334455667788"
        code = textwrap.dedent("""
            fn record(name: &str) {
                let dir = std::env::var("RECORD_DIR").unwrap();
                let pid = std::process::id().to_string();
                let path = std::path::Path::new(&dir).join(name);
                std::fs::write(path, pid).unwrap();
            }
            mod tests {
                use super::record;
                pub mod idle_settle {
                    use super::record;
                    #[test]
                    fn unchanged_safe_area_theme_resize_and_refresh_updates_preserve_idle_badge() {
                        record("idle_settle");
                    }
                }
                pub mod reactive_coherency {
                    use super::record;
                    #[test]
                    fn idle_signal_mutation() { record("idle_signal_mutation"); }
                }
                pub mod hover_boundary {
                    use super::record;
                    #[test]
                    fn key_down_hover() { record("key_down_hover"); }
                }
            }
        """)
        subprocess.run(
            ["rustc", "--edition=2021", "--test", "-", "-o", str(binding_bin)],
            input=code,
            text=True,
            check=True,
            timeout=60,
        )
        for p in list(self.records.iterdir()):
            p.unlink()
        env = os.environ.copy()
        env["RECORD_DIR"] = str(self.records)
        result = subprocess.run(
            [sys.executable, "-B", str(RUNNER), "--run", str(binding_bin), "--test-threads=1"],
            cwd=self.root,
            env=env,
            capture_output=True,
            text=True,
            timeout=30,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        seen = {p.name: p.read_text() for p in self.records.iterdir()}
        self.assertEqual(set(seen), {"idle_settle", "idle_signal_mutation", "key_down_hover"})
        self.assertEqual(seen["idle_settle"], seen["idle_signal_mutation"])
        self.assertNotEqual(seen["idle_settle"], seen["key_down_hover"])


if __name__ == "__main__":
    unittest.main()
