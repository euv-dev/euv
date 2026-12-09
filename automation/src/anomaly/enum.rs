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
