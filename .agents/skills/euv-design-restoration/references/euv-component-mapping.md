# Native Euv & Euv-ui Component, Style, and Token Mapping

Authoritative mapping from visual UI structures, Figma Auto-Layout frames, design tokens, and bespoke graphics to idiomatic native Rust `euv` (`view!`, keyless `style!`, `euv-macros`, `euv-core`) and `euv-ui` components.

> **Important Boundary**: `euv` is a zero-WebView, zero-DOM, zero-VDOM native Rust UI engine. Follow `~/.agents/skills/euv-ui-standards` and [Euv-ui Design System](../../euv-ui-design-system/SKILL.md) for native `euv-ui` authoring, and do NOT use legacy WASM-DOM `html!`, `class!`, `var!`, `VirtualNode`, or `euv_button` macros. Always add `euv-ui` explicitly (`use euv::*; use euv_ui::*;`) because root `euv` re-exports `euv-core` and `euv-macros` only (never `euv-ui`).

---

## 1. Mandatory Macro & Style Authoring Idioms

### Compile-Time Hard Rules (`euv-macros` + `rust-standards`)

- **Pre-bound keyless `style!` ONLY**: Every `style! { ... }` block MUST live outside `view!` (either as a `let s: Style = style! { ... };` variable, a helper `fn`, or a reactive closure `let s = move || -> Style { ... style! { ... } };`).
- **One typed `StyleApply` rule per line, zero semicolons**: Legacy `key: value` entries, inline `style: { ... }` inside `view!`, loose style props inside `view!`, and semicolons inside `style!` are compile errors.
- **Named component attributes only**: Write `EuvButton { label: "Save" tokens: tokens }` — positional `EuvButton("Save")` is a compile error.
- **Custom components**: Derive `Props`, implement `#[component] impl MyWidget { fn render(&self) -> NodeId { ... } }`, and accept `style: Option<Style>` merged via `*style` inside a pre-bound `style!` block.
- **Closures outside `view!`**: Bind multi-statement event handlers, canvas painters, and reactive closures to `let` bindings or helper functions before `view! { ... }`.
- **Reactive state & accessors**: Mutate `Signal<T>` exclusively via `.set(...)` or `.set_if_changed(...)` (never `.update(...)`). Type-annotate all `let` bindings and closure parameters, and prefer Lombok getters (`tokens.get_palette()`, `palette.get_foreground()`) over direct `self.field` access.

### Idiomatic Native `euv` Restoration Pattern

```rust
use euv::*;
use euv_ui::*;

#[derive(Clone, Data, New, Props)]
pub struct MetricTile {
    pub(crate) label: String,
    pub(crate) value: String,
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
}

#[component]
impl MetricTile {
    fn render(&self) -> NodeId {
        let label_text: String = self.get_label().clone();
        let value_text: String = self.get_value().clone();
        let fallback_tokens: ThemeTokens = self.get_tokens();
        let extra_style: Option<Style> = self.get_style();
        let container_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(fallback_tokens);
            let palette: ThemePalette = live.get_palette();
            let geometry: ThemeGeometry = live.get_geometry();
            style! {
                FlexDirection::Column
                Width(Length::Percent(100.0))
                Padding(Edges::all(SPACE_LG))
                Gap(SPACE_XS)
                Overflow::Hidden
                Radius(geometry.get_radius_lg())
                Background(palette.get_card())
                Border::new(geometry.get_border_width(), palette.get_border())
                geometry.get_shadow_sm()
                extra_style
            }
        };
        let label_style = move || -> Style {
            let palette: ThemePalette = use_live_tokens(fallback_tokens).get_palette();
            style! {
                Width(Length::Percent(100.0))
                FontSize(12.0)
                FontWeight::Medium
                TextColor(palette.get_muted_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
            }
        };
        let value_style = move || -> Style {
            let palette: ThemePalette = use_live_tokens(fallback_tokens).get_palette();
            style! {
                Width(Length::Percent(100.0))
                FontSize(24.0)
                FontWeight::Bold
                TextColor(palette.get_card_foreground())
                Overflow::Hidden
                TextOverflow::Ellipsis
            }
        };
        view! {
            column {
                style: container_style
                text {
                    style: label_style
                    { label_text.as_str() }
                }
                text {
                    style: value_style
                    { value_text.as_str() }
                }
            }
        }
    }
}
```

### Complete Keyless `StyleApply` Property Reference (`core/src/style/sheet/impl.rs`)

| Category                      | Verified Keyless `StyleApply` Rules                                                                                                                                                                                                                            |
| :---------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Layout & Positioning**      | `Display`, `Position`, `Inset(Edges)`, `ZIndex(i32)`, `Overflow`, `AspectRatio(f32)`                                                                                                                                                                           |
| **Flex & Grid**               | `FlexDirection`, `FlexWrap`, `JustifyContent`, `AlignItems`, `AlignSelf`, `FlexBasis(Length)`, `FlexGrow(f32)`, `FlexShrink(f32)`, `GridColumns(...)`, `Gap(f32)`, `RowGap(f32)`, `ColumnGap(f32)`                                                             |
| **Sizing & Spacing**          | `Width(Length)`, `Height(Length)`, `MinWidth(Length)`, `MinHeight(Length)`, `MaxWidth(Length)`, `MaxHeight(Length)`, `Padding(Edges)`, `Margin(Edges)`                                                                                                         |
| **Paint, Border & Effects**   | `Background(Color)`, `LinearGradient`, `Border::new(width, color)`, `Radius(f32)`, `CornerRadius`, `Shadow`, `FocusRing`, `Opacity(f32)`, `Transform2D`                                                                                                        |
| **Typography & Selection**    | `TextColor(Color)`, `FontSize(f32)`, `FontWeight`, `FontFamily`, `LineHeight(f32)`, `LetterSpacing(f32)`, `TextAlign`, `TextOverflow`, `Italic(bool)`, `Underline(bool)`, `Strikethrough(bool)`, `TextSelectMode`, `Selectable(bool)`, `SelectionColor(Color)` |
| **Interaction & Composition** | `CursorIcon`, `PointerEvents`, `StopScrollPropagation(bool)`, `StopEventPropagation(bool)`, `Style`, `Option<Style>`                                                                                                                                           |

---

## 2. Built-in `view!` Primitives

| Primitive                         | Purpose & Typical Mapping                                                                                  |
| :-------------------------------- | :--------------------------------------------------------------------------------------------------------- |
| `view`                            | Generic box / container / absolute overlay / divider                                                       |
| `column`                          | Vertical flex stack (`FlexDirection::Column`)                                                              |
| `row`                             | Horizontal flex stack (`FlexDirection::Row`)                                                               |
| `grid`                            | Multi-column CSS-grid-like layout (`GridColumns(...)`)                                                     |
| `scroll`                          | Scrollable viewport with universal scroll chaining                                                         |
| `text`                            | Native HiDPI shaped text node (set `Width(Length::Percent(100.0))` to wrap cleanly inside cards)           |
| `image`                           | Zero-copy `ImageBuffer` bitmap surface                                                                     |
| `input`                           | Native editable text input primitive                                                                       |
| `canvas`                          | Retained/immediate vector `DisplayList` surface (`CanvasCaching::RetainedStatic` for static icons/emblems) |
| `portal`                          | Root-mounted overlay layer (modals, drawers, popovers, fullscreen portals)                                 |
| `fragment` / `slot` / `page_slot` | Grouping and composition slots without extra layout wrappers                                               |

---

## 3. Visual Pattern to `euv-ui` Component Catalog

### Shell, Layout & Navigation

| Visual Pattern in Mockup / Screenshot / PRD                     | Authoritative `euv-ui` Component                                                                          | Key Restoration Notes                                                                                                                                                                                                |
| :-------------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Full app chrome (sidebar + topbar + mobile drawer + bottom nav) | `EuvAppShell`                                                                                             | PC `>= 960px` persistent topbar + sidebar; Mobile `< 960px` topbar + drawer + floating `EuvBottomNav`; supports `auto_hide_chrome_on_scroll`, `brand_logo`, `top_bar_actions`, `breadcrumb`, `theme`, `route_signal` |
| Page root container & max-width centering                       | `EuvPage`, `EuvPageContainer`                                                                             | Responsive padding + `CONTENT_MAX_WIDTH` (`960px`)                                                                                                                                                                   |
| Page title & subtitle header                                    | `EuvHeader`, `EuvNavbar`, `EuvFooter`                                                                     | Concise 1–2 word mobile navbar titles with `TextOverflow::Ellipsis`                                                                                                                                                  |
| Sidebar route list / bottom capsule nav                         | `EuvSidebarNav`, `EuvBottomNav`, `EuvNavItem`                                                             | Pure percentage-flex active pill on `EuvBottomNav`; auto-scroll active sidebar item into view                                                                                                                        |
| Multi-route switching with state retention                      | `EuvRouter`, `EuvRouterOutlet`, `EuvLink`                                                                 | `PageRetention::Freeze` preserves scroll & state; triggers unconditional chrome reveal on switch                                                                                                                     |
| Horizontal tabs / segmented pill bar                            | `EuvTabs`, `EuvSegmented`                                                                                 | Single-line equal-width (`FlexBasis(Length::Px(0.0))` + `FlexGrow(1.0)`) + `TextOverflow::Ellipsis`                                                                                                                  |
| Breadcrumbs, pagination, steppers, accordion, TOC, menus        | `EuvBreadcrumb`, `EuvPagination`, `EuvSteps`, `EuvAccordion`, `EuvToc`, `EuvNavigationMenu`, `EuvMenubar` | Explicit 4px-grid hover padding & `radius_sm`/`radius_md` corners                                                                                                                                                    |
| Documentation chrome (TOC, prev/next pager, section nav, meta)  | `EuvDocToc`, `EuvDocPager`, `EuvDocSectionNav`, `EuvDocMetaBar`                                           | Full doc-site layout parity                                                                                                                                                                                          |

### Surfaces, Cards & Structural Containers

| Visual Pattern                                               | Authoritative `euv-ui` Component                                                                                                        | Key Restoration Notes                                                          |
| :----------------------------------------------------------- | :-------------------------------------------------------------------------------------------------------------------------------------- | :----------------------------------------------------------------------------- |
| Elevated surface card / KPI stat card / KPI grid             | `EuvCard`, `EuvStatCard`, `EuvStatGrid`, `EuvPanel`                                                                                     | `Overflow::Hidden` on cards; outer rounded border emitted once after `PopClip` |
| Responsive grid, spacing, divider, aspect ratio, split panes | `EuvGrid`, `EuvSpace`, `EuvDivider`, `EuvSeparator`, `EuvAspectRatio`, `EuvSplitter`, `EuvResizable`, `EuvCollapsible`, `EuvScrollArea` | Never set `StopScrollPropagation(true)` on ordinary inline `EuvScrollArea`     |

### Buttons, Controls & Forms

| Visual Pattern                                                     | Authoritative `euv-ui` Component                                                                                                | Key Restoration Notes                                                                                             |
| :----------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------ | :---------------------------------------------------------------------------------------------------------------- |
| Primary/secondary/outline/ghost/destructive/link/icon buttons      | `EuvButton`, `EuvButtonGroup`, `EuvActionRow`                                                                                   | Use `EuvActionRow` for equal-width single-row action bars; `InteractionRole` guarantees contrast across 34 themes |
| Toggles, switches, checkboxes, radios, sliders, ratings            | `EuvToggle`, `EuvToggleGroup`, `EuvSwitch`, `EuvCheckbox`, `EuvRadioGroup`, `EuvSlider`, `EuvRating`                            | Micro-motion `MOTION_MICRO_SECS = 0.22s`; full-pill `RADIUS_PILL` on tracks/thumbs                                |
| Text inputs, OTP, number steppers, textareas, tag inputs, forms    | `EuvForm`, `EuvField`, `EuvLabel`, `EuvInput`, `EuvInputGroup`, `EuvInputOtp`, `EuvTextarea`, `EuvNumberInput`, `EuvTagInput`   | Use `EuvField` for unified label + control + inline error message                                                 |
| Dropdowns, selects, searchable comboboxes, date/time/color pickers | `EuvDropdown`, `EuvSelect`, `EuvNativeSelect`, `EuvCombobox`, `EuvDatePicker`, `EuvTimePicker`, `EuvCalendar`, `EuvColorPicker` | Trigger height `geometry.get_control_md()`; popup width matched 1:1 to trigger                                    |

### Overlays, Feedback & Navigation Portals

| Visual Pattern                                                      | Authoritative `euv-ui` Component                                                                                             | Key Restoration Notes                                                                                       |
| :------------------------------------------------------------------ | :--------------------------------------------------------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------- |
| Centered dialog / destructive confirmation / command palette        | `EuvModal`, `EuvAlertDialog`, `EuvCommand`                                                                                   | Register in `EuvOverlayStack` (LIFO Back/Escape); use `EuvCommand::frameless(true)` inside `EuvModal`       |
| Side slide-over drawer / mobile bottom sheet / in-app WebView sheet | `EuvDrawer`, `EuvSheet`, `EuvWebViewSheet`, `EuvExternalLink`                                                                | Monotonic zero-overshoot `EaseOutQuint`/`EaseOutCubic`, reactive `SafeAreaInsets`, interactive drag grabber |
| Anchored popover, hover card, tooltip, right-click menu             | `EuvPopover`, `EuvHoverCard`, `EuvTooltip`, `EuvContextMenu`                                                                 | `Z_INDEX_TOOLTIP (140)` / `Z_INDEX_FLOATING (150)`; explicit 4px-grid padding                               |
| Toasts, banners, alerts, progress, loading skeletons, empty states  | `EuvToast`, `EuvSonner`, `EuvNotification`, `EuvAlert`, `EuvProgress`, `EuvSkeleton`, `EuvSpinner`, `EuvLoading`, `EuvEmpty` | Semantic `EuvTone` colors with guaranteed readable foreground                                               |

### Data Display, Rich Content, Media, AI Chat & 3D

| Visual Pattern                                                             | Authoritative `euv-ui` Component                                                                                              | Key Restoration Notes                                                                                                                                                                                               |
| :------------------------------------------------------------------------- | :---------------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Typography, badges, tags, avatars, vector icons, keycaps                   | `EuvTypography`, `EuvBadge`, `EuvTag`, `EuvAvatar`, `EuvIcon` (`EuvIconName`), `EuvKbd`                                       | Prefer native vector `EuvIcon` (`Copy`, `Check`, `Maximize`, `Minimize`, `Close`, `Search`, `Sun`, `Moon`, `Palette`, `Menu`, `Play`, `Pause`, `Refresh`, `Trash`, `ChevronDown`, `ArrowLeft`, `ArrowRight`)        |
| Lists, trees, timelines, tables, data tables, virtualized lists, carousels | `EuvList`, `EuvItem`, `EuvTree`, `EuvTimeline`, `EuvTable`, `EuvDataTable`, `EuvVirtualList`, `EuvCarousel`                   | Use `EuvVirtualList` for large datasets (>100 rows) to preserve 0-alloc scroll speed                                                                                                                                |
| Markdown, syntax-highlighted code blocks, Mermaid diagrams                 | `EuvMarkdown` (`EuvMarkdownTable`), `EuvCodeBlock`, `EuvMermaid`                                                              | GFM/math/alerts; `EuvCodeBlockSizeMode::AutoExpand` + `TextOverflow::Clip`; 11 vector Mermaid families + 2D scroll + fullscreen                                                                                     |
| Charts & dashboards (20+ ECharts series or lightweight chart)              | `EuvEChart` (`EuvChartOption`), `EuvChart`                                                                                    | Full Apache ECharts parity (`Line`, `Bar`, `Pie`, `Scatter`, `Radar`, `Candlestick`, `Heatmap`, `Treemap`, `Sunburst`, `Sankey`, `Gauge`, `Graph`, `GeoMap`, etc.) with zero top clipping, DataZoom, and fullscreen |
| Video, audio, PDF, AI chat bubbles/traces/attachments                      | `EuvVideoPlayer`, `EuvAudioPlayer`, `EuvPdfViewer`, `EuvBubble`, `EuvAttachment`, `EuvTrace`, `EuvMarker`, `EuvQuestionnaire` | Media playback freezes to 0% CPU/GPU on `SystemEvent::Background`                                                                                                                                                   |
| Interactive 3D viewport / Blender / glTF / shader studio                   | `EuvViewport3D` (`World3D`, `Renderer3D`)                                                                                     | Camera sync, inspector rail, full GPU shader parity across Metal/GLES3/D3D11/WebGL2, edge-to-edge fullscreen                                                                                                        |

---

## 4. Theme Tokens & 1:1 Brand Override Recipe

### Standard Multi-Scheme Resolution (17 Schemes x 2 Modes)

- Schemes: `Shadcn`, `Cupertino`, `Material`, `Fluent`, `AntDesign`, `Bootstrap`, `DaisyUi`, `Geist`, `HeroUi`, `Linear`, `Mantine`, `Monochrome`, `Notion`, `Park`, `Radix`, `Stripe`, `Supabase`.
- Initialize once at app root:
  ```rust
  let theme_state: UiThemeState = use_theme(DesignScheme::Shadcn, ThemeMode::Light);
  provide_theme(theme_state.clone());
  ```
- Read reactively inside style closures with `let live: ThemeTokens = use_live_tokens(fallback_tokens);`.
- Pair backgrounds and foregrounds via `live.surface(SurfaceRole::Card)` or `live.interaction_colors(InteractionRole::OutlineSurface, active, hovered, pressed)` so text contrast never drops below WCAG `4.5:1` (`3.0:1` for muted/UI chrome).

### Exact 1:1 Brand Mockup Override Pattern

When restoring an external design mockup or screenshot with specific brand colors, corner radii, or control heights that differ from the 17 built-in presets:

1. Start from the closest `DesignScheme` baseline (`ThemeTokens::resolve(scheme, mode)`).
2. Construct a dedicated helper `fn resolve_brand_tokens(mode: ThemeMode) -> ThemeTokens` that overrides the exact `ThemePalette` fields (`background`, `foreground`, `card`, `card_foreground`, `primary`, `primary_foreground`, `secondary`, `muted`, `muted_foreground`, `accent`, `border`, `ring`, `overlay`, semantic statuses) and `ThemeGeometry` fields (`radius_sm`..`radius_xl`, `control_sm`..`control_lg`, `font_body`/`heading`/`title`, `shadow_xs`..`shadow_lg`) for BOTH `ThemeMode::Light` and `ThemeMode::Dark`.
3. Verify every paired text/surface contrast using `UiAnomalyAuditor::wcag_contrast_ratio(fg, bg)` or `ThemeTokens::readable_foreground_on(bg)`.
4. Never scatter raw `Color::from_rgb(...)` literals across 20 widgets — centralize all brand literals inside the single brand token module so theme switching, hover states, and 1:1 calibration remain maintainable.

---

## 5. Bespoke Vector Graphics, Custom Layouts & 3D Scenes

When a screenshot, mockup, or video contains elements outside standard form/card components (custom logos, bespoke gauges, curved glass cards, decorative vector waves, custom sparklines, or 3D product hero scenes):

- **Vector Art & Custom Icons**: Use `canvas` with `DisplayList` primitives (rounded rects, bezier/polyline paths, arcs, gradients, strokes) and `CanvasCaching::RetainedStatic` when static. Multiply stroke/raster geometry cleanly by physical `scale_factor` so lines stay razor-sharp at `1x`, `2x`, and `3x` DPR.
- **Interactive / Animated Visuals**: Drive canvas/shader/3D parameters from reactive signals or deterministic `dt` frame stepping with zero heap allocations per frame, and freeze completely when `App::is_background_frozen()` is true.
- **Embedded 3D**: Mount `EuvViewport3D` backed by `World3D` + `Renderer3D`, exposing a single crisp Fullscreen toggle button with `resolve_fullscreen_safe_layout(viewport, safe_area)` clearance.
