#!/usr/bin/env python3
"""Create stable, isolated checkouts of the exact staged Git tree.

The snapshot directory is reused between hook runs so Cargo can retain its
incremental state. Reuse never implies a cached verdict: every run rebuilds and
verifies the complete tree while holding an exclusive operating-system lock.
"""
from __future__ import annotations

import hashlib
import os
from pathlib import Path
import re
import shlex
import shutil
import stat
import subprocess
import tempfile

try:
    import fcntl
except ImportError:
    fcntl = None


class SnapshotError(RuntimeError):
    """A snapshot could not be created safely."""


class SnapshotBusy(SnapshotError):
    """Another hook invocation owns the snapshot for this Git directory."""


_HEX_OBJECT_ID = re.compile(r"(?:[0-9a-f]{40}|[0-9a-f]{64})\Z")
_FLAVOR = re.compile(r"[A-Za-z0-9_-]+\Z")
_INCOMING_PREFIX = ".incoming-"


def _clean_env(env: dict[str, str]) -> dict[str, str]:
    clean = {key: value for key, value in env.items() if not key.startswith("GIT_")}
    clean["GIT_OPTIONAL_LOCKS"] = "0"
    clean["PYTHONDONTWRITEBYTECODE"] = "1"
    return clean


def _snapshot_env(env: dict[str, str]) -> dict[str, str]:
    clean = _clean_env(env)
    clean["GIT_CONFIG_NOSYSTEM"] = "1"
    clean["GIT_CONFIG_GLOBAL"] = os.devnull
    clean["GIT_TERMINAL_PROMPT"] = "0"
    return clean


def _git(
    repo: Path,
    env: dict[str, str],
    *args: str,
    check: bool = True,
) -> subprocess.CompletedProcess[bytes]:
    result = subprocess.run(
        ["git", "-C", str(repo), *args],
        cwd=str(repo),
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    if check and result.returncode != 0:
        detail = result.stderr.decode("utf-8", "replace").strip()
        raise SnapshotError(f"git {shlex.join(args)} failed in {repo}: {detail}")
    return result


def _git_text(repo: Path, env: dict[str, str], *args: str) -> str:
    return _git(repo, env, *args).stdout.decode("utf-8", "surrogateescape").strip()


def _object_id(repo: Path, env: dict[str, str], value: str, kind: str) -> str:
    try:
        resolved = _git_text(repo, env, "rev-parse", "--verify", "--quiet", f"{value}^{{{kind}}}")
    except SnapshotError as error:
        raise SnapshotError(f"invalid {kind} object: {value}") from error
    if not _HEX_OBJECT_ID.fullmatch(resolved):
        raise SnapshotError(f"invalid {kind} object: {value}")
    return resolved


def _source_objects(repo: Path, env: dict[str, str], snapshot_root: Path) -> Path:
    raw = _git_text(repo, env, "rev-parse", "--path-format=absolute", "--git-path", "objects")
    objects = Path(raw).resolve(strict=True)
    if not objects.is_dir():
        raise SnapshotError(f"Git object directory is not a directory: {objects}")
    if objects == snapshot_root or snapshot_root in objects.parents:
        raise SnapshotError("refusing to alternate from the snapshot root itself")
    return objects


def _ensure_private_root(root: Path) -> None:
    try:
        os.mkdir(root, 0o700)
    except FileExistsError:
        pass
    info = root.lstat()
    if not stat.S_ISDIR(info.st_mode) or stat.S_ISLNK(info.st_mode):
        raise SnapshotError(f"snapshot root is not a real directory: {root}")
    if info.st_uid != os.geteuid() or stat.S_IMODE(info.st_mode) & 0o077:
        raise SnapshotError(f"snapshot root is not private to the current user: {root}")


def _acquire_lock(root: Path) -> int:
    flags = os.O_RDWR | os.O_CREAT | getattr(os, "O_CLOEXEC", 0) | getattr(os, "O_NOFOLLOW", 0)
    descriptor = os.open(root / "lock", flags, 0o600)
    try:
        info = os.fstat(descriptor)
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.geteuid() or info.st_nlink != 1:
            raise SnapshotError(f"unsafe snapshot lock file: {root / 'lock'}")
        try:
            fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise SnapshotBusy(f"staged snapshot is already in use: {root}") from error
    except BaseException:
        os.close(descriptor)
        raise
    return descriptor


def _release_lock(descriptor: int) -> None:
    try:
        fcntl.flock(descriptor, fcntl.LOCK_UN)
    finally:
        os.close(descriptor)


def _remove_path(path: Path) -> None:
    try:
        info = path.lstat()
    except FileNotFoundError:
        return
    if stat.S_ISDIR(info.st_mode) and not stat.S_ISLNK(info.st_mode):
        shutil.rmtree(path)
    else:
        path.unlink()


def _clean_transient(root: Path) -> None:
    _remove_path(root / "artifacts")
    try:
        entries = list(os.scandir(root))
    except FileNotFoundError:
        return
    for entry in entries:
        if entry.name.startswith(_INCOMING_PREFIX):
            _remove_path(Path(entry.path))


def _root_identity(root: Path) -> tuple[int, int] | None:
    try:
        info = root.lstat()
    except FileNotFoundError:
        return None
    if not stat.S_ISDIR(info.st_mode) or stat.S_ISLNK(info.st_mode):
        return None
    return info.st_dev, info.st_ino


class SnapshotOwner:
    """Own the snapshot lock and the hook's temporary artifact directory."""

    def __init__(self, root: Path, snapshot: Path, descriptor: int) -> None:
        self.name = str(root)
        self.snapshot = snapshot
        self._root = root
        self._identity = _root_identity(root)
        self._descriptor: int | None = descriptor

    def cleanup(self) -> None:
        """Remove transient artifacts and always release the exclusive lock."""
        if self._descriptor is None:
            return
        error: BaseException | None = None
        try:
            if self._identity is not None and _root_identity(self._root) == self._identity:
                _clean_transient(self._root)
        except BaseException as caught:
            error = caught
        finally:
            descriptor, self._descriptor = self._descriptor, None
            if descriptor is not None:
                try:
                    _release_lock(descriptor)
                except BaseException as caught:
                    if error is None:
                        error = caught
        if error is not None:
            raise error


def _open_regular(path: Path):
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0)
    descriptor = os.open(path, flags)
    try:
        if not stat.S_ISREG(os.fstat(descriptor).st_mode):
            raise SnapshotError(f"expected a regular file: {path}")
        return os.fdopen(descriptor, "rb", closefd=True)
    except BaseException:
        os.close(descriptor)
        raise


def _files_equal(left: Path, right: Path) -> bool:
    with _open_regular(left) as left_file, _open_regular(right) as right_file:
        while True:
            left_chunk = left_file.read(1024 * 1024)
            right_chunk = right_file.read(1024 * 1024)
            if left_chunk != right_chunk:
                return False
            if not left_chunk:
                return True


def _entry_kind(path: Path) -> str:
    info = path.lstat()
    if stat.S_ISREG(info.st_mode):
        return "file"
    if stat.S_ISLNK(info.st_mode):
        return "symlink"
    if stat.S_ISDIR(info.st_mode):
        return "directory"
    return "other"


def _same_reusable_entry(source: Path, target: Path) -> bool:
    source_kind = _entry_kind(source)
    target_kind = _entry_kind(target)
    if source_kind != target_kind:
        return False
    if source_kind == "symlink":
        return os.readlink(source) == os.readlink(target)
    if source_kind == "file":
        cached = target.lstat()
        if cached.st_nlink != 1 or stat.S_IMODE(cached.st_mode) != stat.S_IMODE(source.lstat().st_mode):
            return False
        return _files_equal(source, target)
    return source_kind == "directory"


def _reconcile_directory(source_root: Path, target_root: Path, *, root: bool = True) -> None:
    # Only an unchanged entry in the previous isolated checkout can retain
    # its timestamp. Live worktree mtimes can be older than compiled output.
    source_names = {entry.name for entry in os.scandir(source_root)}
    target_names = {entry.name for entry in os.scandir(target_root)}
    if root:
        source_names.discard(".git")
        target_names.discard(".git")
    for name in target_names - source_names:
        _remove_path(target_root / name)
    for name in source_names:
        source = source_root / name
        target = target_root / name
        if name in target_names:
            if _same_reusable_entry(source, target):
                if _entry_kind(source) == "directory":
                    _reconcile_directory(source, target, root=False)
                continue
            _remove_path(target)
        if _entry_kind(source) == "other":
            raise SnapshotError(f"unsupported tree entry: {source}")
        # The generation was checked out on the same filesystem. A rename
        # retains its fresh Git checkout timestamp without an extra copy.
        os.replace(source, target)


def _verify_checkout(snapshot: Path, env: dict[str, str], tree: str) -> None:
    if _git_text(snapshot, env, "write-tree") != tree:
        raise SnapshotError("snapshot index does not match the requested tree")
    different = _git(
        snapshot,
        env,
        "diff",
        "--quiet",
        "--no-ext-diff",
        "--ignore-submodules=none",
        check=False,
    )
    if different.returncode != 0:
        raise SnapshotError("snapshot worktree does not match the requested tree")
    untracked = _git(snapshot, env, "ls-files", "--others", "-z").stdout
    if untracked:
        raise SnapshotError("snapshot contains untracked files")


def _build_generation(root: Path, repo: Path, env: dict[str, str], tree: str, head: str) -> Path:
    generation = Path(tempfile.mkdtemp(prefix=_INCOMING_PREFIX, dir=root))
    snapshot = generation / "repo"
    snapshot.mkdir()
    isolated_env = _snapshot_env(env)
    _git(snapshot, isolated_env, "init", "--quiet", "--template=")
    _git(snapshot, isolated_env, "config", "core.autocrlf", "false")
    _git(snapshot, isolated_env, "config", "core.filemode", "true")
    _git(snapshot, isolated_env, "config", "core.symlinks", "true")
    objects = _source_objects(repo, env, root)
    alternates = snapshot / ".git" / "objects" / "info" / "alternates"
    alternates.parent.mkdir(parents=True, exist_ok=True)
    alternates.write_text(str(objects) + "\n", encoding="utf-8", errors="surrogateescape")
    _git(snapshot, isolated_env, "update-ref", "HEAD", head)
    _git(snapshot, isolated_env, "read-tree", tree)
    for record in _git(snapshot, isolated_env, "ls-files", "--stage", "-z").stdout.split(b"\0"):
        if record and record.split(b"\t", 1)[0].split()[0] == b"160000":
            raise SnapshotError("gitlink entries cannot be materialized safely in a staged snapshot")
    _git(snapshot, isolated_env, "checkout-index", "--all", "--force", f"--prefix={snapshot}{os.sep}")
    _verify_checkout(snapshot, isolated_env, tree)
    return generation


def create_snapshot(
    repo: Path,
    env: dict[str, str],
    tree: str,
    head: str,
    flavor: str,
) -> tuple[SnapshotOwner | tempfile.TemporaryDirectory, Path]:
    """Return a lock owner and a stable snapshot of ``tree``.

    The caller must call ``owner.cleanup()`` on every exit path. Contention is
    rejected rather than sharing a snapshot or a validation result.
    """
    if not _FLAVOR.fullmatch(flavor):
        raise SnapshotError(f"invalid snapshot flavor: {flavor!r}")
    repo = Path(repo).resolve(strict=True)
    clean = _clean_env(env)
    git_dir = Path(_git_text(repo, clean, "rev-parse", "--absolute-git-dir")).resolve(strict=True)
    tree_id = _object_id(repo, clean, tree, "tree")
    head_id = _object_id(repo, clean, head, "commit")
    digest = hashlib.sha256(os.fsencode(str(git_dir))).hexdigest()
    temporary_base = Path(env.get("TMPDIR") or tempfile.gettempdir()).absolute()
    if not temporary_base.is_dir():
        raise SnapshotError(f"temporary directory does not exist: {temporary_base}")
    if fcntl is None:
        # No exclusive POSIX lock: retain the original fresh-checkout guarantee.
        owner = tempfile.TemporaryDirectory(prefix=f"{flavor}-githook-", dir=temporary_base)
        try:
            generation = _build_generation(Path(owner.name), repo, clean, tree_id, head_id)
            return owner, generation / "repo"
        except BaseException:
            owner.cleanup()
            raise
    root = temporary_base / f".githook-staged-{digest}"
    _ensure_private_root(root)
    descriptor = _acquire_lock(root)
    generation: Path | None = None
    try:
        _clean_transient(root)
        generation = _build_generation(root, repo, clean, tree_id, head_id)
        incoming = generation / "repo"
        snapshot = root / "repo"
        if os.path.lexists(snapshot) and _entry_kind(snapshot) != "directory":
            _remove_path(snapshot)
        snapshot.mkdir(exist_ok=True)
        _reconcile_directory(incoming, snapshot)
        _remove_path(snapshot / ".git")
        os.replace(incoming / ".git", snapshot / ".git")
        _verify_checkout(snapshot, _snapshot_env(clean), tree_id)
        _remove_path(generation)
        generation = None
        return SnapshotOwner(root, snapshot, descriptor), snapshot
    except BaseException:
        if generation is not None:
            try:
                _remove_path(generation)
            except BaseException:
                pass
        _release_lock(descriptor)
        raise