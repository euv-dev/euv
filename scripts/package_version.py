#!/usr/bin/env python3
"""Resolve one package version for native, mobile and web builds via Cargo."""
from __future__ import annotations

import json
import re
import subprocess
from pathlib import Path


def read_workspace_version(manifest: Path, expected: str | None = None) -> str:
    """Require one numeric triplet for Apple releases and Android version codes."""
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--manifest-path", str(manifest)],
        capture_output=True, encoding="utf-8", check=False,
    )
    if result.returncode:
        raise ValueError(f"Cannot read {manifest}: {result.stderr.strip()}")
    metadata = json.loads(result.stdout)
    packages = {pkg["name"]: pkg["version"] for pkg in metadata["packages"]}
    version = packages.get("euv", "")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or set(packages.values()) != {version}:
        raise ValueError(f"Expected one numeric project version, got {packages}")
    if expected and expected.strip() != version:
        raise ValueError(f"Package version {expected!r} does not match {version}")
    return version


if __name__ == "__main__":
    print(read_workspace_version(Path(__file__).resolve().parents[1] / "Cargo.toml"))
