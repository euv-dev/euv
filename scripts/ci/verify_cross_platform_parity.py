#!/usr/bin/env python3
"""Capture and verify cross-platform pixel parity across macOS, Web, iOS, Android, and Linux."""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from typing import Dict, List, Optional, Sequence, Tuple
import zlib

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
SUPPORTED_PLATFORMS = (
    "macos-metal",
    "macos-software",
    "web",
    "ios-sim",
    "android-emu",
    "linux-docker",
)
DEFAULT_PSNR_MIN = 36.0
DEFAULT_SSIM_MIN = 0.96
DEFAULT_MAX_CHANNEL_DIFF = 18
DEFAULT_TIMEOUT_SECS = 120


class ParityError(Exception):
    """Raised when capture or PNG decoding fails."""


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _paeth_predictor(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def decode_png_rgba(path: Path) -> Tuple[int, int, bytearray]:
    """Decode an 8-bit PNG into `(width, height, rgba_bytes)` with zero mandatory third-party deps."""
    try:
        from PIL import Image  # type: ignore

        with Image.open(path) as img:
            rgba = img.convert("RGBA")
            return rgba.width, rgba.height, bytearray(rgba.tobytes())
    except ImportError:
        pass

    data = path.read_bytes()
    if len(data) < 33 or data[:8] != PNG_SIGNATURE:
        raise ParityError(f"invalid PNG signature: {path}")

    pos = 8
    width = 0
    height = 0
    bit_depth = 0
    color_type = 0
    interlace = 0
    idat_chunks: List[bytes] = []
    palette: Optional[bytes] = None
    trns: Optional[bytes] = None

    while pos + 12 <= len(data):
        chunk_len, chunk_type = struct.unpack(">I4s", data[pos : pos + 8])
        pos += 8
        chunk_data = data[pos : pos + chunk_len]
        pos += chunk_len + 4
        if chunk_type == b"IHDR":
            width, height, bit_depth, color_type, _comp, _filt, interlace = struct.unpack(
                ">IIBBBBB", chunk_data[:13]
            )
        elif chunk_type == b"PLTE":
            palette = chunk_data
        elif chunk_type == b"tRNS":
            trns = chunk_data
        elif chunk_type == b"IDAT":
            idat_chunks.append(chunk_data)
        elif chunk_type == b"IEND":
            break

    if width <= 0 or height <= 0:
        raise ParityError(f"missing IHDR dimensions in {path}")
    if bit_depth != 8 or interlace != 0:
        raise ParityError(
            f"pure-Python PNG decoder requires 8-bit non-interlaced PNG (install Pillow for {path})"
        )

    channels_by_type = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}
    if color_type not in channels_by_type:
        raise ParityError(f"unsupported PNG color_type={color_type} in {path}")
    bpp = channels_by_type[color_type]
    stride = width * bpp
    raw = zlib.decompress(b"".join(idat_chunks))
    expected_len = height * (stride + 1)
    if len(raw) < expected_len:
        raise ParityError(f"truncated PNG scanlines in {path}")

    recon = bytearray(height * stride)
    in_off = 0
    for y in range(height):
        filt = raw[in_off]
        in_off += 1
        row_start = y * stride
        prev_start = (y - 1) * stride
        for x in range(stride):
            val = raw[in_off + x]
            a = recon[row_start + x - bpp] if x >= bpp else 0
            b = recon[prev_start + x] if y > 0 else 0
            c = recon[prev_start + x - bpp] if (x >= bpp and y > 0) else 0
            if filt == 0:
                out = val
            elif filt == 1:
                out = (val + a) & 0xFF
            elif filt == 2:
                out = (val + b) & 0xFF
            elif filt == 3:
                out = (val + ((a + b) >> 1)) & 0xFF
            elif filt == 4:
                out = (val + _paeth_predictor(a, b, c)) & 0xFF
            else:
                raise ParityError(f"unsupported PNG filter={filt} in {path}")
            recon[row_start + x] = out
        in_off += stride

    rgba = bytearray(width * height * 4)
    if color_type == 6:
        rgba[:] = recon
    elif color_type == 2:
        for i in range(width * height):
            src = i * 3
            dst = i * 4
            rgba[dst] = recon[src]
            rgba[dst + 1] = recon[src + 1]
            rgba[dst + 2] = recon[src + 2]
            rgba[dst + 3] = 255
    elif color_type == 0:
        for i in range(width * height):
            g = recon[i]
            dst = i * 4
            rgba[dst] = g
            rgba[dst + 1] = g
            rgba[dst + 2] = g
            rgba[dst + 3] = 255
    elif color_type == 4:
        for i in range(width * height):
            g = recon[i * 2]
            a = recon[i * 2 + 1]
            dst = i * 4
            rgba[dst] = g
            rgba[dst + 1] = g
            rgba[dst + 2] = g
            rgba[dst + 3] = a
    elif color_type == 3:
        if palette is None:
            raise ParityError(f"indexed PNG missing PLTE chunk: {path}")
        for i in range(width * height):
            idx = recon[i]
            p_off = idx * 3
            dst = i * 4
            rgba[dst] = palette[p_off] if p_off + 2 < len(palette) else 0
            rgba[dst + 1] = palette[p_off + 1] if p_off + 2 < len(palette) else 0
            rgba[dst + 2] = palette[p_off + 2] if p_off + 2 < len(palette) else 0
            rgba[dst + 3] = trns[idx] if (trns is not None and idx < len(trns)) else 255
    return width, height, rgba


def resize_rgba_bilinear(
    src_w: int, src_h: int, src: bytearray, dst_w: int, dst_h: int
) -> bytearray:
    """Bilinearly resample an RGBA buffer to `(dst_w, dst_h)` for cross-DPI parity comparison."""
    if src_w == dst_w and src_h == dst_h:
        return src
    out = bytearray(dst_w * dst_h * 4)
    scale_x = src_w / float(dst_w)
    scale_y = src_h / float(dst_h)
    for y in range(dst_h):
        fy = (y + 0.5) * scale_y - 0.5
        y0 = max(0, min(src_h - 1, int(math.floor(fy))))
        y1 = max(0, min(src_h - 1, y0 + 1))
        wy = max(0.0, min(1.0, fy - y0))
        row0 = y0 * src_w * 4
        row1 = y1 * src_w * 4
        for x in range(dst_w):
            fx = (x + 0.5) * scale_x - 0.5
            x0 = max(0, min(src_w - 1, int(math.floor(fx))))
            x1 = max(0, min(src_w - 1, x0 + 1))
            wx = max(0.0, min(1.0, fx - x0))
            o00 = row0 + x0 * 4
            o10 = row0 + x1 * 4
            o01 = row1 + x0 * 4
            o11 = row1 + x1 * 4
            dst_off = (y * dst_w + x) * 4
            for ch in range(4):
                top = src[o00 + ch] * (1.0 - wx) + src[o10 + ch] * wx
                bot = src[o01 + ch] * (1.0 - wx) + src[o11 + ch] * wx
                out[dst_off + ch] = int(round(top * (1.0 - wy) + bot * wy)) & 0xFF
    return out


def compute_parity_metrics(
    ref_path: Path, cand_path: Path, diff_tolerance: int = 2
) -> Dict[str, object]:
    """Compute exact PSNR (dB), windowed 8x8 SSIM, MAE, and max per-channel delta."""
    ref_w, ref_h, ref_rgba = decode_png_rgba(ref_path)
    cand_w, cand_h, cand_rgba = decode_png_rgba(cand_path)
    resampled = (cand_w != ref_w) or (cand_h != ref_h)
    if resampled:
        cand_rgba = resize_rgba_bilinear(cand_w, cand_h, cand_rgba, ref_w, ref_h)

    pixel_count = ref_w * ref_h
    if pixel_count == 0:
        raise ParityError("cannot compare empty 0x0 image")

    sq_err_sum = 0.0
    abs_err_sum = 0.0
    max_channel_diff = 0
    diff_pixels = 0

    ref_luma = [0.0] * pixel_count
    cand_luma = [0.0] * pixel_count

    for idx in range(pixel_count):
        off = idx * 4
        dr = abs(ref_rgba[off] - cand_rgba[off])
        dg = abs(ref_rgba[off + 1] - cand_rgba[off + 1])
        db = abs(ref_rgba[off + 2] - cand_rgba[off + 2])
        sq_err_sum += float(dr * dr + dg * dg + db * db)
        abs_err_sum += float(dr + dg + db)
        local_max = max(dr, dg, db)
        if local_max > max_channel_diff:
            max_channel_diff = local_max
        if local_max > diff_tolerance:
            diff_pixels += 1
        ref_luma[idx] = (
            0.2126 * ref_rgba[off]
            + 0.7152 * ref_rgba[off + 1]
            + 0.0722 * ref_rgba[off + 2]
        )
        cand_luma[idx] = (
            0.2126 * cand_rgba[off]
            + 0.7152 * cand_rgba[off + 1]
            + 0.0722 * cand_rgba[off + 2]
        )

    mse = sq_err_sum / float(pixel_count * 3)
    mae = abs_err_sum / float(pixel_count * 3)
    psnr_db = float("inf") if mse <= 1e-12 else 10.0 * math.log10((255.0 * 255.0) / mse)

    c1 = (0.01 * 255.0) ** 2
    c2 = (0.03 * 255.0) ** 2
    block = 8
    ssim_acc = 0.0
    ssim_blocks = 0
    for by in range(0, ref_h, block):
        bh = min(block, ref_h - by)
        for bx in range(0, ref_w, block):
            bw = min(block, ref_w - bx)
            n = bw * bh
            if n == 0:
                continue
            sum_x = 0.0
            sum_y = 0.0
            for y in range(by, by + bh):
                row = y * ref_w + bx
                for x in range(bw):
                    sum_x += ref_luma[row + x]
                    sum_y += cand_luma[row + x]
            mu_x = sum_x / n
            mu_y = sum_y / n
            var_x = 0.0
            var_y = 0.0
            cov_xy = 0.0
            for y in range(by, by + bh):
                row = y * ref_w + bx
                for x in range(bw):
                    dx = ref_luma[row + x] - mu_x
                    dy = cand_luma[row + x] - mu_y
                    var_x += dx * dx
                    var_y += dy * dy
                    cov_xy += dx * dy
            denom_n = float(max(1, n - 1))
            var_x /= denom_n
            var_y /= denom_n
            cov_xy /= denom_n
            num = (2.0 * mu_x * mu_y + c1) * (2.0 * cov_xy + c2)
            den = (mu_x * mu_x + mu_y * mu_y + c1) * (var_x + var_y + c2)
            ssim_acc += num / den if den > 0.0 else 1.0
            ssim_blocks += 1

    ssim = ssim_acc / float(max(1, ssim_blocks))
    return {
        "reference_dims": [ref_w, ref_h],
        "candidate_dims": [cand_w, cand_h],
        "resampled": resampled,
        "psnr_db": round(psnr_db, 4) if math.isfinite(psnr_db) else "inf",
        "psnr_numeric": 999.0 if not math.isfinite(psnr_db) else psnr_db,
        "ssim": round(ssim, 6),
        "mae": round(mae, 4),
        "max_channel_diff": max_channel_diff,
        "diff_pixel_ratio": round(diff_pixels / float(pixel_count), 6),
    }


def _run_cmd(
    cmd: Sequence[str],
    timeout: int = DEFAULT_TIMEOUT_SECS,
    env: Optional[Dict[str, str]] = None,
) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        list(cmd),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=timeout,
        env=env,
        check=False,
    )


def _locate_png_in_dir(directory: Path, route_slug: str) -> Optional[Path]:
    if not directory.is_dir():
        return None
    direct = directory / f"{route_slug}.png"
    if direct.is_file():
        return direct
    pngs = sorted(directory.glob("*.png"))
    return pngs[0] if pngs else None


def capture_platform_screenshot(
    platform: str,
    out_png: Path,
    args: argparse.Namespace,
) -> Tuple[str, str]:
    """Capture a real screenshot for `platform`. Returns `(status, detail)` where status is `captured` or `skipped`."""
    out_png.parent.mkdir(parents=True, exist_ok=True)
    if platform in ("macos-metal", "macos-software"):
        if sys.platform != "darwin":
            return "skipped", f"{platform} requires macOS host"
        bin_path = Path(args.macos_bin)
        if not bin_path.is_file():
            return "skipped", f"macOS binary not found at {bin_path} (pass --macos-bin)"
        mode_flag = "--hardware" if platform == "macos-metal" else "--software"
        shot_dir = out_png.parent / f"_{platform}_raw"
        shot_dir.mkdir(parents=True, exist_ok=True)
        env = dict(os.environ)
        env["EUV_SCREENSHOT_DIR"] = str(shot_dir)
        env["EUV_CAPTURE_ROUTE"] = args.route
        proc = _run_cmd(
            [str(bin_path), mode_flag, "--screenshot-dir", str(shot_dir)],
            timeout=args.timeout,
            env=env,
        )
        found = _locate_png_in_dir(shot_dir, args.route.strip("/") or "overview")
        if proc.returncode != 0 or found is None:
            err = proc.stderr.decode("utf-8", errors="replace").strip()
            raise ParityError(f"{platform} capture failed (rc={proc.returncode}): {err}")
        shutil.copyfile(found, out_png)
        return "captured", f"captured via {bin_path.name} {mode_flag}"

    if platform == "web":
        if not args.web_url:
            return "skipped", "pass --web-url http://127.0.0.1:<port> for Web Playwright capture"
        py_script = (
            "from playwright.sync_api import sync_playwright\n"
            "import sys\n"
            "url, dst = sys.argv[1], sys.argv[2]\n"
            "with sync_playwright() as p:\n"
            "    browser = p.chromium.launch(headless=True)\n"
            "    page = browser.new_page(viewport={'width': 1280, 'height': 800})\n"
            "    page.goto(url, wait_until='networkidle')\n"
            "    page.wait_for_timeout(1200)\n"
            "    page.screenshot(path=dst, full_page=False)\n"
            "    browser.close()\n"
        )
        proc = _run_cmd([sys.executable, "-c", py_script, args.web_url, str(out_png)], timeout=args.timeout)
        if proc.returncode == 0 and out_png.is_file():
            return "captured", f"captured Playwright Chromium from {args.web_url}"
        npx = shutil.which("npx")
        if npx is None:
            return "skipped", "Playwright Python/npx unavailable on PATH"
        proc2 = _run_cmd(
            [npx, "--yes", "playwright", "screenshot", "--viewport-size=1280,800", args.web_url, str(out_png)],
            timeout=args.timeout,
        )
        if proc2.returncode != 0 or not out_png.is_file():
            err = proc2.stderr.decode("utf-8", errors="replace").strip()
            raise ParityError(f"web Playwright screenshot failed: {err}")
        return "captured", f"captured via npx playwright from {args.web_url}"

    if platform == "ios-sim":
        xcrun = shutil.which("xcrun")
        if xcrun is None:
            return "skipped", "xcrun not available (requires macOS with Xcode)"
        probe = _run_cmd([xcrun, "simctl", "list", "devices", "booted"], timeout=15)
        if probe.returncode != 0 or b"(Booted)" not in probe.stdout:
            return "skipped", "no booted iOS Simulator detected"
        proc = _run_cmd(
            [xcrun, "simctl", "io", "booted", "screenshot", "--type=png", str(out_png)],
            timeout=args.timeout,
        )
        if proc.returncode != 0 or not out_png.is_file():
            err = proc.stderr.decode("utf-8", errors="replace").strip()
            raise ParityError(f"iOS Simulator screenshot failed: {err}")
        return "captured", "captured from booted iOS Simulator via xcrun simctl io"

    if platform == "android-emu":
        adb = shutil.which("adb")
        if adb is None:
            return "skipped", "adb not found on PATH"
        probe = _run_cmd([adb, "devices"], timeout=15)
        lines = [
            ln.strip()
            for ln in probe.stdout.decode("utf-8", errors="replace").splitlines()[1:]
            if ln.strip().endswith("\tdevice")
        ]
        if not lines:
            return "skipped", "no running Android Emulator or device detected"
        serial = lines[0].split("\t")[0]
        proc = _run_cmd([adb, "-s", serial, "exec-out", "screencap", "-p"], timeout=args.timeout)
        if proc.returncode != 0 or not proc.stdout.startswith(PNG_SIGNATURE):
            err = proc.stderr.decode("utf-8", errors="replace").strip()
            raise ParityError(f"Android screencap failed on {serial}: {err}")
        out_png.write_bytes(proc.stdout)
        return "captured", f"captured via adb screencap from {serial}"

    if platform == "linux-docker":
        docker = shutil.which("docker")
        if docker is None:
            return "skipped", "docker not found on PATH"
        probe = _run_cmd([docker, "info"], timeout=15)
        if probe.returncode != 0:
            return "skipped", "Docker daemon not running"
        if not args.linux_docker_cmd:
            return (
                "skipped",
                "pass --linux-docker-cmd '<shell cmd writing /out/linux-docker.png>' to run container capture",
            )
        proc = _run_cmd(
            [
                docker,
                "run",
                "--rm",
                "-v",
                f"{out_png.parent.resolve()}:/out",
                args.linux_docker_image,
                "sh",
                "-lc",
                args.linux_docker_cmd,
            ],
            timeout=args.timeout,
        )
        if proc.returncode != 0 or not out_png.is_file():
            err = proc.stderr.decode("utf-8", errors="replace").strip()
            raise ParityError(f"Linux Docker capture failed (rc={proc.returncode}): {err}")
        return "captured", f"captured inside {args.linux_docker_image}"

    raise ParityError(f"unsupported platform: {platform}")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description=(
            "Capture real screenshots across macOS Metal, macOS Software, Web Playwright, "
            "iOS Simulator, Android Emulator, and Linux Docker and compute PSNR/SSIM/max-channel-diff parity."
        )
    )
    parser.add_argument(
        "--platforms",
        default=",".join(SUPPORTED_PLATFORMS),
        help=f"Comma-separated target platforms (default: {','.join(SUPPORTED_PLATFORMS)})",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path("target/cross_platform_parity"),
        help="Directory where captured PNG screenshots and parity reports are stored",
    )
    parser.add_argument(
        "--reference",
        default="macos-metal",
        help="Reference platform name or explicit path to a baseline PNG file",
    )
    parser.add_argument(
        "--route",
        default=None,
        help="Showcase route slug to capture (defaults to /game3d for game3d captures, otherwise /)",
    )
    parser.add_argument(
        "--macos-bin",
        default="target/release/euv-showcase",
        help="Path to built native macOS euv-showcase binary",
    )
    parser.add_argument(
        "--web-url",
        default="",
        help="Running Web showcase URL for Playwright Chromium capture",
    )
    parser.add_argument(
        "--linux-docker-image",
        default="rust:1.85-slim",
        help="Docker image used for Linux software-render screenshot capture",
    )
    parser.add_argument(
        "--linux-docker-cmd",
        default="",
        help="Shell command executed inside Linux Docker container to emit /out/linux-docker.png",
    )
    parser.add_argument(
        "--compare-only",
        action="store_true",
        help="Skip live capture and compare existing <platform>.png files in --out-dir",
    )
    parser.add_argument(
        "--psnr-min",
        type=float,
        default=DEFAULT_PSNR_MIN,
        help=f"Minimum acceptable PSNR in dB (default: {DEFAULT_PSNR_MIN})",
    )
    parser.add_argument(
        "--ssim-min",
        type=float,
        default=DEFAULT_SSIM_MIN,
        help=f"Minimum acceptable SSIM in [0, 1] (default: {DEFAULT_SSIM_MIN})",
    )
    parser.add_argument(
        "--max-channel-diff",
        type=int,
        default=DEFAULT_MAX_CHANNEL_DIFF,
        help=f"Maximum acceptable per-channel RGB delta 0..255 (default: {DEFAULT_MAX_CHANNEL_DIFF})",
    )
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Fail if any requested platform is skipped or unavailable",
    )
    parser.add_argument(
        "--timeout",
        type=int,
        default=DEFAULT_TIMEOUT_SECS,
        help=f"Per-platform capture timeout in seconds (default: {DEFAULT_TIMEOUT_SECS})",
    )
    parser.add_argument(
        "--json-report",
        type=Path,
        default=None,
        help="Optional explicit path to write the JSON parity report",
    )
    return parser


def run_harness(argv: Optional[Sequence[str]] = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    platforms = [p.strip() for p in args.platforms.split(",") if p.strip()]
    for plat in platforms:
        if plat not in SUPPORTED_PLATFORMS:
            parser.error(f"unknown platform '{plat}' (choose from {', '.join(SUPPORTED_PLATFORMS)})")

    if args.route is None:
        ref_lower = str(args.reference).lower()
        out_lower = str(args.out_dir).lower()
        if "game3d" in ref_lower or "game3d" in out_lower:
            args.route = "/game3d"
        else:
            args.route = "/"
    else:
        cleaned_route = str(args.route).strip()
        args.route = cleaned_route if cleaned_route.startswith("/") else f"/{cleaned_route}"

    args.out_dir.mkdir(parents=True, exist_ok=True)
    artifacts: Dict[str, Dict[str, object]] = {}
    hard_failures: List[str] = []

    for plat in platforms:
        png_path = args.out_dir / f"{plat}.png"
        if args.compare_only:
            if png_path.is_file():
                artifacts[plat] = {
                    "status": "captured",
                    "path": str(png_path),
                    "sha256": sha256_file(png_path),
                    "detail": "pre-existing PNG loaded (--compare-only)",
                }
            else:
                artifacts[plat] = {
                    "status": "skipped",
                    "path": str(png_path),
                    "detail": f"missing {png_path}",
                }
                if args.strict:
                    hard_failures.append(f"{plat}: missing {png_path}")
            continue

        try:
            status, detail = capture_platform_screenshot(plat, png_path, args)
            entry: Dict[str, object] = {
                "status": status,
                "path": str(png_path),
                "detail": detail,
            }
            if status == "captured" and png_path.is_file():
                entry["sha256"] = sha256_file(png_path)
            elif args.strict:
                hard_failures.append(f"{plat}: {detail}")
            artifacts[plat] = entry
        except ParityError as exc:
            artifacts[plat] = {"status": "error", "path": str(png_path), "detail": str(exc)}
            hard_failures.append(f"{plat}: {exc}")

    ref_candidate = Path(args.reference)
    ref_path: Optional[Path] = None
    ref_label = args.reference
    if ref_candidate.is_file():
        ref_path = ref_candidate
    elif args.reference in artifacts and artifacts[args.reference].get("status") == "captured":
        ref_path = Path(str(artifacts[args.reference]["path"]))
    else:
        for plat in platforms:
            if artifacts[plat].get("status") == "captured":
                ref_path = Path(str(artifacts[plat]["path"]))
                ref_label = plat
                break

    comparisons: Dict[str, Dict[str, object]] = {}
    if ref_path is not None and ref_path.is_file():
        for plat in platforms:
            entry = artifacts[plat]
            if entry.get("status") != "captured":
                continue
            cand_path = Path(str(entry["path"]))
            if cand_path.resolve() == ref_path.resolve():
                comparisons[plat] = {
                    "reference": True,
                    "passed": True,
                    "psnr_db": "inf",
                    "ssim": 1.0,
                    "mae": 0.0,
                    "max_channel_diff": 0,
                    "diff_pixel_ratio": 0.0,
                }
                continue
            metrics = compute_parity_metrics(ref_path, cand_path)
            psnr_ok = float(metrics["psnr_numeric"]) >= args.psnr_min
            ssim_ok = float(metrics["ssim"]) >= args.ssim_min
            diff_ok = int(metrics["max_channel_diff"]) <= args.max_channel_diff
            passed = psnr_ok and ssim_ok and diff_ok
            metrics["passed"] = passed
            metrics["reference"] = False
            comparisons[plat] = metrics
            if not passed:
                hard_failures.append(
                    f"{plat} vs {ref_label}: PSNR={metrics['psnr_db']} (min {args.psnr_min}), "
                    f"SSIM={metrics['ssim']} (min {args.ssim_min}), "
                    f"max_diff={metrics['max_channel_diff']} (max {args.max_channel_diff})"
                )
    elif args.strict:
        hard_failures.append("no captured reference screenshot available for parity comparison")

    report = {
        "route": args.route,
        "reference": ref_label,
        "reference_path": str(ref_path) if ref_path is not None else None,
        "thresholds": {
            "psnr_min_db": args.psnr_min,
            "ssim_min": args.ssim_min,
            "max_channel_diff": args.max_channel_diff,
        },
        "platforms": artifacts,
        "comparisons": comparisons,
        "passed": len(hard_failures) == 0,
        "failures": hard_failures,
    }

    report_path = args.json_report or (args.out_dir / "parity_report.json")
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    print(f"[euv-parity] reference={ref_label} report={report_path}")
    for plat in platforms:
        status = artifacts[plat]["status"]
        comp = comparisons.get(plat)
        if comp:
            verdict = "PASS" if comp["passed"] else "FAIL"
            print(
                f"  - {plat:15s} [{verdict}] PSNR={comp['psnr_db']} dB "
                f"SSIM={comp['ssim']} MAE={comp['mae']} max_diff={comp['max_channel_diff']}"
            )
        else:
            print(f"  - {plat:15s} [{str(status).upper()}] {artifacts[plat]['detail']}")

    return 0 if not hard_failures else 1


def main() -> None:
    sys.exit(run_harness())


if __name__ == "__main__":
    main()
