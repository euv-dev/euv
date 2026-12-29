#!/usr/bin/env python3
"""Unit self-tests for scripts/test/hot_update_e2e.py."""
from __future__ import annotations

import gzip
import hashlib
import http.server
import json
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import threading
import unittest

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import hot_update_e2e as e2e


class HotUpdateE2eTests(unittest.TestCase):
    def test_cli_parser_defaults_and_flags(self) -> None:
        args = e2e.parse_args([])
        self.assertFalse(args.skip_build)
        self.assertFalse(args.keep_temp)
        self.assertIsNone(args.json_out)
        self.assertGreater(args.timeout, 0)

        custom = e2e.parse_args(
            [
                "--skip-build",
                "--keep-temp",
                "--json-out",
                "/tmp/out.json",
                "--wasm-v1",
                "/tmp/v1.wasm",
                "--wasm-v2",
                "/tmp/v2.wasm",
                "--timeout",
                "180",
            ]
        )
        self.assertTrue(custom.skip_build)
        self.assertTrue(custom.keep_temp)
        self.assertEqual(custom.json_out, Path("/tmp/out.json"))
        self.assertEqual(custom.wasm_v1, Path("/tmp/v1.wasm"))
        self.assertEqual(custom.wasm_v2, Path("/tmp/v2.wasm"))
        self.assertEqual(custom.timeout, 180)

    def test_reserve_occupied_port_blocks_bind_and_releases_cleanly(self) -> None:
        sock, port = e2e.reserve_occupied_port("127.0.0.1")
        try:
            self.assertGreater(port, 0)
            with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
                with self.assertRaises(OSError):
                    probe.bind(("127.0.0.1", port))
        finally:
            sock.close()

    def test_verify_wasm_and_gzip_artifacts_and_checksums(self) -> None:
        with tempfile.TemporaryDirectory(prefix="euv-e2e-art-") as tmp:
            root = Path(tmp)
            v1 = root / "v1.wasm"
            v2 = root / "v2.wasm"
            v1_bytes = b"\x00asm\x01\x00\x00\x00v1-payload"
            v2_bytes = b"\x00asm\x01\x00\x00\x00v2-payload-updated"
            v1.write_bytes(v1_bytes)
            v2.write_bytes(v2_bytes)
            v1_gz = Path(f"{v1}.gz")
            v2_gz = Path(f"{v2}.gz")
            v1_gz.write_bytes(gzip.compress(v1_bytes))
            v2_gz.write_bytes(gzip.compress(v2_bytes))
            sums = e2e.write_sha256sums(root / "SHA256SUMS.txt", [v1, v1_gz, v2, v2_gz])
            self.assertEqual(sums[v1.name], hashlib.sha256(v1_bytes).hexdigest())
            summary = e2e.verify_artifact_pair(v1, v2, root / "SHA256SUMS.txt")
            self.assertEqual(summary["v1_sha256"], hashlib.sha256(v1_bytes).hexdigest())
            self.assertEqual(summary["v2_sha256"], hashlib.sha256(v2_bytes).hexdigest())
            self.assertNotEqual(summary["v1_sha256"], summary["v2_sha256"])
            self.assertTrue(summary["gzip_roundtrip_verified"])

            v2_gz.write_bytes(gzip.compress(b"\x00asm\x01\x00\x00\x00corrupted"))
            with self.assertRaisesRegex(ValueError, "gzip"):
                e2e.verify_artifact_pair(v1, v2, root / "SHA256SUMS.txt")

    def test_build_json_report_schema_and_failure_status(self) -> None:
        ok_report = e2e.build_report(
            workspace=Path("/tmp/ws"),
            temp_dir=Path("/tmp/run"),
            started_at="2026-01-01T00:00:00Z",
            finished_at="2026-01-01T00:00:05Z",
            duration_secs=5.0,
            stages={
                "build_guest_artifacts": {"status": "passed"},
                "update_server_live": {"status": "passed"},
            },
        )
        self.assertEqual(ok_report["schema_version"], 1)
        self.assertTrue(ok_report["passed"])
        self.assertEqual(ok_report["failed_stages"], [])

        fail_report = e2e.build_report(
            workspace=Path("/tmp/ws"),
            temp_dir=Path("/tmp/run"),
            started_at="2026-01-01T00:00:00Z",
            finished_at="2026-01-01T00:00:05Z",
            duration_secs=5.0,
            stages={
                "build_guest_artifacts": {"status": "passed"},
                "update_server_live": {"status": "failed", "error": "healthz timeout"},
            },
        )
        self.assertFalse(fail_report["passed"])
        self.assertEqual(fail_report["failed_stages"], ["update_server_live"])

    def test_parse_sse_frame_and_http_json_helper(self) -> None:
        raw_stream = (
            b": connected\n"
            b"retry: 1000\n\n"
            b"id: 2\n"
            b"event: release.activated\n"
            b'data: {"to_release":2,"server_url":"http://127.0.0.1:8788"}\n\n'
        )
        frames = e2e.parse_sse_frames(raw_stream.decode("utf-8"))
        self.assertEqual(len(frames), 1)
        self.assertEqual(frames[0]["id"], "2")
        self.assertEqual(frames[0]["event"], "release.activated")
        payload = json.loads(frames[0]["data"])
        self.assertEqual(payload["to_release"], 2)

        class StubHandler(http.server.BaseHTTPRequestHandler):
            def do_GET(self) -> None:  # noqa: N802
                body = b'{"status":"ok","server_url":"http://127.0.0.1:1"}'
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, format: str, *args: object) -> None:
                return

        srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), StubHandler)
        thread = threading.Thread(target=srv.serve_forever, daemon=True)
        thread.start()
        try:
            status, headers, body = e2e.http_request(
                "127.0.0.1", srv.server_address[1], "GET", "/healthz"
            )
            self.assertEqual(status, 200)
            self.assertEqual(headers.get("content-type"), "application/json")
            self.assertEqual(json.loads(body.decode("utf-8"))["status"], "ok")
        finally:
            srv.shutdown()
            srv.server_close()

    def test_cli_failure_writes_json_report_and_exits_nonzero(self) -> None:
        with tempfile.TemporaryDirectory(prefix="euv-e2e-fail-") as tmp:
            out_path = Path(tmp) / "report.json"
            bad_ws = Path(tmp) / "missing-workspace"
            bad_ws.mkdir()
            proc = subprocess.run(
                [
                    sys.executable,
                    "-B",
                    str(SCRIPT_DIR / "hot_update_e2e.py"),
                    "--workspace",
                    str(bad_ws),
                    "--skip-build",
                    "--json-out",
                    str(out_path),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(proc.returncode, 0)
            self.assertTrue(out_path.is_file())
            report = json.loads(out_path.read_text(encoding="utf-8"))
            self.assertFalse(report["passed"])
            self.assertEqual(report["schema_version"], 1)
            self.assertTrue(report["failed_stages"])


if __name__ == "__main__":
    unittest.main()
