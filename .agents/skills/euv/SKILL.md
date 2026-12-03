---
name: euv
description: 'Use when implementing, refactoring, or verifying an euv cross-platform native Rust UI: view!/keyless style! macros, Signal::set, semantic naming, 13 targets, proxy OTA, or CLI/PR release gates.'
license: MIT
metadata:
  hermes:
    related_skills:
      [
        rust-standards,
        euv-ui-standards,
        euv-ui-design-system,
        git-standards,
        euv-ai-automation,
        euv-design-restoration,
        euv-e2e-replay,
        euv-performance,
      ]
---

# Euv Workspace Standards and Workflow

## Mandatory Standards

1. Load `rust-standards` before editing any `.rs` or `Cargo.toml` file; load `euv-ui-standards` and `euv-ui-design-system` for `euv-ui` work. Prefer clean root-cause architectural redesign over incremental patchwork whenever UI logic, rendering invariants, or API ergonomics diverge.
2. `euv` is a **13-target direct-OS-API native Rust UI framework** (`Web`, `Android`, `iOS`, `iPadOS`, `macOS`, `Windows`, `Linux`, `HarmonyOs`, `Wearable`, `MiniApp`, `QuickApp`, `Terminal`, `TerminalCli`) with zero WebView, zero DOM, and zero virtual DOM. `euv-ui` is a separate crate not re-exported by root `euv`.
3. Enforce zero-cost declarative macro, state, accessor, and semantic naming discipline (`AGENTS.md` §2):

- **Pre-Bound Styles Only (`view!` Inline `style` Ban)**: Define styles via named `style!` functions or sibling `let card_style: Style = style! { ... };` bindings before `view!`. Inline `style: { ... }`, `style: style! { ... }`, `style: Style::default()...`, and loose style attributes inside `view!` are hard compile errors.
- **Keyless Strongly-Typed `style!`**: Pass typed structs/enums directly inside `style! { ... }` (`Width(Length::Px(120.0))`, `Padding(Edges::all(SPACE_MD))`, `AlignItems::Center`, `Background(palette.get_card())`), one rule per line with **zero semicolons** (`;` and `key: value` are compile errors).
- **Zero-Cost Minimal Macro Expansions**: Keep `euv-macros` expansions minimal via `NodeInitPatch`, `finish_node_basic`/`finish_node_full`, and `StyleApply::into_base_style`/`apply_in_place`, emitting zero `use` statements, zero synthetic doc-comment bloat, and `#[cfg_attr(not(target_arch = "wasm32"), inline)]`.
- **Never Embed Multi-Line Logic Inside Macros**: Bind event handlers, canvas painters, and reactive closures to sibling `let` variables or helper `fn`s before `view!`; pass custom `#[derive(Props)]` component attributes by name (`Component { prop: value }`, optional `style: Option<Style>`).
- **Unified `.set(...)` & Lombok Accessors**: Mutate reactive state strictly via `.set(...)` / `.set_if_changed(...)` across `Signal`, `LocalState`, `GlobalState`, and `#[store]` (never `.update(...)`). Use Lombok accessors (`.get_*()`, `.set_*()`, `.get_mut_*()`, non-panicking `.try_get_*()`) instead of `self.field`.
- **100% Semantic Naming & Docstring Accuracy**: Every variable, parameter, closure parameter, generic type parameter, function, struct, enum, static, and constant across every `.rs` file must use clear English semantic names (`0` `aabb`/`obb`, `0` single-letter identifiers, `0` opaque abbreviations), with all `///` / `//!` doc comments kept current.

4. Enforce runtime, rendering, OTA, and UI consistency invariants (`AGENTS.md` §3):

- **Cross-Theme Interaction, HiDPI Crispness & GPU Shader Precompilation**: Drive interactive hover/press/active colors via `ThemePalette::interaction_colors(InteractionRole, ...)` across all 34 Light/Dark theme pairs without hover border mutations. Thread physical `scale_factor` through text, ECharts tooltips, SVG rasterization, and chart cache keys (`scale_bits`), and re-stroke outer rounded borders after `PopClip`. Precompile all four built-in GPU shaders (`UiUber`, `BackdropBlur`, `Engine3dPbr`, `FluidOceanOptical`) via `precompile_shaders` / `precompile_shaders_async` and `RoutePrewarmer` (`PrewarmWorkKind::PipelineWarmup`) with process-wide PSO caches and Apple Metal `MTLBinaryArchive` persistence.
- **Zero-Jitter Overlay Chrome, Safe-Area Policy & 3D/Fluid Engines**: Route posture geometry through `EuvChromeLayoutPolicy` (`SideSafeRailStrategy`, `TopSafeHeaderStrategy`, `WatchCompactStrategy`, `BottomFloatingDockStrategy`, `DesktopSidebarStrategy`) and four-sided fullscreen clearance through `resolve_fullscreen_safe_layout`. Keep auto-hiding top/bottom navigation bars out of document flow (`0.00px` layout shift), re-anchor touch drag baselines at scroll boundaries, preserve velocity-history inertia across dropped frames, auto-scroll active sidebar items into viewport (`request_scroll_into_view`, `SIDEBAR_BOTTOM_SPACER_PX = 8.0`), run UE5-aligned dynamic-resolution/TSR 13-axis SAT `OrientedBox3D` + BVH4/BVH8 SIMD in `World3D`, and render pre-baked LUT Beer-Lambert/Snell/Schlick ocean optics with a watertight origami boat on `/water`.
- **Dual-Track Dynamic OTA (`euv update`) & Pure-Rust 38-Target CLI (`euv-cli`)**: Use `euv build --target <targets|groups|all> --skip-unavailable --parallel` (with `[profile.cli-fast]` in CI, `euv.toml` config, dynamic `Cargo.toml` versioning, pure-Rust PNG/ICO/ICNS icons, `.tar.gz`/`.zip` archiving, `--raw-wasm`, `--theme-variants`, `--verify`, `--include-cli`, `--smoke`), `euv dev --hot-ota --watch-ota` (unified v1 OTA + build-before-swap + browser error overlay), `euv update init|keygen|build|dev|serve|stage|publish|push|watch|verify|diff|gc|rollback|status`, `euv check --deny-warnings`, `euv docs --wasm`, `euv doctor --fix`, `euv targets`, `euv clean`, `euv completions`, and `euv inspect`. Maintain `DynamicReleaseRuntime` dual tracks (`WasmComponent` + `DeclarativeData`, HTTP `407` proxy auth, forward + `/euv-edge` reverse proxy, lock-free `AtomicBool` sync) across all 38 targets.

5. Keep `euv fmt` layered on `crate-cli`: `euv fmt` runs `crate_cli::execute_unified_fmt` first, then `format_workspace_macros` and `cargo fmt --all` (forwarding `--manifest-path` for external directories).

## Mandatory Post-Development Verification & PR Auto-Merge Workflow

Run every formatting, static-analysis, test, and audit gate locally before committing:

```sh
cargo run --profile cli-fast -p euv-cli -- fmt && cargo run --profile cli-fast -p euv-cli -- fmt && cargo run --profile cli-fast -p euv-cli -- fmt --check
crate fmt && cargo fmt --all -- --check
cargo clippy -p euv-cli --no-default-features --all-targets -- -D warnings
cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
cargo clippy --all-features --workspace --all-targets -- -D warnings
cargo clippy --manifest-path performance/Cargo.toml --all-targets -- -D warnings
cargo test -p euv-ui --no-default-features
cargo test --all-features --workspace
./scripts/test/e2e-all.sh
python3 ~/.agents/skills/rust-standards/scripts/staged_file_gate.py .
python3 ~/.agents/skills/rust-standards/scripts/verify_dep_order.py .
```

## Release & Auto-Merge Delivery

1. Bump `[workspace.package].version` and internal `[workspace.dependencies]` pins in root `Cargo.toml` (`euv-cli` resolves workspace versions and `versionCode` dynamically; `scripts/build/build-*.sh` delegate to `euv build`).
2. Validate English-only commit/PR text (`verify_english_only.py`), commit on a feature branch without `--no-verify`, push, create the PR via `gh pr create`, enable `gh pr merge --auto --squash --delete-branch`, and monitor `gh pr checks --watch` until all CI checks pass and auto-merge completes.
3. Update `AGENTS.md`, `README.md`, and affected `.agents/skills/*/SKILL.md` (`<= 160` lines, synced with `~/.agents/skills/euv/SKILL.md`) in the same PR.

## Reference Index

- Companion project skills: [UI Design System](../euv-ui-design-system/SKILL.md) · [AI Automation](../euv-ai-automation/SKILL.md) · [Design Restoration](../euv-design-restoration/SKILL.md) · [E2E Replay](../euv-e2e-replay/SKILL.md) · [Performance & Observability](../euv-performance/SKILL.md)
- Workspace docs: [AGENTS Governance](../../../AGENTS.md) · [Workspace README](../../../README.md) · [Automation README](../../../automation/README.md) · [Benchmark Report](../../../performance/BENCHMARK_REPORT.md)
