---
name: euv
description: 'Use when implementing or debugging an euv cross-platform native Rust UI: view!/style! macros, signals, scene graph, 13 platform targets, SystemEvent, GPU direct-draw, dynamic OTA, or euv CLI. Excludes AI bridge and E2E replay.'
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

1. Load `rust-standards` before editing any `.rs` or `Cargo.toml` file; load `euv-ui-standards` for `euv-ui` work. Resolve authoritative crate membership and version from `Cargo.toml` / `cargo metadata --no-deps --format-version 1`.
2. `euv` is a **13-target direct-OS-API native Rust UI framework** (`Web`, `Android`, `iOS`, `iPadOS`, `macOS`, `Windows`, `Linux`, `HarmonyOs`, `Wearable`, `MiniApp`, `QuickApp`, `Terminal`, `TerminalCli`) with zero WebView, zero DOM, and zero virtual DOM. `euv-ui` is a separate crate not re-exported by root `euv`.
3. Enforce declarative macro discipline (`AGENTS.md` §2):

- Never embed multi-line business logic, event handlers, canvas painters, or reactive closures inline inside `view!` or other macros; bind them to sibling `let` variables or outer helper `fn`s first.
- Pass custom component parameters inside `view!` exclusively via named attributes (`Component { prop: value }`, backed by `#[derive(Props)]`); positional `Component(...)` calls are rejected at compile time.
- `style! { ... }` and `view!` `style: { ... }` use one rule per line with **no semicolons** (`;` is a compile error); all styling on **both** built-in `view!` elements **and** custom `#[derive(Props)]` components MUST converge strictly inside `style: { ... }`, `style: style! { ... }`, or `style: expr` (never expose loose top-level style key/value props on components; use `style: Option<Style>` with `Style::with_overrides`).
- Use the single-word macro suite (`view!`, `style!`, `var!`, `state!`, `#[store]`, `watch!`, `computed!`, `#[component]`, `#[event]`, `emit!`, `on!`, `#[euv]`, plus `#[derive(Props)]`) with `state!(init)` / `state!(global Type [= init])` and unified `#[euv]` cross-platform entry points (exporting `euv_web_start`, `euv_miniapp_entry`, `euv_blueos_entry`, `euv_android_entry`, `euv_ios_entry`, `euv_harmony_entry`, `euv_wearable_entry`); preserve IDE Go-to-Definition bindings (`euv::ViewElement`..`euv::PageSlotElement`, `euv::StyleProps`, direct component type and prop field spans) and never emit `use` statements inside proc-macro bodies (`TextNodeContent` UFCS only).
- Use ambient framework-managed `Context` (`with_current_context`), `#[component(retention = Freeze)]` (`Component::NEEDS_LIFECYCLE`), and `PageRetention::Freeze` for inactive routes with directional slide transitions.

4. Enforce runtime, lifecycle, gesture, and UI invariants (`AGENTS.md` §3):

- **13-Target `SystemEvent`, 6-DOF Motion, `PageLifecycleController`, Full Ecosystem Parity & 0% CPU/GPU Background Freeze**: Normalize lifecycle/OS signals via `SystemEvent` (`Appear`, `Disappear`, `Foreground`, `Background`, `Inactive`, `Terminate`, `SafeAreaChanged`, `ThemeChanged`, `MemoryWarning`, `BackPressed`, `DeepLink`, `DeviceMotion(DeviceMotionSample)` with reactive `use_device_motion()` powering SI PBF `GyroLiquidGameScene` on `/water`); distinguish `SurfaceLost`/`SurfaceRecreated` from background freeze via `PageLifecycleController`, track leaks via `ResourceAccountant`, and maintain full parity across HarmonyOS App/PC (`2in1`)/Atomic Service (`OH_NativeXComponent` + N-API + EGL/GLES3 + OHOS fonts), 13 mainstream MiniApps (`WeChat`..`HarmonyAtomic`), QuickApp Alliance & Huawei (shared zero-DOM WASM `euv_host_*` bridge in `scripts/build/wasm-host-common.sh`), 9 smartwatch ecosystems (`WearableVendor::from_str_id`, watchOS `aarch64-apple-watchos*` + SwiftUI/CoreGraphics/DigitalCrown, `vivo_watch_round`/`vivo_watch_gt`, `oppo-watch`, `garmin`, `zeppos`), and 36 `euv-cli` targets.
- **Full-Platform Adaptive Rendering, Direct GPU, SoA Scene & Extreme 240/360/480Hz+ Engine**: Use GPU-first 5-stage `AdaptiveRenderRouter` (`RecommendOnly` default / `AutoSwitch` live) + `HandoffCoordinator` + truthful `AdaptiveFrameMetrics` (`ObservableMetric` serializing unobservable slots as `null`, never fake zeros) + sparse-effect `HybridRenderer` (disqualified if net gain `<= 0`), single-backend lazy `Renderer::new` with zero-CPU-mirror direct GPU present across Android GLES 3.0 `EGLSurface`, iOS/macOS `CAMetalDrawable` (`MTLPixelFormatBGRA8Unorm` with Simulator `MTLBinaryArchive` guard), Windows DXGI, Linux Vulkan WSI + real double-buffered Wayland `wl_shm` & X11 multi-rect fallbacks, Web stacked dual-canvas handoff (`SubmissionProxy` rAF), `HostChannelCapabilities` single-channel/simulated-profile honesty, bounded 16-rect `DirtyRectSet` + surgical portal/backdrop `effect_dependency_damage`, route pre-warm + retained scroll layer reuse, 64B `GpuPrimitiveInstance` uber-shader (WGSL/MSL/GLSL ES 3.0/HLSL + Dual-Kawase `BackdropBlur`), hardware-fenced `GpuResourceRing`, native 240/360/480Hz+ VSync (1000Hz ceiling, 9-tier non-degrading `FallbackPolicyEngine`), SoA `SceneTree` + `Component::NEEDS_LIFECYCLE`, `CanvasCaching::RetainedStatic`, universal `TextSelectMode::{None, SelectAndCopy, All}` + `Cmd/Ctrl+C`, 24B SBO O(1) reactive runtime (`Signal::with_ref`), Taffy-style `SplitLayoutCache`, `AppFrameArena`/`DisplayListFrameArena`, `StartupTelemetry`/`PresentOutcome`, `Bvh4Node`/`Bvh8Node` SIMD (NEON/SSE2/AVX2/WASM `simd128`) + decoupled fixed-step/present shared-GPU-chain 2D/3D RT, real GIF89a/MP4 decoders, and non-GPU/non-Hz double-buffered `TerminalRenderer` (`TerminalNonGpuTelemetry`).
- **Universal Scroll Chaining, Safe-Area Chrome Policy & Zero-Drift Navigation**: Enforce Rule A (non-overflowing containers never intercept) and Rule B (directional boundary overscroll chains to parent across wheel/touch/fling) in `core/src/scene/event/` and `GestureArena`; resolve shell chrome and safe-area-clipped route transition stages via `EuvChromeLayoutPolicy` (`SideSafeRailStrategy`, `TopSafeHeaderStrategy`, `WatchCompactStrategy`, `BottomFloatingDockStrategy`, `DesktopSidebarStrategy`) and unified curved-corner `resolve_fullscreen_safe_layout`; keep equal-inset horizontal/vertical/icon-only `EuvBottomNav` on pure percentage-flex tracking with immediate resize transition cancellation, left safe-area rail visible/interactive while the drawer opens, and 1:1 drawer-to-topbar brand logo alignment; keep Web/Docs `popstate`/`hashchange` history and platform focus/pointer-cancel edge cases synchronized.
- **Dynamic OTA & Embedded Hyperlane Update Server**: Use `euv update serve|stage|publish|push|watch|rollback|status` (`euv-cli` default feature `update-server`), `DynamicReleaseRuntime` (per-route pinned closures), dual-track `DynamicUpdateHub::apply_prepared_release` (Declarative JSON + `rustc`-compatible sandboxed WASM VM), lock-free `AtomicBool` zero-overhead `App::step_frame()` safe-boundary auto-sync, persistent on-device OTA cache (`active_manifest.json`/`previous_manifest.json`/`blobs/`), iOS ATS + `NSUserDefaults` + `euv://hot-update` live deep link, Web `wasm32` browser `EventSource` + `fetch`, `BusinessStateStore`, and `DynamicComponentContract`.
- **UI/UX, 23-Route Showcase, Docs & Live Pages**: Enforce color-only 17-theme canonical geometry + 3-layer WCAG contrast (`SurfaceRole`/`ThemeBaseline`/`mark_theme_owned`) + `RADIUS_PILL`, unified global motion (`motion_duration`/`set_reduced_motion`), fluid full-width `EuvPage`, `EuvAppShell` (`SHELL_TOPBAR_CONTROL_HEIGHT = 32.0`, `auto_hide_chrome_on_scroll`/`auto_hide_chrome_signal`, reactive topbar theming), symmetric close animations & strictly monotonic easing (`Easing::EaseOutQuint` / `Easing::EaseOutCubic`) with floating drag grabbers on `EuvDrawer`/`EuvSheet`, unified 1:1 width dropdowns, `Overflow::Hidden` on cards/bubbles/alerts with explicit wrapped text width, `EuvCodeBlock` (`EuvCodeBlockSizeMode::AutoExpand` default, native monospace WCAG Eva Light/Dark Bold, `TextSelectMode::SelectAndCopy`), full-area fullscreen + 2D scroll on 11-family `EuvMermaid` / 20+ series `EuvEChart` / no-ellipsis wrapped `EuvMarkdownTable`, 23-route modular `example/` (`SHOWCASE_ROUTES`, incl. `/settings` & `/water` fullscreen), `doc_kit` + EUVZ Brotli-compressed showcase `euv-docs` (`build_multilocale_wasm_site`), `euv-dev/euv` GitHub Pages deployment (`.github/workflows/pages.yml`), minimal `type` aliases, and zero `#[inline]` in WASM `cdylib` crates.

5. Keep `euv fmt` layered on `crate-cli`: `euv fmt` MUST invoke `crate_cli::execute_unified_fmt` (Prettier-aligned `.md`/`.yml`/`.json`/`.toml` + Rust derives + `cargo fmt`) first, then `format_workspace_macros` and `cargo fmt --all`.

## Verification Workflow

Run every gate locally before committing or pushing:

```sh
cargo run -p euv-cli -- fmt
cargo run -p euv-cli -- fmt
cargo run -p euv-cli -- fmt --check
cargo fmt --all -- --check
cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
cargo clippy --all-features --workspace --all-targets -- -D warnings
cargo clippy --manifest-path performance/Cargo.toml --all-targets -- -D warnings
cargo test -p euv-ui --no-default-features
cargo test -p euv-ui --features theme-shadcn
cargo test --all-features --workspace
cargo test --manifest-path performance/Cargo.toml
python3 ~/.agents/skills/rust-standards/scripts/staged_file_gate.py .
python3 ~/.agents/skills/rust-standards/scripts/verify_dep_order.py .
```

For performance, stress-matrix, and cross-platform checks:

- Run canonical release benchmarks, counting `#[global_allocator]` (`CountingAllocator`) alloc/byte checks, `--ttff` cold-start stages, and 240/360/480Hz `p99.9` interleaved A/B partial-damage parity via `cargo run --release -p euv-performance -- --ttff` and `python3 scripts/bench/run-stress-report.py --runs 3 --write-report`, updating only `performance/BENCHMARK_REPORT.md`, and validate `--observability-json` via `python3 .agents/skills/euv-performance/scripts/validate_report.py`.
- Run cross-target `RUSTFLAGS="-D warnings" cargo check -p euv-core` (`wasm32-unknown-unknown`, `aarch64-linux-android`, `aarch64-unknown-linux-ohos`, etc.), headless smokes (`euv-example --headless --software`, `euv-docs --headless`, `euv-cli doctor`), `./scripts/test/e2e-all.sh`, and visual verification across platforms.

## Release Workflow

`euv` is **Tier 2** (depends on published `ctares` crates `crate-cli` and `lombok-macros`):

1. Wait until upstream `ctares` is live on `crates.io`, then upgrade `crate-cli` and `lombok-macros` in root `Cargo.toml`.
2. Bump `[workspace.package].version`, internal `[workspace.dependencies]` pins, and build scripts (`scripts/build/build-{android-apk,ios-sim,web,harmony,miniapp,quickapp,wearable}.sh`).
3. Verify all local gates pass, validate English-only commit/PR text via `verify_english_only.py`, ship to `master`, and wait until `.github/workflows/rust.yml` (`check`, `tests`, `clippy`, `build`, `publish`, `release`) completes green.

## Documentation & Skill Governance

- Update root `README.md`, `<crate>/README.md`, `docs/`, `AGENTS.md`, and affected project skills under `.agents/skills/` **in the same commit/PR** per `AGENTS.md` §4.
- Keep every `SKILL.md` strictly to standards, contracts, and workflows (`<= 160` lines, pure English, valid YAML frontmatter), synchronized with any `~/.agents/skills/` mirror, and verified with `audit_skills.py` and `cargo run -p euv-cli -- fmt --check`.

## Reference Index

- Companion project skills: [UI Design System](../euv-ui-design-system/SKILL.md) · [AI Automation](../euv-ai-automation/SKILL.md) · [Design Restoration](../euv-design-restoration/SKILL.md) · [E2E Replay](../euv-e2e-replay/SKILL.md) · [Performance & Observability](../euv-performance/SKILL.md)
- Workspace docs: [AGENTS Governance](../../../AGENTS.md) · [Workspace README](../../../README.md) · [Automation README](../../../automation/README.md) · [Benchmark Report](../../../performance/BENCHMARK_REPORT.md)
- User-global prerequisite skills (loaded by skill name): `rust-standards` · `euv-ui-standards` · `git-standards`
