# AGENTS.md — Euv Workspace Engineering & Documentation Governance

Mandatory architectural, macro authoring, UI/layout consistency, semantic naming, CLI formatting/verification, release, and documentation governance rules for all contributors and AI coding agents working in the `euv` repository.

---

## 1. Repository Architecture & Redesign Philosophy

`euv` is a unified Rust 2024 monorepo (`[workspace.package].version` in root `Cargo.toml`) delivering a zero-WebView, zero-VDOM, 13-target native UI framework (Web, Android, iOS, iPadOS, macOS, Windows, Linux, HarmonyOS/OpenHarmony, Wearables, MiniApps, QuickApps, Interactive TUI, and Static/Pipe CLI).

- **Root-Cause Architectural Redesign Over Patchwork**: Never layer incremental workarounds on top of flawed UI, rendering, macro, or API abstractions. When interaction logic, layout stability, or developer ergonomics diverge across themes or platforms, refactor the underlying architecture cleanly to guarantee logical and API consistency.

| Crate             | Path           | Primary Responsibility                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| :---------------- | :------------- | :-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `euv`             | `.` (`src/`)   | Umbrella facade crate re-exporting `euv-core` and `euv-macros` (does NOT re-export `euv-ui`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `euv-core`        | `core/`        | 24B SBO O(1) reactive arena (`.set(...)` / `.set_if_changed(...)`), Taffy-style `SplitLayoutCache` & parent-relative Flexbox/Grid layout with `DirtyRectSet`, SoA `SceneTree` + `request_scroll_into_view`, HiDPI scale-aware OS fonts & `GlyphAtlas`, single-backend lazy renderer with 5-stage `AdaptiveRenderRouter` + `HybridRenderer`, 64B `GpuPrimitiveInstance` uber-shader (WGSL/MSL/GLSL ES 3.0/HLSL + Dual-Kawase `BackdropBlur`), native 240/360/480Hz+ VSync, 6-DOF `DeviceMotionSample`, Beer-Lambert/Snell/Schlick optical PBF fluid engine, 13-axis SAT `OrientedBox3D` + BVH4/BVH8 SIMD 3D engine, GIF89a/MP4 media codecs, proxy-aware Hyperlane dynamic OTA engine, and 13 native platform backends |
| `euv-macros`      | `macros/`      | Zero-cost minimal-codegen single-word procedural macro suite (`view!`, keyless `style!`, `var!`, `state!`, `#[store]`, `watch!`, `computed!`, `#[component]`, `#[event]`, `emit!`, `on!`, `#[euv]`, `#[derive(Props)]`) backed by `NodeInitPatch`, `finish_node_*`, and `StyleApply`                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `euv-ui`          | `ui/`          | Separate adaptive UI component library: 60+ components (`EuvWebViewSheet`, `EuvExternalLink`, `EuvActionRow`, `EuvTabs`, `EuvSegmented`, `EuvButton::small/large`, `I18nCatalog::translate`), color-only 17 Light/Dark themes (34 pairs) unified on `ThemePalette::interaction_colors(InteractionRole, ...)` + 3-layer WCAG contrast, zero-jitter overlay `EuvAppShell` (`SHELL_TOPBAR_CONTROL_HEIGHT = 32.0`, `SIDEBAR_BOTTOM_SPACER_PX = 8.0`), `PageRetention::Freeze` router, `doc_kit`, GFM `EuvMarkdown`, HiDPI `EuvEChart` (20+ series, unclipped rounded borders), and VS Code Eva Light/Dark Bold `EuvCodeBlock`                                                                                             |
| `euv-cli`         | `cli/`         | Developer CLI (`euv doctor`, `euv new`, `euv dev`, `euv build` across 27 targets, `euv docs`, embedded Hyperlane HTTP+SSE + forward/reverse-proxy `euv update` server, parallel `euv fmt` layered on `crate-cli`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `euv-docs`        | `docs/`        | Showcase zero-JS static & EUVZ Brotli-compressed multi-locale WASM (`build_multilocale_wasm_site`, browser `popstate`/`hashchange` history sync) documentation site generator powered by `euv` + `euv-ui`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `euv-automation`  | `automation/`  | Deterministic `UiAutomator`, 9-rule `UiAnomalyAuditor`, all-14-platform `LivePlatformAiSession` & `AiCrossPlatformParityVerifier` (`euv.ai.parity.v1`, `euv://automation/*` URI & JSON protocol), `euv.ui-e2e.v1` recorder/replayer + HTML5 report, and dev-only async `DevAutomationBridge` (`cfg(debug_assertions)`, 0 bytes in release)                                                                                                                                                                                                                                                                                                                                                                            |
| `euv-performance` | `performance/` | Reproducible benchmark suite, counting `#[global_allocator]` (`CountingAllocator`), `--ttff` (`ColdStartTtffReport`), `--stress-matrix` 240/360/480Hz `p99.9` & A/B partial-damage verifier, `--observability-json` `report-v1.schema.json` emitter, and `performance/BENCHMARK_REPORT.md`                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `euv-example`     | `example/`     | Full 23-route modular cross-platform reference showcase (`/settings`, `/water` ultra-clear glass aquarium, `/game3d` SAT collision, `/overlays` WebView half-sheet & browser links, `/charts` ECharts studio, Media, Mermaid/Markdown, Stress Lab)                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |

---

## 2. Declarative Macro, Reactive State & Semantic Naming Rules

### 2.1 Zero-Cost Minimal-Codegen `view!` & Keyless `style!`

- **Pre-Bind Styles Outside `view!` (Inline `style` Is a Compile Error)**: Define every style via a named `style!` function or pre-bound `let panel_style: Style = style! { ... };` variable and pass `style: panel_style` into `view!`. Inline `style: { ... }`, `style: style! { ... }`, `style: Style::default()...`, and loose style attributes inside `view!` are rejected at compile time.
- **Keyless Strongly-Typed `style!`**: Pass typed structs/enums directly inside `style! { ... }` (`Width(Length::Percent(100.0))`, `Padding(Edges::all(SPACE_MD))`, `AlignItems::Center`, `Background(palette.get_card())`), one rule per line with **zero semicolons**; legacy `key: value` entries and trailing `;` are compile errors.
- **Never Embed Multi-Line Logic Inside Macros**: Bind multi-statement event handlers, painters, and reactive closures to sibling `let` variables or helper `fn`s before `view!`.
- **Zero-Cost Minimal Macro Expansion**: Keep proc-macro codegen minimal via shared runtime helpers (`NodeInitPatch`, `finish_node_basic`, `finish_node_full`, `StyleApply::into_base_style` / `apply_in_place`), emit zero `use` statements or synthetic doc-comment bloat inside expansions, and guard inline hints with `#[cfg_attr(not(target_arch = "wasm32"), inline)]`.
- **Named Component Props**: Custom components in `view!` MUST derive `Props`, expose optional overrides via `style: Option<Style>` (`Style::with_overrides`), and use named attributes `Component { prop: value }`.

### 2.2 Unified `.set(...)`, Lombok Accessors & 100% Semantic Naming

- **Unified `.set(...)` Reactive Mutation**: Mutate state exclusively via `.set(...)` / `.set_if_changed(...)` across `Signal`, `LocalState`, `GlobalState`, `#[store]`, and `ReactiveRuntime` (never `.update(...)`).
- **Lombok Accessor Discipline**: Prefer generated `Data` / `New` accessors (`.get_*()`, `.set_*()`, `.get_mut_*()`, and non-panicking `.try_get_*()` on `Option<ValueType>`) over direct `self.field` access.
- **100% Semantic Naming & Fresh Docstrings (Zero Exceptions)**: Every variable, parameter, closure parameter, generic type parameter, function, struct, enum, static, and constant across every `.rs` file MUST use clear, self-explanatory English names. Strictly forbid `aabb`/`obb`, single-letter identifiers, and opaque abbreviations. Keep all `///` and `//!` doc comments synchronized with current signatures and behavior.

---

## 3. UI Consistency, HiDPI Rendering & Scroll/Chrome Invariants

- **Unified Cross-Theme Interaction Roles**: Resolve interactive hover, press, and active states exclusively via `ThemePalette::interaction_colors(InteractionRole, active, hovered, pressed)` so background and foreground pairing behaves identically across all 34 `(DesignScheme, ThemeMode)` combinations without dynamically adding or mutating borders on hover/focus/scroll.
- **Framework-Wide HiDPI Crispness & Unclipped Rounded Borders**: Thread physical `scale_factor` into glyph rasterization, canvas text, ECharts hover tooltips, SVG rasterization, and chart cache keys (`scale_bits`) to prevent mosaic artifacts; expand dirty clip bounds by `border_halo` and re-stroke outer rounded borders after `PopClip` so ECharts/card corners are never clipped.
- **Zero-Jitter Floating Navigation Chrome & Boundary-Reversal Scroll**: Anchor auto-hiding top/bottom navigation bars with `Position::Absolute` / `Position::Fixed` outside document flow while keeping scroll-container padding constant (`0.00px` layout shift). Re-anchor touch drag baselines dynamically at top/bottom scroll limits so reversing finger direction scrolls immediately without lifting the finger, and drive release flings from velocity history for tear-free inertia even across dropped game frames.
- **Sidebar Active Viewport Alignment, Equal-Width Controls & Hyperlinks**: Auto-scroll active desktop/drawer sidebar items into view post-layout (`SceneTree::request_scroll_into_view` + `flush_scroll_into_view_requests`, `SIDEBAR_BOTTOM_SPACER_PX = 8.0`). Keep `EuvActionRow`, `EuvTabs`, `EuvSegmented`, and `EuvButton` single-line and equal-width (`flex_basis: Length::Px(0.0)`, `flex_grow: 1.0`) with graceful `TextOverflow::Ellipsis` truncation. Support hyperlinks via both `EuvWebViewSheet` (bottom half-sheet drawer) and `EuvExternalLink` (system default browser).

---

## 4. Standardized CLI Formatting, Verification, Skills & PR Auto-Merge Pipeline

Update affected `.agents/skills/<skill>/SKILL.md` (`<= 160` lines, pure English, synced with `~/.agents/skills/` mirrors) and docs in the **same commit/PR** whenever architecture, macros, UI contracts, AI/E2E schemas, or CLI workflows change:

| Skill Name               | Path                                             | Authoritative Domain                                                                                                        |
| :----------------------- | :----------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------- |
| `euv`                    | `.agents/skills/euv/SKILL.md`                    | Architecture, keyless `style!`/`view!`, `Signal::set`, semantic naming, proxy OTA, CLI fmt/test/release/PR auto-merge       |
| `euv-ai-automation`      | `.agents/skills/euv-ai-automation/SKILL.md`      | All-14-platform `LivePlatformAiSession`, `AiCrossPlatformParityVerifier`, AI Schema v1/v2, `DevAutomationBridge`, redaction |
| `euv-design-restoration` | `.agents/skills/euv-design-restoration/SKILL.md` | Mockup/image & motion/video restoration, HiDPI & zero-jitter chrome QA, side-by-side parity                                 |
| `euv-e2e-replay`         | `.agents/skills/euv-e2e-replay/SKILL.md`         | `UiE2eRecorder`, `euv.ui-e2e.v1` JSON/YAML flows, `UiE2eReplayer` 6-verdict engine, multi-platform E2E & `e2e-all.sh`       |
| `euv-performance`        | `.agents/skills/euv-performance/SKILL.md`        | Cross-platform observability (`report-v1.schema.json`), 240/360/480Hz `p99.9` & `CountingAllocator` gates                   |
| `euv-ui-design-system`   | `.agents/skills/euv-ui-design-system/SKILL.md`   | 17 Light/Dark themes (`InteractionRole`), equal-width `EuvTabs`/`EuvActionRow`, `EuvWebViewSheet`/`EuvExternalLink`, scroll |

### Mandatory Post-Development Verification & Release Sequence

1. **Layered Formatting (Idempotent)**:
   ```sh
   cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt --check
   crate fmt && cargo fmt --all -- --check
   ```
2. **Static Analysis, Standards Audit & Full Test Matrix**:
   ```sh
   cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
   cargo clippy --all-features --workspace --all-targets -- -D warnings
   ./scripts/test/e2e-all.sh
   python3 ~/.agents/skills/rust-standards/scripts/staged_file_gate.py .
   python3 ~/.agents/skills/rust-standards/scripts/verify_dep_order.py .
   python3 ~/.agents/skills/git-standards/scripts/verify_english_only.py text AGENTS.md .agents/skills/*/SKILL.md
   ```
3. **Version Bump, Pull Request & CI Auto-Merge**:
   - Bump `[workspace.package].version` and internal `[workspace.dependencies]` in root `Cargo.toml` plus `scripts/build/build-{android-apk,ios-sim,web,harmony,miniapp,quickapp,wearable}.sh`.
   - Commit on a feature branch (passing git hooks without `--no-verify`), push, open a PR via `gh pr create`, enable auto-merge (`gh pr merge --auto --squash --delete-branch`), and watch `gh pr checks --watch` until all CI jobs pass and merge cleanly.
