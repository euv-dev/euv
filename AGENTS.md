# AGENTS.md — Euv Workspace Architecture & Standards

Mandatory architecture boundaries, AI-native verification invariants, panic forensics guarantees, and engineering standards for all contributors and AI agents working in `euv`.

---

## 1. Project Architecture

`euv` is a Rust 2024 monorepo (`Cargo.toml`) delivering a zero-WebView, zero-VDOM, multi-platform native UI framework across Web, Mobile, Desktop, HarmonyOS, Wearables, MiniApps, QuickApps, and Terminal.

- **Root-Cause Redesign Over Patchwork**: Fix architectural, layout, interaction, performance, and rendering flaws at their source rather than layering workarounds across themes, components, or platforms.

| Crate             | Path           | Architectural Responsibility                                                                                     |
| :---------------- | :------------- | :--------------------------------------------------------------------------------------------------------------- |
| `euv`             | `src/`         | Umbrella facade crate re-exporting `euv-core` and `euv-macros` (never re-exports `euv-ui`)                       |
| `euv-core`        | `core/`        | Core runtime: reactivity, layout, scene tree, fonts, GPU/software/terminal renderers, game/media, OTA, forensics |
| `euv-macros`      | `macros/`      | Zero-cost declarative UI, style, reactive, lifecycle, event, and `Props` procedural macros                       |
| `euv-ui`          | `ui/`          | Standalone adaptive component library, theme system, responsive shell/chrome policy, router, rich UI             |
| `euv-cli`         | `cli/`         | Multi-target build/dev CLI, layered `euv fmt` formatter, `euv verify` protocol runner, and embedded OTA server   |
| `euv-docs`        | `docs/`        | Zero-JS static and multi-locale WASM documentation site generator and viewer                                     |
| `euv-automation`  | `automation/`  | Headless automation, anomaly auditor, E2E replay, `EuvVerifyProtocol v1`, and `devtools` AI protocol bridges     |
| `euv-performance` | `performance/` | Reproducible CPU/GPU/allocation/TTFF benchmarks, high-Hz stress matrix, baselines, and observability validators  |
| `euv-example`     | `example/`     | Modular cross-platform reference showcase application exercising `euv` and `euv-ui`                              |

---

## 2. Core Engineering Standards

### 2.1 Macros, UI Logic & Semantic Hygiene

- **Pure Component Assembly & Keyless `style!`**: Compose pages from `euv-ui` components rather than raw layout boilerplate; pre-bind every `style!` outside `view!` with one typed rule per line and zero semicolons; keep multi-statement closures outside macros; derive `Props` with `style: Option<Style>`.
- **Reactive State, Accessors & Naming**: Mutate reactive state strictly via `.set(...)` / `.set_if_changed(...)`; prefer Lombok accessors over direct `self.field`; enforce semantic English identifiers, fresh docstrings, and `~/.agents/skills/rust-standards` without exception.

### 2.2 Non-Regression Guarantees, AI-Native Protocol & Panic Forensics

- **Five Mandatory Non-Regression Gates**: Every code change MUST preserve: (1) UI consistency (zero overlap, clipping, truncation, blur Z-order bleed, 34-theme WCAG AA contrast, uniform icon-only fullscreen buttons, single-button games), (2) UI logic standards, (3) interaction consistency (hover-invariant text/border across 34 themes, route chrome pre-reveal, smooth scrolling with zero-jump thumb grab, zero-hitch WebView Frame 0, zero translucent portal RGB drift, continuous 3D boost and deadlock-free NPCs), (4) zero performance regression (latency within baseline tolerance, zero steady-state allocations, true idle zero FPS/CPU), and (5) zero visual quality regression (HiDPI sharpness, contrast floor, temporal anti-flicker, SSIM/PSNR, zero GPU/console errors).
- **AI-First Zero-Human-in-the-Loop Verification (All Platforms)**: Verify changes primarily through structured, deterministic runtime protocol data across Web, Mobile, Desktop, HarmonyOS, Wearables, and Terminal (display geometry and draw-command digest, reactive state, bounded event trace, frame/alloc/GPU telemetry, and panic forensics) backed by real stress/unit tests; keep screenshots strictly auxiliary and fail-only, and never emit fake zeros for unobservable metrics.
- **Mandatory Cross-Platform Panic Forensics**: Preserve always-active cold-path panic forensics (`install_panic_forensics_hook()`, zero hot-path locks/allocations) capturing forced stack backtraces, exact error messages, source locations, and thread metadata on every panic across all platforms (including unwind boundaries and restored terminals), with live scene/event breadcrumbs gated behind `devtools`; never silently swallow panics.
- **Devtools Isolation & Strict `--release` Stripping Boundary**: Gate AI introspection, `DevAutomationBridge`, `window.__euvAiProtocol`, `euv_ai_protocol_dispatch_json`, and dev hooks strictly behind `#[cfg(any(debug_assertions, feature = "devtools"))]` / `#[cfg(not(any(debug_assertions, feature = "devtools")))]` (`default = []` across `euv-core`, `euv`, `euv-automation`, `euv-example`; enabled in debug builds automatically and opt-in for `--release` `euv-cli` `euv verify`) inside framework/component internals so business code calls normal APIs cleanly. All CI client/release builds compile strictly in `--release` without `devtools` (`debug_assertions = false`) and must contain zero dev/AI protocol markers.
- **Test-First New Feature Discipline**: Before implementing any new feature or behavioral addition, first write and complete the corresponding unit tests in the target crate's `tests/` tree covering expected behavior, boundary conditions, and error/fallback branches.
- **Full & Incremental Line + Branch Coverage Gate**: Every PR MUST pass `crate coverage --profile coverage --line-threshold 78 --branch-threshold 58 --inc-line-threshold 90 --inc-branch-threshold 70 --base-ref origin/master --show-missed` via `crate-cli` (no standalone coverage scripts) enforcing full-workspace and incremental line + branch coverage toward the 100% target in CI.

---

## 3. Governance, Skills & Verification

Keep human-facing `README.md` and crate `README.md` files strictly free of AI/agent governance per `~/.agents/skills/agents-standards`. Apply centralized global skills under `~/.agents/skills/`:

| Skill                     | Directory                                  | Domain                                                                |
| :------------------------ | :----------------------------------------- | :-------------------------------------------------------------------- |
| `euv`                     | `~/.agents/skills/euv`                     | Euv workspace architecture, UI/rendering/OTA standards & release      |
| `euv-verify-protocol`     | `~/.agents/skills/euv-verify-protocol`     | AI-first 5-channel verification protocol, baselines & panic forensics |
| `agents-standards`        | `~/.agents/skills/agents-standards`        | `AGENTS.md`, global skill, and `README.md` governance standards       |
| `rust-standards`          | `~/.agents/skills/rust-standards`          | Mandatory Rust module layout, typing, linting & safety gates          |
| `git-standards`           | `~/.agents/skills/git-standards`           | Pure-English commits, hook compliance & branch policy                 |
| `gh-pr-creation-workflow` | `~/.agents/skills/gh-pr-creation-workflow` | Pull request creation, CI verification & squash-merge delivery        |

### Mandatory Pre-Merge Gate Sequence

1. **Idempotent Layered Formatting**:
   ```sh
   cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt --check
   crate fmt && cargo fmt --all -- --check
   ```
2. **Protocol Verification, Coverage, Static Analysis & Tests**:
   ```sh
   cargo run -p euv-cli -- verify --suite all
   cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
   cargo clippy --all-features --workspace --all-targets -- -D warnings
   crate coverage --profile coverage --line-threshold 78 --branch-threshold 58 --inc-line-threshold 90 --inc-branch-threshold 70 --base-ref origin/master --show-missed
   ./scripts/test/e2e-all.sh
   ```
   Pass all Rust, dependency-order, protocol-validator, and pure-English gates in `~/.agents/skills/rust-standards`, `~/.agents/skills/euv-verify-protocol`, and `~/.agents/skills/git-standards`.
3. **Version Bump & PR Delivery**:
   - Bump `[workspace.package].version`, internal `[workspace.dependencies]` in `Cargo.toml`, and client build scripts in `scripts/build/`.
   - Deliver via feature branch, hooks-verified commits, verified CI, and clean squash-merge per `~/.agents/skills/git-standards` and `~/.agents/skills/gh-pr-creation-workflow`.
