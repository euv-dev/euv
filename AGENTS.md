# AGENTS.md — Euv Workspace Engineering & Documentation Governance

Mandatory architectural, macro authoring, UI/layout, formatting, release, and documentation governance rules for all contributors and AI coding agents working in the `euv` repository.

---

## 1. Repository Architecture & Crate Responsibility Matrix

`euv` is a unified Rust 2024 monorepo (`[workspace.package].version` in root `Cargo.toml`) delivering a zero-WebView, zero-VDOM, 13-target native UI framework (Web, Android, iOS, iPadOS, macOS, Windows, Linux, HarmonyOS/OpenHarmony, Wearables, MiniApps, QuickApps, Interactive TUI, and Static/Pipe CLI).

| Crate             | Path           | Primary Responsibility                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| :---------------- | :------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `euv`             | `.` (`src/`)   | Umbrella facade crate re-exporting `euv-core` and `euv-macros` (does NOT re-export `euv-ui`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `euv-core`        | `core/`        | 24B SBO O(1) reactive arena, Taffy-style `SplitLayoutCache` & parent-relative Flexbox/Grid layout with surgical partial-layout/effect damage, SoA `SceneTree` + `Component::NEEDS_LIFECYCLE`, `CanvasCaching::RetainedStatic`, zero-cost DSL Go-to-Definition schema structs (`StyleProps`, `ViewElement`..`PageSlotElement`), lazy OS fonts & decoupled `TextShapingCache`/`GlyphAtlas`, single-backend lazy renderer, 64B `GpuPrimitiveInstance` uber-shader (WGSL/MSL/GLSL ES 3.0/HLSL + Dual-Kawase `BackdropBlur`), `AppFrameArena`/`DisplayListFrameArena` + composite-only scroll, `StartupTelemetry`/`PresentOutcome`, native 240/360/480Hz+ VSync (1000Hz ceiling, 9-tier non-degrading `FallbackPolicyEngine`), double-buffered Terminal TUI/CLI renderer, BVH4/BVH8 SIMD + object-space interpolated dynamic RT 2D/3D game engine, pure-Rust GIF89a/MP4 media codecs, Hyperlane-compatible dynamic OTA engine, and 13 platform backends |
| `euv-macros`      | `macros/`      | Zero-overhead single-word procedural macro suite: `view!`, `style!`, `var!`, `state!`, `#[store]`, `watch!`, `computed!`, `#[component]`, `#[event]`, `emit!`, `on!`, `#[euv]`, plus `#[derive(Props)]`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `euv-ui`          | `ui/`          | Separate adaptive UI component library: 60+ components, 17 zero-CSS compiled Light/Dark themes, `PageRetention::Freeze` router, `EuvAppShell::auto_hide_chrome_on_scroll` + reactive topbar theming, zero-drift percentage-flex `EuvBottomNav`, universal scroll chaining, gesture-draggable `EuvDrawer`/`EuvSheet`, unified 1:1 width dropdowns, `doc_kit` (`EuvDocToc`/`EuvDocPager`/`EuvDocSectionNav`/`EuvDocMetaBar`), GFM `EuvMarkdown` (11-family vector Mermaid, Math, Alerts, Footnotes, no-ellipsis wrapped tables with fullscreen + 2D scroll), `EuvEChart` (20+ series + fullscreen), and VS Code Eva Light/Dark Bold `EuvCodeBlock` (`EuvCodeBlockSizeMode::AutoExpand` default)                                                                                                                                                                                                                                                      |
| `euv-cli`         | `cli/`         | Developer CLI (`euv doctor`, `euv new`, `euv dev`, `euv build` across 27 targets incl. `vivo-watch`/`blueos`, `oppo-watch`, `garmin`, `zeppos`, `euv docs`, embedded Hyperlane HTTP+SSE `euv update` server, parallel `euv fmt` layered on `crate-cli`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `euv-docs`        | `docs/`        | Showcase zero-JS static & multi-locale WASM (`build_multilocale_wasm_site`) documentation site generator powered by `euv` + `euv-ui` (`doc_kit`, Eva Bold highlighting, 11-family inline Mermaid SVGs, and live search)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `euv-automation`  | `automation/`  | Deterministic headless `UiAutomator`, `euv.ui-e2e.v1` JSON/YAML recorder/replayer + HTML5 report & `OrderWorkspaceFixture`, multi-platform E2E adapters, and dev-only async AI Schema v2 bridge (`cfg(debug_assertions)`, 0 bytes in release)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `euv-performance` | `performance/` | Reproducible benchmark suite, counting `#[global_allocator]` (`CountingAllocator`), `--ttff` (`ColdStartTtffReport`), `--stress-matrix` 240/360/480Hz `p99.9` & A/B partial-damage verifier, `--observability-json` `report-v1.schema.json` emitter, canonical `scripts/bench/run-stress-report.py` runner, and single latest `performance/BENCHMARK_REPORT.md`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `euv-example`     | `example/`     | Full cross-platform reference showcase (Bottom Nav, swipe routing, live FPS telemetry, BVH4/BVH8 SIMD interpolated 2D/3D RT, real GIF/MP4 Media Studio, 11-family Mermaid & Markdown Studio, Stress Lab) deployed to `euv-dev/euv` GitHub Pages via `.github/workflows/pages.yml`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |

---

## 2. Declarative Macro Authoring Rules (`view!`, `style!`, `var!`, `state!`, `#[store]`, `watch!`, `computed!`, `#[component]`, `#[event]`, `emit!`, `on!`, `#[euv]`)

### 2.1 Never Embed Full Logic or Multi-Line Closures Directly Inside Macros

- **Do NOT write business logic, multi-statement event handlers, canvas painters, or reactive text/children builder closures inline inside `view! { ... }` or other `euv` macros.**
- **Instead**: define the handler or reactive closure as a sibling `let` binding immediately before the macro invocation (or as a standalone outer helper `fn`), and pass only the identifier into the macro.
- **Good**:

  ```rust
  let on_save = move |_: &UiEvent| {
      let next: String = draft.get_untracked().trim().to_string();
      if !next.is_empty() {
          let _: bool = saved.set_if_changed(next);
      }
  };
  let summary_text = move || -> String {
      let entries: Vec<EuvRouteLifecycleEntry> = entries_sig.get();
      format!("Cached: {}", entries.len())
  };
  view! {
      EuvButton {
          label: BTN_SAVE
          tokens: tokens
          on_click: on_save
      }
      text {
          { summary_text }
      }
  }
  ```

### 2.2 `style!` Macro Syntax: One Rule Per Line, No Semicolons

- Every statement inside `style! { ... }` must sit on its own line **without** trailing semicolons `;`.
- Placing two rules on the same line or adding trailing `;` is a compile-time error.

### 2.3 Named Component Props, IDE Go-to-Definition & Zero Macro-Emitted `use`

- Built-in `view!` tags (`view`, `row`, `column`, `grid`, `scroll`, `portal`, `fragment`, `text`, `input`, `image`, `canvas`, `slot`, `page_slot`) and properties resolve directly to zero-cost re-exported schema structs in `euv` (`ViewElement`, `ColumnElement`, `TextElement`, etc.); `style!` and `style: { ... }` keys resolve to `euv::StyleProps`. All styling on `view!` elements MUST live inside `style: { ... }`, `style: style! { ... }`, or `style: expr` (loose top-level style props and removed aliases `col` / `grid:` are compile-time errors).
- Custom components in `view!` MUST derive `Props` (implementing `ComponentProps`) and receive parameters exclusively as self-documenting named attributes inside `Component { prop: value }` blocks; positional `Component(...)` calls are rejected at compile time.
- Custom component invocations preserve the type path span (`<#path as ::euv::ComponentProps>::init_props()`) and field spans on generated setters, keeping `::euv::Component::mount(...)` on `Span::call_site()`.
- Proc-macro expansions MUST NEVER emit `use` statements inside generated blocks; use absolute `::crate::Item` paths and UFCS traits (`TextNodeContent`).

---

## 3. UI Component, Layout & Quality Standards

- **Zero-Overshoot Overlays & Gesture Drawers**: Drawers (`EuvDrawer`, `EuvAppShell` left drawer) and sheets (`EuvSheet`) must use strictly monotonic easing (`Easing::EaseOutQuint` / `Easing::EaseOutCubic`, never overshooting springs) and provide interactive floating grabber handles supporting drag-to-close and drag-to-expand.
- **Unified Dropdown & Trigger Widths**: Dropdowns (`EuvDropdown`, `EuvSelect`, `EuvCombobox`, `EuvNativeSelect`, `EuvDatePicker`) must use the unified full-width control trigger (`height: g.get_control_md()`, `padding: Edges::symmetric(0.0, SPACE_MD)`, `background: p.get_background()`, crisp vector chevron) and match popup list width 1:1 with the trigger width.
- **No Card Text Overflow**: All card/bubble/alert containers must set `overflow: Overflow::Hidden`, and wrapped `text` nodes inside cards must explicitly specify `width: Length::Percent(100.0)` (or `flex_shrink: 1.0` + `min_width: Length::Px(0.0)` inside rows) so text wraps cleanly across `360px` to `4K`.
- **Strict Code, Rich Media & Fullscreen Fidelity**: Code blocks (`EuvCodeBlock`) default to `EuvCodeBlockSizeMode::AutoExpand`, use native monospace glyphs, preserve leading indentation via `TextOverflow::Clip`, and align strictly to VS Code `Eva Light Bold` / `Eva Dark Bold` palettes. Mermaid diagrams (11 families), `EuvEChart` (20+ series), and GFM tables (`EuvMarkdownTable` with no-ellipsis wrapped cells) support full-area edge-to-edge fullscreen and 2D scrolling. Static icon/emblem canvases MUST set `CanvasCaching::RetainedStatic` to preserve `PaintFragmentCache` reuse, and `EuvAppShell` supports `auto_hide_chrome_on_scroll` with reactive topbar theming.
- **Unified Layered Formatting**: `euv fmt` executes `crate_cli::execute_unified_fmt` (Prettier-aligned `.md`/`.yml`/`.json`/`.toml` + Rust derives + `cargo fmt`) first, then normalizes `view!`/`style!`/`var!`/`watch!`/`computed!`/`on!`/`emit!`/`state!` macro blocks and runs `cargo fmt --all`. Always verify double-run idempotency (`euv fmt` twice, then `euv fmt --check` and `cargo fmt --all -- --check`).
- **Rust Standards & Gates**: Enforce 9-keyword filenames, 3-section `mod.rs`, centralized imports, explicit types on `let` and closure parameters, minimal `type` aliases (keep `type` only when `clippy::type_complexity`, `#[cfg]` divergence, or FFI requires it), zero `#[allow]`, zero `self.field` outside accessors/Debug/Display/constructors, zero `#[inline]` in WASM `cdylib` crates, zero warnings under `cargo clippy --all-features --workspace --all-targets -- -D warnings`, and zero new violations under `staged_file_gate.py` & `verify_dep_order.py`.

---

## 4. Unified Documentation & Skill Maintenance Policy

All workspace documentation and project skills under `.agents/skills/` are first-class engineering artifacts governed by a single maintenance contract.

### 4.1 Project Skill Registry

| Skill Name               | Path                                             | Authoritative Domain                                                                                                                                           |
| :----------------------- | :----------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `euv`                    | `.agents/skills/euv/SKILL.md`                    | Workspace architecture, declarative macro discipline (§2), 13-target `SystemEvent`/bg-freeze, GPU direct-draw, dynamic OTA, CLI, verification & releases       |
| `euv-ai-automation`      | `.agents/skills/euv-ai-automation/SKILL.md`      | AI Schema v1/v2 (`euv.ai.schema.v2`), non-blocking `DevAutomationBridge` (`DevBridgeSession`, `/ai/observation`), `UiAutomator`, redaction & pixel masking     |
| `euv-design-restoration` | `.agents/skills/euv-design-restoration/SKILL.md` | Static mockup/image restoration, video/motion keyframe restoration, pixel/motion/latency QA (delegates token/component architecture to `euv-ui-design-system`) |
| `euv-e2e-replay`         | `.agents/skills/euv-e2e-replay/SKILL.md`         | `UiE2eRecorder`, `euv.ui-e2e.v1` JSON/YAML flows, `UiE2eReplayer` 6-verdict engine, `UiE2eHtmlReport`, `OrderWorkspaceFixture`, multi-platform adapters, E2E   |
| `euv-performance`        | `.agents/skills/euv-performance/SKILL.md`        | Unified cross-platform observability schema (`report-v1.schema.json`), metrics catalog (`catalog-v1.json`), leak forensics, and `validate_report.py` gates     |
| `euv-ui-design-system`   | `.agents/skills/euv-ui-design-system/SKILL.md`   | `euv-ui` design tokens (`ThemePalette`/`ThemeGeometry`), 17 Light/Dark schemes, layout grid, `EuvAppShell`/SafeArea/fullscreen, universal scroll chaining, UI  |

### 4.2 When to Update Skills & Docs (Mandatory Trigger Matrix)

Update the listed skills and documentation **in the exact same commit or PR** whenever any trigger below occurs:

| Change Trigger                                                                                                      | Target Skill(s) & Document(s)                                                                                                                                                                           | Mandatory Update Action                                                                                                                   |
| :------------------------------------------------------------------------------------------------------------------ | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | :---------------------------------------------------------------------------------------------------------------------------------------- |
| Add, rename, or remove a workspace crate, 7-platform backend, or `SystemEvent` hook                                 | `.agents/skills/euv/SKILL.md`, root `README.md`, `<crate>/README.md`, `AGENTS.md`                                                                                                                       | Update crate matrix, lifecycle/freeze contracts, and cross-platform verification commands.                                                |
| Add or change macros (`view!`/`style!`/`var!`/`state!`/`#[store]`/`on!`/`#[euv]`), `euv-ui` components, or UI rules | `.agents/skills/euv/SKILL.md`, `.agents/skills/euv-ui-design-system/SKILL.md`, `.agents/skills/euv-design-restoration/SKILL.md`, `macros/README.md`, `ui/README.md`, `docs/docs/en/guide/`, `AGENTS.md` | Document exact syntax, design tokens/themes, component & fullscreen/SafeArea/auto-fill contracts, and minimal §2-compliant examples.      |
| Add or change AI Schema v1/v2 fields, `DevAutomationBridge` endpoints, or redaction                                 | `.agents/skills/euv-ai-automation/SKILL.md`, `automation/README.md`, `AGENTS.md`                                                                                                                        | Sync protocol version constants, HTTP routes, queue/latency budgets, `UiSelector`/`AiAction` variants, and release-strip checks.          |
| Add or change `euv.ui-e2e.v1` / `result.v1` / `migration.v1` schemas or `e2e-all.sh`                                | `.agents/skills/euv-e2e-replay/SKILL.md`, `automation/README.md`, `AGENTS.md`                                                                                                                           | Sync recorder/replayer rules, verdict codes, `assertions_changed: false` guard, and full E2E verification commands.                       |
| Add or change CLI subcommands (`euv fmt`, `euv update`), build scripts, benchmarks, or observability                | `.agents/skills/euv/SKILL.md`, `.agents/skills/euv-performance/SKILL.md`, `.agents/skills/euv-design-restoration/SKILL.md`, `cli/README.md`, `performance/README.md`, `scripts/README.md`, `AGENTS.md`  | Sync CLI commands, `scripts/bench/run-stress-report.py` / `performance/BENCHMARK_REPORT.md` workflow, observability schemas, and budgets. |
| Fix a recurring bug class, review rejection, or CI/hook failure mode                                                | Relevant `.agents/skills/<skill>/SKILL.md`, `AGENTS.md`                                                                                                                                                 | Codify the root-cause invariant and deterministic regression gate so the defect class cannot recur.                                       |
| Upgrade upstream `ctares` dependencies or cut a minor release                                                       | Root `Cargo.toml`, `scripts/build/build-{android-apk,ios-sim,web,harmony,miniapp,quickapp,wearable}.sh`, `.agents/skills/euv/SKILL.md`                                                                  | Wait until `ctares` is live on `crates.io`, bump versions, run `euv fmt` (2x) + all local gates, and verify green CI + publish.           |

### 4.3 How to Update Skills (Mandatory 6-Step Procedure)

1. **Read Authoritative Source First**: Inspect the real Rust source, tests, schemas, and scripts before editing any skill. Never invent or guess struct names, method signatures, HTTP routes, CLI flags, or file paths.
2. **Enforce Concise Structure & Budgets**: Keep every `.agents/skills/<skill>/SKILL.md` strictly to standards, contracts, requirements, and executable workflows in **pure English**, with valid YAML frontmatter (`name` matching folder, concise trigger `description` `<= 240` chars / `<= 60` words) and **`<= 160` lines**. Place bulky lookup tables in `references/` only when genuinely required, and prune obsolete or duplicated prose.
3. **Keep User-Global Mirrors Synchronized**: When maintaining a matching user-global skill under `~/.agents/skills/<skill>/SKILL.md`, synchronize its standards and workflows while keeping every relative link valid in both trees.
4. **Verify Every Referenced Symbol & Path**: Confirm every Rust type, schema identifier, HTTP endpoint, CLI command, relative link, and script path cited in the updated skill exists in the repository (preserve YAML frontmatter in `docs/README.md` and `cli/README.md`).
5. **Run Formatting, English & Structural Audit Gates**:

```sh
wc -l .agents/skills/*/SKILL.md
cargo run -p euv-cli -- fmt
cargo run -p euv-cli -- fmt
cargo run -p euv-cli -- fmt --check
python3 ~/.agents/skills/git-standards/scripts/verify_english_only.py text AGENTS.md .agents/skills/*/SKILL.md
python3 ~/.agents/scripts/audit_skills.py --repo .agents
```

6. **Land Atomically in the Same Commit / PR**: Always commit `.agents/skills/**` and `AGENTS.md` changes in the **same commit or PR** as the triggering engineering change — never defer skill updates to a follow-up PR.
