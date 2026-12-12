#!/usr/bin/env python3
"""Behavioral tests for stable, isolated staged-tree snapshots."""
from __future__ import annotations

import importlib.util
import json
import os
from pathlib import Path
import stat
import subprocess
import tempfile
import unittest

REPO_ROOT = Path(__file__).resolve().parents[2]
MODULE_PATH = REPO_ROOT / ".githooks" / "staged_snapshot.py"
SPEC = importlib.util.spec_from_file_location("staged_snapshot", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
staged_snapshot = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(staged_snapshot)


class StagedSnapshotTests(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory(prefix="staged-snapshot-test-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.tmpdir = self.root / "tmp"
        self.tmpdir.mkdir()
        self.home = self.root / "home"
        self.home.mkdir()
        self.env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        self.env.update(
            {
                "TMPDIR": str(self.tmpdir),
                "HOME": str(self.home),
                "GIT_CONFIG_NOSYSTEM": "1",
                "GIT_CONFIG_GLOBAL": os.devnull,
                "PYTHONDONTWRITEBYTECODE": "1",
            }
        )
        self.git("init", "--quiet", "--initial-branch=master")
        self.write("Cargo.toml", '[workspace]\nmembers = ["crate-a"]\n')
        self.write("crate-a/src/lib.rs", "pub fn value() -> u32 { 1 }\n")
        self.write("README.md", "# Fixture\n")
        self.write("scripts/run.sh", "#!/bin/sh\nprintf 'fixture\\n'\n")
        (self.repo / "scripts/run.sh").chmod(0o755)
        (self.repo / "crate-a/src/link.rs").symlink_to("lib.rs")
        self.git("add", ".")
        self.git("-c", "user.name=Fixture Bot", "-c", "user.email=fixture@example.invalid", "commit", "--quiet", "-m", "chore: fixture baseline")

    def git(self, *args: str, cwd: Path | None = None, input_text: str | None = None) -> str:
        result = subprocess.run(
            ["git", *args],
            cwd=cwd or self.repo,
            env=self.env,
            input=input_text,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=True,
        )
        return result.stdout.strip()

    def write(self, relative: str, content: str) -> Path:
        path = self.repo / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        return path

    def tree(self) -> str:
        return self.git("write-tree")

    def head(self) -> str:
        return self.git("rev-parse", "HEAD")

    def create(self, tree: str | None = None, flavor: str = "euv"):
        owner, snapshot = staged_snapshot.create_snapshot(
            self.repo,
            self.env,
            tree or self.tree(),
            self.head(),
            flavor,
        )
        self.addCleanup(owner.cleanup)
        return owner, snapshot

    def test_cargo_reuses_clean_artifacts_but_rebuilds_backdated_staged_content(self) -> None:
        self.write("crate-a/Cargo.toml", '[package]\nname = "snapshot-probe"\nversion = "0.1.0"\nedition = "2021"\n')
        self.write("crate-a/src/main.rs", 'fn main() { println!("{}", snapshot_probe::value()); }\n')
        self.git("add", "crate-a")
        target = self.root / "target"
        env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        env["CARGO_TARGET_DIR"] = str(target)
        env["CARGO_TERM_COLOR"] = "never"

        def build():
            owner, directory = self.create()
            try:
                compiled = subprocess.run(
                    ["cargo", "build", "--offline", "--message-format=json"],
                    cwd=directory, env=env, capture_output=True, text=True, timeout=45,
                )
                self.assertEqual(compiled.returncode, 0, compiled.stderr)
                rows = [json.loads(line) for line in compiled.stdout.splitlines()]
                artifacts = [row for row in rows if row.get("reason") == "compiler-artifact"]
                exe, = [row["executable"] for row in artifacts if row.get("executable")]
                return subprocess.check_output([exe], env=env, text=True, timeout=5).strip(), all(row["fresh"] for row in artifacts)
            finally:
                owner.cleanup()

        self.assertEqual(build(), ("1", False))
        self.assertEqual(build(), ("1", True))
        source = self.write("crate-a/src/lib.rs", "pub fn value() -> u32 { 2 }\n")
        os.utime(source, (1_600_000_000, 1_600_000_000))
        self.git("add", "crate-a/src/lib.rs")
        self.assertEqual(build(), ("2", False))
        self.assertEqual(build(), ("2", True))

    def test_lockless_host_uses_disposable_verified_checkouts(self) -> None:
        original = staged_snapshot.fcntl
        self.addCleanup(setattr, staged_snapshot, "fcntl", original)
        staged_snapshot.fcntl = None
        owner, directory = self.create()
        second, other = self.create()
        self.assertNotEqual(directory, other)
        self.assertEqual(self.git("write-tree", cwd=directory), self.tree())
        self.assertEqual(self.git("write-tree", cwd=other), self.tree())
        owner.cleanup()
        self.assertFalse(directory.exists())
        self.assertTrue(other.is_dir())
        second.cleanup()
        self.assertFalse(other.exists())

    def test_repeated_cleanup_cannot_remove_the_next_owners_artifacts(self) -> None:
        owner, _ = self.create()
        owner.cleanup()
        later, _ = self.create()
        artifacts = Path(later.name) / "artifacts"
        artifacts.mkdir()
        marker = artifacts / "report.json"
        marker.write_text("{}", encoding="utf-8")
        owner.cleanup()
        self.assertTrue(marker.exists())

    def test_snapshot_materializes_exact_tree_and_reuses_private_path(self) -> None:
        self.write("crate-a/src/lib.rs", "pub fn value() -> u32 { 2 }\n")
        self.git("add", "crate-a/src/lib.rs")
        staged = "pub fn value() -> u32 { 2 }\n"
        self.write("crate-a/src/lib.rs", staged + "// unstaged only\n")
        unchanged = self.repo / "README.md"
        os.utime(unchanged, ns=(1_600_000_000_000_000_000, 1_600_000_001_000_000_000))
        executable = self.repo / "scripts/run.sh"
        os.utime(executable, ns=(1_600_000_002_000_000_000, 1_600_000_003_000_000_000))
        source_link = self.repo / "crate-a/src/link.rs"
        os.utime(source_link, ns=(1_600_000_004_000_000_000, 1_600_000_005_000_000_000), follow_symlinks=False)
        expected_tree = self.tree()

        owner, snapshot = self.create(expected_tree)
        root = Path(owner.name)
        self.assertEqual((snapshot / "crate-a/src/lib.rs").read_text(encoding="utf-8"), staged)
        self.assertEqual((snapshot / "README.md").read_text(encoding="utf-8"), "# Fixture\n")
        self.assertTrue((snapshot / "crate-a/src/link.rs").is_symlink())
        self.assertEqual(os.readlink(snapshot / "crate-a/src/link.rs"), "lib.rs")
        self.assertTrue((snapshot / "scripts/run.sh").stat().st_mode & stat.S_IXUSR)
        self.assertTrue((snapshot / ".git").is_dir())
        self.assertFalse((snapshot / ".git").is_symlink())
        self.assertEqual(self.git("write-tree", cwd=snapshot), expected_tree)
        self.assertEqual(self.git("rev-parse", "HEAD", cwd=snapshot), self.head())
        self.assertEqual(self.git("ls-files", "--others", "-z", cwd=snapshot), "")
        self.assertEqual(stat.S_IMODE(root.stat().st_mode), 0o700)
        preserved_ns = (snapshot / "README.md").stat().st_mtime_ns
        script_ns = (snapshot / "scripts/run.sh").stat().st_mtime_ns
        link_ns = (snapshot / "crate-a/src/link.rs").lstat().st_mtime_ns
        self.assertGreater(preserved_ns, unchanged.stat().st_mtime_ns)
        self.assertGreater(script_ns, executable.stat().st_mtime_ns)
        self.assertGreater(link_ns, source_link.lstat().st_mtime_ns)
        owner.cleanup()

        warm_owner, warm_snapshot = self.create(expected_tree)
        self.assertEqual(Path(warm_owner.name), root)
        self.assertEqual(warm_snapshot, snapshot)
        self.assertEqual((warm_snapshot / "README.md").stat().st_mtime_ns, preserved_ns)
        self.assertEqual((warm_snapshot / "scripts/run.sh").stat().st_mtime_ns, script_ns)
        self.assertEqual((warm_snapshot / "crate-a/src/link.rs").lstat().st_mtime_ns, link_ns)

    def test_reuse_repairs_mode_drift_even_with_the_same_executable_bit(self) -> None:
        owner, directory = self.create()
        script = directory / "scripts/run.sh"
        expected = stat.S_IMODE(script.stat().st_mode)
        script.chmod(expected ^ stat.S_IWUSR)
        owner.cleanup()
        _, warm = self.create()
        self.assertEqual(stat.S_IMODE((warm / "scripts/run.sh").stat().st_mode), expected)

    def test_snapshot_root_symlink_is_replaced_without_touching_its_target(self) -> None:
        owner, snapshot = self.create()
        owner.cleanup()
        external = self.root / "external"
        external.mkdir()
        (external / "sentinel").write_text("keep\n", encoding="utf-8")
        (external / ".git").mkdir()
        (external / ".git" / "sentinel").write_text("keep git\n", encoding="utf-8")
        snapshot.rename(self.root / "old-snapshot")
        snapshot.symlink_to(external, target_is_directory=True)

        _, replacement = self.create()

        self.assertFalse(replacement.is_symlink())
        self.assertEqual((external / "sentinel").read_text(encoding="utf-8"), "keep\n")
        self.assertEqual((external / ".git" / "sentinel").read_text(encoding="utf-8"), "keep git\n")
        self.assertFalse((external / "Cargo.toml").exists())

    def test_warm_reconcile_handles_partial_staging_renames_deletes_and_stale_links(self) -> None:
        owner, snapshot = self.create()
        manifest_ns = (snapshot / "Cargo.toml").stat().st_mtime_ns
        owner.cleanup()
        root = Path(owner.name)
        external = self.root / "external"
        external.mkdir()
        (external / "sentinel").write_text("keep\n", encoding="utf-8")
        (snapshot / "escape").symlink_to(external, target_is_directory=True)
        (snapshot / "stale/ignored").mkdir(parents=True)
        (snapshot / "stale/ignored/file.rs").write_text("stale\n", encoding="utf-8")
        (snapshot / "crate-a/src/stale.rs").write_text("stale\n", encoding="utf-8")
        (root / "artifacts").mkdir()
        (root / "artifacts" / "old.json").write_text("{}\n", encoding="utf-8")
        (root / ".incoming-abandoned").mkdir()
        (root / ".incoming-abandoned" / "file").write_text("stale\n", encoding="utf-8")

        self.write("crate-a/src/new.rs", "pub fn added() {}\n")
        self.git("add", "crate-a/src/new.rs")
        (self.repo / "docs").mkdir()
        self.git("mv", "README.md", "docs/Guide.md")
        self.git("rm", "--cached", "scripts/run.sh")
        (self.repo / "crate-a/src/link.rs").unlink()
        (self.repo / "crate-a/src/link.rs").symlink_to("new.rs")
        self.git("add", "crate-a/src/link.rs")
        staged = "pub fn value() -> u32 { 3 }\n"
        source = self.write("crate-a/src/lib.rs", staged)
        source.chmod(0o755)
        self.git("add", "crate-a/src/lib.rs")
        partial = staged + "// unstaged user hunk\n"
        self.write("crate-a/src/lib.rs", partial)
        os.utime(source, ns=(1_600_000_002_000_000_000, 1_600_000_003_000_000_000))
        unchanged = self.write("Cargo.toml", '[workspace]\nmembers = ["crate-a"]\n')
        os.utime(unchanged, ns=(1_600_000_004_000_000_000, 1_600_000_005_000_000_000))
        untracked = self.write("scratch/untracked.rs", "// user only\n")
        expected_tree = self.tree()
        live_status = self.git("status", "--porcelain=v1", "-z")

        _, reconciled = self.create(expected_tree)

        self.assertEqual((reconciled / "crate-a/src/lib.rs").read_text(encoding="utf-8"), staged)
        self.assertTrue((reconciled / "crate-a/src/lib.rs").stat().st_mode & stat.S_IXUSR)
        self.assertNotEqual((reconciled / "crate-a/src/lib.rs").stat().st_mtime_ns, source.stat().st_mtime_ns)
        self.assertEqual((reconciled / "Cargo.toml").stat().st_mtime_ns, manifest_ns)
        self.assertNotEqual(manifest_ns, unchanged.stat().st_mtime_ns)
        self.assertEqual((reconciled / "crate-a/src/new.rs").read_text(encoding="utf-8"), "pub fn added() {}\n")
        self.assertEqual(os.readlink(reconciled / "crate-a/src/link.rs"), "new.rs")
        self.assertTrue((reconciled / "docs/Guide.md").is_file())
        self.assertFalse((reconciled / "README.md").exists())
        self.assertFalse((reconciled / "scripts/run.sh").exists())
        self.assertFalse((reconciled / "stale").exists())
        self.assertFalse((reconciled / "crate-a/src/stale.rs").exists())
        self.assertFalse(os.path.lexists(reconciled / "escape"))
        self.assertFalse((root / "artifacts").exists())
        self.assertFalse((root / ".incoming-abandoned").exists())
        self.assertEqual((external / "sentinel").read_text(encoding="utf-8"), "keep\n")
        self.assertEqual(self.git("write-tree", cwd=reconciled), expected_tree)
        self.assertEqual(self.git("ls-files", "--others", "-z", cwd=reconciled), "")
        self.assertEqual(source.read_text(encoding="utf-8"), partial)
        self.assertEqual((self.repo / "scripts/run.sh").read_text(encoding="utf-8"), "#!/bin/sh\nprintf 'fixture\\n'\n")
        self.assertEqual(untracked.read_text(encoding="utf-8"), "// user only\n")
        self.assertEqual(self.tree(), expected_tree)
        self.assertEqual(self.git("status", "--porcelain=v1", "-z"), live_status)

    def test_lock_contention_fails_closed_and_cleanup_is_idempotent(self) -> None:
        owner, snapshot = self.create()
        root = Path(owner.name)
        marker = snapshot / "owner-marker"
        marker.write_text("first owner\n", encoding="utf-8")

        with self.assertRaises(staged_snapshot.SnapshotBusy):
            self.create()
        self.assertEqual(marker.read_text(encoding="utf-8"), "first owner\n")

        owner.cleanup()
        owner.cleanup()
        self.assertFalse((root / "artifacts").exists())
        warm_owner, warm_snapshot = self.create()
        self.assertEqual(Path(warm_owner.name), root)
        self.assertEqual(warm_snapshot, snapshot)
        self.assertFalse(marker.exists(), "a later run must rebuild rather than reuse stale contents")

    def test_cleanup_releases_lock_even_when_artifact_removal_fails(self) -> None:
        owner, snapshot = self.create()
        root = Path(owner.name)
        (root / "artifacts").mkdir()
        (root / "artifacts" / "report.json").write_text("{}\n", encoding="utf-8")
        root.chmod(0)
        try:
            with self.assertRaises(PermissionError):
                owner.cleanup()
        finally:
            root.chmod(0o700)
        owner.cleanup()

        warm_owner, warm_snapshot = self.create()
        self.assertEqual(warm_snapshot, snapshot)
        self.assertFalse((root / "artifacts").exists())

    def test_creation_exception_removes_generation_and_releases_lock(self) -> None:
        self.git("update-index", "--add", "--cacheinfo", "160000", self.head(), "vendor/submodule")
        rejected_tree = self.tree()
        with self.assertRaisesRegex(staged_snapshot.SnapshotError, "gitlink"):
            self.create(rejected_tree)
        self.git("rm", "--cached", "--ignore-unmatch", "vendor/submodule")

        owner, snapshot = self.create()
        root = Path(owner.name)
        self.assertEqual(self.git("write-tree", cwd=snapshot), self.tree())
        self.assertFalse(any(path.name.startswith(".incoming-") for path in root.iterdir()))

    def test_hardlinked_snapshot_entries_are_replaced_without_contamination(self) -> None:
        owner, snapshot = self.create()
        owner.cleanup()
        external = self.root / "hardlink-target"
        external.write_text("# Fixture\n", encoding="utf-8")
        (snapshot / "README.md").unlink()
        os.link(external, snapshot / "README.md")
        self.assertEqual(external.stat().st_nlink, 2)

        _, independent = self.create()
        self.assertEqual((independent / "README.md").stat().st_nlink, 1)
        (independent / "README.md").write_text("snapshot only\n", encoding="utf-8")

        self.assertEqual(external.read_text(encoding="utf-8"), "# Fixture\n")
        self.assertEqual((self.repo / "README.md").read_text(encoding="utf-8"), "# Fixture\n")

    def test_symlinked_source_directory_is_not_followed_for_mtime_or_writes(self) -> None:
        external = self.root / "external-source"
        (external / "src").mkdir(parents=True)
        (external / "src/lib.rs").write_text("pub fn value() -> u32 { 1 }\n", encoding="utf-8")
        os.utime(external / "src/lib.rs", ns=(1_600_000_006_000_000_000, 1_600_000_007_000_000_000))
        (self.repo / "crate-a/src").rename(self.root / "original-src")
        (self.repo / "crate-a/src").symlink_to(external / "src", target_is_directory=True)
        expected_tree = self.tree()

        _, snapshot = self.create(expected_tree)

        self.assertEqual((snapshot / "crate-a/src/lib.rs").read_text(encoding="utf-8"), "pub fn value() -> u32 { 1 }\n")
        self.assertNotEqual((snapshot / "crate-a/src/lib.rs").stat().st_mtime_ns, (external / "src/lib.rs").stat().st_mtime_ns)
        self.assertEqual((external / "src/lib.rs").read_text(encoding="utf-8"), "pub fn value() -> u32 { 1 }\n")
        self.assertFalse((external / "src/.git").exists())

    def test_snapshot_root_symlink_is_rejected_without_deleting_target(self) -> None:
        owner, _ = self.create()
        root = Path(owner.name)
        owner.cleanup()
        external = self.root / "external-root"
        external.mkdir()
        (external / "sentinel").write_text("keep\n", encoding="utf-8")
        root.rename(self.root / "saved-root")
        root.symlink_to(external, target_is_directory=True)

        with self.assertRaisesRegex(staged_snapshot.SnapshotError, "not a real directory"):
            self.create()
        self.assertEqual((external / "sentinel").read_text(encoding="utf-8"), "keep\n")
        self.assertEqual(list(external.iterdir()), [external / "sentinel"])

    def test_private_path_is_keyed_by_absolute_git_directory(self) -> None:
        owner, _ = self.create()
        first_root = Path(owner.name)
        owner.cleanup()
        alias = self.root / "repo-alias"
        alias.symlink_to(self.repo, target_is_directory=True)
        alias_owner, _ = staged_snapshot.create_snapshot(alias, self.env, self.tree(), self.head(), "euv")
        self.addCleanup(alias_owner.cleanup)
        self.assertEqual(Path(alias_owner.name), first_root)
        alias_owner.cleanup()

        other = self.root / "other" / "repo"
        other.mkdir(parents=True)
        subprocess.run(["git", "init", "--quiet", "--initial-branch=master"], cwd=other, env=self.env, check=True)
        (other / "file").write_text("other\n", encoding="utf-8")
        subprocess.run(["git", "add", "file"], cwd=other, env=self.env, check=True)
        subprocess.run(
            ["git", "-c", "user.name=Fixture Bot", "-c", "user.email=fixture@example.invalid", "commit", "--quiet", "-m", "chore: other fixture"],
            cwd=other,
            env=self.env,
            check=True,
        )
        other_tree = subprocess.run(["git", "write-tree"], cwd=other, env=self.env, text=True, stdout=subprocess.PIPE, check=True).stdout.strip()
        other_head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=other, env=self.env, text=True, stdout=subprocess.PIPE, check=True).stdout.strip()
        other_owner, _ = staged_snapshot.create_snapshot(other, self.env, other_tree, other_head, "euv")
        self.addCleanup(other_owner.cleanup)
        self.assertNotEqual(Path(other_owner.name), first_root)
        self.assertEqual(stat.S_IMODE(Path(other_owner.name).stat().st_mode), 0o700)


if __name__ == "__main__":
    unittest.main(verbosity=2)