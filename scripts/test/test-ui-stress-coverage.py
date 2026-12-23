#!/usr/bin/env python3
"""Verify 100% of renderable Euv* UI components are covered by euv-performance stress tests.

Scans every public `Euv*` component struct in `ui/src/component/` (and `ui/src/router/`)
that exposes a `pub fn render` or `pub fn mount_with` widget entrypoint, and asserts that
every single widget is instantiated inside `performance/src/` stress/benchmark harnesses.
"""

from __future__ import annotations

import pathlib
import re
import sys

REPO_ROOT: pathlib.Path = pathlib.Path(__file__).resolve().parents[2]
COMPONENT_ROOTS: tuple[pathlib.Path, ...] = (
    REPO_ROOT / "ui" / "src" / "component",
    REPO_ROOT / "ui" / "src" / "router",
)
PERF_SRC_ROOT: pathlib.Path = REPO_ROOT / "performance" / "src"

STRUCT_RE = re.compile(r"^pub struct (Euv[A-Za-z0-9_]+)\b", re.MULTILINE)
IMPL_WIDGET_RE = re.compile(
    r"impl(?:<[^>]*>)?\s+(Euv[A-Za-z0-9_]+)(?:<[^>]*>)?\s*(?:where[^{]*)?\{",
    re.MULTILINE,
)
RENDER_OR_MOUNT_RE = re.compile(r"\bpub fn (?:render|mount_with)\s*(?:<[^>]*>)?\s*\(")
# Router helpers that mount widgets via EuvRouter factory methods (`router.outlet(...)` / `router.link(...)`).
ROUTER_FACTORY_USAGE: dict[str, tuple[str, ...]] = {
    "EuvRouterOutlet": ("EuvRouterOutlet", ".outlet("),
    "EuvLink": ("EuvLink", ".link("),
}


def discover_renderable_widgets() -> set[str]:
    """Return every public `Euv*` struct whose module defines `pub fn render` or `pub fn mount_with`."""
    declared: dict[pathlib.Path, set[str]] = {}
    for root in COMPONENT_ROOTS:
        if not root.is_dir():
            continue
        for rs_file in sorted(root.rglob("*.rs")):
            text = rs_file.read_text(encoding="utf-8")
            names = set(STRUCT_RE.findall(text))
            if names:
                declared.setdefault(rs_file.parent, set()).update(names)

    renderable: set[str] = set()
    for mod_dir, struct_names in declared.items():
        combined_impl = []
        for rs_file in sorted(mod_dir.glob("*.rs")):
            combined_impl.append(rs_file.read_text(encoding="utf-8"))
        blob = "\n".join(combined_impl)
        # Match every `impl EuvFoo { ... }` block and check whether it defines `pub fn render` or `pub fn mount_with`.
        for match in IMPL_WIDGET_RE.finditer(blob):
            name = match.group(1)
            if name not in struct_names:
                continue
            start = match.end()
            depth = 1
            pos = start
            n = len(blob)
            while pos < n and depth > 0:
                ch = blob[pos]
                if ch == "{":
                    depth += 1
                elif ch == "}":
                    depth -= 1
                pos += 1
            body = blob[start : pos - 1]
            if RENDER_OR_MOUNT_RE.search(body):
                renderable.add(name)
    return renderable


def collect_perf_source_text() -> str:
    """Concatenate all Rust sources under `performance/src/`."""
    chunks: list[str] = []
    for rs_file in sorted(PERF_SRC_ROOT.rglob("*.rs")):
        chunks.append(rs_file.read_text(encoding="utf-8"))
    return "\n".join(chunks)


def main() -> int:
    widgets = discover_renderable_widgets()
    if len(widgets) < 150:
        sys.stderr.write(
            f"FAIL: expected >=150 renderable Euv* UI widgets, discovered only {len(widgets)}\n"
        )
        return 1
    perf_text = collect_perf_source_text()
    missing: list[str] = []
    for widget in sorted(widgets):
        patterns = ROUTER_FACTORY_USAGE.get(widget, (widget,))
        matched = False
        for pat in patterns:
            if pat.startswith("."):
                if pat in perf_text:
                    matched = True
                    break
            elif re.search(rf"(?<![A-Za-z0-9_]){re.escape(pat)}", perf_text):
                matched = True
                break
        if not matched:
            missing.append(widget)
    if missing:
        sys.stderr.write(
            f"FAIL: {len(missing)}/{len(widgets)} renderable Euv* UI components are NOT covered by euv-performance stress tests:\n"
        )
        for name in missing:
            sys.stderr.write(f"  - {name}\n")
        return 1
    print(f"test-ui-stress-coverage.py: PASS ({len(widgets)}/{len(widgets)} Euv* UI components covered)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
