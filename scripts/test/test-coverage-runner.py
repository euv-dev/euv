#!/usr/bin/env python3
"""Exercise coverage scheduling through a real Rust test executable."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


RUNNER = Path(__file__).with_name("coverage_runner.py")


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
        self.binary = self.root / "euv_example-1122334455667788"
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
        for name in ("euv_example", "euv_agent_app"):
            self.binary = self.root / (name + "-1122334455667788")
            subprocess.run(["rustc", "--edition=2021", "--test", "-", "-o", str(self.binary)],
                           input="", text=True, check=True, timeout=60)
            with self.subTest(name=name):
                result = self.run_fixture()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("empty", result.stderr.lower())

    def test_unrelated_binary_stays_native(self):
        self.binary = self.binary.rename(self.root / "euv_core-1122334455667788")
        result = self.run_fixture("--test-threads=1")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len({p.read_text() for p in self.records.iterdir()}), 1)


if __name__ == "__main__":
    unittest.main()
