use super::*;

/// Rules evaluated by `UiAnomalyAuditor` across scene layout, contrast, scroll chaining, reactive repaints, and display-list Z-order.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiAnomalyRule {
    /// Bordered child card/panel/table sits flush against or protrudes outside a bordered rounded parent card.
    EdgeFlushInset,
    /// Visible text, control, or child extends outside a non-`ScrollView` `Overflow::Hidden` clipping ancestor.
    ClippedOrOverflowingContent,
    /// Visible interactive control or text intersects `safe_area.top` or bottom scrollable content cannot clear `vp_h - safe_area.bottom`.
    SafeAreaCollision,
    /// Visible in-flow sibling controls, text, or cards overlap beyond tolerance.
    SiblingOverlap,
    /// Visible text fails WCAG 2.1 contrast floor against its alpha-composited ancestor background.
    ContrastFloor,
    /// Sibling interactive controls in the same horizontal `FlexDirection::Row` bar diverge in height.
    SiblingControlHeightParity,
    /// Non-overlay `ScrollView` carries `stop_scroll_propagation == true` or fails active wheel scroll-chaining at boundary.
    ScrollTrapWithoutChaining,
    /// Clicking an interactive control fails to repaint rendered RGBA framebuffer pixels on the next frame.
    ReactiveRenderCoherency,
    /// Rendered text draw command is occluded by a later opaque fill primitive in the same display-list layer and region.
    DisplayListZOrder,
    /// Bounded widget or scroll subtree exposes two competing scroll regions simultaneously on the same axis or view.
    DualScrollRegion,
    /// Two unshielded painted `DrawCommand::TextRun` lines intersect visually in the same display-list layer.
    PaintedTextOverlap,
    /// Visible non-overlay content or control overflows the logical viewport horizontally without an enclosing horizontal `ScrollView`.
    ViewportHorizontalOverflow,
    /// Sibling interactive controls in a single-line horizontal `FlexDirection::Row` diverge in vertical center alignment.
    RowControlAlignmentDrift,
    /// Painted `DrawCommand::TextRun` native glyph width overflows its declared layout box beyond tolerance.
    TextNativeBoxOverflow,
    /// Idle layout bounds oscillate or drift across consecutive frames with no user input.
    IdleLayoutJitter,
    /// Main body content begins below an unexpectedly large empty top blank void.
    ExcessiveBlankVoid,
    /// Stale ghost pixels or un-cleared previous text bounds remain in the framebuffer after a text or state update.
    StaleGhostPixels,
    /// Wrapped or stacked orphan action button sits on a separate line directly below a single-line input instead of inside its inline trailing slot.
    OrphanInputActionButton,
    /// Large unexplained interior blank void exists inside a styled container card between or after visible content.
    InteriorBlankVoid,
    /// Immersive or OS window fullscreen state disagrees with visible active `Z_INDEX_FULLSCREEN` portals.
    FullscreenStateParity,
    /// Portal or overlay `DrawCommand::BackdropBlur` covers an excessive fraction (`>= 25%`) of the viewport.
    ExcessiveBackdropBlur,
    /// Visible interactive button inside an active portal (such as a fullscreen exit/close button) is occluded at its center hit-test point.
    OccludedInteractiveControl,
    /// Settled static surface continues emitting dirty frames or redraws after idle settle.
    ContinuousDirtyFrames,
    /// Scrollbar thumb drifts from its visible scroll container edge, is clipped out, overlaps a perpendicular scrollbar at the bottom-right corner, or shifts across scroll positions.
    ScrollbarAlignmentDrift,
}

/// Severity classification assigned to each `UiAnomalyFinding`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum UiAnomalySeverity {
    /// Non-blocking visual quality warning (e.g., normal body text contrast between `3.0` and `4.5`).
    Warning,
    /// Hard UI logic defect that causes `UiAnomalyReport::assert_clean()` to fail.
    #[default]
    Error,
}
