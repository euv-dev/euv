#!/usr/bin/env python3
"""Unit self-test fixture verifying scripts/test/automation_batch.py invariants."""
from __future__ import annotations

import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import automation_batch as batch


def make_executable(path: Path, body: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


class AutomationBatchTests(unittest.TestCase):
    def test_real_suite_manifests_load_cleanly_and_cover_all_six_suites(self) -> None:
        manifests = batch.load_suite_manifests(batch.DEFAULT_SUITES_DIR)
        ids = {m["id"] for m in manifests}
        self.assertEqual(
            ids,
            {
                "anomaly_protocol",
                "fullscreen_matrix",
                "updater_recovery",
                "guest_wasm_routes",
                "ui_comprehensive_matrix",
                "ui_quick_matrix",
            },
        )
        active_no_wasm, skipped_no_wasm = batch.select_suites(manifests, "gate", [], False)
        self.assertNotIn("guest_wasm_routes", {s["id"] for s in active_no_wasm})
        self.assertEqual([s["id"] for s in skipped_no_wasm], ["guest_wasm_routes"])

        active_with_wasm, skipped_with_wasm = batch.select_suites(manifests, "gate", [], True)
        self.assertIn("guest_wasm_routes", {s["id"] for s in active_with_wasm})
        self.assertEqual(skipped_with_wasm, [])

    def test_parse_libtest_output_enforces_zero_test_and_ignored_guards(self) -> None:
        ok = batch.parse_libtest_output(
            "test a::one ... ok\ntest a::two ... ok\n"
            "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n",
            0,
        )
        self.assertTrue(ok["passed"])
        self.assertEqual(ok["tests_passed"], 2)

        zero = batch.parse_libtest_output(
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out;\n",
            0,
        )
        self.assertFalse(zero["passed"])
        self.assertIn("zero tests executed", zero["error"])

        ignored = batch.parse_libtest_output(
            "test a::one ... ok\ntest a::skip ... ignored\n"
            "test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out;\n",
            0,
        )
        self.assertFalse(ignored["passed"])
        self.assertIn("ignored", ignored["error"])

        failed = batch.parse_libtest_output(
            "test a::boom ... FAILED\n"
            "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n",
            101,
        )
        self.assertFalse(failed["passed"])
        self.assertEqual(failed["failed_cases"], ["a::boom"])

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_parallel_fanout_isolated_tmpdir_and_json_report_schema(self) -> None:
        with tempfile.TemporaryDirectory(prefix="euv-batch-test-") as tmp:
            root = Path(tmp).resolve()
            suites_dir = root / "suites"
            suites_dir.mkdir()
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
            obs_file = root / "lane-env.jsonl"
            fake_bin = root / "bin"
            fake_test = fake_bin / "fake-test-bin"
            make_executable(
                fake_test,
                f"#!{sys.executable}\n"
                "import json, os, pathlib, sys, time\n"
                "tmp = os.environ['TMPDIR']\n"
                "home = os.environ['HOME']\n"
                "assert pathlib.Path(tmp).is_dir()\n"
                "assert home.startswith(tmp) and pathlib.Path(home).is_dir()\n"
                "assert pathlib.Path(os.environ['XDG_CONFIG_HOME']).is_dir()\n"
                "assert pathlib.Path(os.environ['XDG_DATA_HOME']).is_dir()\n"
                "assert os.environ['RUST_TEST_THREADS'] == '1'\n"
                "assert os.environ['EUV_REQUIRE_REAL_GUEST_WASM'] == '1'\n"
                "t_start = time.monotonic()\n"
                "time.sleep(0.35)\n"
                "t_end = time.monotonic()\n"
                f"with open({str(obs_file)!r}, 'a', encoding='utf-8') as fh:\n"
                "    fh.write(json.dumps({'tmp': tmp, 'home': home, 'pid': os.getpid(), 'start': t_start, 'end': t_end, 'args': sys.argv[1:]}) + '\\n')\n"
                "print('test sample::case_one ... ok')\n"
                "print('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;')\n",
            )
            fake_wasm = root / "fake-v1.wasm"
            fake_wasm.write_bytes(b"\x00asm\x01\x00\x00\x00")
            artifact_line = json.dumps(
                {
                    "reason": "compiler-artifact",
                    "manifest_path": str(root / "Cargo.toml"),
                    "target": {"name": "euv_showcase"},
                    "profile": {"test": True},
                    "executable": str(fake_test),
                    "fresh": True,
                }
            )
            make_executable(
                fake_bin / "cargo",
                f"#!{sys.executable}\n"
                "import sys\n"
                f"print({artifact_line!r})\n",
            )
            (suites_dir / "parallel_demo.json").write_text(
                json.dumps(
                    {
                        "schema_version": batch.SUITE_SCHEMA_VERSION,
                        "id": "parallel_demo",
                        "description": "Parallel fixture",
                        "tiers": ["gate"],
                        "requires_guest_wasm": True,
                        "lanes": [
                            {
                                "id": f"lane-{idx}",
                                "package": "euv-showcase",
                                "crate": "euv_showcase",
                                "filters": [f"tests::lane_{idx}::"],
                                "exact": False,
                                "timeout_sec": 30,
                            }
                            for idx in range(3)
                        ],
                    }
                ),
                encoding="utf-8",
            )
            report_path = root / "batch-report.json"
            env = dict(os.environ)
            env["PATH"] = str(fake_bin) + os.pathsep + env.get("PATH", "")
            t0 = time.monotonic()
            proc = subprocess.run(
                [
                    sys.executable,
                    "-B",
                    str(SCRIPT_DIR / "automation_batch.py"),
                    "--workspace",
                    str(root),
                    "--suites-dir",
                    str(suites_dir),
                    "--tier",
                    "gate",
                    "--with-guest-wasm",
                    "--guest-wasm-v1",
                    str(fake_wasm),
                    "--max-workers",
                    "3",
                    "--json-out",
                    str(report_path),
                ],
                env=env,
                capture_output=True,
                text=True,
                timeout=15,
                check=False,
            )
            wall = time.monotonic() - t0
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            report = json.loads(report_path.read_text(encoding="utf-8"))
            self.assertEqual(report["schema_version"], "euv-automation-batch/v1")
            self.assertTrue(report["passed"])
            self.assertEqual(report["totals"]["lanes_total"], 3)
            self.assertEqual(report["totals"]["lanes_passed"], 3)
            self.assertEqual(report["totals"]["tests_passed"], 3)
            rows = [json.loads(line) for line in obs_file.read_text(encoding="utf-8").splitlines()]
            self.assertEqual(len(rows), 3)
            self.assertEqual(len({r["pid"] for r in rows}), 3, "each lane must run in its own OS process")
            self.assertLess(
                max(r["start"] for r in rows),
                min(r["end"] for r in rows),
                f"expected overlapping parallel execution across all 3 lanes (wall={wall:.2f}s, rows={rows})",
            )
            self.assertEqual(len({r["tmp"] for r in rows}), 3, "each lane must get an isolated TMPDIR")
            self.assertEqual(len({r["home"] for r in rows}), 3, "each lane must get an isolated HOME")
            self.assertTrue(all(not Path(r["tmp"]).exists() for r in rows), "lane TMPDIR leaked")

    @unittest.skipUnless(os.name == "posix", "POSIX process group fail-fast fixture")
    def test_fail_fast_cancels_slow_sibling_and_zero_test_lane_fails(self) -> None:
        with tempfile.TemporaryDirectory(prefix="euv-batch-ff-") as tmp:
            root = Path(tmp).resolve()
            suites_dir = root / "suites"
            suites_dir.mkdir()
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
            fake_bin = root / "bin"
            fake_test = fake_bin / "fake-test-ff"
            slow_pid_file = root / "slow.pid"
            make_executable(
                fake_test,
                f"#!{sys.executable}\n"
                "import os, pathlib, sys, time\n"
                "filt = sys.argv[-1]\n"
                "if 'zero_tests' in filt:\n"
                "    print('test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out;')\n"
                "    raise SystemExit(0)\n"
                f"pathlib.Path({str(slow_pid_file)!r}).write_text(str(os.getpid()))\n"
                "time.sleep(20)\n",
            )
            artifact_line = json.dumps(
                {
                    "reason": "compiler-artifact",
                    "manifest_path": str(root / "Cargo.toml"),
                    "target": {"name": "euv_automation"},
                    "profile": {"test": True},
                    "executable": str(fake_test),
                    "fresh": True,
                }
            )
            make_executable(
                fake_bin / "cargo",
                f"#!{sys.executable}\n"
                f"print({artifact_line!r})\n",
            )
            (suites_dir / "ff.json").write_text(
                json.dumps(
                    {
                        "schema_version": batch.SUITE_SCHEMA_VERSION,
                        "id": "ff_suite",
                        "description": "Fail-fast and zero-test guard fixture",
                        "tiers": ["gate"],
                        "requires_guest_wasm": False,
                        "lanes": [
                            {
                                "id": "lane-zero",
                                "package": "euv-automation",
                                "crate": "euv_automation",
                                "filters": ["tests::zero_tests::"],
                                "exact": False,
                                "timeout_sec": 30,
                            },
                            {
                                "id": "lane-slow",
                                "package": "euv-automation",
                                "crate": "euv_automation",
                                "filters": ["tests::slow_tests::"],
                                "exact": False,
                                "timeout_sec": 30,
                            },
                        ],
                    }
                ),
                encoding="utf-8",
            )
            report_path = root / "ff-report.json"
            env = dict(os.environ)
            env["PATH"] = str(fake_bin) + os.pathsep + env.get("PATH", "")
            t0 = time.monotonic()
            proc = subprocess.run(
                [
                    sys.executable,
                    "-B",
                    str(SCRIPT_DIR / "automation_batch.py"),
                    "--workspace",
                    str(root),
                    "--suites-dir",
                    str(suites_dir),
                    "--tier",
                    "gate",
                    "--fail-fast",
                    "--max-workers",
                    "2",
                    "--json-out",
                    str(report_path),
                ],
                env=env,
                capture_output=True,
                text=True,
                timeout=15,
                check=False,
            )
            wall = time.monotonic() - t0
            self.assertNotEqual(proc.returncode, 0)
            self.assertLess(wall, 5.0, f"fail-fast did not abort slow lane quickly ({wall:.2f}s)")
            report = json.loads(report_path.read_text(encoding="utf-8"))
            self.assertFalse(report["passed"])
            lanes_by_id = {lane["id"]: lane for lane in report["lanes"]}
            self.assertEqual(lanes_by_id["lane-zero"]["status"], "failed")
            self.assertIn("zero tests executed", lanes_by_id["lane-zero"]["error"])
            self.assertIn(lanes_by_id["lane-slow"]["status"], ("cancelled", "failed"))

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_ensure_real_guest_wasm_follows_cargo_json_target_dir_override(self) -> None:
        with tempfile.TemporaryDirectory(prefix="euv-batch-target-") as tmp:
            root = Path(tmp).resolve()
            workspace = root / "snapshot"
            workspace.mkdir()
            external_target = root / "external-target"
            external_target.mkdir()
            actual_target = workspace / "target"
            actual_euv = actual_target / "cli-fast" / "euv"
            observed_target_file = root / "observed-target.txt"
            make_executable(
                actual_euv,
                f"#!{sys.executable}\n"
                "import os, pathlib, sys\n"
                f"pathlib.Path({str(observed_target_file)!r}).write_text(os.environ.get('CARGO_TARGET_DIR', ''), encoding='utf-8')\n"
                "out_idx = sys.argv.index('--out') + 1\n"
                "out_path = pathlib.Path(sys.argv[out_idx])\n"
                "out_path.parent.mkdir(parents=True, exist_ok=True)\n"
                "out_path.write_bytes(b'\\x00asm\\x01\\x00\\x00\\x00')\n",
            )
            fake_bin = root / "bin"
            euv_artifact = json.dumps(
                {
                    "reason": "compiler-artifact",
                    "manifest_path": str(workspace / "cli" / "Cargo.toml"),
                    "target": {"name": "euv", "kind": ["bin"]},
                    "profile": {"test": False},
                    "executable": str(actual_euv),
                    "fresh": True,
                }
            )
            make_executable(
                fake_bin / "cargo",
                f"#!{sys.executable}\n"
                f"print({euv_artifact!r})\n",
            )
            env = dict(os.environ)
            env["PATH"] = str(fake_bin) + os.pathsep + env.get("PATH", "")
            env["CARGO_TARGET_DIR"] = str(external_target)
            out_wasm = batch.ensure_real_guest_wasm(
                workspace=workspace,
                work_dir=root / "work",
                env=env,
                explicit_wasm=None,
                explicit_euv_bin=None,
                profile="cli-fast",
                timeout_sec=30,
            )
            self.assertTrue(out_wasm.is_file())
            self.assertEqual(
                Path(observed_target_file.read_text(encoding="utf-8")).resolve(),
                actual_target.resolve(),
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
