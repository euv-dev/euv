---
name: euv-ui-design-system
description: 'Use when authoring euv-ui design tokens, 17 Light/Dark themes, layout grids, chrome, auto-fill rows, SafeArea/fullscreen, overlays, or rich components (EuvMarkdown, EuvEChart). Excludes mockup/video restoration.'
license: MIT
metadata:
  hermes:
    related_skills:
      [euv, euv-design-restoration, euv-ui-standards, rust-standards]
---

# Euv-ui Design System & Component Specification

Authoritative token, theme, geometry, layout, chrome, fullscreen, and component architecture standard for `euv-ui` across all 13 `euv` targets (Web, Android, iOS, iPadOS, macOS, Windows, Linux, HarmonyOS, Wearables, MiniApps, QuickApps, Terminal TUI/CLI). (For pixel/keyframe restoration from mockups, images, or videos, use [`euv-design-restoration`](../euv-design-restoration/SKILL.md).)

## 1. Spatial Grid, Breakpoints & `EuvAppShell`

All surfaces snap to the **4px spatial grid** (`ui/src/theme/token/const.rs`):

| Token                  |   Value | Usage                                                                                                                                           |
| :--------------------- | ------: | :---------------------------------------------------------------------------------------------------------------------------------------------- |
| `SPACE_XS` / `SM`      |   `4/8` | Inline icon/label gaps (`4px`); action-row & form-control gaps (`8px`)                                                                          |
| `SPACE_MD` / `LG`      | `12/16` | Control horizontal padding & card gaps (`12px`); card/section pad (`16`)                                                                        |
| `SPACE_XL` / `2XL`     | `20/24` | Desktop canvas/overlay padding (`20px`); spacious empty states (`24px`)                                                                         |
| `MOBILE_HEADER_HEIGHT` |  `44px` | Compact top bar (`44px` when `top_inset == 0`; `top_inset + 40px` when `> 0`: `2px` safe gap + `32px` controls + `6px` bottom); desktop matches |
| `NAV_SIDEBAR_WIDTH`    | `240px` | Expanded sidebar width (`204px` on Medium rail); `CONTENT_MAX_WIDTH: 960`                                                                       |

- **Breakpoints (`Breakpoint::from_width`)**: `Compact` (`< 768px`, top bar + `224..256px` left slide drawer expandable to `380px`, `SPACE_MD` canvas pad, 1-col KPI grid), `Medium` (`768px..1023px`, `204px` rail, `SPACE_LG` pad, 2-col KPI), `Expanded` (`>= 1024px`, `240px` rail, `SPACE_XL` pad, 3-col KPI).
- **Shell Chrome, Auto-Hide & Brand Identity**: `EuvAppShell` renders the unified `26x26px` `Euv Studio` Emperor-Armor Winged Golden Dragon vector emblem (`CanvasCaching::RetainedStatic`) across navbar, sidebar, and drawer, aligns topbar controls on `SHELL_TOPBAR_CONTROL_HEIGHT = 32.0`, anchors auto-hiding top/bottom chrome out of flow (`0.00px` layout shift, `SIDEBAR_BOTTOM_SPACER_PX = 8.0`, post-layout `request_scroll_into_view` keeping the active sidebar item visible), supports optional centered equal-inset (`4px` uniform padding) floating capsule `EuvBottomNav` (`60px` high, `max-width: 436px`, pure percentage-flex active pill tracking with zero resize drift and immediate resize transition reset), optional live FPS pill (`show_fps`), and zero-teardown `UiThemeState` in-place restyling (`remap_subtree_theme_in_place`).
- **Reactive `SafeAreaInsets`, `EuvChromeLayoutPolicy` & Safe-Area-Clipped Route Stage**: Route all shell posture geometry through `EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics)` (`DesktopSidebarStrategy`, `WatchCompactStrategy`, `SideSafeRailStrategy`, `TopSafeHeaderStrategy`, `BottomFloatingDockStrategy`) and `resolve_nav_dock_presentation(viewport, safe_area)`: dock borderless persistent `EuvBottomNav` vertically inside asymmetric left/right hardware safe-area strips (`>= 52dp`, clear of signal icons and camera cutouts), keep left safe-area rails uncovered and click-to-navigate+dismiss while the mobile drawer opens, align drawer and topbar brand logos 1:1 across all postures/curved corners, host top bars inside wide top safe areas avoiding the top-right hardware cutout, or dock icon-only inside compact watch chords (`< 300dp`). Apply `route_stage_insets` on `EuvAppShell`'s `content_column` (`Overflow::Hidden`) strictly for dedicated side safe-area rails and watch chords (keeping standard mobile/desktop viewports full-bleed `0..vp` so scrolling renders immersively behind transparent top status and bottom system navigation bars) and trim `top_bar_divider` so `EuvRouterOutlet` slide transitions NEVER cross side hardware nav rails. Bind `EuvDrawer`, `EuvSheet`, `EuvToast`, and `EuvNotification` reactively to `Context::get_safe_area()`, and use `EuvCommand::frameless(true)` inside `EuvModal`.

## 2. Multi-Theme Tokens (`ThemePalette` & `ThemeGeometry`)

**Zero hardcoded color literals, control heights, border widths, or corner radii in business pages.** Resolve tokens via O(1) compile-time LUTs (`ThemeTokens::resolve(scheme, mode)`) and ambient `provide_theme` / `use_live_tokens` / `live_tokens_untracked`.

- **Color-Only 17 `DesignScheme` x 2 `ThemeMode` (`Light` / `Dark`) & 3-Layer WCAG Contrast**: `Shadcn`, `Cupertino`, `Material`, `Fluent`, `AntDesign`, `Bootstrap`, `DaisyUi`, `Geist`, `HeroUi`, `Linear`, `Mantine`, `Monochrome`, `Notion`, `Park`, `Radix`, `Stripe`, `Supabase` share canonical geometry so switching themes changes colors cleanly without layout jump. Enforce unified `ThemePalette::interaction_colors(InteractionRole, active, hovered, pressed)` across all 34 `(DesignScheme, ThemeMode)` pairs (identical paired background/foreground hover & press transitions, zero dynamic border mutations on hover) plus 3-layer WCAG contrast (`SurfaceRole`, `ThemeBaseline`, `mark_theme_owned`).
- **`ThemePalette` Semantic Roles**: Surfaces (`background`, `card`, `muted`, `media_surface`, `overlay`), Ink (`foreground`, `card_foreground`, `muted_foreground`), Brand/Interactive (`primary`/`primary_foreground`, `secondary`/`secondary_foreground`, `accent`), Status (`destructive`, `success`, `warning` + `*_foreground`), Controls (`switch_track_off`, `switch_thumb`), Chrome (`border` `1px`, `ring` `2px`).
- **`ThemeGeometry` Unified 3-Tier Control Ramp & Typography**:
  - Heights: `control_sm` (`max(control_md - 6, 28)px`, `12px` text, `SPACE_SM` x-pad), `control_md` (`36px` canonical, `13px` text, `SPACE_MD` x-pad), `control_lg` (`control_md + 8px`, `14px` text, `SPACE_XL` x-pad); `SHELL_TOPBAR_CONTROL_HEIGHT = 32.0`; `EuvButtonSize::Icon` is square `control_md x control_md`.
  - Type scale: `font_title` (`24px` Bold), `font_heading` (`16px` SemiBold), `font_body` (`14px` Regular), `13px` Medium controls/labels, `12px` muted captions, `11px` SemiBold badges/kbd.
  - Shadows: `shadow_xs` (controls/pills), `shadow_sm` (cards), `shadow_md` (popovers/dropdowns/toasts), `shadow_lg` (modals/drawers/sheets).
- **Disciplined Corner Radii**: `radius_sm` (`max(radius_md * 0.65, 2px)` — checkboxes, tags, kbd, segmented/tab pills), `radius_md` (buttons, inputs, dropdowns, popovers), `radius_lg` (cards, alerts, empty states), `radius_xl` (`radius_lg + 4px` — modals, sheets), `RADIUS_PILL` (`999.0` — switches, avatars, badges, radios, slider thumbs, capsule bars).

## 3. Declarative Composition, Chrome & Layout Invariants

1. **Macro & Props Discipline (`AGENTS.md` §2)**: Compose `euv-ui` components inside `view!` exclusively with named `#[derive(Props)]` attributes (`Component { prop: value }`); positional `Component(...)` calls are rejected at compile time. Pre-bind all styles outside `view!` using keyless `style! { Width(...) Padding(...) AlignItems::Center }` (inline `style` inside `view!`, legacy `key: value`, and semicolons are compile errors; custom components expose `style: Option<Style>` merged via `Style::with_overrides`, and size helpers `EuvButton::small()` / `large()`, `I18nCatalog::translate()`). Bind handlers, painters, and reactive closures to sibling `let` bindings before `view!`, and mutate signals via `.set(...)` / `.set_if_changed(...)`.

```rust
let on_save = move |_: &UiEvent| {
    let _: bool = saved.set_if_changed(true);
};
let save_btn: NodeId = view! {
    EuvButton {
        label: "Save".to_string()
        tokens: tokens
        fill: true
        on_click: on_save
    }
};
```

2. **Compact Icon-Only Chrome**: Prefer crisp native vector `EuvIcon` glyphs via `EuvIconName` (`Copy`, `Check`, `Maximize`, `Minimize`, `Close`, `Search`, `Sun`, `Moon`, `Palette`, `Menu`, `Play`, `Pause`, `Refresh`, `Trash`, `ChevronDown`, `ArrowLeft`, `ArrowRight`) with explicit `a11y_label` and `test_id:` hints over verbose toolbar text. Keep navbar titles to 1–2 concise words with `TextOverflow::Ellipsis`.
3. **Single-Line Equal-Width Adaptive Button & Tab Rows**: `EuvActionRow`, `EuvTabs`, `EuvSegmented`, and `EuvButton { fill: true }` distribute width equally on a single row (`flex_basis: Length::Px(0.0)`, `flex_grow: 1.0`, `flex_shrink: 1.0`, `min_width: Length::Px(0.0)`) with centered `TextOverflow::Ellipsis` labels and responsive fallback wrapping only when below minimum readable width. Allow at most one `EuvButtonVariant::Primary` per action group.
4. **Unified 1:1 Dropdowns**: `EuvDropdown`, `EuvSelect`, `EuvCombobox`, `EuvNativeSelect`, and `EuvDatePicker` MUST use the full-width `control_md` trigger (`Edges::symmetric(0.0, SPACE_MD)`, `p.get_background()`, vector `ChevronDown`) and match popup list width 1:1 to the trigger width.
5. **Zero Card Text Overflow**: All card, bubble, and alert containers (`EuvCard`, `EuvStatCard`, `ThemeTokens::card_style`) MUST set `overflow: Overflow::Hidden`, and wrapped `text` nodes inside cards MUST specify `width: Length::Percent(100.0)` (or `flex_shrink: 1.0` + `min_width: Length::Px(0.0)` inside rows) from `360px` mobile to `4K`.
6. **Zero-Boilerplate Page & Docs Scaffolding**: Compose screens with fluid full-width `EuvPage` (automatic `EuvHeader`, `SPACE_LG` rhythm, filling available shell canvas width), `EuvStatGrid` (reactive 1/2/3-col KPI grid), `EuvCard`, `doc_kit` (`EuvDocToc`, `EuvDocPager`, `EuvDocSectionNav`, `EuvDocMetaBar` powering showcase `euv-docs` & `build_multilocale_wasm_site`), and `EuvRouter` / `EuvRouterOutlet` (`PageRetention::Freeze`, `DOUBLE_BACK_EXIT_PROMPT`).

## 4. Z-Index Ladder, Edge-to-Edge Fullscreen & Overlay Motion

- **Z-Index Hierarchy**: `Z_INDEX_CONTENT` (`1`) < `Z_INDEX_CHROME` (`100`) < `Z_INDEX_TOOLTIP` (`140`) < `Z_INDEX_FLOATING` (`150`) < `Z_INDEX_OVERLAY` (`200`) < `Z_INDEX_DRAWER` (`201`) < `Z_INDEX_MODAL` (`1000`) < `Z_INDEX_TOAST` (`1100`) < `Z_INDEX_FULLSCREEN` (`1200`).
- **True Edge-to-Edge Fullscreen & Curved-Corner Clearance**: Fullscreen portals (`EuvTable`, `EuvCodeBlock`, `EuvMermaid`, `EuvEChart`, `EuvMarkdownTable`, game/water canvases incl. SI PBF `GyroLiquidGameScene` `/water`) mount at `Z_INDEX_FULLSCREEN` (`1200`) with `0` outer margin, padding, and radius while routing header/footer/body insets through `resolve_fullscreen_safe_layout(viewport, safe_area)` so close buttons and HUD controls clear large display rounded corners and hardware cutouts (`>= 24dp` horizontal / `>= 22dp` vertical floor on safe-area devices, `0dp` extra on rectangular desktops). Never zero physical hardware safe areas in fullscreen host bridges; pair refcounted `enter_fullscreen()` / `exit_fullscreen()` (synced via `bind_fullscreen_context` and `use_fullscreen_active()`) so `EuvAppShell` chrome hides and restores cleanly.
- **Zero-Overshoot Overlays & Symmetric Close Motion**: Animate transform/opacity only so layout is never recomputed mid-flight:
  - `EuvDrawer`, `EuvAppShell` mobile drawer, `EuvSheet`, and `EuvWebViewSheet`: `220ms EaseOutCubic` scrim fade + `260ms EaseOutQuint` panel slide (strictly monotonic, never overshooting springs) with symmetric close/retarget/drag-cancel transitions, interactive floating grabber handles (drag-to-close / drag-to-expand), and frame-locked native WebView viewport synchronization (`SceneTree::set_active_webview_node`, `sync_webview_sheet_frame`, `reload_webview_sheet_bridge`, iOS/macOS `WKWebView`, Android `WebView`, Web `<iframe>`).
  - `EuvRouterOutlet` coupled route slide: `260ms EaseOutCubic` (`220ms` cancel snap-back); `EuvBottomNav` active pill: `240ms EaseOutCubic` (`200ms` cancel).
  - `EuvModal`, `EuvAlertDialog`, `EuvPopover`, `EuvDropdown`, `EuvContextMenu`: symmetric open/close `EaseOutQuint` / `EaseOutCubic` fade/scale transitions (`NodeTransition::modal_enter`, `PointerEvents::None` set immediately on close initiation, `Display::None` applied on transition completion); fullscreen portals dismiss immediately via `SceneHandle::dismiss_portal_immediate` so full-viewport surfaces release on frame 1.
- **Zero-Stuck Overlay Dismissal**: Register every modal, drawer, sheet, popover, dropdown, and fullscreen portal in `EuvOverlayStack` (LIFO Back/Escape dismissal). On close, `on_pointer_cancel`, `on_cleanup`, or route change: cancel active transitions, immediately apply `PointerEvents::None` (and `Display::None` after symmetric close animation or immediately on unmount/route switch), and clear descendant hover/drag state.

## 5. Rich Content Fidelity & Single-Owner Scroll Containment

- **`EuvCodeBlock` & `EuvMarkdown`**: Render GFM (`EuvMarkdown`: alerts, math, no-ellipsis wrapped `EuvMarkdownTable` with full-area 2D scroll + fullscreen, `<details>`, footnotes, checklists; `TextSelectMode::None` by default) and native monospace `EuvCodeBlock` (`EuvCodeBlockSizeMode::AutoExpand` default, plus `AutoExpandHeight`, `AutoExpandWidth`, `Fixed`; `TextSelectMode::SelectAndCopy` excluding headers/line-number gutters) with `TextOverflow::Clip` (preserving leading indentation), WCAG-compliant VS Code `Eva Light Bold` (`#EBEEF5`) / `Eva Dark Bold` (`#282C34`) `CodeThemePalette`, single-border `radius_md` (`6.0px`) container with concentric header/scroll child radii, zero duplicate outer border wrappers, H+V scrolling, partial-selection copy action, and edge-to-edge fullscreen. Every clipped rounded container in `PaintPass` emits its outer rounded border strictly once after `PopClip`, and `DrawCommand::PushRoundedClip` enforces analytical SDF per-corner clipping across both `SoftwareRenderer` and GPU uber-shaders (`WGSL`, `MSL`, `GLSL ES 3.0`, `HLSL`). Every interactive hover target and floating tooltip/popover (`EuvTooltip`, `EuvPopover`, `EuvHoverCard`, `EuvEChart` tooltip, `EuvAppShell` brand controls, `EuvSteps`, `EuvBreadcrumb`, `EuvCollapsible`, `EuvMarkdown` links/checklists) MUST carry explicit 4px-grid padding (`SPACE_XS` / `SPACE_SM` / `SPACE_MD`) and spec-aligned corner radii (`radius_sm` / `radius_md`).
- **`EuvMermaid` & `EuvEChart`**: `EuvMermaid` renders all 11 native vector diagram families (`Flowchart`, `Sequence`, `State`, `Class`, `ER`, `Pie`, `Gantt`, `Timeline`, `Mindmap`, `XYChart`, `GitGraph`) with full-area 2D scrolling, zoom, and edge-to-edge fullscreen. `EuvEChart` renders Apache ECharts via `EuvChartOption` across 20+ series (`EuvChartSeriesData`: `Line`, `Bar`, `Pie`, `Scatter`, `EffectScatter`, `Radar`, `Candlestick`, `Boxplot`, `Heatmap`, `Treemap`, `Sunburst`, `Sankey`, `Funnel`, `Gauge`, `Graph`, `Tree`, `Parallel`, `Lines`, `ThemeRiver`, `PictorialBar`, `Custom`, `GeoMap`) with HiDPI `scale_bits`-keyed cached vector `DisplayList`, scale-aware crisp hover tooltips, outer rounded border halo/re-stroke after `PopClip` (zero corner clipping across tab switches), legends, DataZoom, VisualMap, Toolbox, and fullscreen (`EuvChartEncode::x_dimension`/`y_dimension`).
- **Universal Scroll Chaining & GestureArena**: Enforce exclusive `ActiveGesture` arbitration (`10dp` touch slop, `1.25x` axis hysteresis across `VerticalScroll`, `HorizontalScroll`, `RouteSwipe`, `DirectDrag`, `ScrollbarDrag`, `TextSelection`, `Pinch`) plus universal scroll chaining (`core/src/scene/event/`): Rule A non-overflowing containers never intercept; Rule B boundary overscroll clamps and chains leftover delta to the nearest scrollable ancestor while dynamically re-anchoring touch drag baselines at scroll limits (immediate reverse-direction scroll without lifting fingers) and driving flings from velocity history. Do NOT set `stop_scroll_propagation: true` on ordinary inline scrollables (`EuvCodeBlock`, `EuvMarkdownTable`, `EuvMermaid`, `EuvScrollArea`, `EuvVirtualList`, `EuvSlider`, `EuvCombobox`); reserve explicit scroll locks for Tier 0 overlay barriers (`Portal`/`Position::Fixed`) and interactive charts (`EuvEChart` DataZoom).

## 6. Verification & Related Skills

```sh
cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt && cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
cargo clippy -p euv-ui --all-features --all-targets -- -D warnings
cargo test -p euv-ui --no-default-features && cargo test -p euv-ui --features theme-shadcn && cargo test -p euv-ui --all-features
```

- Companion skills: [Euv Core](../euv/SKILL.md) · [Design Restoration](../euv-design-restoration/SKILL.md) · [AI Automation](../euv-ai-automation/SKILL.md) · [E2E Replay](../euv-e2e-replay/SKILL.md) · [AGENTS Governance](../../../AGENTS.md)
