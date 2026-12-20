#!/usr/bin/env python3
"""Behavioral fixtures for workspace_tests.py using tiny real Cargo workspaces."""

from __future__ import annotations

import collections
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import textwrap
import time
import unittest


SCHEDULER = Path(__file__).with_name("workspace_tests.py")


def write(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(textwrap.dedent(content).lstrip(), encoding="utf-8")


def cargo_env(root: Path, log: Path) -> dict[str, str]:
    env = os.environ.copy()
    env.update(
        {
            "CARGO_TARGET_DIR": str(root / "target"),
            "CARGO_BUILD_JOBS": "2",
            "WORKSPACE_TEST_LOG": str(log),
            "WORKSPACE_TEST_ENV": "inherited",
            "RUST_TEST_THREADS": "4",
        }
    )
    return env


def run(
    command: list[str], root: Path, env: dict[str, str], cwd: Path | None = None
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=cwd or root,
        env=env,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=120,
        check=False,
    )


def records(log: Path) -> list[tuple[str, str, str]]:
    if not log.exists():
        return []
    result = []
    for line in log.read_text(encoding="utf-8").splitlines():
        fields = line.split("\t")
        if len(fields) == 3:
            result.append((fields[0], fields[1], fields[2]))
    return result


def starts(log: Path) -> collections.Counter[str]:
    return collections.Counter(item for event, item, _group in records(log) if event == "START")


RECORD_HELPER = r'''
#[allow(dead_code)]
fn record(event: &str, item: &str, group: &str) {
    use std::fs::OpenOptions;
    use std::io::Write;
    let path = std::env::var("WORKSPACE_TEST_LOG").expect("WORKSPACE_TEST_LOG");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open test log");
    file.write_all(format!("{event}\t{item}\t{group}\n").as_bytes()).expect("write test log");
    if std::env::var("WORKSPACE_TEST_FAIL").as_deref() == Ok(item) {
        panic!("intentional fixture failure: {item}");
    }
}
'''


FAKE_CARGO = r'''#!/usr/bin/env python3
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

args = sys.argv[1:]
if "--skip" in args:
    phase = "parallel"
elif "tests::video_worker_wake::" in args:
    phase = "strict"
elif "euv-performance" in args:
    phase = "performance"
else:
    phase = "parallel"
control = Path(os.environ["WORKSPACE_TEST_CONTROL"])
with control.open("a", encoding="utf-8") as file:
    file.write(f"START\t{phase}\t{os.getpid()}\t{os.getpgrp()}\n")
scenario = os.environ["WORKSPACE_TEST_SCENARIO"]
if scenario == "failure" and os.environ.get("CARGO_INCREMENTAL") != "0":
    raise SystemExit(91)
if scenario in ("timeout", "interrupt") and phase == "strict":
    child = subprocess.Popen(
        [sys.executable, "-c", "import os, signal, time; signal.signal(signal.SIGTERM, signal.SIG_IGN); open(os.environ['WORKSPACE_TEST_CHILD_PID'], 'w').write(str(os.getpid())); time.sleep(60)"]
    )
    Path(os.environ["WORKSPACE_TEST_CHILD_PID"]).write_text(str(child.pid), encoding="utf-8")
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    time.sleep(60)
    raise SystemExit(0)
codes = {"strict": 7, "performance": 9, "parallel": 11} if scenario == "failure" else {"strict": 0, "performance": 9, "parallel": 0}
raise SystemExit(codes[phase])
'''


def make_euv_fixture(root: Path) -> None:
    write(
        root / "Cargo.toml",
        '''
        [package]
        name = "fixture-root"
        version = "0.1.0"
        edition = "2024"

        [workspace]
        members = ["core", "ordinary", "performance"]
        resolver = "2"

        [profile.cli-fast]
        inherits = "dev"
        opt-level = 0
        debug = 0
        incremental = false

        [profile.fast]
        inherits = "dev"
        opt-level = 0
        debug = 0
        incremental = false
        ''',
    )
    write(
        root / "src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn root_unit() { record("START", "root:lib", "ordinary"); record("END", "root:lib", "ordinary"); }
        }
        ''' + RECORD_HELPER,
    )
    write(
        root / "core/Cargo.toml",
        '''
        [package]
        name = "euv-core"
        version = "0.1.0"
        edition = "2024"
        autotests = false

        [features]
        extra = []
        ''',
    )
    write(
        root / "core/src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            mod video_worker_wake {
                use super::*;
                #[test]
                fn strict_probe() {
                    record("START", "core:strict", "strict");
                    std::thread::sleep(std::time::Duration::from_millis(180));
                    record("END", "core:strict", "strict");
                }
            }

            static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            static PEAK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

            fn parallel_test(item: &str) {
                record("START", item, "ordinary");
                let active = ACTIVE.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                PEAK.fetch_max(active, std::sync::atomic::Ordering::SeqCst);
                std::thread::sleep(std::time::Duration::from_millis(160));
                record("END", item, "ordinary");
                ACTIVE.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
            }

            #[test]
            fn parallel_a() { parallel_test("core:parallel-a"); }
            #[test]
            fn parallel_b() { parallel_test("core:parallel-b"); }

            #[test]
            fn duplicate() { record("START", "core:duplicate", "ordinary"); record("END", "core:duplicate", "ordinary"); }
        }
        ''' + RECORD_HELPER,
    )
    write(
        root / "ordinary/Cargo.toml",
        '''
        [package]
        name = "euv-ui"
        version = "0.1.0"
        edition = "2024"
        autotests = false

        [features]
        extra = []

        [[bin]]
        name = "ordinary-bin"
        path = "src/main.rs"

        [[test]]
        name = "integration"
        path = "tests/integration.rs"

        [[test]]
        name = "required"
        path = "tests/required.rs"
        required-features = ["extra"]
        ''',
    )
    write(
        root / "ordinary/src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn duplicate() { record("START", "integration:duplicate", "ordinary"); record("END", "integration:duplicate", "ordinary"); }
            #[cfg(feature = "extra")]
            #[test]
            fn feature_gated() { record("START", "ordinary:feature", "ordinary"); record("END", "ordinary:feature", "ordinary"); }
            #[test]
            #[ignore]
            fn ignored() { record("START", "ordinary:ignored", "ordinary"); record("END", "ordinary:ignored", "ordinary"); }
        }

        /// ```
        /// use std::fs::OpenOptions;
        /// use std::io::Write;
        /// let mut file = OpenOptions::new().create(true).append(true)
        ///     .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
        /// file.write_all(format!("START\\tordinary:doc\\tordinary\\n").as_bytes()).unwrap();
        /// file.write_all(format!("END\\tordinary:doc\\tordinary\\n").as_bytes()).unwrap();
        /// assert_eq!(std::env::var("WORKSPACE_TEST_ENV").as_deref(), Ok("inherited"));
        /// ```
        pub fn documented() {}
        ''' + RECORD_HELPER,
    )
    write(
        root / "ordinary/src/main.rs",
        '''
        #[cfg(test)]
        mod tests {
            #[test]
            fn bin_unit() {
                let mut file = std::fs::OpenOptions::new().create(true).append(true)
                    .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
                use std::io::Write;
                file.write_all(format!("START\\tordinary:bin\\tordinary\\n").as_bytes()).unwrap();
                file.write_all(format!("END\\tordinary:bin\\tordinary\\n").as_bytes()).unwrap();
            }
        }
        fn main() {}
        ''',
    )
    write(
        root / "ordinary/tests/integration.rs",
        '''
        fn record(event: &str) {
            let mut file = std::fs::OpenOptions::new().create(true).append(true)
                .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
            use std::io::Write;
            file.write_all(format!("{event}\\tintegration:integration\\tordinary\\n").as_bytes()).unwrap();
        }
        #[test]
        fn duplicate() { record("START"); record("END"); }
        ''',
    )
    write(
        root / "ordinary/tests/required.rs",
        '''
        #[test]
        fn required_feature() {
            let mut file = std::fs::OpenOptions::new().create(true).append(true)
                .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
            use std::io::Write;
            file.write_all(format!("START\\tordinary:required\\tordinary\\n").as_bytes()).unwrap();
            file.write_all(format!("END\\tordinary:required\\tordinary\\n").as_bytes()).unwrap();
        }
        ''',
    )
    write(
        root / "performance/Cargo.toml",
        '''
        [package]
        name = "euv-performance"
        version = "0.1.0"
        edition = "2024"
        autotests = false
        ''',
    )
    write(
        root / "performance/src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn benchmark() {
                record("START", "performance:benchmark", "performance");
                std::thread::sleep(std::time::Duration::from_millis(180));
                record("END", "performance:benchmark", "performance");
            }
        }
        ''' + RECORD_HELPER,
    )


def make_agent_fixture(root: Path) -> None:
    write(
        root / "Cargo.toml",
        '''
        [workspace]
        members = ["app", "runtime", "kernel"]
        resolver = "2"

        [profile.fast]
        inherits = "dev"
        opt-level = 0
        debug = 0
        incremental = false
        ''',
    )
    write(
        root / "app/Cargo.toml",
        '''
        [package]
        name = "euv-agent-app"
        version = "0.1.0"
        edition = "2024"
        autotests = false

        [[bin]]
        name = "agent-bin"
        path = "src/main.rs"

        [[test]]
        name = "app-integration"
        path = "tests/integration.rs"
        ''',
    )
    write(
        root / "app/src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn first() {
                record("START", "app:first", "app");
                std::thread::sleep(std::time::Duration::from_millis(140));
                record("END", "app:first", "app");
            }
            #[test]
            fn second() {
                record("START", "app:second", "app");
                std::thread::sleep(std::time::Duration::from_millis(140));
                record("END", "app:second", "app");
            }
        }

        /// ```
        /// let mut file = std::fs::OpenOptions::new().create(true).append(true)
        ///     .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
        /// use std::io::Write;
        /// file.write_all(format!("START\\tapp:doc\\tapp\\n").as_bytes()).unwrap();
        /// ```
        pub fn documented() {}
        ''' + RECORD_HELPER,
    )
    write(
        root / "app/src/main.rs",
        '''
        #[cfg(test)]
        mod tests {
            #[test]
            fn bin_unit() {
                let mut file = std::fs::OpenOptions::new().create(true).append(true)
                    .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
                use std::io::Write;
                file.write_all(format!("START\\tapp:bin\\tapp\\n").as_bytes()).unwrap();
            }
        }
        fn main() {}
        ''',
    )
    write(
        root / "app/tests/integration.rs",
        '''
        #[test]
        fn integration() {
            let mut file = std::fs::OpenOptions::new().create(true).append(true)
                .open(std::env::var("WORKSPACE_TEST_LOG").unwrap()).unwrap();
            use std::io::Write;
            file.write_all(format!("START\\tapp:integration\\tapp\\n").as_bytes()).unwrap();
        }
        ''',
    )
    write(
        root / "runtime/Cargo.toml",
        '''
        [package]
        name = "euv-agent-runtime"
        version = "0.1.0"
        edition = "2024"
        autotests = false
        ''',
    )
    write(
        root / "runtime/src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn shared_state() {
                record("START", "runtime:shared-state", "runtime");
                std::thread::sleep(std::time::Duration::from_millis(140));
                record("END", "runtime:shared-state", "runtime");
            }
        }
        ''' + RECORD_HELPER,
    )
    write(
        root / "kernel/Cargo.toml",
        '''
        [package]
        name = "euv-agent-kernel"
        version = "0.1.0"
        edition = "2024"
        autotests = false

        [features]
        extra = []
        ''',
    )
    write(
        root / "kernel/src/lib.rs",
        '''
        #[cfg(test)]
        mod tests {
            use super::*;
            fn parallel_test(item: &str) {
                record("START", item, "ordinary");
                std::thread::sleep(std::time::Duration::from_millis(160));
                record("END", item, "ordinary");
            }
            #[test]
            fn parallel_a() { parallel_test("kernel:parallel-a"); }
            #[test]
            fn parallel_b() { parallel_test("kernel:parallel-b"); }
            #[cfg(feature = "extra")]
            #[test]
            fn feature_gated() { record("START", "kernel:feature", "ordinary"); }
            #[test]
            #[ignore]
            fn ignored() { record("START", "kernel:ignored", "ordinary"); }
        }
        ''' + RECORD_HELPER,
    )


def process_alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    status = subprocess.run(
        ["ps", "-o", "stat=", "-p", str(pid)],
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        check=False,
    )
    return status.returncode == 0 and not status.stdout.strip().startswith("Z")


class WorkspaceSchedulerFailureTests(unittest.TestCase):
    def setUp(self) -> None:
        scratch = Path(os.environ.get("TMPDIR", tempfile.gettempdir()))
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="workspace-failures-", dir=scratch)
        self.root = Path(self.temp.name)
        make_euv_fixture(self.root)
        self.control = self.root / "control.log"
        self.child_pid = self.root / "child.pid"
        bin_dir = self.root / "bin"
        cargo = bin_dir / "cargo"
        write(cargo, FAKE_CARGO)
        cargo.chmod(0o755)
        self.env = cargo_env(self.root, self.root / "unused.log")
        self.env["PATH"] = f"{bin_dir}{os.pathsep}{self.env['PATH']}"
        self.env["WORKSPACE_TEST_CONTROL"] = str(self.control)
        self.env["WORKSPACE_TEST_CHILD_PID"] = str(self.child_pid)

    def tearDown(self) -> None:
        self.temp.cleanup()

    def command(self, *extra: str) -> list[str]:
        return [sys.executable, "-B", str(SCHEDULER), "cli-fast", "--test-threads", "4", *extra]

    def phases(self) -> list[str]:
        if not self.control.exists():
            return []
        return [line.split("\t")[1] for line in self.control.read_text(encoding="utf-8").splitlines()]

    def assert_process_gone(self, pid: int) -> None:
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            if not process_alive(pid):
                return
            time.sleep(0.05)
        self.fail(f"process {pid} was left running")

    def assert_diagnostics_precede_later_phases(
        self, output: str, expected: list[str]
    ) -> None:
        lines = output.splitlines()
        commands = [index for index, line in enumerate(lines) if line.startswith("==> cargo test")]
        self.assertEqual(len(commands), 3, output)
        diagnostics = [line for line in lines if line.startswith("workspace_tests:")]
        self.assertEqual(diagnostics, expected)
        for index, diagnostic in enumerate(expected[:-1]):
            self.assertLess(lines.index(diagnostic), commands[index + 1], output)

    def test_normal_failures_report_immediately_and_keep_first_status(self) -> None:
        self.env["WORKSPACE_TEST_SCENARIO"] = "failure"
        self.env["CARGO_INCREMENTAL"] = "1"
        scheduled = run(self.command(), self.root, self.env)
        self.assertEqual(scheduled.returncode, 7, scheduled.stdout)
        self.assertEqual(self.phases(), ["strict", "performance", "parallel"])
        self.assert_diagnostics_precede_later_phases(
            scheduled.stdout,
            [
                "workspace_tests: video worker wake (serial) failed with exit code 7",
                "workspace_tests: performance benchmarks (serial) failed with exit code 9",
                "workspace_tests: remaining workspace tests (parallel) failed with exit code 11",
            ],
        )

    def test_timeout_kills_process_group_reports_immediately_and_keeps_first_status(self) -> None:
        self.env["WORKSPACE_TEST_SCENARIO"] = "timeout"
        scheduled = run(self.command("--phase-timeout", "1"), self.root, self.env)
        self.assertEqual(scheduled.returncode, 124, scheduled.stdout)
        self.assertEqual(self.phases(), ["strict", "performance", "parallel"])
        self.assert_diagnostics_precede_later_phases(
            scheduled.stdout,
            [
                "workspace_tests: video worker wake (serial) timed out after 1s",
                "workspace_tests: performance benchmarks (serial) failed with exit code 9",
            ],
        )
        self.assert_process_gone(int(self.child_pid.read_text(encoding="utf-8")))
        strict = self.control.read_text(encoding="utf-8").splitlines()[0].split("\t")
        self.assert_process_gone(int(strict[2]))

    def test_interrupt_kills_process_group_and_propagates_without_later_phases(self) -> None:
        self.check_signal(signal.SIGINT)

    def test_termination_reaps_the_process_group(self) -> None:
        self.check_signal(signal.SIGTERM)

    def check_signal(self, requested: int) -> None:
        self.env["WORKSPACE_TEST_SCENARIO"] = "interrupt"
        process = subprocess.Popen(
            self.command(),
            cwd=self.root,
            env=self.env,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        try:
            deadline = time.monotonic() + 5
            while not self.child_pid.exists() and time.monotonic() < deadline:
                time.sleep(0.05)
            self.assertTrue(self.child_pid.exists(), "fixture child did not start")
            os.kill(process.pid, requested)
            output, _ = process.communicate(timeout=10)
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
            if self.control.exists():
                for line in self.control.read_text(encoding="utf-8").splitlines():
                    fields = line.split("\t")
                    try:
                        os.killpg(int(fields[3]), signal.SIGKILL)
                    except ProcessLookupError:
                        pass
            if self.child_pid.exists():
                try:
                    os.kill(int(self.child_pid.read_text(encoding="utf-8")), signal.SIGKILL)
                except ProcessLookupError:
                    pass
            if process.stdout is not None:
                process.stdout.close()
        self.assertEqual(process.returncode, 128 + requested, output)
        self.assertEqual(self.phases(), ["strict"])
        self.assert_process_gone(int(self.child_pid.read_text(encoding="utf-8")))
        strict = self.control.read_text(encoding="utf-8").splitlines()[0].split("\t")
        self.assert_process_gone(int(strict[2]))


class WorkspaceSchedulerTests(unittest.TestCase):
    def setUp(self) -> None:
        scratch = Path(os.environ.get("TMPDIR", tempfile.gettempdir()))
        scratch.mkdir(parents=True, exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="workspace-tests-", dir=scratch)
        self.root = Path(self.temp.name)

    def tearDown(self) -> None:
        self.temp.cleanup()

    def test_euv_scheduler_matches_cargo_inventory_and_isolates_timing_suites(self) -> None:
        make_euv_fixture(self.root)
        baseline_log = self.root / "baseline.log"
        baseline = run(
            ["cargo", "test", "--profile", "cli-fast", "--all-features", "--workspace", "--", "--nocapture", "--test-threads=4"],
            self.root,
            cargo_env(self.root, baseline_log),
        )
        self.assertEqual(baseline.returncode, 0, baseline.stdout)

        scheduled_log = self.root / "scheduled.log"
        scheduled = run(
            [sys.executable, "-B", str(SCHEDULER), "cli-fast", "--test-threads", "4"],
            self.root,
            cargo_env(self.root, scheduled_log),
        )
        self.assertEqual(scheduled.returncode, 0, scheduled.stdout)
        self.assertEqual(
            starts(scheduled_log),
            starts(baseline_log),
            f"missing={starts(baseline_log) - starts(scheduled_log)} extra={starts(scheduled_log) - starts(baseline_log)}",
        )
        self.assertEqual(
            set(starts(scheduled_log)),
            {
                "root:lib",
                "core:strict",
                "core:parallel-a",
                "core:parallel-b",
                "core:duplicate",
                "integration:duplicate",
                "integration:integration",
                "ordinary:feature",
                "ordinary:doc",
                "ordinary:bin",
                "ordinary:required",
                "performance:benchmark",
            },
        )

        by_item: dict[str, list[tuple[int, str, str, str]]] = collections.defaultdict(list)
        for index, (event, item, group) in enumerate(records(scheduled_log)):
            by_item[item].append((index, event, item, group))
        intervals = []
        for item, group in (
            ("core:strict", "strict"),
            ("performance:benchmark", "performance"),
            ("core:parallel-a", "ordinary"),
        ):
            events = by_item[item]
            start = next(index for index, row in enumerate(events) if row[1] == "START")
            end = next(index for index, row in enumerate(events) if row[1] == "END")
            intervals.append((events[start][0], events[end][0], group))
        for index, (start_a, end_a, group_a) in enumerate(intervals):
            for start_b, end_b, group_b in intervals[index + 1 :]:
                if group_a != group_b:
                    self.assertTrue(end_a <= start_b or end_b <= start_a, f"{group_a} overlapped {group_b}")

        a_events = by_item["core:parallel-a"]
        b_events = by_item["core:parallel-b"]
        a_start = next(row[0] for row in a_events if row[1] == "START")
        a_end = next(row[0] for row in a_events if row[1] == "END")
        b_start = next(row[0] for row in b_events if row[1] == "START")
        b_end = next(row[0] for row in b_events if row[1] == "END")
        self.assertTrue(a_start < b_end and b_start < a_end, "ordinary tests did not run in parallel")

    def test_agent_scheduler_matches_lib_inventory_and_serializes_shared_state_packages(self) -> None:
        make_agent_fixture(self.root)
        baseline_log = self.root / "baseline.log"
        baseline = run(
            ["cargo", "test", "--profile", "fast", "--workspace", "--lib", "--", "--nocapture", "--test-threads=4"],
            self.root,
            cargo_env(self.root, baseline_log),
        )
        self.assertEqual(baseline.returncode, 0, baseline.stdout)

        scheduled_log = self.root / "scheduled.log"
        scheduled = run(
            [sys.executable, "-B", str(SCHEDULER), "--test-threads", "4"],
            self.root,
            cargo_env(self.root, scheduled_log),
        )
        self.assertEqual(scheduled.returncode, 0, scheduled.stdout)
        self.assertEqual(
            starts(scheduled_log),
            starts(baseline_log),
            f"missing={starts(baseline_log) - starts(scheduled_log)} extra={starts(scheduled_log) - starts(baseline_log)}",
        )
        self.assertEqual(
            set(starts(scheduled_log)),
            {"app:first", "app:second", "runtime:shared-state", "kernel:parallel-a", "kernel:parallel-b"},
        )

        by_item: dict[str, list[tuple[int, str]]] = collections.defaultdict(list)
        for index, (event, item, _group) in enumerate(records(scheduled_log)):
            by_item[item].append((index, event))

        def interval(item: str) -> tuple[int, int]:
            return (
                next(index for index, event in by_item[item] if event == "START"),
                next(index for index, event in by_item[item] if event == "END"),
            )

        groups = [
            (*interval("app:first"), "app"),
            (*interval("runtime:shared-state"), "runtime"),
            (*interval("kernel:parallel-a"), "ordinary"),
        ]
        for index, (start_a, end_a, group_a) in enumerate(groups):
            for start_b, end_b, group_b in groups[index + 1 :]:
                self.assertTrue(end_a <= start_b or end_b <= start_a, f"{group_a} overlapped {group_b}")
        self.assertTrue(
            interval("app:first")[1] <= interval("app:second")[0]
            or interval("app:second")[1] <= interval("app:first")[0],
            "app tests overlapped despite --test-threads=1",
        )
        self.assertLess(
            interval("kernel:parallel-a")[0],
            interval("kernel:parallel-b")[1],
            "ordinary agent tests did not run in parallel",
        )
        self.assertLess(interval("kernel:parallel-b")[0], interval("kernel:parallel-a")[1])

    def test_ambiguous_profiles_require_an_explicit_flavor(self) -> None:
        make_euv_fixture(self.root)
        scheduled = run(
            [sys.executable, "-B", str(SCHEDULER), "--dry-run"],
            self.root,
            cargo_env(self.root, self.root / "unused.log"),
        )
        self.assertEqual(scheduled.returncode, 2, scheduled.stdout)
        self.assertIn("multiple supported profiles found", scheduled.stdout)
        self.assertFalse((self.root / "target").exists())

    def test_dry_run_autodetects_profile_from_nested_directory(self) -> None:
        make_euv_fixture(self.root)
        manifest = self.root / "Cargo.toml"
        manifest.write_text(
            manifest.read_text(encoding="utf-8").replace(
                '[profile.fast]\ninherits = "dev"\nopt-level = 0\ndebug = 0\nincremental = false\n',
                "",
            ),
            encoding="utf-8",
        )
        scheduled = run(
            [sys.executable, "-B", str(SCHEDULER), "--dry-run", "--test-threads", "3"],
            self.root,
            cargo_env(self.root, self.root / "unused.log"),
            cwd=self.root / "core/src",
        )
        self.assertEqual(scheduled.returncode, 0, scheduled.stdout)
        self.assertIn("cargo test --profile cli-fast --all-features --workspace", scheduled.stdout)
        self.assertIn(
            "--test-threads=1 tests::video_worker_wake:: test_blend_50k_triangle_performance_budget",
            scheduled.stdout,
        )
        self.assertIn("clipboard _copy _paste _cut webview_sheet external_url", scheduled.stdout)
        self.assertIn("-p euv-performance", scheduled.stdout)
        self.assertIn("--workspace --exclude euv-performance", scheduled.stdout)
        self.assertIn(
            "--test-threads=3 --skip tests::video_worker_wake:: --skip test_blend_50k_triangle_performance_budget",
            scheduled.stdout,
        )
        self.assertIn(
            "--skip clipboard --skip _copy --skip _paste --skip _cut --skip webview_sheet --skip external_url",
            scheduled.stdout,
        )
        self.assertFalse((self.root / "target").exists())

    def test_partial_phase_failure_is_nonzero_and_later_phases_still_run(self) -> None:
        make_euv_fixture(self.root)
        scheduled_log = self.root / "scheduled.log"
        env = cargo_env(self.root, scheduled_log)
        env["WORKSPACE_TEST_FAIL"] = "core:strict"
        scheduled = run(
            [sys.executable, "-B", str(SCHEDULER), "cli-fast", "--test-threads", "4"],
            self.root,
            env,
        )
        self.assertNotEqual(scheduled.returncode, 0, scheduled.stdout)
        self.assertIn("intentional fixture failure: core:strict", scheduled.stdout)
        self.assertIn("performance:benchmark", starts(scheduled_log))
        self.assertIn("core:parallel-a", starts(scheduled_log))
        self.assertIn("core:parallel-b", starts(scheduled_log))


if __name__ == "__main__":
    unittest.main(verbosity=2)
