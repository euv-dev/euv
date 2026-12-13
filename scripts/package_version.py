#!/usr/bin/env python3
"""Resolve one package version for native, mobile and web builds via Cargo."""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import tomllib
from pathlib import Path


def _require_declared_versions(metadata: dict) -> None:
    """Reject Cargo's synthesized 0.0.0 for manifests without a version."""
    workspace_manifest = Path(metadata["workspace_root"]) / "Cargo.toml"
    workspace = tomllib.loads(workspace_manifest.read_text(encoding="utf-8")).get("workspace", {})
    workspace_version = workspace.get("package", {}).get("version")
    for package in metadata["packages"]:
        package_manifest = Path(package["manifest_path"])
        declared = tomllib.loads(package_manifest.read_text(encoding="utf-8")).get("package", {}).get("version")
        if isinstance(declared, dict) and declared.get("workspace") is True:
            if not isinstance(workspace_version, str) or not workspace_version:
                raise ValueError(f"Expected one numeric project version, missing {workspace_manifest}")
        elif not isinstance(declared, str) or not declared:
            raise ValueError(f"Expected one numeric project version, missing {package_manifest}")


def read_workspace_version(manifest: Path, expected: str | None = None) -> str:
    """Require declared, matching numeric versions for releases and version codes."""
    result = subprocess.run(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1", "--manifest-path", str(manifest)],
        capture_output=True, encoding="utf-8", check=False,
    )
    if result.returncode:
        raise ValueError(f"Cannot read {manifest}: {result.stderr.strip()}")
    metadata = json.loads(result.stdout)
    _require_declared_versions(metadata)
    packages = {pkg["name"]: pkg["version"] for pkg in metadata["packages"]}
    version = packages.get("euv", "")
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or set(packages.values()) != {version}:
        raise ValueError(f"Expected one numeric project version, got {packages}")
    if expected is not None and expected.strip() != version:
        raise ValueError(f"Package version {expected!r} does not match {version}")
    return version


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--version", action="append", default=[], help="Require this exact project version")
    versions = parser.parse_args().version
    if len(versions) > 1:
        parser.error("--version may only be specified once")
    try:
        print(read_workspace_version(
            Path(__file__).resolve().parents[1] / "Cargo.toml", versions[0] if versions else None,
        ))
    except (OSError, ValueError) as error:
        parser.error(str(error))
