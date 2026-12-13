---
title: Native GPU Drivers, System Fonts & UI Catalog
order: 3
section: guide
tagline: Native GPU rendering, system fonts, Unicode and CJK text shaping, and the euv-ui component catalog.
---

## Physical Native GPU Drivers

`NativeGpuDriver::probe` binds directly to the host OS graphics stack without external wrapper bloat, driving the unified 64-byte `GpuPrimitiveInstance` uber-shader and Dual-Kawase `BackdropBlur` pass across all backends:

- **macOS, iOS, and iPadOS (`Metal.framework`)**: Initializes `MTLCreateSystemDefaultDevice`, renders directly into `CAMetalLayer` (`framebufferOnly = YES`) via `MTLRenderPipelineState` with persistent ring `MTLBuffer` uploads, `CVDisplayLink`/`CADisplayLink` VSync, and `MTLCommandBuffer` presentation handlers.
- **Windows (`d3d12.dll` + `dxgi.dll`)**: Direct3D 12 + DXGI 1.6 waitable swapchain (`AllowTearing` for VRR / 240–480Hz+) and HLSL uber-shader with automatic Win32 GDI fallback.
- **Linux and Android (`libvulkan.so.1` / `libEGL.so` + `libGLESv3.so`)**: Native Wayland + Vulkan WSI (and X11 `MIT-SHM` fallback) on Linux; persistent render-thread GLES3/Vulkan with `EGLSync`, swap-with-damage, and `CHANGE_FRAME_RATE_ALWAYS` on Android.
- **Web (`GPUCanvasContext` / `WebGl2RenderingContext`)**: WebGPU WGSL uber-shader primary with WebGL2 GLSL ES 3.0 instanced draw automatic fallback and demand-driven `requestAnimationFrame`.

## System Fonts, Monospace & CJK Shaping

`NativeSystemFont::system()` performs zero startup font scanning and lazily dispatches glyph rasterization to native OS text engines with distinct proportional, monospace, bold, and italic variants:

- **Apple CoreText + CoreGraphics**: Fixed-size O(1) font cache with tight dirty-bbox `CGBitmapContext` rasterization and automatic `CTFontCreateForString` cascade supporting Latin (`SF Pro`), native monospace (`SF Mono` / `Menlo`), bold/italic traits, and CJK (`PingFang SC`).
- **Windows Win32 GDI**: `GetGlyphOutlineW` (`GGO_GRAY8_BITMAP`) smooth coverage extraction with monospace, bold, and italic face selection.
- **Linux / Android FreeType & Web Batched Strip**: Persistent single-`dlopen` FreeType on Linux, Android NDK FreeType (zero per-glyph JNI Bitmap storms), and Web single-strip batched glyph uploads with deterministic Unicode/CJK fallback.
- **Packed GPU Glyph Atlas & Zero-Drift Caret**: Single-probe `TextShapingCache` paired with `GlyphAtlas::pack_rgba_atlas()` shelf-packing and `DrawCommand::TextCaret` exact glyph-advance alignment.

## `euv-ui` component examples

See the [component catalog](../components/README.md) for individual guides and each guide’s documented parts.

- **Layout & Surface**: `EuvAppShell` (`auto_hide_chrome_on_scroll`, reactive topbar theming, bottom nav, live FPS badge, drag-to-close/expand left drawer), `EuvPageContainer`, `EuvPanel`, `EuvSpace`, `EuvGrid`, `EuvScrollArea`, `EuvSplitter`, `EuvNavbar`, `EuvBottomNav`, `EuvFooter`, `EuvDivider`, `EuvButtonGroup`, `EuvToggle`.
- **Display, Markdown, Mermaid, Charts & Doc Kit**: `EuvHeader`, `EuvCard`, `EuvStatCard`, `EuvBadge`, `EuvTag`, `EuvAvatar`, `EuvIcon`, `EuvKbd`, `EuvTypography`, `EuvEmpty`, `EuvSkeleton`, `EuvSpinner`, `EuvProgress`, `EuvCodeBlock` (`EuvCodeBlockSizeMode::AutoExpand` default, VS Code Eva Light/Dark Bold), `EuvMarkdown` (no-ellipsis wrapped tables with fullscreen + 2D scroll), `EuvMermaid` (11 diagram families with fullscreen + zoom), `EuvEChart` (20+ series + fullscreen), `doc_kit` (`EuvDocToc`, `EuvDocPager`, `EuvDocSectionNav`, `EuvDocMetaBar`), `EuvTimeline`, `EuvList`, `EuvTable`, `EuvVirtualList`, `EuvTree`, `EuvAlert`, `EuvBubble`.
- **Forms & Unified Controls**: `EuvButton`, `EuvInput`, `EuvTextarea`, `EuvNumberInput`, `EuvField`, `EuvForm`, `EuvLabel`, `EuvSwitch`, `EuvCheckbox`, `EuvRadioGroup`, `EuvSlider`, `EuvSelect`, `EuvCombobox`, `EuvNativeSelect`, `EuvDatePicker`, `EuvRating`, `EuvSegmented`.
- **Navigation**: `EuvBottomNav`, `EuvSidebarNav`, `EuvTabs`, `EuvBreadcrumb`, `EuvPagination`, `EuvSteps`, `EuvAccordion`, `EuvToc`.
- **Overlays & Hooks**: `EuvModal`, `EuvDrawer` (left-edge drag grabber), `EuvSheet` (top drag grabber), `EuvPopover`, `EuvTooltip`, `EuvDropdown` (1:1 full-width trigger & menu), `EuvToast`, `EuvNotification`, `EuvLoading`, plus `use_theme`, `use_i18n`, `use_breakpoint`, `use_router`, `use_gesture`, and `use_window`.
