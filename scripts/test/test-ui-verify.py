#!/usr/bin/env python3
"""Behavioral tests for the quick UI + action verification driver."""
from __future__ import annotations

import json
import os
from pathlib import Path
import shlex
import signal
import subprocess
import sys
import tempfile
import time
import unittest

import ui_verify as ui


class VerifyTests(unittest.TestCase):
    def test_exact_manifest_and_matrix_are_nonempty(self):
        for crate in ui.QUICK:
            names = [*ui.QUICK[crate], *ui.MATRIX[crate]]
            self.assertEqual(ui.selection(crate, "quick", names), list(ui.QUICK[crate]))
            self.assertEqual(ui.selection(crate, "matrix", names), names)
            self.assertEqual(ui.selection(crate, "full", [*names, "future"]), [*names, "future"])
            self.assertGreater(len(names), len(ui.QUICK[crate]))
            self.assertGreater(len(ui.QUICK[crate]), 0)
            self.assertEqual(len(names), len(set(names)))
            with self.assertRaisesRegex(ValueError, "missing"):
                ui.selection(crate, "quick", [s + "_renamed" for s in names])
            with self.assertRaisesRegex(ValueError, "missing"):
                ui.selection(crate, "full", names[1:])

    def test_quick_agent_checks_stream_labels_and_rejects_incomplete_inventories(self):
        case = "tests::chat_ux_topology::r#fn::mounted_topology_tracks_real_subagent_streams_swarm_a2a_and_trailing_calls"
        inventory = list(dict.fromkeys([*ui.QUICK["euv_agent_app"], case]))
        selected = ui.selection("euv_agent_app", "quick", inventory)
        groups = ui.batches("euv_agent_app", "quick", selected)
        self.assertEqual(sum(group.count(case) for group in groups), 1)
        with self.assertRaisesRegex(ValueError, "mounted_topology_tracks_real_subagent_streams"):
            ui.selection("euv_agent_app", "quick", [name for name in inventory if name != case])

    def test_quick_ui_covers_focused_carets_across_theme_switches(self):
        case = "tests::touch_selection_ui_consistency::r#fn::focused_caret_tracks_live_scheme_and_mode_without_remount"
        inventory = list(dict.fromkeys([*ui.QUICK["euv_ui"], case]))
        self.assertIn(case, ui.selection("euv_ui", "quick", inventory))
        with self.assertRaisesRegex(ValueError, "focused_caret_tracks_live"):
            ui.selection("euv_ui", "quick", [name for name in inventory if name != case])

    def test_quick_showcase_requires_the_command_palette_pixel_check(self):
        case = "tests::showcase::platform_web::r#fn::command_palette_search_surround_matches_modal_in_light_and_dark"
        inventory = list(dict.fromkeys([*ui.QUICK["euv_showcase"], case]))
        self.assertIn(case, ui.selection("euv_showcase", "quick", inventory))
        with self.assertRaisesRegex(ValueError, "command_palette_search_surround"):
            ui.selection("euv_showcase", "quick", [name for name in inventory if name != case])

    def test_list_cannot_silently_select_nothing(self):
        self.assertEqual(ui.inventory("a::press: test\nb::press: test\n"), ["a::press", "b::press"])
        for output in ("", "not a test", "a: test\na: test\n"):
            with self.subTest(output=output), self.assertRaises(ValueError):
                ui.inventory(output)

    def test_checks_every_exact_result_and_exit_status(self):
        names = ["a::click", "b::tap"]
        green = "test b::tap ... ok\ntest a::click ... ok\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.00s\n"
        self.assertTrue(ui.results(names, green, 0)["passed"])
        self.assertFalse(ui.results(names, green, 1)["passed"])
        for bad in ("", green.split("test result:")[0], green.replace("2 passed", "0 passed"),
                    green.replace("b::tap", "a::click"), green.replace("a::click", "another"),
                    green.replace("... ok", "... ignored"), green.replace("... ok", "... FAILED")):
            with self.subTest(bad=bad):
                self.assertFalse(ui.results(names, bad, 0)["passed"])
        self.assertEqual(ui.results(names, "test b::tap ... FAILED\n", 101)["failed"], ["b::tap"])
        self.assertFalse(ui.results([], "test result: ok. 0 passed; 0 failed; 0 ignored;", 0)["passed"])

    def test_missing_agent_fails_and_replaces_old_success_report(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "summary.json"
            path.write_text('{"passed":true}', encoding="utf-8")
            result = subprocess.run([sys.executable, "-B", str(Path(__file__).with_name("ui_verify.py")), "agent", "--agent-root", directory,
                                     "--json-out", str(path)], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            summary = json.loads(path.read_text(encoding="utf-8"))
            self.assertFalse(summary["passed"])
            self.assertIn("Cargo.toml", summary["workspaces"]["agent"]["error"])

    def test_agent_build_refuses_missing_or_stale_lock_without_writing_it(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            manifest = root / "Cargo.toml"
            lock = root / "Cargo.lock"
            source = root / "lib.rs"
            source.write_text("#[test] fn smoke() {}\n", encoding="utf-8")
            manifest.write_text(
                '[package]\nname = "euv-agent-app"\nversion = "1.0.0"\nedition = "2021"\n'
                '[lib]\npath = "lib.rs"\n[profile.fast]\ninherits = "dev"\nincremental = false\n',
                encoding="utf-8",
            )
            profile, packages = ui.WORKSPACES["agent"]
            with self.assertRaisesRegex(ValueError, "--locked"):
                ui.build(root, profile, packages, 60)
            self.assertFalse(lock.exists())
            subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)
            original = lock.read_bytes()
            self.assertEqual(set(ui.build(root, profile, packages, 60)), {"euv_agent_app"})
            self.assertEqual(original, lock.read_bytes())
            manifest.write_text(manifest.read_text(encoding="utf-8").replace("1.0.0", "1.0.1"), encoding="utf-8")
            report = ui.workspace("agent", root, "quick", 60)
            self.assertFalse(report["passed"])
            self.assertIn("--locked", report["error"])
            self.assertEqual(original, lock.read_bytes())

    def test_failure_names_have_commands_to_replay_the_failed_case_only(self):
        report = ui.results(["tests::ok", "tests::bad"], "test tests::ok ... ok\ntest tests::bad ... FAILED\n", 101)
        commands = ui.replay("euv_agent_app", report)
        self.assertEqual(commands, [["cargo", "test", "--locked", "--profile", "fast", "-p", "euv-agent-app", "--lib", "--", "--exact", "tests::bad", "--test-threads=1", "--nocapture"]])
        self.assertNotIn("--locked", ui.replay("euv_showcase", report)[0])
        self.assertEqual(ui.replay("euv_showcase", {"failed": [], "missing": []}), [])

    def test_empty_run_with_zero_exit_is_not_a_pass(self):
        report = ui.results(["tests::expected"], "test result: ok. 0 passed; 0 failed; 0 ignored;", 0)
        self.assertFalse(report["passed"])
        self.assertEqual(report["missing"], ["tests::expected"])

    def test_matrix_splits_heavy_app_sweeps_without_losing_cases(self):
        names = [*ui.QUICK["euv_agent_app"], *ui.MATRIX["euv_agent_app"]]
        split = ui.batches("euv_agent_app", "matrix", names)
        self.assertEqual(len(split), 4)
        self.assertCountEqual([name for batch in split for name in batch], names)
        self.assertTrue(all(split))
        self.assertTrue(all(any("all_viewports" in name or "full_feature_and_display" in name
                                or "wave7_multi_viewport" in name for name in batch) for batch in split))
        quick = list(ui.QUICK["euv_agent_app"])
        short = ui.batches("euv_agent_app", "quick", quick)
        self.assertEqual(len(short), 2)
        self.assertTrue(all(short))
        self.assertCountEqual([name for batch in short for name in batch], quick)
        for crate, lane in [("euv_showcase", "matrix"), ("euv_agent_app", "full")]:
            self.assertEqual(ui.batches(crate, lane, names), [names])

    def test_shard_failure_survives_successful_neighbours(self):
        good = ui.results(["tests::first"], "test tests::first ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;", 0)
        bad = ui.results(["tests::second"], "test tests::second ... FAILED\n", 101)
        combined = ui.combine([good, bad])
        self.assertFalse(combined["passed"])
        self.assertEqual(combined["failed"], ["tests::second"])
        self.assertEqual(combined["exit_code"], 101)
        self.assertEqual((combined["ok"], combined["expected"]), (1, 2))
        self.assertFalse(ui.combine([good, good])["passed"])
        self.assertFalse(ui.combine([])["passed"])

    def test_invocation_respects_shorter_shared_deadline_even_during_a_child(self):
        deadline = ui.Deadline(0.2)
        with self.assertRaises(subprocess.TimeoutExpired):
            ui.invoke([sys.executable, "-c", "import time; time.sleep(1)"], Path.cwd(), 4, deadline=deadline)
        self.assertEqual(deadline.reason(), "overall timeout exceeded")

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_slow_first_workspace_cannot_starve_the_second(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
            cargo = root / "cargo"
            exe = root / "agent-tests"
            slow = root / "build.pid"
            listing = "\n".join(f"{name}: test" for name in ui.QUICK["euv_agent_app"])
            artifact = json.dumps({
                "reason": "compiler-artifact", "manifest_path": str(root / "Cargo.toml"),
                "target": {"name": "euv_agent_app"}, "profile": {"test": True},
                "executable": str(exe), "fresh": True,
            })
            cargo.write_text(
                '#!/bin/sh\nset -eu\nif [ "$1" = "--fixture-ready" ]; then exit 0; fi\n'
                f'if [ -f {shlex.quote(str(exe))} ] && [ -f ./agent-tests ]; then\n'
                f'    printf "%s\\n" {shlex.quote(artifact)}\n    exit 0\nfi\n'
                f'trap "" TERM\nprintf "%s" "$$" > {shlex.quote(str(slow))}\nexec sleep 30\n',
                encoding="utf-8",
            )
            exe.write_text(
                '#!/bin/sh\nset -eu\nif [ "$1" = "--fixture-ready" ]; then exit 0; fi\n'
                f'if [ "$1" = "--list" ]; then printf "%s\\n" {shlex.quote(listing)}; exit 0; fi\n'
                'while [ "$1" != "--exact" ]; do shift; done\nshift\n'
                'for name do printf "test %s ... ok\\n" "$name"; done\n'
                'printf "test result: ok. %s passed; 0 failed; 0 ignored;\\n" "$#"\n',
                encoding="utf-8",
            )
            for program in (cargo, exe):
                program.chmod(0o755)
                subprocess.run([program, "--fixture-ready"], check=True, timeout=5)
            report = root / "report.json"
            env = {**os.environ, "PATH": str(root) + os.pathsep + os.environ.get("PATH", "")}
            result = subprocess.run(
                [sys.executable, "-B", str(Path(__file__).with_name("ui_verify.py")), "both",
                 "--agent-root", str(root), "--json-out", str(report), "--timeout", "1"],
                env=env, capture_output=True, text=True, timeout=4,
            )
            self.assertNotEqual(result.returncode, 0)
            summary = json.loads(report.read_text(encoding="utf-8"))
            self.assertFalse(summary["passed"])
            self.assertEqual(summary["error"], "overall timeout exceeded")
            self.assertFalse(summary["workspaces"]["showcase"]["passed"])
            self.assertFalse(self._process_running(int(slow.read_text())))
            self.assertTrue(summary["workspaces"]["agent"]["passed"], summary)
            agent = summary["workspaces"]["agent"]["crates"]["euv_agent_app"]
            self.assertCountEqual(agent["cases"], ui.QUICK["euv_agent_app"])

    def test_timeout_is_not_a_success(self):
        with self.assertRaises(subprocess.TimeoutExpired):
            ui.invoke([sys.executable, "-c", "import time; time.sleep(1)"], Path.cwd(), 0.05)

    @unittest.skipUnless(os.name == "posix", "POSIX process-group cleanup")
    def test_timeout_kills_real_child_and_pipe_holding_descendant(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            descendant_pid = root / "descendant.pid"
            child_pid = root / "child.pid"
            descendant = (
                "import os, pathlib, time; "
                f"pathlib.Path({str(descendant_pid)!r}).write_text(str(os.getpid())); "
                "time.sleep(30)"
            )
            child = (
                "import os, pathlib, subprocess, sys, time; "
                f"pathlib.Path({str(child_pid)!r}).write_text(str(os.getpid())); "
                f"subprocess.Popen([sys.executable, '-c', {descendant!r}]); "
                "time.sleep(30)"
            )
            pids = []
            try:
                start = time.monotonic()
                with self.assertRaises(subprocess.TimeoutExpired):
                    ui.invoke([sys.executable, "-c", child], root, 0.25)
                self.assertLess(time.monotonic() - start, 2.0)
                self.assertTrue(child_pid.is_file(), "child did not start")
                self.assertTrue(descendant_pid.is_file(), "descendant did not start")
                pids = [int(child_pid.read_text()), int(descendant_pid.read_text())]
                deadline = time.monotonic() + 2.0
                while time.monotonic() < deadline and any(self._process_running(pid) for pid in pids):
                    time.sleep(0.02)
                self.assertFalse([pid for pid in pids if self._process_running(pid)], "timed-out process tree survived")
            finally:
                for path in (child_pid, descendant_pid):
                    if path.is_file():
                        try:
                            os.kill(int(path.read_text()), signal.SIGKILL)
                        except ProcessLookupError:
                            pass

    @staticmethod
    def _process_running(pid):
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return False
        if os.name == "posix":
            state = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True, check=False)
            return bool(state.stdout.strip()) and not state.stdout.strip().startswith("Z")
        return True

    @unittest.skipUnless(os.name == "posix", "POSIX process-group cleanup")
    def test_timeout_drain_is_bounded_and_retains_partial_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            descendant_pid = root / "detached.pid"
            descendant = (
                "import os, pathlib, time; "
                f"pathlib.Path({str(descendant_pid)!r}).write_text(str(os.getpid())); "
                "time.sleep(30)"
            )
            child = (
                "import subprocess, sys, time; "
                f"subprocess.Popen([sys.executable, '-c', {descendant!r}], start_new_session=True); "
                "print('partial-evidence', flush=True); time.sleep(30)"
            )
            try:
                start = time.monotonic()
                with self.assertRaises(subprocess.TimeoutExpired) as caught:
                    ui.invoke([sys.executable, "-c", child], root, 0.25)
                self.assertLess(time.monotonic() - start, 2.0)
                output = caught.exception.output
                if isinstance(output, bytes):
                    output = output.decode("utf-8", "replace")
                self.assertIn("partial-evidence", output or "")
            finally:
                if descendant_pid.is_file():
                    try:
                        os.kill(int(descendant_pid.read_text()), signal.SIGKILL)
                    except ProcessLookupError:
                        pass

    @unittest.skipUnless(os.name == "posix", "POSIX runner interruption and process groups")
    def test_running_sentinel_and_interruption_keep_one_failing_run_id(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
            child_pid = root / "cargo.pid"
            descendant_pid = root / "descendant.pid"
            descendant = (
                "import os, pathlib, time; "
                f"pathlib.Path({str(descendant_pid)!r}).write_text(str(os.getpid())); "
                "time.sleep(30)"
            )
            self._write_fake_cargo(root, (
                "import os, pathlib, subprocess, sys, time\n"
                f"pathlib.Path({str(child_pid)!r}).write_text(str(os.getpid()))\n"
                f"subprocess.Popen([sys.executable, '-c', {descendant!r}])\n"
                "time.sleep(30)\n"
            ))
            report_path = root / "summary.json"
            report_path.write_text('{"passed":true,"run_id":"stale"}', encoding="utf-8")
            env = {**os.environ, "PATH": str(root / "bin") + os.pathsep + os.environ.get("PATH", "")}
            runner = subprocess.Popen(
                [sys.executable, "-B", str(Path(__file__).with_name("ui_verify.py")), "agent",
                 "--agent-root", str(root), "--json-out", str(report_path), "--timeout", "30"],
                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env,
            )
            pids = []
            try:
                deadline = time.monotonic() + 5
                while time.monotonic() < deadline and not (child_pid.is_file() and descendant_pid.is_file() and report_path.is_file()):
                    time.sleep(0.01)
                self.assertTrue(child_pid.is_file(), "fake cargo did not start")
                self.assertTrue(descendant_pid.is_file(), "fake cargo descendant did not start")
                running = json.loads(report_path.read_text(encoding="utf-8"))
                self.assertFalse(running["passed"])
                self.assertEqual(running["status"], "running")
                self.assertTrue(running["run_id"])
                self.assertNotEqual(running["run_id"], "stale")
                pids = [int(child_pid.read_text()), int(descendant_pid.read_text())]
                runner.send_signal(signal.SIGTERM)
                stdout, stderr = runner.communicate(timeout=5)
                self.assertNotEqual(runner.returncode, 0, stdout + stderr)
                final = json.loads(report_path.read_text(encoding="utf-8"))
                self.assertFalse(final["passed"])
                self.assertEqual(final["run_id"], running["run_id"])
                self.assertEqual(final["status"], "interrupted")
                self.assertIn("SIGTERM", final["error"])
                deadline = time.monotonic() + 2
                while time.monotonic() < deadline and any(self._process_running(pid) for pid in pids):
                    time.sleep(0.02)
                self.assertFalse([pid for pid in pids if self._process_running(pid)], "interrupted process tree survived")
            finally:
                if runner.poll() is None:
                    runner.kill()
                    runner.communicate(timeout=5)
                for path in (child_pid, descendant_pid):
                    if path.is_file():
                        try:
                            os.kill(int(path.read_text()), signal.SIGKILL)
                        except ProcessLookupError:
                            pass

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_each_batch_gets_a_disposable_private_temp_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            observations = root / "tempdirs.jsonl"
            executable = root / "fake-test"
            executable.write_text(
                f"#!{sys.executable}\n"
                "import json, os, pathlib, sys\n"
                "tmp = os.environ['TMPDIR']\n"
                "assert pathlib.Path(tmp).is_dir()\n"
                "assert tmp == os.environ['TEMP'] == os.environ['TMP']\n"
                "home = os.environ['HOME']\n"
                "assert pathlib.Path(home).is_dir() and home.startswith(tmp)\n"
                "assert home == os.environ['EUV_AGENT_HOME'] == os.environ['USERPROFILE']\n"
                "assert pathlib.Path(os.environ['XDG_CONFIG_HOME']).is_dir()\n"
                "assert pathlib.Path(os.environ['XDG_DATA_HOME']).is_dir()\n"
                f"with open({str(observations)!r}, 'a', encoding='utf-8') as out:\n"
                "    out.write(json.dumps({'tmp': tmp, 'home': home, 'cwd': os.getcwd()}) + '\\n')\n"
                "names = sys.argv[sys.argv.index('--exact') + 1:]\n"
                "for name in names:\n"
                "    print(f'test {name} ... ok')\n"
                "print(f'test result: ok. {len(names)} passed; 0 failed; 0 ignored;')\n",
                encoding="utf-8",
            )
            executable.chmod(0o755)
            first = ui.test_batch(str(executable), root, "euv_showcase", "quick", ["a", "b"], 5)
            second = ui.test_batch(str(executable), root, "euv_showcase", "quick", ["a", "b"], 5)
            self.assertTrue(first["passed"], first)
            self.assertTrue(second["passed"], second)
            rows = [json.loads(line) for line in observations.read_text(encoding="utf-8").splitlines()]
            self.assertEqual(len(rows), 2)
            self.assertNotEqual(rows[0]["tmp"], rows[1]["tmp"])
            self.assertNotEqual(rows[0]["home"], rows[1]["home"])
            self.assertTrue(all(row["cwd"] == str(root) for row in rows))
            self.assertTrue(all(not Path(row["tmp"]).exists() for row in rows), "batch temp directory leaked")

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_failed_batch_prepends_failed_test_names_before_noisy_tail(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            executable = root / "noisy-fail"
            executable.write_text(
                f"#!{sys.executable}\n"
                "print('test tests::boom_case ... FAILED')\n"
                "print('\\nfailures:\\n    tests::boom_case\\n')\n"
                "print('X' * 7000)\n"
                "print('test result: FAILED. 0 passed; 1 failed; 0 ignored;')\n"
                "raise SystemExit(101)\n",
                encoding="utf-8",
            )
            executable.chmod(0o755)
            report = ui.test_batch(str(executable), root, "euv_agent_app", "coverage", ["tests::boom_case"], 5)
            self.assertFalse(report["passed"])
            self.assertIn("failed tests: tests::boom_case", report["error"])
            self.assertIn("failures:", report["error"])

    @unittest.skipUnless(os.name == "posix", "POSIX executable fixture")
    def test_ignored_cases_fail_every_lane_and_name_the_ignored_tests(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            executable = root / "ignored-test"
            executable.write_text(
                f"#!{sys.executable}\n"
                "print('test tests::ok ... ok')\n"
                "print('test tests::ignored ... ignored')\n"
                "print('test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 2 filtered out;')\n",
                encoding="utf-8",
            )
            executable.chmod(0o755)
            for lane in ("quick", "matrix", "full"):
                with self.subTest(lane=lane):
                    report = ui.test_batch(str(executable), root, "euv_showcase", lane, ["tests::ok", "tests::ignored"], 5)
                    self.assertFalse(report["passed"])
                    self.assertEqual(report["exit_code"], 0)
                    self.assertEqual(report["ignored"], ["tests::ignored"])
                    self.assertIn("ignored tests are not allowed", report["error"])
                    self.assertIn("tests::ignored", report["error"])

    @staticmethod
    def _write_fake_cargo(root, body):
        script = root / "bin" / "cargo"
        script.parent.mkdir(parents=True, exist_ok=True)
        script.write_text(f"#!{sys.executable}\n{body}", encoding="utf-8")
        script.chmod(0o755)

    @unittest.skipUnless(os.name == "posix", "POSIX runner process groups")
    def test_end_to_end_overall_timeout_preserves_finished_sibling_evidence(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
            (root / "bin").mkdir()
            packages = ("euv_showcase", "euv_ui", "euv_automation")
            artifacts = []
            slow_pids = []
            for crate in packages:
                names = [*ui.QUICK[crate], *ui.MATRIX[crate]]
                executable = root / "bin" / f"test-{crate}"
                # Preflight generated executables outside the measured interval:
                # macOS can spend most of a second assessing each new file.
                listing = "\n".join(f"{name}: test" for name in names)
                if crate == "euv_showcase":
                    action = (
                        'while [ "$1" != "--exact" ]; do shift; done\nshift\n'
                        'for name do printf "test %s ... ok\\n" "$name"; done\n'
                        'printf "test result: ok. %s passed; 0 failed; 0 ignored;\\n" "$#"\n'
                    )
                else:
                    pid_path = root / f"{crate}.pid"
                    descendant_path = root / f"{crate}-descendant.pid"
                    slow_pids.extend((pid_path, descendant_path))
                    action = (
                        f'printf "%s" "$$" > {shlex.quote(str(pid_path))}\n'
                        'sleep 30 &\n'
                        f'printf "%s" "$!" > {shlex.quote(str(descendant_path))}\n'
                        'wait\n'
                    )
                executable.write_text(
                    '#!/bin/sh\nset -eu\nif [ "$1" = "--fixture-ready" ]; then exit 0; fi\n'
                    'if [ "$1" = "--list" ]; then\n'
                    + ("    sleep 0.8\n" if crate != "euv_showcase" else "")
                    + f'    printf "%s\\n" {shlex.quote(listing)}\n    exit 0\nfi\n'
                    + action,
                    encoding="utf-8",
                )
                executable.chmod(0o755)
                artifacts.append({
                    "reason": "compiler-artifact", "manifest_path": str(root / "Cargo.toml"),
                    "target": {"name": crate}, "profile": {"test": True},
                    "executable": str(executable), "fresh": True,
                })
            cargo = root / "bin" / "cargo"
            rows = "\n".join(json.dumps(row) for row in artifacts)
            cargo.write_text(f'#!/bin/sh\nprintf "%s\\n" {shlex.quote(rows)}\n', encoding="utf-8")
            cargo.chmod(0o755)
            for path in [cargo, *(a["executable"] for a in artifacts)]:
                subprocess.run([path, "--fixture-ready"], capture_output=True, check=True, timeout=5)
            report_path = root / "summary.json"
            env = {**os.environ, "PATH": str(root / "bin") + os.pathsep + os.environ.get("PATH", "")}
            start = time.monotonic()
            result = subprocess.run(
                [sys.executable, "-B", str(Path(__file__).with_name("ui_verify.py")), "showcase",
                 "--json-out", str(report_path), "--timeout", "1"],
                capture_output=True, text=True, timeout=6, env=env,
            )
            elapsed = time.monotonic() - start
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertLess(elapsed, 1.5, f"overall deadline was multiplied: {elapsed:.3f}s")
            summary = json.loads(report_path.read_text(encoding="utf-8"))
            self.assertFalse(summary["passed"])
            self.assertEqual(summary["status"], "failed")
            self.assertEqual(summary["error"], "overall timeout exceeded")
            crates = summary["workspaces"]["showcase"]["crates"]
            self.assertIn("euv_showcase", crates, f"finished sibling evidence was lost: {summary}")
            self.assertTrue(crates["euv_showcase"]["passed"], f"finished sibling evidence was lost: {summary}")
            self.assertGreater(crates["euv_showcase"]["ok"], 0)
            self.assertFalse(crates["euv_ui"]["passed"])
            self.assertFalse(crates["euv_automation"]["passed"])
            self.assertTrue(all(path.is_file() for path in slow_pids), "slow batches did not run")
            pids = [int(path.read_text()) for path in slow_pids]
            deadline = time.monotonic() + 2
            while time.monotonic() < deadline and any(self._process_running(pid) for pid in pids):
                time.sleep(0.02)
            self.assertFalse([pid for pid in pids if self._process_running(pid)], "timed-out test services survived")


if __name__ == "__main__":
    unittest.main()
