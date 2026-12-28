---
title: Architecture & Backends
order: 2
section: guide
tagline: Direct OS API bindings, multi-mode rendering, and unified window abstractions.
---

## Unified Architecture

Every platform compiles the same pure imperative `euv-core` runtime (SoA `SceneTree` + `Component::NEEDS_LIFECYCLE`, Taffy-style `SplitLayoutCache`, `AppFrameArena` / `DisplayListFrameArena` + composite-only scroll, `CanvasCaching::RetainedStatic`, `StartupTelemetry` / `PresentOutcome`, extensible `CoreRuntimeHooks`) paired via `euv-binding` with the standalone GUI-free `euv-reactive` runtime (24B SBO O(1) signals, memos, topological effects, ownership scopes), lazy OS glyph rasterizer, and unified 64B `GpuPrimitiveInstance` direct-draw pipeline with native 240/360/480Hz+ VSync:

- Web (`wasm32-unknown-unknown`): WebGPU primary / WebGL2 fallback + demand-driven `rAF` + batched glyph strip via `web-sys`.
- macOS (`aarch64-apple-darwin`): Direct `libobjc` + AppKit `NSWindow` + CoreText + `CAMetalLayer` + `CVDisplayLink` / `CADisplayLink`.
- iOS and iPadOS (`aarch64-apple-ios`): Direct `libobjc` + UIKit (`UIDevice.userInterfaceIdiom` detection, SafeArea, Apple Pencil, Stage Manager) + `CAMetalLayer` + ProMotion `CADisplayLink`.
- Android (`aarch64-linux-android`): Direct NDK `ANativeWindow` + persistent GLES3 / Vulkan + `Choreographer` + `CHANGE_FRAME_RATE_ALWAYS` + NDK FreeType.
- Windows (`x86_64-pc-windows-msvc`): Direct Win32 + Direct3D 12 / DXGI 1.6 waitable swapchain (`AllowTearing`) + high-resolution waitable timers.
- Linux (`x86_64-unknown-linux-gnu`): Runtime `dlopen` native Wayland primary + Vulkan WSI (and X11 `MIT-SHM` fallback) + persistent FreeType.

## Game audio

`GameAudioSession` mixes stereo effects and continuous engine or water sounds. The showcase shares a session across its game routes. Muting, leaving a game, or moving the app to the background clears old audio. Returning to a game preserves the user's mute preference.

`AudioDriverKind` identifies the selected driver: `AndroidAAudio` on Android, `CoreAudioRemoteIo` on iOS, `CoreAudioAuhal` on macOS, `LinuxAlsa` on Linux, `WindowsWaveOut` on Windows, `OpenHarmonyAudio` on OpenHarmony, and `WebAudio` in browsers. The browser must receive a user gesture before playback. `PullMixer` only generates samples for a caller to read; it does not play them through a device.

`AudioOutputBackend::start_native` reports an initial native device error to its caller. For Android, Linux, Windows, and OpenHarmony, best-effort playback opens the device on a worker when the first sound is ready. A selected driver alone does not prove audible playback. To verify a device, check the active system stream and measure output during a game, then confirm silence after mute or route exit. Native headless checks can use `EUV_HEADLESS_AUDIO=1` or `GameAudioSession::with_headless(true)`.

## Render Modes

`Renderer::new` instantiates strictly one active backend (allocating 0 CPU framebuffer bytes in GPU mode and creating the CPU reference fallback lazily only when required). Switch modes with `app.set_render_mode(...)`:

- `RenderMode::Auto`: Selects hardware GPU direct-draw when available and applies the 9-tier non-degrading `FallbackPolicyEngine` (`[480, 360, 240, 180, 144, 120, 90, 60, 30]` Hz, 1000Hz ceiling) without sacrificing visual fidelity.
- `RenderMode::Software`: Analytical SDF tile rasterizer with padded adaptive `BandWorkerPool`, parallel separable `O(W*H)` `BackdropBlur`, inner-box rounded occlusion, exact `GlyphAtlas` caret alignment (`DrawCommand::TextCaret`), and deterministic pixel hashing.
- `RenderMode::Hardware`: Unified 64-byte `GpuPrimitiveInstance` instanced uber-shader (RoundedRect, Gradient, Shadow, R8/RGBA8 GlyphAtlas, Image, SDF vector primitives, ExternalGpuSurface) across WGSL, MSL, GLSL ES 3.0, and HLSL plus effect-dependency Dual-Kawase `BackdropBlur`.
- `RenderMode::Hybrid`: CPU vector rasterizer composited with GPU texture upload batches.

## Declarative Macros & IDE Navigation

`euv-macros` compiles the single-word macro suite (`view!`, `style!`, `var!`, `state!`, `#[store]`, `watch!`, `computed!`, `#[component]`, `#[event]`, `emit!`, `on!`, `#[euv]`, plus `#[derive(Props)]`) directly to static Rust without a virtual DOM:

- **Named Component Props, Pre-Bound `style!` & Go-to-Definition Schemas**: Primitive `view!` tags/properties resolve to flat re-exported schema structs (`euv::ViewElement`, `euv::ColumnElement`, `euv::TextElement`, etc.) and keyless `style!` rules resolve directly to typed `StyleApply` rules (`Flex`, `Layout`, `Width`, `Height`, `Aspect`, `Space`, `Paint`, `Text`, `Interact`) with automatic bare-variant shorthands (`Flex::Direction(FlexDirection::Column)`, `Layout::Overflow(Overflow::Hidden)`, `Text::Weight(FontWeight::Medium)`, `Interact::Cursor(CursorIcon::Pointer)`). All styling on **both** built-in `view!` elements **and** custom components converges strictly into pre-bound `style!` variables or helper functions passed as `style: my_style` (inline `style: { ... }`, `style: style! { ... }`, legacy bare enums like `FlexDirection::Column`, legacy wrappers like `Width::new(...)`, bare tuple calls like `Width(...)`, and loose style props inside `view!` are rejected at compile time). Custom components annotate their `struct` with `#[component]` (never `impl`), derive `Props` (auto-generating `impl Into<Option<Style>>` setters for `style: Option<Style>`), pass parameters as self-documenting named attributes (`EuvButton { label: "Save" tokens: tokens style: button_style }`), and expand via `<ComponentPath as ::euv::ComponentProps>::init_props()` so IDE jump-to-definition lands directly on the component struct and each field declaration.
- **Clean `style!` Syntax**: One typed subject-first typed enum rule per line with zero trailing semicolons; the compiler rejects stray `;` tokens, legacy bare enums/wrappers, legacy `key: value` entries, or multiple rules packed on a single line.
- **Sibling Closure Discipline**: Keep multi-statement handlers and reactive text builders in sibling `let` bindings or outer helper `fn`s, then pass identifiers into `view!` (`text { { summary_text } }`, `on_click: on_save`).

## Route Lifecycle, Swipes & Interactive Overlays

- **Active / Frozen / Destroyed Route Lifecycle**: Routes only execute reactive work while active; inactive routes freeze or destroy cleanly based on their lifecycle policy (`Display::None` preserves `SplitLayoutCache` in O(1)), with cross-route state updates safely propagated via `#[store]` / `GlobalState` and `#[event]` / `emit!` / `on!`.
- **Twitter/X-Style Bottom Navigation, Auto-Hide Chrome & Horizontal Swipe Routing**: `EuvAppShell` pairs a persistent `EuvBottomNav`, optional `auto_hide_chrome_on_scroll` with reactive topbar theming, live navbar FPS readout, and full-surface horizontal swipe routing across routes.
- **Zero-Overshoot Bidirectional Drag Drawers & Sheets**: `EuvAppShell` left drawers, `EuvDrawer` right drawers, and `EuvSheet` bottom sheets animate with strictly monotonic easing (`EaseOutQuint` / `EaseOutCubic`) and include floating grabber handles supporting drag-to-close and drag-to-expand.
