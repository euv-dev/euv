#!/usr/bin/env python3
"""Local-vs-CI parity guards preventing Ubuntu Linux x86_64 CI regressions on non-Linux hosts.

Enforces three deterministic checks that complement cross-target `cargo check --tests`:
1. `headless-linux-tests`: Rejects unguarded `.create_window(` calls inside
   `#[cfg(target_os = "linux")]` test functions unless guarded by `$DISPLAY` /
   `$WAYLAND_DISPLAY` detection or using a headless/synthetic platform.
2. `simd-parity`: Ensures `core/src/game/engine3d/{renderer,tsr}/impl.rs` never adds
   ARM64-only `#[cfg(target_arch = "aarch64")]` SIMD kernels without matching
   `#[cfg(target_arch = "x86_64")]` SSE2/SIMD parity.
3. `cross-os-coverage`: On non-Linux hosts (e.g. macOS), guards against Linux-only
   incremental coverage drift by requiring matching `#[cfg(target_os = "linux")]`
   tests whenever non-trivial logic is added under `core/src/platform/linux/` and
   enforcing a conservative projected Linux CI incremental line coverage floor.
"""

from __future__ import annotations

import argparse
from pathlib import Path
import re
import subprocess
import sys
import json
from typing import Any


LINUX_CFG_RE = re.compile(r'#\s*\[\s*cfg\s*\([^]]*target_os\s*=\s*"linux"[^]]*\)\s*\]')
AARCH64_CFG_RE = re.compile(r'#\s*\[\s*cfg\s*\([^]]*target_arch\s*=\s*"aarch64"[^]]*\)\s*\]')
X86_64_CFG_RE = re.compile(r'#\s*\[\s*cfg\s*\([^]]*target_arch\s*=\s*"x86_64"[^]]*\)\s*\]')
FN_DECL_RE = re.compile(r"\b(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:const\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)\b")
CREATE_WINDOW_RE = re.compile(r"([A-Za-z0-9_.)\]]+)\s*\.\s*create_window\s*\(")
DISPLAY_GUARD_RE = re.compile(r'DISPLAY|WAYLAND_DISPLAY|has_display|headless_display')
HEADLESS_RECEIVER_RE = re.compile(r"(?:headless|mock|stub|fake|dummy)", re.IGNORECASE)


def run_git(repo: Path, args: list[str]) -> str:
    proc = subprocess.run(
        ["git", "-C", str(repo), *args],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        return ""
    return proc.stdout


def strip_line_comment(line: str) -> str:
    in_str = False
    escaped = False
    for idx, ch in enumerate(line):
        if escaped:
            escaped = False
            continue
        if ch == "\\" and in_str:
            escaped = True
            continue
        if ch == '"':
            in_str = not in_str
            continue
        if not in_str and ch == "/" and idx + 1 < len(line) and line[idx + 1] == "/":
            return line[:idx]
    return line


def brace_delta(line: str) -> int:
    code = strip_line_comment(line)
    in_str = False
    escaped = False
    delta = 0
    for ch in code:
        if escaped:
            escaped = False
            continue
        if ch == "\\" and in_str:
            escaped = True
            continue
        if ch == '"':
            in_str = not in_str
            continue
        if not in_str:
            if ch == "{":
                delta += 1
            elif ch == "}":
                delta -= 1
    return delta


def check_headless_linux_tests(repo: Path) -> list[str]:
    """Reject unguarded `.create_window(` calls inside `#[cfg(target_os = "linux")]` test fns."""
    violations: list[str] = []
    test_files: list[Path] = []
    for path in sorted(repo.glob("*/tests/**/*.rs")):
        if "target" in path.parts:
            continue
        test_files.append(path)
    for path in sorted(repo.glob("tests/**/*.rs")):
        if "target" in path.parts:
            continue
        test_files.append(path)

    for path in test_files:
        text = path.read_text(encoding="utf-8", errors="replace")
        if 'target_os = "linux"' not in text or "create_window(" not in text:
            continue
        lines = text.splitlines()
        rel = path.relative_to(repo).as_posix()

        i = 0
        while i < len(lines):
            if not LINUX_CFG_RE.search(lines[i]):
                i += 1
                continue

            # Walk subsequent attributes/blanks to find the item this #[cfg(target_os = "linux")] guards.
            j = i + 1
            while j < len(lines):
                stripped = lines[j].strip()
                if not stripped or stripped.startswith("#[") or stripped.startswith("//"):
                    j += 1
                    continue
                break
            if j >= len(lines):
                break

            # Collect the full brace-balanced block of this guarded item (fn or mod).
            block_start = j
            depth = 0
            saw_open = False
            k = j
            while k < len(lines):
                d = brace_delta(lines[k])
                if "{" in strip_line_comment(lines[k]):
                    saw_open = True
                depth += d
                if saw_open and depth <= 0:
                    break
                if not saw_open and ";" in strip_line_comment(lines[k]):
                    break
                k += 1

            block_lines = lines[block_start : min(k + 1, len(lines))]
            header_line = strip_line_comment(block_lines[0])
            if re.search(r"\bmod\s+[A-Za-z0-9_]+", header_line):
                # Check each fn inside the #[cfg(target_os = "linux")] mod independently.
                m_idx = 1
                while m_idx < len(block_lines):
                    if FN_DECL_RE.search(strip_line_comment(block_lines[m_idx])):
                        fn_start = m_idx
                        fn_depth = 0
                        fn_open = False
                        fn_end = m_idx
                        while fn_end < len(block_lines):
                            if "{" in strip_line_comment(block_lines[fn_end]):
                                fn_open = True
                            fn_depth += brace_delta(block_lines[fn_end])
                            if fn_open and fn_depth <= 0:
                                break
                            fn_end += 1
                        fn_slice = block_lines[fn_start : min(fn_end + 1, len(block_lines))]
                        if not DISPLAY_GUARD_RE.search("\n".join(fn_slice)):
                            for fn_off, raw_line in enumerate(fn_slice):
                                for match in CREATE_WINDOW_RE.finditer(strip_line_comment(raw_line)):
                                    receiver = match.group(1).strip()
                                    if HEADLESS_RECEIVER_RE.search(receiver):
                                        continue
                                    lineno = block_start + fn_start + fn_off + 1
                                    violations.append(
                                        f"{rel}:{lineno}: unguarded `{receiver}.create_window(...)` inside "
                                        "`#[cfg(target_os = \"linux\")]` test fails on headless Ubuntu CI "
                                        "without $DISPLAY/$WAYLAND_DISPLAY — use a synthetic LinuxWindowRecord "
                                        "or guard with DISPLAY/WAYLAND_DISPLAY check"
                                    )
                        m_idx = max(fn_end + 1, m_idx + 1)
                    else:
                        m_idx += 1
            else:
                block_text = "\n".join(block_lines)
                if not DISPLAY_GUARD_RE.search(block_text):
                    for offset, raw_line in enumerate(block_lines):
                        code_line = strip_line_comment(raw_line)
                        for match in CREATE_WINDOW_RE.finditer(code_line):
                            receiver = match.group(1).strip()
                            if HEADLESS_RECEIVER_RE.search(receiver):
                                continue
                            lineno = block_start + offset + 1
                            violations.append(
                                f"{rel}:{lineno}: unguarded `{receiver}.create_window(...)` inside "
                                "`#[cfg(target_os = \"linux\")]` test fails on headless Ubuntu CI "
                                "without $DISPLAY/$WAYLAND_DISPLAY — use a synthetic LinuxWindowRecord "
                                "or guard with DISPLAY/WAYLAND_DISPLAY check"
                            )
            i = max(k + 1, i + 1)

    return violations


def parse_added_lines_by_file(diff_text: str) -> dict[str, list[tuple[int, str]]]:
    """Return `{rel_path: [(1-based line_no, added_content), ...]}` from unified `-U0` diff."""
    added: dict[str, list[tuple[int, str]]] = {}
    cur_file: str | None = None
    cur_line = 0
    for raw in diff_text.splitlines():
        if raw.startswith("+++ b/"):
            cur_file = raw[6:]
            added.setdefault(cur_file, [])
        elif raw.startswith("@@ ") and cur_file is not None:
            m = re.search(r"\+(\d+)(?:,(\d+))?", raw)
            cur_line = int(m.group(1)) if m else 0
        elif raw.startswith("+") and not raw.startswith("+++") and cur_file is not None:
            added[cur_file].append((cur_line, raw[1:]))
            cur_line += 1
    return added


def is_executable_rust_line(line: str) -> bool:
    s = line.strip()
    if not s or s.startswith("//") or s.startswith("/*") or s.startswith("*"):
        return False
    if s.startswith("#[") or s.startswith("use ") or s.startswith("pub use "):
        return False
    if s in {"{", "}", "};", "},", "),", ");", "(", ")", "[", "]", "];", "else {"}:
        return False
    return True


def check_simd_parity(repo: Path, base_ref: str | None, staged: bool) -> list[str]:
    """Verify x86_64 SSE2 parity exists alongside aarch64 NEON kernels in engine3d/{renderer,tsr}."""
    violations: list[str] = []
    target_paths = [
        "core/src/game/engine3d/renderer/impl.rs",
        "core/src/game/engine3d/tsr/impl.rs",
    ]
    existing_targets = [p for p in target_paths if (repo / p).is_file()]
    if not existing_targets:
        return violations

    for rel in existing_targets:
        text = (repo / rel).read_text(encoding="utf-8", errors="replace")
        a64_count = len(AARCH64_CFG_RE.findall(text))
        x64_count = len(X86_64_CFG_RE.findall(text))
        if a64_count > 0 and x64_count == 0:
            violations.append(
                f"{rel}: defines {a64_count} `#[cfg(target_arch = \"aarch64\")]` SIMD block(s) "
                "with 0 `#[cfg(target_arch = \"x86_64\")]` SSE2 counterparts — Ubuntu x86_64 CI "
                "will fall back to scalar and risk exceeding the 50ms perf budget"
            )

    diff_args: list[str] = ["diff", "-U0"]
    if staged:
        diff_args.append("--cached")
    elif base_ref:
        diff_args.append(base_ref)
    diff_args.extend(["--", *existing_targets])
    diff_text = run_git(repo, diff_args)
    if not diff_text:
        return violations

    added_by_file = parse_added_lines_by_file(diff_text)
    for rel, entries in added_by_file.items():
        if not entries:
            continue
        added_lines = [content for _, content in entries]
        added_a64_fns = 0
        added_x64_cfgs = 0
        for idx, line in enumerate(added_lines):
            if X86_64_CFG_RE.search(line):
                added_x64_cfgs += 1
            if AARCH64_CFG_RE.search(line):
                window = "\n".join(added_lines[idx : min(len(added_lines), idx + 6)])
                if FN_DECL_RE.search(window):
                    added_a64_fns += 1
        if added_a64_fns > 0 and added_x64_cfgs == 0:
            violations.append(
                f"{rel}: diff adds {added_a64_fns} new `#[cfg(target_arch = \"aarch64\")]` SIMD "
                "function(s) without any matching `#[cfg(target_arch = \"x86_64\")]` addition — "
                "add x86_64 SSE2 parity so Ubuntu x86_64 CI stays under the 50ms stress budget"
            )

    return violations


def warn_small_incremental_branch_denominator(
    report: dict[str, Any],
    host_os: str,
) -> list[str]:
    """Warn on non-Linux hosts when incremental branches excluding macOS-only files have <= 4 branches and < 100% coverage."""
    inc_branches = report.get("inc_branches")
    if not isinstance(inc_branches, dict):
        return []
    b_cov = int(inc_branches.get("covered", 0))
    b_tot = int(inc_branches.get("total", 0))
    macos_b_cov = 0
    macos_b_tot = 0
    for entry in report.get("files") or []:
        if not isinstance(entry, dict):
            continue
        rel = str(entry.get("path", "")).replace("\\", "/")
        if not rel.startswith("core/src/platform/macos/"):
            continue
        file_inc = entry.get("inc_branches")
        if isinstance(file_inc, dict):
            macos_b_cov += int(file_inc.get("covered", 0))
            macos_b_tot += int(file_inc.get("total", 0))
    non_macos_tot = max(0, b_tot - macos_b_tot)
    non_macos_cov = min(non_macos_tot, max(0, b_cov - macos_b_cov))
    if 0 < non_macos_tot <= 4 and non_macos_cov < non_macos_tot:
        pct = 100.0 * non_macos_cov / non_macos_tot
        return [
            f"tiny non-macOS incremental branch denominator {non_macos_cov}/{non_macos_tot} ({pct:.1f}% < 100.0%) "
            f"on {host_os} (raw {b_cov}/{b_tot}, macOS-only {macos_b_cov}/{macos_b_tot}) — "
            "a single missed branch can drop Ubuntu Linux CI below the 70% incremental branch gate; "
            "cover every new branch before pushing"
        ]
    return []


def check_cross_os_coverage(
    repo: Path,
    base_ref: str | None,
    staged: bool,
    cov_json: Path | None,
    inc_line_threshold: float,
    host_os: str,
) -> list[str]:
    """Guard against Linux-only incremental coverage drift when running locally on non-Linux."""
    violations: list[str] = []
    if host_os.startswith("linux"):
        return violations

    report: dict[str, Any] | None = None
    if cov_json is not None and cov_json.is_file():
        try:
            parsed = json.loads(cov_json.read_text(encoding="utf-8"))
            if isinstance(parsed, dict):
                report = parsed
        except (OSError, json.JSONDecodeError):
            report = None
    if report is not None:
        for warning in warn_small_incremental_branch_denominator(report, host_os):
            print(f"ci-parity-guard: WARNING — {warning}", file=sys.stderr)

    diff_args: list[str] = ["diff", "-U0"]
    if staged and not base_ref:
        diff_args.append("--cached")
    elif base_ref:
        diff_args.append(base_ref)
    diff_args.extend(
        [
            "--",
            "core/src/platform/linux/",
            "core/src/platform/macos/",
            "core/tests/platform/",
        ]
    )
    diff_text = run_git(repo, diff_args)
    if not diff_text:
        return violations

    added_by_file = parse_added_lines_by_file(diff_text)

    linux_logic_added = 0
    for rel, entries in added_by_file.items():
        if not rel.startswith("core/src/platform/linux/"):
            continue
        if rel.endswith(("const.rs", "struct.rs", "enum.rs", "mod.rs", "type.rs", "static.rs")):
            continue
        linux_logic_added += sum(1 for _, content in entries if is_executable_rust_line(content))

    linux_test_added_lines = 0
    has_linux_cfg_in_test_diff = False
    for rel, entries in added_by_file.items():
        if not rel.startswith("core/tests/platform/"):
            continue
        # Detect whether added test lines include #[cfg(target_os = "linux")] or live inside one.
        file_path = repo / rel
        file_lines = (
            file_path.read_text(encoding="utf-8", errors="replace").splitlines()
            if file_path.is_file()
            else []
        )
        for lineno, content in entries:
            if LINUX_CFG_RE.search(content):
                has_linux_cfg_in_test_diff = True
            if is_executable_rust_line(content):
                # Check nearby context above this line for #[cfg(target_os = "linux")]
                ctx_start = max(0, lineno - 80)
                ctx_slice = "\n".join(file_lines[ctx_start:lineno])
                if LINUX_CFG_RE.search(ctx_slice) or "linux" in content.lower():
                    linux_test_added_lines += 1
                    if LINUX_CFG_RE.search(ctx_slice):
                        has_linux_cfg_in_test_diff = True

    if linux_logic_added >= 10 and (not has_linux_cfg_in_test_diff or linux_test_added_lines == 0):
        violations.append(
            f"core/src/platform/linux/: added {linux_logic_added} executable Linux-only line(s) "
            "with 0 matching `#[cfg(target_os = \"linux\")]` test additions in `core/tests/platform/` "
            "— Ubuntu Linux CI measures these lines against the 90% incremental coverage gate"
        )

    if report is None or linux_logic_added == 0:
        return violations

    inc_lines = report.get("inc_lines")
    if not isinstance(inc_lines, dict):
        return violations
    inc_cov = int(inc_lines.get("covered", 0))
    inc_tot = int(inc_lines.get("total", 0))
    if inc_tot <= 0:
        return violations

    # Compute macOS-only incremental covered/total lines that Ubuntu Linux CI will NOT count.
    macos_added_line_nums: dict[str, set[int]] = {}
    for rel, entries in added_by_file.items():
        if rel.startswith("core/src/platform/macos/"):
            macos_added_line_nums[rel] = {ln for ln, content in entries if is_executable_rust_line(content)}

    macos_inc_total = 0
    macos_inc_covered = 0
    files_list = report.get("files") or []
    files_by_path = {
        str(entry.get("path", "")): entry
        for entry in files_list
        if isinstance(entry, dict) and entry.get("path")
    }
    for rel, line_nums in macos_added_line_nums.items():
        fstat = files_by_path.get(rel)
        if not fstat:
            continue
        missed_set = set(int(x) for x in (fstat.get("missed_lines") or []))
        macos_inc_total += len(line_nums)
        macos_inc_covered += sum(1 for ln in line_nums if ln not in missed_set)

    if not has_linux_cfg_in_test_diff or linux_test_added_lines == 0:
        assumed_linux_ratio = 0.0
    elif linux_test_added_lines * 2 >= linux_logic_added:
        assumed_linux_ratio = 0.80
    else:
        assumed_linux_ratio = 0.50

    assumed_linux_covered = int(linux_logic_added * assumed_linux_ratio)
    proj_total = max(0, inc_tot - macos_inc_total) + linux_logic_added
    proj_covered = max(0, inc_cov - macos_inc_covered) + assumed_linux_covered
    proj_pct = (100.0 * proj_covered / proj_total) if proj_total > 0 else 100.0

    if proj_pct < inc_line_threshold:
        mac_pct = 100.0 * inc_cov / inc_tot
        violations.append(
            f"projected Ubuntu Linux CI incremental line coverage {proj_covered}/{proj_total} "
            f"({proj_pct:.2f}% < {inc_line_threshold:.2f}%): local {host_os} measured "
            f"{inc_cov}/{inc_tot} ({mac_pct:.2f}%), minus macOS-only {macos_inc_covered}/{macos_inc_total}, "
            f"plus unmeasured Linux-only {assumed_linux_covered}/{linux_logic_added} "
            f"(assumed {int(assumed_linux_ratio * 100)}% from {linux_test_added_lines} Linux test lines) "
            "— add more unit tests before pushing to avoid Linux CI coverage failure"
        )

    return violations


def main() -> int:
    parser = argparse.ArgumentParser(description="Euv local-vs-CI parity guard.")
    parser.add_argument(
        "--repo",
        type=Path,
        default=Path(__file__).resolve().parents[2],
        help="Repository root directory.",
    )
    parser.add_argument(
        "--check",
        choices=("headless-linux-tests", "simd-parity", "cross-os-coverage", "all"),
        default="all",
        help="Which parity guard(s) to execute.",
    )
    parser.add_argument(
        "--base-ref",
        default=None,
        help="Git base ref for diff comparison (e.g. origin/master).",
    )
    parser.add_argument(
        "--staged",
        action="store_true",
        help="Inspect staged diff for SIMD parity when --base-ref is omitted.",
    )
    parser.add_argument(
        "--cov-json",
        type=Path,
        default=None,
        help="Path to crate coverage JSON report for projected Linux coverage check.",
    )
    parser.add_argument(
        "--inc-line-threshold",
        type=float,
        default=90.0,
        help="Projected incremental line coverage floor (default: 90.0).",
    )
    parser.add_argument(
        "--host-os",
        default=sys.platform,
        help="Override host OS platform string for testing.",
    )
    args = parser.parse_args()
    repo = args.repo.resolve()

    violations: list[str] = []
    if args.check in ("headless-linux-tests", "all"):
        violations.extend(check_headless_linux_tests(repo))
    if args.check in ("simd-parity", "all"):
        violations.extend(check_simd_parity(repo, args.base_ref, args.staged))
    if args.check in ("cross-os-coverage", "all"):
        violations.extend(
            check_cross_os_coverage(
                repo,
                args.base_ref,
                args.staged,
                args.cov_json,
                args.inc_line_threshold,
                args.host_os,
            )
        )

    if violations:
        print("ci-parity-guard: FAILED — local-vs-CI blind-spot violation(s) detected:", file=sys.stderr)
        for item in violations:
            print(f"  - {item}", file=sys.stderr)
        return 1

    print(f"ci-parity-guard ({args.check}): PASS (0 violations)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
