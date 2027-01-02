#!/usr/bin/env python3
"""Automated Real-Artifact Hot-Update / OTA / Full-App Guest WASM E2E Runner."""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
import gzip
import hashlib
import http.client
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
from typing import Any

DEFAULT_WORKSPACE = Path(__file__).resolve().parents[2]
WASM_MAGIC = b"\x00asm"
GZIP_MAGIC = b"\x1f\x8b"
E2E_PROJECT = "euv-showcase"
E2E_CHANNEL = "prod"
E2E_SIGNING_KEY = "euv-hot-update-e2e-signing-key-2026-32b"


def utc_now_iso() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Run real-artifact end-to-end verification for EUV hot-update / OTA: "
            "real wasm32 guest-wasm builds, live Hyperlane update server + SSE + gzip/Range, "
            "Rust hot-swap E2E suites, and mobile host templates."
        )
    )
    parser.add_argument(
        "--workspace",
        type=Path,
        default=DEFAULT_WORKSPACE,
        help="Path to the euv workspace root.",
    )
    parser.add_argument(
        "--json-out",
        type=Path,
        default=None,
        help="Optional path where the structured JSON report is written.",
    )
    parser.add_argument(
        "--skip-build",
        action="store_true",
        default=False,
        help="Skip compiling real guest-wasm artifacts (use --wasm-v1/--wasm-v2 if supplied).",
    )
    parser.add_argument(
        "--wasm-v1",
        type=Path,
        default=None,
        help="Optional pre-compiled guest-wasm v1 artifact path.",
    )
    parser.add_argument(
        "--wasm-v2",
        type=Path,
        default=None,
        help="Optional pre-compiled guest-wasm v2 artifact path.",
    )
    parser.add_argument(
        "--euv-bin",
        type=Path,
        default=None,
        help="Optional path to an already-compiled euv CLI binary.",
    )
    parser.add_argument(
        "--target-dir",
        type=Path,
        default=None,
        help="Optional CARGO_TARGET_DIR override.",
    )
    parser.add_argument(
        "--keep-temp",
        action="store_true",
        default=False,
        help="Keep temporary E2E workspace artifacts on disk after exit.",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=600,
        help="Per-stage subprocess timeout in seconds (default: 600).",
    )
    return parser.parse_args(argv)


def reserve_occupied_port(host: str = "127.0.0.1") -> tuple[socket.socket, int]:
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.bind((host, 0))
    sock.listen(4)
    port = int(sock.getsockname()[1])
    return sock, port


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_sha256sums(sums_path: Path, files: list[Path]) -> dict[str, str]:
    mapping: dict[str, str] = {}
    lines: list[str] = []
    for item in files:
        digest = sha256_file(item)
        mapping[item.name] = digest
        lines.append(f"{digest}  {item.name}")
    sums_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return mapping


def parse_sha256sums(sums_path: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    for raw_line in sums_path.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            raise ValueError(f"malformed SHA256SUMS line: {raw_line!r}")
        digest, name = parts[0].strip().lower(), parts[1].strip().lstrip("*")
        out[name] = digest
    return out


def verify_artifact_pair(
    v1_wasm: Path,
    v2_wasm: Path,
    sums_path: Path | None = None,
) -> dict[str, Any]:
    for label, path in (("v1", v1_wasm), ("v2", v2_wasm)):
        if not path.is_file():
            raise ValueError(f"missing {label} wasm artifact: {path}")
        raw = path.read_bytes()
        if not raw.startswith(WASM_MAGIC):
            raise ValueError(f"{label} artifact lacks WASM magic header: {path}")
    v1_bytes = v1_wasm.read_bytes()
    v2_bytes = v2_wasm.read_bytes()
    v1_sha = hashlib.sha256(v1_bytes).hexdigest()
    v2_sha = hashlib.sha256(v2_bytes).hexdigest()
    if v1_sha == v2_sha:
        raise ValueError("v1 and v2 guest artifacts must have distinct SHA-256 digests")
    gzip_verified = False
    v1_gz = Path(f"{v1_wasm}.gz")
    v2_gz = Path(f"{v2_wasm}.gz")
    if v1_gz.is_file() and v2_gz.is_file():
        for label, raw, gz_path in (("v1", v1_bytes, v1_gz), ("v2", v2_bytes, v2_gz)):
            gz_bytes = gz_path.read_bytes()
            if not gz_bytes.startswith(GZIP_MAGIC):
                raise ValueError(f"{label} gzip artifact lacks gzip magic: {gz_path}")
            decompressed = gzip.decompress(gz_bytes)
            if decompressed != raw:
                raise ValueError(f"{label} gzip round-trip mismatch against {gz_path}")
        gzip_verified = True
    if sums_path is not None and sums_path.is_file():
        expected = parse_sha256sums(sums_path)
        for path in (v1_wasm, v2_wasm, v1_gz, v2_gz):
            if path.is_file() and path.name in expected:
                actual = sha256_file(path)
                if actual != expected[path.name]:
                    raise ValueError(
                        f"SHA256SUMS mismatch for {path.name}: expected {expected[path.name]}, got {actual}"
                    )
    return {
        "v1_path": str(v1_wasm),
        "v2_path": str(v2_wasm),
        "v1_bytes": len(v1_bytes),
        "v2_bytes": len(v2_bytes),
        "v1_sha256": v1_sha,
        "v2_sha256": v2_sha,
        "gzip_roundtrip_verified": gzip_verified,
    }


def http_request(
    host: str,
    port: int,
    method: str,
    path: str,
    headers: dict[str, str] | None = None,
    timeout: float = 10.0,
) -> tuple[int, dict[str, str], bytes]:
    conn = http.client.HTTPConnection(host, port, timeout=timeout)
    try:
        conn.request(method, path, headers=headers or {})
        resp = conn.getresponse()
        body = resp.read()
        resp_headers = {k.lower(): v for k, v in resp.getheaders()}
        return resp.status, resp_headers, body
    finally:
        conn.close()


def parse_sse_frames(text: str) -> list[dict[str, str]]:
    frames: list[dict[str, str]] = []
    current: dict[str, str] = {}
    data_lines: list[str] = []
    for raw_line in text.splitlines():
        line = raw_line.rstrip("\r")
        if not line:
            if data_lines:
                current["data"] = "\n".join(data_lines)
                frames.append(current)
            current = {}
            data_lines = []
            continue
        if line.startswith(":"):
            continue
        if ":" in line:
            field, value = line.split(":", 1)
            value = value.lstrip(" ")
            if field == "data":
                data_lines.append(value)
            else:
                current[field] = value
    if data_lines:
        current["data"] = "\n".join(data_lines)
        frames.append(current)
    return frames


def read_sse_until(
    host: str,
    port: int,
    path: str,
    last_event_id: str | None,
    target_id: str,
    timeout: float = 10.0,
) -> list[dict[str, str]]:
    req_lines = [f"GET {path} HTTP/1.1", f"Host: {host}:{port}", "Accept: text/event-stream"]
    if last_event_id is not None:
        req_lines.append(f"Last-Event-ID: {last_event_id}")
    raw_req = ("\r\n".join(req_lines) + "\r\n\r\n").encode("utf-8")
    deadline = time.monotonic() + timeout
    with socket.create_connection((host, port), timeout=timeout) as sock:
        sock.sendall(raw_req)
        sock.settimeout(0.5)
        buf = bytearray()
        header_done = False
        body_start = 0
        while time.monotonic() < deadline:
            try:
                chunk = sock.recv(4096)
                if not chunk:
                    break
                buf.extend(chunk)
            except socket.timeout:
                pass
            if not header_done:
                marker = buf.find(b"\r\n\r\n")
                if marker >= 0:
                    head_text = buf[:marker].decode("utf-8", errors="replace")
                    if "200" not in head_text.splitlines()[0]:
                        raise RuntimeError(f"SSE endpoint did not return 200: {head_text}")
                    header_done = True
                    body_start = marker + 4
            if header_done:
                body_text = buf[body_start:].decode("utf-8", errors="replace")
                frames = parse_sse_frames(body_text)
                if any(frame.get("id") == target_id for frame in frames):
                    return frames
        if header_done:
            return parse_sse_frames(buf[body_start:].decode("utf-8", errors="replace"))
        return []


def build_report(
    workspace: Path,
    temp_dir: Path,
    started_at: str,
    finished_at: str,
    duration_secs: float,
    stages: dict[str, dict[str, Any]],
) -> dict[str, Any]:
    failed = [name for name, info in stages.items() if info.get("status") == "failed"]
    return {
        "schema_version": 1,
        "passed": len(failed) == 0 and len(stages) > 0,
        "started_at": started_at,
        "finished_at": finished_at,
        "duration_secs": round(duration_secs, 3),
        "workspace": str(workspace),
        "temp_dir": str(temp_dir),
        "failed_stages": failed,
        "stages": stages,
    }


def cargo_env(target_dir: Path | None, extra: dict[str, str] | None = None) -> dict[str, str]:
    env = os.environ.copy()
    env["CARGO_INCREMENTAL"] = "0"
    env["RUST_TEST_THREADS"] = "1"
    if target_dir is not None:
        env["CARGO_TARGET_DIR"] = str(target_dir)
    if extra:
        env.update(extra)
    return env


def run_cmd(
    cmd: list[str],
    cwd: Path,
    env: dict[str, str],
    timeout: int,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        cmd,
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )


def ensure_euv_cli(
    workspace: Path,
    target_dir: Path,
    explicit_bin: Path | None,
    timeout: int,
) -> Path:
    if explicit_bin is not None:
        if not explicit_bin.is_file():
            raise RuntimeError(f"--euv-bin not found: {explicit_bin}")
        return explicit_bin
    bin_name = "euv.exe" if os.name == "nt" else "euv"
    candidate = target_dir / "cli-fast" / bin_name
    env = cargo_env(target_dir)
    proc = run_cmd(
        ["cargo", "build", "--profile", "cli-fast", "-p", "euv-cli", "--bin", "euv"],
        cwd=workspace,
        env=env,
        timeout=timeout,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"failed building euv CLI:\n{proc.stderr[-2000:]}")
    if not candidate.is_file():
        raise RuntimeError(f"compiled euv binary missing at {candidate}")
    return candidate


def stage_build_guest_artifacts(
    workspace: Path,
    work_dir: Path,
    target_dir: Path,
    euv_bin: Path,
    args: argparse.Namespace,
) -> dict[str, Any]:
    artifacts_dir = work_dir / "artifacts"
    artifacts_dir.mkdir(parents=True, exist_ok=True)
    if args.skip_build:
        if args.wasm_v1 and args.wasm_v2:
            info = verify_artifact_pair(args.wasm_v1, args.wasm_v2)
            info["status"] = "passed"
            info["mode"] = "prebuilt"
            return info
        return {
            "status": "skipped",
            "reason": "skip-build requested without prebuilt --wasm-v1/--wasm-v2",
        }
    v1_out = artifacts_dir / "showcase-v1.wasm"
    v2_out = artifacts_dir / "showcase-v2.wasm"
    for label, version, out_path in (
        ("v1", "0.99.1", v1_out),
        ("v2", "0.99.2", v2_out),
    ):
        env = cargo_env(target_dir, {"EUV_BUILD_VERSION": version})
        proc = run_cmd(
            [
                str(euv_bin),
                "update",
                "build-guest",
                "--package",
                "euv-showcase",
                "--path",
                str(workspace),
                "--out",
                str(out_path),
                "--version",
                version,
                "--gzip",
                "--skip-wasm-opt",
                "--json",
            ],
            cwd=workspace,
            env=env,
            timeout=args.timeout,
        )
        if proc.returncode != 0:
            raise RuntimeError(
                f"euv build-guest {label} ({version}) failed (exit {proc.returncode}):\n"
                f"{proc.stdout[-1500:]}\n{proc.stderr[-1500:]}"
            )
    v1_gz = Path(f"{v1_out}.gz")
    v2_gz = Path(f"{v2_out}.gz")
    sums_path = artifacts_dir / "SHA256SUMS.txt"
    write_sha256sums(sums_path, [p for p in (v1_out, v1_gz, v2_out, v2_gz) if p.is_file()])
    info = verify_artifact_pair(v1_out, v2_out, sums_path)
    info["status"] = "passed"
    info["mode"] = "compiled"
    info["checksums_file"] = str(sums_path)
    return info


def stage_update_server_live(
    workspace: Path,
    work_dir: Path,
    target_dir: Path,
    euv_bin: Path,
    artifact_info: dict[str, Any],
    timeout: int,
) -> dict[str, Any]:
    store_dir = work_dir / "update-store"
    env = cargo_env(target_dir)
    init_proc = run_cmd(
        [
            str(euv_bin),
            "update",
            "init",
            "--store",
            str(store_dir),
            "--project",
            E2E_PROJECT,
            "--channel",
            E2E_CHANNEL,
            "--signing-key",
            E2E_SIGNING_KEY,
            "--json",
        ],
        cwd=workspace,
        env=env,
        timeout=timeout,
    )
    if init_proc.returncode != 0:
        raise RuntimeError(f"euv update init failed: {init_proc.stderr}")

    use_real_wasm = bool(artifact_info.get("v1_path") and artifact_info.get("v2_path"))
    v1_push_args = (
        ["--scope", "app", "--file", artifact_info["v1_path"]]
        if use_real_wasm
        else ["--title", "E2E Hot Update V1", "--body", "Initial E2E release"]
    )
    v2_push_args = (
        ["--scope", "app", "--file", artifact_info["v2_path"]]
        if use_real_wasm
        else ["--title", "E2E Hot Update V2", "--body", "Live SSE pushed release"]
    )
    expected_abi = 2 if use_real_wasm else 1

    push_v1 = run_cmd(
        [
            str(euv_bin),
            "update",
            "push",
            "--store",
            str(store_dir),
            "--project",
            E2E_PROJECT,
            "--channel",
            E2E_CHANNEL,
            "--signing-key",
            E2E_SIGNING_KEY,
            *v1_push_args,
        ],
        cwd=workspace,
        env=env,
        timeout=timeout,
    )
    if push_v1.returncode != 0:
        raise RuntimeError(f"euv update push v1 failed: {push_v1.stderr}\n{push_v1.stdout}")

    blocker_sock, occupied_port = reserve_occupied_port("127.0.0.1")
    server_proc: subprocess.Popen[str] | None = None
    try:
        server_proc = subprocess.Popen(
            [
                str(euv_bin),
                "update",
                "serve",
                "--store",
                str(store_dir),
                "--host",
                "0.0.0.0",
                "--port",
                str(occupied_port),
                "--poll-ms",
                "30",
                "--heartbeat-ms",
                "0",
            ],
            cwd=workspace,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        bound_port: int | None = None
        health_payload: dict[str, Any] = {}
        deadline = time.monotonic() + 15.0
        while time.monotonic() < deadline:
            if server_proc.poll() is not None:
                err_text = server_proc.stderr.read() if server_proc.stderr else ""
                raise RuntimeError(f"euv update serve exited early: {err_text}")
            for offset in range(1, 16):
                cand = occupied_port + offset
                try:
                    status, _, body = http_request("127.0.0.1", cand, "GET", "/healthz", timeout=0.5)
                    if status == 200:
                        parsed = json.loads(body.decode("utf-8"))
                        parsed_root = parsed.get("store_root") or ""
                        if parsed.get("status") == "ok" and Path(parsed_root).resolve() == store_dir.resolve():
                            bound_port = cand
                            health_payload = parsed
                            break
                except OSError:
                    continue
            if bound_port is not None:
                break
            time.sleep(0.1)
        if bound_port is None:
            raise RuntimeError(
                f"euv update serve failed to auto-increment past occupied port {occupied_port}"
            )
        if not health_payload.get("server_url") or not health_payload.get("advertised_urls"):
            raise RuntimeError(f"/healthz missing server_url or advertised_urls: {health_payload}")

        manifest_path = (
            f"/v1/projects/{E2E_PROJECT}/channels/{E2E_CHANNEL}/manifest"
            f"?protocol=1&abi={expected_abi}"
        )
        st, hdrs, body = http_request("127.0.0.1", bound_port, "GET", manifest_path)
        if st != 200:
            raise RuntimeError(f"manifest GET returned {st}: {body!r}")
        etag = hdrs.get("etag", "")
        if not etag:
            raise RuntimeError("manifest response missing ETag header")
        st_304, _, _ = http_request(
            "127.0.0.1", bound_port, "GET", manifest_path, headers={"If-None-Match": etag}
        )
        if st_304 != 304:
            raise RuntimeError(f"expected 304 for matching ETag, got {st_304}")

        st_409, _, body_409 = http_request(
            "127.0.0.1",
            bound_port,
            "GET",
            f"/v1/projects/{E2E_PROJECT}/channels/{E2E_CHANNEL}/manifest?scope=bad%22quote&abi=1",
        )
        if st_409 != 409:
            raise RuntimeError(f"expected 409 for invalid quoted scope, got {st_409}")
        parsed_409 = json.loads(body_409.decode("utf-8"))
        if parsed_409.get("error") != "incompatible":
            raise RuntimeError(f"unexpected 409 JSON body: {parsed_409}")

        manifest_json = json.loads(body.decode("utf-8"))
        first_art = next(iter(manifest_json["artifacts"].values()))
        blob_sha = first_art["sha256"]
        st_206, _, body_206 = http_request(
            "127.0.0.1",
            bound_port,
            "GET",
            f"/v1/blobs/{blob_sha}",
            headers={"Range": "bytes=0-15"},
        )
        if st_206 != 206 or len(body_206) != 16:
            raise RuntimeError(f"Range 206 failed: status={st_206}, len={len(body_206)}")
        st_416, _, _ = http_request(
            "127.0.0.1",
            bound_port,
            "GET",
            f"/v1/blobs/{blob_sha}",
            headers={"Range": "bytes=999999999-"},
        )
        if st_416 != 416:
            raise RuntimeError(f"expected 416 for out-of-range request, got {st_416}")

        gzip_negotiation_ok = False
        if use_real_wasm:
            v1_gz = Path(f"{artifact_info['v1_path']}.gz")
            if v1_gz.is_file():
                blob_gz_dst = store_dir / "blobs" / "sha256" / f"{blob_sha}.wasm.gz"
                shutil.copy2(v1_gz, blob_gz_dst)
                st_gz, hdrs_gz, body_gz = http_request(
                    "127.0.0.1",
                    bound_port,
                    "GET",
                    f"/v1/blobs/{blob_sha}",
                    headers={"Accept-Encoding": "gzip"},
                )
                if st_gz != 200 or hdrs_gz.get("content-encoding") != "gzip":
                    raise RuntimeError(f"gzip blob negotiation failed: {st_gz} {hdrs_gz}")
                if gzip.decompress(body_gz) != Path(artifact_info["v1_path"]).read_bytes():
                    raise RuntimeError("served gzip blob does not decompress to original v1 bytes")
                gzip_negotiation_ok = True

        events_path = f"/v1/projects/{E2E_PROJECT}/channels/{E2E_CHANNEL}/events"
        replayed = read_sse_until("127.0.0.1", bound_port, events_path, "0", "1", timeout=6.0)
        if not replayed or replayed[0].get("id") != "1":
            raise RuntimeError(f"SSE Last-Event-ID: 0 replay failed: {replayed}")
        replay_ev = json.loads(replayed[0]["data"])
        if not replay_ev.get("server_url") or not replay_ev.get("advertised_urls"):
            raise RuntimeError(f"replayed SSE event missing server URLs: {replay_ev}")

        live_frames: list[dict[str, str]] = []
        live_err: list[BaseException] = []

        def _watch_live() -> None:
            try:
                live_frames.extend(
                    read_sse_until("127.0.0.1", bound_port, events_path, "1", "2", timeout=10.0)
                )
            except BaseException as exc:  # noqa: BLE001
                live_err.append(exc)

        sse_thread = threading.Thread(target=_watch_live, daemon=True)
        sse_thread.start()
        time.sleep(0.25)

        push_v2 = run_cmd(
            [
                str(euv_bin),
                "update",
                "push",
                "--store",
                str(store_dir),
                "--project",
                E2E_PROJECT,
                "--channel",
                E2E_CHANNEL,
                "--signing-key",
                E2E_SIGNING_KEY,
                *v2_push_args,
            ],
            cwd=workspace,
            env=env,
            timeout=timeout,
        )
        if push_v2.returncode != 0:
            raise RuntimeError(f"euv update push v2 failed: {push_v2.stderr}")
        sse_thread.join(timeout=12.0)
        if live_err:
            raise RuntimeError(f"live SSE reader error: {live_err[0]}")
        live_ids = [f.get("id") for f in live_frames]
        if "1" in live_ids or "2" not in live_ids:
            raise RuntimeError(f"live SSE Last-Event-ID: 1 expected only id=2, got {live_ids}")

        verify_proc = run_cmd(
            [
                str(euv_bin),
                "update",
                "verify",
                "--store",
                str(store_dir),
                "--signing-key",
                E2E_SIGNING_KEY,
            ],
            cwd=workspace,
            env=env,
            timeout=timeout,
        )
        if verify_proc.returncode != 0:
            raise RuntimeError(f"euv update verify failed: {verify_proc.stderr}\n{verify_proc.stdout}")

        return {
            "status": "passed",
            "occupied_port": occupied_port,
            "bound_port": bound_port,
            "healthz_server_url": health_payload["server_url"],
            "expected_abi": expected_abi,
            "etag_304_verified": True,
            "range_206_416_verified": True,
            "conflict_409_json_escaped": True,
            "gzip_negotiation_verified": gzip_negotiation_ok,
            "sse_replay_and_live_push_verified": True,
        }
    finally:
        if server_proc is not None and server_proc.poll() is None:
            server_proc.terminate()
            try:
                server_proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                server_proc.kill()
        blocker_sock.close()


def stage_rust_e2e_suites(
    workspace: Path,
    target_dir: Path,
    artifact_info: dict[str, Any],
    timeout: int,
) -> dict[str, Any]:
    extra_env: dict[str, str] = {}
    if artifact_info.get("v1_path"):
        extra_env["EUV_REAL_GUEST_WASM_V1"] = artifact_info["v1_path"]
        extra_env["EUV_REQUIRE_REAL_GUEST_WASM"] = "1"
    if artifact_info.get("v2_path"):
        extra_env["EUV_REAL_GUEST_WASM_V2"] = artifact_info["v2_path"]
        v2_gz = Path(f"{artifact_info['v2_path']}.gz")
        if v2_gz.is_file():
            extra_env["EUV_REAL_GUEST_WASM_V2_GZ"] = str(v2_gz)
    env = cargo_env(target_dir, extra_env)

    build_proc = run_cmd(
        [
            "cargo",
            "test",
            "--no-run",
            "--profile",
            "cli-fast",
            "-p",
            "euv-core",
            "-p",
            "euv-cli",
            "-p",
            "euv-showcase",
            "--lib",
            "--message-format=json",
        ],
        cwd=workspace,
        env=env,
        timeout=timeout,
    )
    if build_proc.returncode != 0:
        raise RuntimeError(
            f"failed prebuilding rust E2E test binaries:\n"
            f"{build_proc.stdout[-2000:]}\n{build_proc.stderr[-1000:]}"
        )

    executables: dict[str, tuple[str, Path]] = {}
    for line in build_proc.stdout.splitlines():
        if not line.startswith("{"):
            continue
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if row.get("reason") == "compiler-artifact" and row.get("executable") and row.get("profile", {}).get("test"):
            crate_name = row.get("target", {}).get("name")
            if crate_name in {"euv_core", "euv_cli", "euv_showcase"}:
                manifest_parent = Path(row["manifest_path"]).parent if row.get("manifest_path") else workspace
                executables[crate_name] = (row["executable"], manifest_parent)

    missing_bins = sorted({"euv_core", "euv_cli", "euv_showcase"} - set(executables))
    if missing_bins:
        raise RuntimeError(f"missing prebuilt E2E test binaries for: {', '.join(missing_bins)}")

    lanes: list[tuple[str, str, list[str]]] = [
        ("euv-core::guest_hot_swap", "euv_core", ["guest_hot_swap"]),
        ("euv-core::updater_recovery", "euv_core", ["tests::updater_recovery::"]),
        ("euv-cli::hot_ota", "euv_cli", ["hot_ota"]),
        ("euv-showcase::error_boundary", "euv_showcase", ["error_boundary"]),
        ("euv-showcase::updater_recovery_suite", "euv_showcase", ["tests::updater_recovery::"]),
        (
            "euv-showcase::updater_recovery",
            "euv_showcase",
            [
                "--exact",
                "tests::error_boundary::r#fn::showcase_updater_phases_actions_topbar_click_and_fallback_route",
                "tests::error_boundary::r#fn::showcase_updater_hides_downloads_when_up_to_date_and_reuses_ready_installer",
                "tests::error_boundary::r#fn::showcase_wasm_hot_update_restores_persisted_module_and_routes_slot_interact",
                "tests::error_boundary::r#fn::showcase_settings_full_app_hot_update_ui_and_app_wiring",
            ],
        ),
    ]
    if artifact_info.get("v1_path"):
        lanes.append(
            ("euv-showcase::guest_wasm_routes", "euv_showcase", ["tests::guest_wasm_routes::"])
        )

    def _run_lane(label: str, crate_name: str, filter_args: list[str]) -> tuple[str, int, str, str]:
        exe, crate_cwd = executables[crate_name]
        with tempfile.TemporaryDirectory(prefix="euv-hot-e2e-lane-") as lane_tmp:
            lane_home = Path(lane_tmp) / "home"
            lane_home.mkdir(parents=True, exist_ok=True)
            lane_env = dict(env)
            lane_env.update(
                {
                    "TMPDIR": lane_tmp,
                    "TEMP": lane_tmp,
                    "TMP": lane_tmp,
                    "HOME": str(lane_home),
                    "XDG_CONFIG_HOME": str(lane_home / ".config"),
                    "XDG_DATA_HOME": str(lane_home / ".local" / "share"),
                }
            )
            proc = run_cmd(
                [exe, "--color", "never", "--test-threads=1", *filter_args],
                cwd=crate_cwd,
                env=lane_env,
                timeout=timeout,
            )
            return label, proc.returncode, proc.stdout, proc.stderr

    failures: list[str] = []
    with ThreadPoolExecutor(max_workers=min(len(lanes), os.cpu_count() or 4)) as pool:
        future_map = {
            pool.submit(_run_lane, label, crate_name, filter_args): label
            for label, crate_name, filter_args in lanes
        }
        for fut in as_completed(future_map):
            label, rc, out, err = fut.result()
            if rc != 0:
                failures.append(f"{label} failed (exit {rc}):\n{out[-1500:]}\n{err[-800:]}")
            elif "0 passed;" in out and "passed;" in out:
                failures.append(f"{label} executed 0 tests:\n{out[-1000:]}")

    if failures:
        raise RuntimeError("\n\n".join(failures))

    return {
        "status": "passed",
        "real_artifacts_passed": bool(artifact_info.get("v1_path")),
        "require_real_guest_wasm": extra_env.get("EUV_REQUIRE_REAL_GUEST_WASM") == "1",
        "parallel_lanes": True,
        "suites": [label for label, _, _ in lanes],
    }


def stage_mobile_templates_and_java(
    workspace: Path,
    target_dir: Path,
    timeout: int,
) -> dict[str, Any]:
    env = cargo_env(target_dir)
    mobile_proc = run_cmd(
        ["cargo", "test", "--profile", "cli-fast", "-p", "euv-cli", "--lib", "builder_mobile"],
        cwd=workspace,
        env=env,
        timeout=timeout,
    )
    if mobile_proc.returncode != 0:
        raise RuntimeError(
            f"euv-cli builder_mobile tests failed:\n"
            f"{mobile_proc.stdout[-2000:]}\n{mobile_proc.stderr[-1000:]}"
        )
    java_status = "skipped_no_android_sdk"
    sdk_root = os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or ""
    api_level = os.environ.get("ANDROID_API_LEVEL") or "35"
    android_jar = Path(sdk_root) / "platforms" / f"android-{api_level}" / "android.jar" if sdk_root else None
    if shutil.which("javac") and android_jar is not None and android_jar.is_file():
        java_dir = workspace / "target" / "mobile-hosts" / "android-host" / "java"
        if java_dir.is_dir():
            check_proc = run_cmd(
                [sys.executable, "-B", str(workspace / "scripts" / "test" / "check-android-generated-java.py"), "--workspace", str(workspace)],
                cwd=workspace,
                env=env,
                timeout=timeout,
            )
            if check_proc.returncode != 0:
                raise RuntimeError(f"javac Android template check failed:\n{check_proc.stderr}")
            java_status = "passed"
        else:
            java_status = "skipped_no_generated_android_host_dir"
    return {
        "status": "passed",
        "mobile_tests": "euv-cli::builder_mobile",
        "java_check": java_status,
    }


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    workspace = args.workspace.resolve()
    target_dir = (
        args.target_dir.resolve()
        if args.target_dir is not None
        else Path(os.environ.get("CARGO_TARGET_DIR", str(workspace / "target"))).resolve()
    )
    started_at = utc_now_iso()
    t0 = time.monotonic()
    temp_dir = Path(tempfile.mkdtemp(prefix="euv-hot-update-e2e-"))
    stages: dict[str, dict[str, Any]] = {}
    try:
        if not (workspace / "Cargo.toml").is_file():
            stages["preflight"] = {
                "status": "failed",
                "error": f"workspace missing Cargo.toml: {workspace}",
            }
        else:
            euv_bin: Path | None = None
            try:
                euv_bin = ensure_euv_cli(workspace, target_dir, args.euv_bin, args.timeout)
            except BaseException as exc:  # noqa: BLE001
                stages["build_euv_cli"] = {"status": "failed", "error": str(exc)}

            artifact_info: dict[str, Any] = {}
            if euv_bin is not None:
                try:
                    artifact_info = stage_build_guest_artifacts(
                        workspace, temp_dir, target_dir, euv_bin, args
                    )
                    stages["build_guest_artifacts"] = artifact_info
                except BaseException as exc:  # noqa: BLE001
                    stages["build_guest_artifacts"] = {"status": "failed", "error": str(exc)}

                try:
                    stages["update_server_live"] = stage_update_server_live(
                        workspace, temp_dir, target_dir, euv_bin, artifact_info, args.timeout
                    )
                except BaseException as exc:  # noqa: BLE001
                    stages["update_server_live"] = {"status": "failed", "error": str(exc)}

                try:
                    stages["rust_e2e_suites"] = stage_rust_e2e_suites(
                        workspace, target_dir, artifact_info, args.timeout
                    )
                except BaseException as exc:  # noqa: BLE001
                    stages["rust_e2e_suites"] = {"status": "failed", "error": str(exc)}

                try:
                    stages["mobile_templates_and_java"] = stage_mobile_templates_and_java(
                        workspace, target_dir, args.timeout
                    )
                except BaseException as exc:  # noqa: BLE001
                    stages["mobile_templates_and_java"] = {"status": "failed", "error": str(exc)}
    finally:
        finished_at = utc_now_iso()
        report = build_report(
            workspace=workspace,
            temp_dir=temp_dir,
            started_at=started_at,
            finished_at=finished_at,
            duration_secs=time.monotonic() - t0,
            stages=stages,
        )
        if args.json_out is not None:
            args.json_out.parent.mkdir(parents=True, exist_ok=True)
            args.json_out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(report, indent=2))
        if not args.keep_temp:
            shutil.rmtree(temp_dir, ignore_errors=True)
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
