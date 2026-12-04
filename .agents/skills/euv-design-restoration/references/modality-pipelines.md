# Multimodal Input-to-Euv Conversion Pipelines

Detailed step-by-step workflows for restoring **Images / Screenshots**, **Design Mockups**, **Videos / Recordings**, **Natural-Language Descriptions**, and **Multimodal Combinations** into 1:1 native Rust `euv` + `euv-ui` code.

---

## 1. Images and Screenshots

Use this pipeline when the input is one or more static UI captures, app screenshots, web/mobile page images, or visual reference photos.

### Step 1.1: Direct Visual & Resolution Audit

1. Inspect every input image directly with `read_file` before writing any code. Never rely on a textual summary when the actual image is available.
2. Record the image's exact pixel dimensions (`W x H`), inferred device scale factor (`1x`, `2x`, `3x`), logical viewport (`W / DPR x H / DPR`), device posture (mobile phone with notch/island, tablet, desktop window, watch, ultrawide), and color polarity (`ThemeMode::Light` or `ThemeMode::Dark`).
3. For dense screens (dashboards, charts, toolbars, icon grids, small tables), crop high-detail subregions into scratch PNGs and inspect them with `read_file` so 1px borders, micro-icons, badge radii, and typography weights are never guessed.

### Step 1.2: Structural & Layer Decomposition

Break the screenshot into an explicit scene-tree blueprint before coding:

- **Shell & Safe-Area Chrome**: Status bar / top safe-area inset, top navigation bar (brand emblem, page title, action icons), persistent sidebar or collapsible drawer, floating/docked bottom navigation capsule, sticky headers, and bottom home indicator inset.
- **Z-Index Layers**: Content (`Z_INDEX_CONTENT = 1`), sticky chrome (`100`), tooltips (`140`), floating popovers/dropdowns (`150`), scrim backdrops (`200`), drawers/sheets (`201`), modals (`1000`), toasts (`1100`), edge-to-edge fullscreen (`1200`).
- **Layout Geometry**: Identify exact outer page padding, max readable width, grid column counts and aspect ratios, flex row/column directions, `JustifyContent` / `AlignItems` alignment, fixed vs. fluid regions (`FlexGrow(1.0)` + `FlexShrink(1.0)` + `MinWidth(Length::Px(0.0))`), and clipping containers (`Overflow::Hidden`).
- **Scroll Boundaries**: Mark vertical page scroll roots, horizontal carousels/chip bars, and nested 2D scrollables (tables, code blocks, charts, diagrams). Ensure non-overflowing inner containers never trap parent scroll.

### Step 1.3: Exact Visual Token Extraction

Extract every visual property systematically:

1. **Colors & Surfaces**: Sample canvas `background`, elevated `card`/`panel` fills, muted/tinted sub-surfaces, primary/secondary/accent fills, destructive/success/warning badges, exact text hierarchy (`foreground`, `muted_foreground`, disabled), hairline `border` opacity/color, backdrop `overlay` alpha, and multi-stop `LinearGradient` angles and stops.
2. **Typography**: Identify font family (`FontFamily::SansSerif` vs `FontFamily::Monospace`), exact logical `FontSize`, `FontWeight` (`Thin`..`Black`), `LineHeight`, `LetterSpacing`, `TextAlign`, single-line `TextOverflow::Ellipsis` vs multi-line wrapping (`Width(Length::Percent(100.0))`), and tabular/numeric alignment in KPIs or tables.
3. **Geometry & Elevation**: Measure corner radii (`radius_sm`..`radius_xl`, per-corner `CornerRadius`, or `RADIUS_PILL` for pills/circles), `Border::new(width, color)` hairlines, control heights (`control_sm` / `control_md` / `control_lg` or exact mockup height), spacing rhythm (snap to 4px `SPACE_*` grid when consistent, or exact logical pixels when a brand mockup specifies bespoke rhythm), and drop/ambient `Shadow` offsets, blur radius, spread, and alpha.
4. **Icons, Illustrations & Media**:
   - Standard UI icons -> crisp vector `EuvIcon` (`EuvIconName`) sized to exact pixel dimensions with matching stroke contrast.
   - Brand emblems, custom icons, sparklines, progress rings, decorative blobs -> native `canvas` (`DisplayList` vector paths/shapes with `CanvasCaching::RetainedStatic` and physical `scale_factor` scaling).
   - Photographic assets, avatars, product thumbnails -> `image` (`ImageBuffer`) with explicit aspect ratio (`EuvAspectRatio` or `AspectRatio`) and rounded clipping (`Overflow::Hidden` + `Radius(...)`).

### Step 1.4: Theme Strategy (Standard vs. Bespoke Brand 1:1)

- **In-System Page / Component**: Map extracted roles to `ThemeTokens` (`ThemePalette` + `ThemeGeometry`) via `use_live_tokens(tokens)`, `ThemeTokens::surface(SurfaceRole)`, and `ThemeTokens::interaction_colors(InteractionRole, ...)`. Zero hardcoded color literals inside business views.
- **External Brand Screenshot Requiring Exact Palette Match**: Derive a bespoke `ThemeTokens` struct from the nearest `DesignScheme` and override `ThemePalette` / `ThemeGeometry` fields at the theme boundary (providing BOTH the exact reference polarity AND a contrast-verified opposite Light/Dark polarity), then pass that `ThemeTokens` down via `provide_theme` / `use_live_tokens` so the rendered pixels match the screenshot 1:1 while preserving clean theme architecture.

### Step 1.5: Synthesizing Missing Interactive & Responsive States

A static screenshot shows only one viewport and one state. Complete the restoration by adding:

- Real interactive state machines (`Signal` / `state!`) for tabs, segmented controls, filters, search inputs, switches, checkboxes, dropdowns, drawers, modals, and pagination visible in the screenshot.
- Hover, pressed, focus-ring (`FocusRing`), active, and disabled states without layout reflow (paint-only hover changes; never mutate border width on `:hover`).
- Responsive adaptations across `Compact` (`< 768px`), `Medium` (`768..1023px`), and `Expanded` (`>= 1024px`) while guaranteeing exact 1:1 parity at the screenshot's native viewport size.

---

## 2. Design Mockups (Figma, Sketch, MasterGo, Pixso, XD)

Use this pipeline when the input includes structured design files, exported artboards, inspector CSS/JSON/token exports, design system specs, or annotated wireframes.

### Step 2.1: Artboard, Token & Spec Ingestion

1. Inspect rendered artboard previews visually via `read_file` AND read any attached structured metadata (Figma REST/MCP node trees, design token JSON, CSS variables, typography tables, redline specs).
2. Extract the full variable/token table first: primitive palette -> semantic color roles (Light & Dark) -> spacing scale -> radius ramp -> shadow ramp -> typography styles -> breakpoint definitions.
3. Inventory all component definitions and variant axes (`variant`, `size`, `state`, `icon_position`, `density`) so reusable components are authored once as `#[derive(Props)]` + `#[component]` structs accepting `style: Option<Style>`.

### Step 2.2: Auto-Layout to Native `euv` Layout 1:1 Translation

| Design Tool Property (Figma / MasterGo / Pixso / Sketch) | Native `euv` `view!` / Keyless `style!` Equivalent                                                     |
| :------------------------------------------------------- | :----------------------------------------------------------------------------------------------------- |
| Frame (Auto-Layout Horizontal)                           | `row { style: ... }` or `FlexDirection::Row`                                                           |
| Frame (Auto-Layout Vertical)                             | `column { style: ... }` or `FlexDirection::Column`                                                     |
| Frame (Auto-Layout Wrap)                                 | `FlexWrap::Wrap` + `RowGap(...)` + `ColumnGap(...)`                                                    |
| CSS Grid / Multi-column Bento                            | `grid { style: ... }` + `GridColumns(...)` + `Gap(...)`                                                |
| `Fill container` (main or cross axis)                    | `FlexGrow(1.0)` + `FlexShrink(1.0)` + `MinWidth(Length::Px(0.0))` (or `Width(Length::Percent(100.0))`) |
| `Hug contents`                                           | Omit fixed width/height (default intrinsic sizing); `FlexShrink(0.0)` on icons/badges                  |
| `Fixed width / height`                                   | `Width(Length::Px(w))` / `Height(Length::Px(h))` + `MinWidth` / `MaxWidth` bounds                      |
| `Space between` / `Packed`                               | `JustifyContent::SpaceBetween` / `Start` / `Center` / `End` / `SpaceAround`                            |
| Cross-axis alignment                                     | `AlignItems::Start` / `Center` / `End` / `Stretch` / `Baseline` (or child `AlignSelf`)                 |
| Padding (`T, R, B, L` / `V, H` / uniform)                | `Padding(Edges::new(t, r, b, l))` / `Edges::symmetric(v, h)` / `Edges::all(v)`                         |
| Item spacing                                             | `Gap(px)` or separate `RowGap(px)` / `ColumnGap(px)`                                                   |
| `Clip content`                                           | `Overflow::Hidden` (outer rounded border auto-emitted once after `PopClip`)                            |
| `Absolute position` / Constraints                        | `Position::Absolute` + `Inset(Edges::new(t, r, b, l))` + `ZIndex(...)`                                 |
| Independent corner radii                                 | `CornerRadius::new(tl, tr, br, bl)` (uniform -> `Radius(r)`, pill -> `Radius(RADIUS_PILL)`)            |
| Linear gradient fill                                     | `LinearGradient::new(angle_deg, stops)`                                                                |
| Drop shadow / Layer elevation                            | `Shadow::new(offset_x, offset_y, blur, spread, color)`                                                 |
| Stroke (`1px` inside/center)                             | `Border::new(width, color)`                                                                            |
| Text truncation (`Truncate text`)                        | `Overflow::Hidden` + `TextOverflow::Ellipsis` + `Width(Length::Percent(100.0))`                        |
| Scrollable frame (`Horizontal` / `Vertical`)             | `scroll { ... }` or `EuvScrollArea` (never set `StopScrollPropagation(true)` on inline scrollables)    |

### Step 2.3: Multi-Artboard Responsive & Prototype Flow Stitching

1. Map artboards across breakpoints (`360–390px` Mobile, `768px` Tablet, `1280–1440px` Desktop) to `use_breakpoint()`, `use_viewport_size()`, and `EuvAppShell` (`DESKTOP_LAYOUT_BREAKPOINT = 960.0`).
2. Stitch prototype flow arrows (screen-to-screen transitions, modal triggers, sheet opens, tab switches, back navigation) into `EuvRouter` / `EuvRouterOutlet` (`PageRetention::Freeze`) and `EuvOverlayStack` (LIFO Back/Escape dismissal).
3. Wire all form fields (`EuvField`, `EuvInput`, `EuvSelect`, `EuvCombobox`, `EuvDatePicker`, `EuvSwitch`, `EuvCheckbox`, `EuvSlider`) to live reactive signals with validation and error copy from the mockup's error states.

### Step 2.4: Wireframe & Low-Fidelity Spec Elevation

When a mockup is a structural wireframe rather than a hi-fi visual spec:

- Preserve 100% of the wireframe's spatial architecture, hierarchy, proportions, and interaction flow.
- Elevate visual styling cleanly onto the target `DesignScheme` (`ThemeTokens`, 4px `SPACE_*` grid, WCAG contrast, `EuvIcon` vector chrome, crisp typography hierarchy) so the output is production-ready with zero unfinished placeholder boxes.

---

## 3. Videos, Screen Recordings, and Interactive Prototypes

Use this pipeline when the input is an `.mp4`, `.mov`, `.webm`, `.gif`, Lottie/motion reference, or screen recording demonstrating animations, gestures, transitions, scroll physics, or 2D/3D canvas dynamics.

### Step 3.1: Keyframe & Timeline Extraction

Extract frames cleanly into a temporary scratch folder (NEVER inside `~/.agents` or the repo working tree):

```sh
# 1. Inspect duration, FPS, and pixel resolution
ffprobe -v error -select_streams v:0 \
  -show_entries stream=width,height,r_frame_rate,nb_frames,duration \
  -of default=noprint_wrappers=1 reference.mp4

# 2. Extract dense timeline frames (e.g. 20 fps for fast micro-interactions)
ffmpeg -i reference.mp4 -vf "fps=20" /tmp/euv-ref-frames/frame_%04d.png

# 3. Build an annotated 5-column contact sheet for rapid timeline inspection
ffmpeg -i reference.mp4 -vf "fps=10,scale=360:-1,tile=5x6" -frames:v 1 /tmp/euv-ref-frames/contact_sheet.png
```

Inspect the contact sheet AND critical individual keyframes (`t0` rest, `t_start` gesture onset, `25%`, `50%`, `75%` mid-flight, `t1` settled, and reverse/cancel frames) directly with `read_file`.

### Step 3.2: Motion, Curve & Stagger Decomposition

For every animated element or transition in the recording, record a concrete motion table:

- **Trigger**: Tap/click, hover enter/leave, pointer drag/swipe, scroll delta, route change, timer, or sensor/simulation tick.
- **Animated Properties**: Prefer GPU/compositor-friendly `Transform2D` (translate/scale/rotate) and `Opacity` so layout is NOT recomputed mid-flight; track color transitions, clip reveals, or custom canvas/3D parameters separately.
- **Timing**: Start delay (`ms`), stagger offset between siblings (`ms`), total duration (`ms`), and symmetric/asymmetric exit duration (`ms`).
- **Easing Fit**: Compare element displacement at `25%`, `50%`, and `75%` of transition time against `euv`'s `Easing` curves:
  - Fast start, long silky settle -> `Easing::EaseOutQuint` (`MOTION_EASE_ENTER`)
  - Crisp deceleration / exits -> `Easing::EaseOutCubic` (`MOTION_EASE_EXIT`)
  - Accelerating exit -> `Easing::EaseInCubic`
  - Symmetric S-curve -> `Easing::EaseInOutCubic`
  - Linear scrub / progress -> `Easing::Linear`
  - Expressive non-edge floating card bounce -> `Easing::SpringGentle` / `Easing::SpringSnappy` / `Easing::EaseOutBack`

### Step 3.3: Mandatory Motion & Gesture Invariants in `euv`

1. **Strict Zero-Overshoot on Edge-Anchored Surfaces**: `EuvDrawer`, `EuvSheet`, `EuvWebViewSheet`, `EuvAppShell` mobile drawer/top bar/bottom nav, and route slides MUST use strictly monotonic curves (`EaseOutQuint` / `EaseOutCubic` / `EaseInCubic`) — NEVER overshooting springs that expose empty gaps behind screen edges.
2. **1:1 Direct Manipulation & Scrub Coupling**: Couple horizontal route swipes, drawer pulls, and bottom-sheet drags 1:1 to live finger displacement (`Context::get_swipe_drag_offset` / `GestureArena`), including interactive floating grabbers (`drag-to-close` and `drag-to-expand`) and snap-back cancel transitions.
3. **Exclusive Gesture Ownership & Universal Scroll Chaining**: Honor `ActiveGesture` arbitration (`10dp` slop, `1.25x` axis hysteresis across `VerticalScroll`, `HorizontalScroll`, `RouteSwipe`, `DirectDrag`, `ScrollbarDrag`, `TextSelection`, `Pinch`). Never set `StopScrollPropagation(true)` on ordinary inline scrollables; allow boundary overscroll to chain seamlessly to ancestor containers with immediate reverse-direction re-anchoring.
4. **Clean Cancellation & State Reset**: Cancel active transitions and reset drag/pressed state immediately on `PointerCancel`, focus loss, route change, `SystemEvent::Inactive`, or `SystemEvent::Background`. Never kill descendant `EuvBottomNav` pill transitions when revealing shell chrome (`cancel_node_transitions`, not `cancel_subtree_transitions`).
5. **Reduced Motion & 0% Background Freeze**: Respect `MOTION_REDUCED_SECS` (`0.001s`) when Reduced Motion is active. Suspend continuous animations, timers, media playback, and 2D/3D loops completely on `SystemEvent::Background` (`App::is_background_frozen() == true`, `layout_nodes == 0`, `draw_commands == 0`, `pixels_shaded == 0`) and resume losslessly on `SystemEvent::Foreground`.
6. **Zero-Alloc High-Hz Steadiness**: Keep per-frame animation callbacks, canvas painters, and 3D render loops allocation-free in steady state to sustain `240Hz <= 4.17ms`, `360Hz <= 2.78ms`, and `480Hz <= 2.08ms` frame budgets.

---

## 4. Natural-Language Descriptions and PRDs

Use this pipeline when the user provides a text prompt, feature specification, user story, or product requirements document without visual mockups.

### Step 4.1: Pre-Code Visual & Interaction Blueprint

Before emitting Rust code, turn prose requirements into an explicit concrete design specification:

1. **Information Architecture & Shell**: Define routes, navigation chrome (`EuvAppShell` sidebar/topbar/mobile bottom nav), primary/secondary page regions, and mobile vs. desktop layout transformations.
2. **Visual Language & Tokens**: Choose the matching `DesignScheme` (from the 17 built-in schemes, defaulting to `DesignScheme::Shadcn` unless a domain language like `Cupertino`, `Linear`, `Stripe`, `Material`, or a bespoke brand palette is requested) with full `ThemeMode::Light` and `ThemeMode::Dark` support.
3. **Typography & Spatial Hierarchy**: Specify distinct display title, section heading, card title, metric KPI, body, and muted caption scales snapped to the 4px `SPACE_*` spatial grid (`4 / 8 / 12 / 16 / 20 / 24px`).
4. **Realistic Domain Content (Zero Placeholders)**: Author authentic, coherent labels, metrics, table rows, charts, empty/error copy, and actions matching the described product — NEVER write `"Lorem ipsum"`, `"Item 1"`, `"TODO"`, or inert stub buttons.

### Step 4.2: Complete Interactive State Matrix

Every described screen MUST implement and verify all relevant states:

- **Primary Flow**: Navigation, search/filter/sort, tab/segmented switching, create/edit/delete mutations via reactive `Signal` / `state!` / `#[store]` / `computed!`.
- **Feedback & Overlays**: Confirmation `EuvAlertDialog` / `EuvModal`, slide-over `EuvDrawer` / `EuvSheet`, contextual `EuvPopover` / `EuvDropdown` / `EuvTooltip`, status `EuvToast` / `EuvNotification` registered with `EuvOverlayStack`.
- **Edge States**: Empty state (`EuvEmpty` with recovery CTA), loading skeleton (`EuvSkeleton` / `EuvSpinner`), inline form validation error (`EuvField::error`), long-text truncation (`TextOverflow::Ellipsis` or bounded wrapping with `Overflow::Hidden`), and live Light/Dark theme switching without layout jump.

---

## 5. Multimodal Synthesis and Conflict Resolution

Real requests frequently combine modalities — for example, a Figma screenshot + a screen recording of a drawer gesture + natural-language requirements for new filters, Dark mode, or brand color adjustments.

### Precedence Hierarchy (Highest to Lowest)

1. **Explicit User Instructions / Deltas**: Direct user requests ("switch primary to `#2563EB`", "add a date range filter in the top bar", "support both Light and Dark") override all static/video references where they conflict.
2. **Videos / Screen Recordings**: Authoritative for motion curves, transition durations, stagger choreography, gesture drag thresholds, scroll-linked behaviors, and live hover/press/active feedback.
3. **Design Mockups & High-Res Screenshots**: Authoritative for exact static geometry, proportions, spacing, typography hierarchy, colors, borders, radii, shadows, iconography, and visual density.
4. **Natural-Language Descriptions / PRDs**: Authoritative for business logic, state transitions, validation rules, edge cases (loading/empty/error), copy, and responsive breakpoints not depicted in a single static frame.

### Mandatory Adaptation & Transparency Rule

Whenever strict 1:1 literal reproduction would violate a hard `euv` platform safety invariant (for example: text contrast below WCAG `4.5:1` / `3.0:1`, controls colliding with hardware SafeArea notches/Dynamic Island, scroll traps blocking parent scrolling, or hover border-width jitter), preserve the exact visual intent while fixing the root cause cleanly — and note the exact adaptation in your verification summary.
