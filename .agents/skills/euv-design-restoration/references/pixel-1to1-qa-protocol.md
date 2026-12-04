# Pixel, Layout, and Motion 1:1 QA Verification Protocol

Deterministic verification loop ensuring every restored `euv` + `euv-ui` screen matches its source image, design mockup, video recording, or natural-language specification at 1:1 detail quality across desktop, mobile, Light/Dark modes, and high-refresh targets.

---

## 1. Mandatory Viewport, DPR & Polarity Matrix

Never validate only one desktop screenshot. Capture and verify across:

| Pass                | Viewport (Logical)             | DPR                            | Mode / Posture                      | Required Goal                                                                       |
| :------------------ | :----------------------------- | :----------------------------- | :---------------------------------- | :---------------------------------------------------------------------------------- |
| **Reference Exact** | Exact reference `W x H`        | Reference DPR (`1x`/`2x`/`3x`) | Reference `ThemeMode`               | Strict 1:1 overlay & pixel/bounding-box parity against source image/mockup/keyframe |
| **Compact Small**   | `360 x 780`                    | `2x` / `3x`                    | `Light` & `Dark` + SafeArea insets  | Zero horizontal overflow, zero clipped text, zero mobile scrollbars                 |
| **Compact Phone**   | `390 x 844`                    | `2x` / `3x`                    | `Light` & `Dark` + Notch/Bottom bar | Mobile drawer, floating `EuvBottomNav`, SafeArea & route-switch chrome reveal       |
| **Tablet / Medium** | `768 x 1024`                   | `2x`                           | `Light` & `Dark`                    | Medium rail / 2-column adaptive grid parity                                         |
| **Desktop / PC**    | `1280 x 800` & `1440 x 900`    | `2x`                           | `Light` & `Dark`                    | Persistent PC topbar (`>= 960px`), sidebar alignment, desktop scrollbars intact     |
| **Fullscreen**      | Full viewport + curved corners | Native DPR                     | Fullscreen portal active            | `Z_INDEX_FULLSCREEN (1200)`, 0 outer padding/radius, safe-area HUD clearance        |

---

## 2. Deterministic Same-Frame Capture & Automation Pipeline

### Headless Rust Driver (`euv-automation`)

Use `UiAutomator` and `AiSchemaProtocol` inside integration tests or a headless verification harness to guarantee the layout tree and RGBA framebuffer belong to the exact same rendered frame:

```rust
let mut driver: UiAutomator<'_> = UiAutomator::new(&mut app);
let _ = driver.resize(reference_w, reference_h)?;
let _ = driver.step_frames(2)?;

// 1. Same-frame synchronized layout + RGBA capture
let capture: AiSameFrameCapture = AiSchemaProtocol::capture_same_frame(
    driver.app_ref(),
    true,  // include layout tree
    true,  // include RGBA pixels
    None,
);
assert!(capture.get_synced());

// 2. Full 10-rule automated UI anomaly audit
let strict_config: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
driver.assert_no_ui_anomalies(&strict_config)?;

// 3. Layout snapshot anomaly assertion
let snapshot: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(driver.app_ref(), true);
assert!(snapshot.get_anomalies().is_empty());
```

### Real Platform Visual Capture Commands

- **Headless Software Reference**: `cargo run -p euv-example -- --headless --software` (or your app binary's headless flag).
- **Web (WASM / WebGL2)**: Build via `euv build --target web --release --verify`, serve locally, capture exact viewport/DPR PNGs via headless Chrome CDP (`deviceScaleFactor` matched to reference), verify 0 console/WASM/GL errors, 0 `putImageData`, 0 steady-state idle rAF loops.
- **macOS Native (Metal)**: Launch built `.app` / binary at exact window size, capture window PNG, inspect HiDPI crispness.
- **iOS Simulator (Metal)**: `xcrun simctl io booted screenshot /tmp/euv-qa/ios.png`.
- **Android Emulator (GLES 3.0)**: `adb exec-out screencap -p > /tmp/euv-qa/android.png`.

Always inspect rendered screenshots directly with `read_file` — never rely solely on numeric assertions.

---

## 3. Automated 10-Rule `UiAnomalyAuditor` Gate

Every restored screen MUST pass all 10 `UiAnomalyRule` checks cleanly (`UiAnomalyReport::assert_clean()`):

1. **`EdgeFlushInset`**: No bordered child card/panel/table sits flush against or protrudes outside a bordered rounded parent card.
2. **`ClippedOrOverflowingContent`**: No visible text, control, or child clips unintentionally outside a non-`ScrollView` `Overflow::Hidden` ancestor.
3. **`SafeAreaCollision`**: No interactive control or text intersects `safe_area.top`, and scrollable bottoms clear `vp_h - safe_area.bottom`.
4. **`SiblingOverlap`**: No in-flow sibling controls, labels, or cards overlap unintentionally.
5. **`ContrastFloor`**: Every visible text run meets WCAG 2.1 contrast (`>= 4.5:1` body/labels, `>= 3.0:1` large/muted/UI elements) against its true alpha-composited ancestor background.
6. **`SiblingControlHeightParity`**: Interactive controls inside the same horizontal `FlexDirection::Row` bar maintain uniform height.
7. **`ScrollTrapWithoutChaining`**: No inline `ScrollView` blocks scroll propagation (`stop_scroll_propagation == false`), and boundary wheel/touch scroll chains cleanly to parent scrollables.
8. **`ReactiveRenderCoherency`**: Clicking any interactive control updates rendered RGBA pixels on the next frame (`audit_click_repaints`).
9. **`DisplayListZOrder`**: No rendered text command is occluded by a later opaque fill primitive in the same layer and region.
10. **`DualScrollRegion`**: No bounded widget or subtree exposes two competing scroll regions on the same axis simultaneously.

---

## 4. Side-by-Side & Quantitative Pixel / Bounding-Box Diffing

When restoring from an **Image**, **Design Mockup**, or **Video Keyframe**:

1. **Generate a 3-Panel Inspection Sheet** (in `/tmp/euv-qa/`, never inside the repo):
   - Left: Reference image / mockup / keyframe (scaled to exact identical pixel dimensions).
   - Center: Rendered `euv` capture at exact identical viewport & DPR.
   - Right: Amplified per-pixel absolute difference heatmap (highlighting any offset > 2px, color drift, missing border, or font-weight mismatch).
2. **Inspect the 3-Panel Sheet Visually with `read_file`**, plus native 1:1 crops of dense regions (headers, icons, cards, charts, badges).
3. **Quantitative Targets**:
   - **Bounding-Box Alignment**: Major section bounds, card edges, control heights, and icon centers within `<= 1–2px` logical delta of the reference.
   - **Color Accuracy**: Brand fills, canvas backgrounds, text ink, and hairline borders match reference RGB/alpha cleanly (within rounding tolerance `<= 2/255` for bespoke brand tokens, or exact semantic role match for standard themes).
   - **Structural Similarity**: High global SSIM / low MAE on static layouts after accounting for platform system font rasterization differences; zero unexplained red hotspots in the diff heatmap.

---

## 5. Micro-Detail 1:1 Inspection Checklist

Verify every single item before signing off:

- [ ] **1px Hairlines & Single-Stroke Rounded Borders**: Outer rounded borders are crisp, continuous, and unclipped at all 4 corners (no double borders, no missing bottom/right border edges).
- [ ] **Typography Fidelity**: Exact hierarchy across titles, subtitles, KPIs, body copy, captions, and monospace code; proper `LineHeight`, `LetterSpacing`, `FontWeight`, baseline alignment, and wrap vs. `TextOverflow::Ellipsis` / `TextOverflow::Clip`.
- [ ] **Zero Card / Row Text Overflow**: Wrapped `text` inside cards carries `Width(Length::Percent(100.0))`; text inside flex rows carries `FlexGrow(1.0)` + `FlexShrink(1.0)` + `MinWidth(Length::Px(0.0))` so long strings never push sibling icons/buttons off-screen.
- [ ] **Equal-Width Single-Line Controls**: `EuvActionRow`, `EuvTabs`, and `EuvSegmented` items maintain identical height and balanced widths (`FlexBasis(Length::Px(0.0))` + `FlexGrow(1.0)`).
- [ ] **Paint-Only Hover & Pressed States**: Hovering or pressing buttons, nav items, cards, and links produces visible contrast-safe feedback with **0.0px** geometry reflow (never change border widths or padding on hover).
- [ ] **Scroll Chaining & Mobile Scrollbars**: Wheel/touch drags chain smoothly across nested scrollables; reverse direction scrolls immediately at boundaries; **zero scrollbars** render at mobile viewport sizes (`viewport_w < 900px` or `viewport_h < 540px`) while desktop retains scrollbars.
- [ ] **Route-Transition Chrome Reveal & Active Pill**: Every route switch (click, back/forward, deep link, swipe — even mid-fling!) immediately reveals hidden top and bottom navigation bars, cancels leaked scroll inertia, and preserves the exact active `EuvBottomNav` pill position.
- [ ] **Rich Content & Chart Clearance**: `EuvEChart` titles, subtitles, legends, `MarkPoint` pins, `MarkLine` badges, and radial labels have zero top clipping; `EuvCodeBlock` preserves leading indentation (`TextOverflow::Clip`); `EuvMarkdownTable` and `EuvMermaid` scroll smoothly in 2D and open cleanly in edge-to-edge fullscreen.
- [ ] **SafeArea & Fullscreen**: Top bars, bottom docks, drawers, sheets, and fullscreen HUD controls clear hardware notches, Dynamic Island, status bars, home indicators, and rounded screen corners cleanly.
- [ ] **Icons & Media Sharpness**: Vector `EuvIcon` and `Canvas` graphics are razor-sharp at `2x`/`3x` DPR (zero blurry upscaled bitmaps or jagged aliasing); brand emblem aligns 1:1 between topbar and drawer (`<= 0.5px`).
- [ ] **Zero-Stuck Overlays**: Modals, drawers, sheets, popovers, dropdowns, and fullscreen portals dismiss cleanly via backdrop tap, Escape/Back (LIFO via `EuvOverlayStack`), and route switches, immediately applying `PointerEvents::None` on close.
- [ ] **Idle & Background 0% Freeze**: Static pages render `0.0 FPS` / `0` idle ticks when nothing animates; `SystemEvent::Background` suspends all continuous motion/media/3D loops (`App::is_background_frozen() == true`, `layout_nodes == 0`, `draw_commands == 0`, `pixels_shaded == 0`).

---

## 6. Motion & Keyframe Continuity Verification (Videos / Prototypes)

For every animated transition or gesture restored from a video/recording:

1. **Multi-Timestamp Capture**: Step deterministic frames via `UiAutomator::step_frames(n)` / `App::step_game_frame(dt)` and call `AiSchemaProtocol::capture_same_frame` at `t0`, `25%`, `50%`, `75%`, and `t1` (settled).
2. **Keyframe Strip Comparison**: Assemble side-by-side reference keyframes vs. rendered `euv` frames at matching timestamps and inspect via `read_file`.
3. **Invariant Assertions**:
   - `synced == true` on every captured frame.
   - Strictly monotonic bounding-box progression on drawers, sheets, chrome bars, and route slides (zero overshoot past target rest coordinates).
   - `rgba_fnv1a` changes across active motion frames and stabilizes identically once `has_active_animations == false`.
   - Interrupted / retargeted gestures (e.g., dragging halfway then releasing back, or pressing Escape mid-open) recover symmetrically with zero visual pop or stuck scrim.
4. **High-Hz Latency & Zero-Alloc Gate**: Verify smooth frame pacing and zero steady-state heap allocations against release budgets (**240Hz `<= 4.17ms`**, **360Hz `<= 2.78ms`**, **480Hz `<= 2.08ms`**) via `./scripts/bench/stress-bench.sh --runs 3` when introducing custom animations, canvases, or 3D scenes.

---

## 7. Iterative Fix-Until-1:1 Exit Loop

Repeat this loop until every defect bucket is empty:

1. **Capture** exact reference viewport/DPR + responsive Light/Dark matrix (+ video keyframes if animated).
2. **Audit** with `UiAnomalyAuditor` (`strict()`) and `AiSchemaProtocol::snapshot`.
3. **Diff** rendered captures side-by-side + heatmap against reference artifacts via `read_file`.
4. **Triage & Root-Cause Fix** in priority order:
   1. Layout geometry, alignment, proportions, spacing, overflow, SafeArea
   2. Typography size, weight, line-height, tracking, truncation/wrapping
   3. Colors, surfaces, gradients, 1px borders, radii, shadows, Light/Dark contrast
   4. Vector icons, brand marks, media framing, charts/rich content
   5. Interactive states (hover/pressed/focus/disabled/empty/error) and overlay dismissal
   6. Motion curves, durations, gesture coupling, scroll chaining, background freeze
5. **Re-Verify** from Step 1 — NEVER assume a CSS/style tweak fixed a pixel defect without inspecting the new rendered screenshot.

**Exit Criteria**: `0` `UiAnomalyAuditor` errors, `0` layout snapshot anomalies, `0` compile/clippy/test/fmt issues, clean Light & Dark rendering across `360px`..`1440px`, and visual side-by-side parity confirmed directly via `read_file`.
