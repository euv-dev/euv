# AGENTS.md — Euv Workspace Architecture & Standards

Mandatory architecture boundaries, engineering standards, and verification gates for all contributors and AI agents working in `euv`.

---

## 1. Project Architecture

`euv` is a Rust 2024 monorepo (`Cargo.toml`) delivering a zero-WebView, zero-VDOM, multi-platform native UI framework across Web, Mobile, Desktop, HarmonyOS, Wearables, MiniApps, QuickApps, and Terminal.

- **Root-Cause Redesign Over Patchwork**: Fix architectural flaws at their source rather than layering workarounds across themes, components, or platforms.

| Crate             | Path           | Architectural Responsibility                                                                          |
| :---------------- | :------------- | :---------------------------------------------------------------------------------------------------- |
| `euv`             | `src/`         | Umbrella facade crate re-exporting `euv-core` and `euv-macros` (never re-exports `euv-ui`)            |
| `euv-core`        | `core/`        | Core runtime: reactivity, layout, scene tree, fonts, GPU/software/terminal renderers, game/media, OTA |
| `euv-macros`      | `macros/`      | Zero-cost declarative UI, style, reactive, lifecycle, event, and `Props` procedural macros            |
| `euv-ui`          | `ui/`          | Standalone adaptive component library, theme system, responsive shell/chrome policy, router, rich UI  |
| `euv-cli`         | `cli/`         | Multi-target build/dev CLI, layered `euv fmt` formatter, and embedded OTA update server               |
| `euv-docs`        | `docs/`        | Zero-JS static and multi-locale WASM documentation site generator and viewer                          |
| `euv-automation`  | `automation/`  | Headless UI automation, layout anomaly auditor, E2E record/replay, and debug-only AI bridge           |
| `euv-performance` | `performance/` | Reproducible CPU/GPU/allocation/TTFF benchmarks, high-Hz stress matrix, and observability reports     |
| `euv-example`     | `example/`     | Modular cross-platform reference showcase application exercising `euv` and `euv-ui`                   |

---

## 2. Core Engineering Standards

### 2.1 Macros, Reactivity & Naming

- **Declarative `view!` & Keyless `style!`**: Pre-bind every `style!` outside `view!` (inline `style` blocks and loose style attributes inside `view!` are forbidden); write one typed rule per line in `style!` with zero semicolons; keep multi-statement closures/handlers outside macros.
- **Minimal Macro Expansion & `Props`**: Keep proc-macro expansions minimal via shared `euv-core` runtime helpers with zero emitted `use` statements; custom components must derive `Props` and accept `style: Option<Style>`.
- **Reactive State & Accessors**: Mutate reactive state exclusively via `.set(...)` / `.set_if_changed(...)` (never `.update(...)`); prefer Lombok accessors over direct `self.field` access.
- **Semantic English Naming & Fresh Docs**: Use clear, self-explanatory English identifiers everywhere (no single-letter names or opaque abbreviations), and keep `///`/`//!` docstrings synchronized with code.

### 2.2 UI, Rendering & Rust Hygiene

- **Cross-Theme & Safe-Area Consistency**: Resolve interactive states through unified theme tokens with WCAG contrast across Light/Dark schemes, route viewport chrome through the shell chrome policy with zero layout jitter, respect safe-area insets, and reveal hidden navigation chrome on route transitions.
- **HiDPI, Collision & Zero-Allocation Discipline**: Thread physical `scale_factor` across text, vector, and canvas rendering; keep hot rendering, layout, and game loops steady-state allocation-free and flicker-free; maintain solid 3D collision without overlapping static world geometry.
- **Rust Standards Gates**: Follow `~/.agents/skills/rust-standards` without exception.

---

## 3. Governance, Skills & Verification

Keep human-facing `README.md` and crate `README.md` files strictly free of AI/agent governance per `~/.agents/skills/agents-standards`. Project skills are centralized under `~/.agents/skills/`:

| Skill                     | Directory                                  | Domain                                                           |
| :------------------------ | :----------------------------------------- | :--------------------------------------------------------------- |
| `euv`                     | `~/.agents/skills/euv`                     | Euv workspace architecture, UI/rendering/OTA standards & release |
| `agents-standards`        | `~/.agents/skills/agents-standards`        | `AGENTS.md`, global skill, and `README.md` governance standards  |
| `rust-standards`          | `~/.agents/skills/rust-standards`          | Mandatory Rust module layout, typing, linting & safety gates     |
| `git-standards`           | `~/.agents/skills/git-standards`           | Pure-English commits, hook compliance & branch policy            |
| `gh-pr-creation-workflow` | `~/.agents/skills/gh-pr-creation-workflow` | Pull request creation, CI verification & squash-merge delivery   |

### Mandatory Pre-Merge Gate Sequence

1. **Idempotent Layered Formatting**:
   ```sh
   cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt --check
   crate fmt && cargo fmt --all -- --check
   ```
2. **Static Analysis, Standards & Tests**:
   ```sh
   cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
   cargo clippy --all-features --workspace --all-targets -- -D warnings
   ./scripts/test/e2e-all.sh
   ```
   Pass all Rust, dependency-order, and English-only gates required by `~/.agents/skills/rust-standards` and `~/.agents/skills/git-standards`.
3. **Version Bump & PR Delivery**:
   - Bump `[workspace.package].version`, internal `[workspace.dependencies]` in `Cargo.toml`, and client build scripts in `scripts/build/`.
   - Deliver via feature branch, hooks-verified commits, verified CI, and clean squash-merge following `~/.agents/skills/git-standards` and `~/.agents/skills/gh-pr-creation-workflow`.
