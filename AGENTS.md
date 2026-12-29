# AGENTS.md — Euv Architecture & Standards

Mandatory architectural, verification, coverage, panic-forensics, and governance standards for `euv`.

---

## 1. Project Architecture

`euv` is a Rust 2024 Cargo workspace (`Cargo.toml`) delivering a zero-WebView, zero-VDOM, multi-platform native UI framework across Web, Mobile, Desktop, HarmonyOS, Wearables, MiniApps, QuickApps, and Terminal.

- **Root-Cause Redesign Over Patchwork**: Fix architectural, layout, interaction, performance, and rendering flaws at their source rather than layering workarounds across themes, components, or platforms.

| Crate            | Path          | Architectural Responsibility                                                                                                                                |
| :--------------- | :------------ | :---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `euv`            | `src/`        | Umbrella facade crate re-exporting `euv-core`, `euv-reactive`, `euv-binding`, and `euv-macros` (never `euv-ui`).                                            |
| `euv-core`       | `core/`       | Pure imperative scene tree, layout, fonts, GPU/software/terminal renderers, media, OTA, and panic forensics.                                                |
| `euv-reactive`   | `reactive/`   | Standalone GUI-free fine-grained reactive runtime (signals, memos, effects, scopes, resources, host hooks).                                                 |
| `euv-binding`    | `binding/`    | Strict one-directional reactive bridge connecting `euv-reactive` and `euv-core` for retained scene updates, lifecycle, routing, and platform event binding. |
| `euv-macros`     | `macros/`     | Zero-cost declarative UI, keyless style, reactive, lifecycle, event, and `Props` procedural macros.                                                         |
| `euv-ui`         | `ui/`         | Standalone adaptive component library, theme system, responsive shell/chrome policy, and router.                                                            |
| `euv-cli`        | `cli/`        | Multi-target build/dev CLI, layered `euv fmt` formatter, `euv verify` protocol runner, and OTA server.                                                      |
| `euv-docs`       | `docs/`       | Zero-JS static and multi-locale WASM documentation site generator and viewer.                                                                               |
| `euv-automation` | `automation/` | Headless automation, anomaly auditing, E2E replay, verification protocol engine, and `devtools` bridges.                                                    |
| `euv-benchmarks` | `benchmarks/` | Reproducible CPU/GPU/allocation/TTFF benchmarks, stress matrix, baselines, and protocol validators.                                                         |
| `euv-showcase`   | `showcase/`   | Modular cross-platform reference showcase exercising `euv`, `euv-ui`, media, and rendering engines.                                                         |

---

## 2. Core Engineering Standards

### 2.1 Macros, UI Assembly & Semantic Hygiene

- **Pure Component Assembly & Keyless Style Macros**: Compose pages from `euv-ui` components rather than raw layout boilerplate; pre-bind keyless styles outside view trees with one typed subject-first typed enum rule per line (`Width`, `Height`, `Aspect`, `Flex`, `Layout`, `Space`, `Paint`, `Text`, `Interact`, e.g. `Flex::Direction(FlexDirection::Column)`, `Width::Size(Length::Number(120.0))`, `Text::Size(Length::Number(14.0))`, `Text::Weight(FontWeight::Bold)`) and zero semicolons; place `#[component]` on `struct` declarations (never on `impl`); keep multi-statement closures outside macros.
- **Pre-Commit README Syntax, Benchmark Data & Crates.io Hygiene**: Before every commit, update root and all crate `README.md` code examples, `docs/docs/` guides, crate rustdoc examples, and `~/.agents/skills/euv` references so zero stale syntax remains; whenever a `README.md` or benchmark report publishes performance data, re-run the release benchmark suite and refresh reported numbers from the latest verified run; and keep `AGENTS.md` and non-code tooling/governance files listed in `Cargo.toml` `exclude` for crates.io packaging (keeping human-facing `README.md` files strictly free of AI/agent governance).
- **Reactive State, Accessors & Rust Hygiene**: Mutate reactive state through setter methods rather than direct field writes, prefer generated accessors, keep pure-English identifiers and docstrings, and enforce `~/.agents/skills/rust-standards` without exception.

### 2.2 Verification, Coverage, Panic Forensics & Devtools Isolation

- **Five Non-Regression Gates & Protocol-First Verification**: Preserve UI consistency, UI logic, interaction consistency, performance baselines (zero steady-state allocations and true idle zero FPS), and visual quality across all platforms; treat structured runtime protocol telemetry as primary truth with fail-only diagnostic screenshots and zero fake zeros.
- **Always-Active Panic Forensics & Release Devtools Stripping**: Keep cold-path cross-platform panic forensics active with zero hot-path overhead and never swallow panics; gate all AI/devtools bridges behind debug assertions or the opt-in `devtools` feature (`default = []`) so release artifacts strip 100% of devtools code.
- **Test-First Coverage & Lowercase CI**: Follow `~/.agents/skills/unit-testing-standards` by writing `<crate>/tests/` unit tests first, enforce full and incremental line and branch coverage in CI (installing latest `crate-cli` via `cargo install --force crate-cli` without cache) and `.githooks/pre-commit`, keep all GitHub Actions workflow, job, and step names lowercase, and never bypass `.githooks/`.

---

## 3. Governance, Skills & Verification

Keep human-facing `README.md` files strictly free of AI/agent governance per `~/.agents/skills/agents-standards`, and apply required global skills under `~/.agents/skills/`:

| Skill                    | Directory                                 | Domain                                                             |
| :----------------------- | :---------------------------------------- | :----------------------------------------------------------------- |
| `euv`                    | `~/.agents/skills/euv`                    | Euv workspace architecture, UI/rendering/verify-protocol & release |
| `agents-standards`       | `~/.agents/skills/agents-standards`       | `AGENTS.md`, global skill, and `README.md` governance standards    |
| `rust-standards`         | `~/.agents/skills/rust-standards`         | Mandatory Rust module layout, typing, linting & safety gates       |
| `unit-testing-standards` | `~/.agents/skills/unit-testing-standards` | Test-first delivery and evidence-based correctness gates           |
| `git-standards`          | `~/.agents/skills/git-standards`          | Pure-English commits, hooks, PR lifecycle & merge gates            |

### Mandatory Pre-Merge Gate Sequence

1. **Formatting**: Run `cargo run -p euv-cli -- fmt` and `crate fmt` twice, then pass `crate fmt --check`, `cargo run -p euv-cli -- fmt --check`, and `cargo fmt --all -- --check`.
2. **Static Analysis, Tests & Coverage**: Pass `cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings`, `cargo clippy --all-features --workspace --all-targets -- -D warnings`, `cargo clippy --manifest-path benchmarks/Cargo.toml --all-targets --no-default-features -- -D warnings`, `cargo test --all-features --workspace`, `cargo run -p euv-cli -- verify --suite all`, `crate coverage --profile coverage --line-threshold 78 --branch-threshold 58 --inc-line-threshold 90 --inc-branch-threshold 70 --base-ref origin/master --show-missed`, `./scripts/test/e2e-all.sh`, plus `~/.agents/skills/rust-standards` and `~/.agents/skills/unit-testing-standards` gates.
3. **Version Bump & PR Delivery**: Bump `[workspace.package].version`, run `crate sync`, verify client build scripts and docs, and deliver via PR per `~/.agents/skills/git-standards`.
