/// Default minimum split ratio for `EuvSplitPane`.
pub(crate) const SPLIT_PANE_DEFAULT_MIN_RATIO: f32 = 0.15;

/// Default maximum split ratio for `EuvSplitPane`.
pub(crate) const SPLIT_PANE_DEFAULT_MAX_RATIO: f32 = 0.85;

/// Default reset split ratio for `EuvSplitPane` on double-click.
pub(crate) const SPLIT_PANE_DEFAULT_RATIO: f32 = 0.5;

/// Absolute hard lower bound for any `EuvSplitPane` ratio.
pub(crate) const SPLIT_PANE_HARD_MIN_RATIO: f32 = 0.05;

/// Absolute hard upper bound for any `EuvSplitPane` ratio.
pub(crate) const SPLIT_PANE_HARD_MAX_RATIO: f32 = 0.95;

/// Gutter hit-target thickness in logical pixels for `EuvSplitPane`.
pub(crate) const SPLIT_PANE_GUTTER_SIZE: f32 = 10.0;

/// Visual grip handle thickness in logical pixels inside the split gutter.
pub(crate) const SPLIT_PANE_GRIP_THICKNESS: f32 = 3.0;

/// Visual grip handle span in logical pixels inside the split gutter.
pub(crate) const SPLIT_PANE_GRIP_LENGTH: f32 = 32.0;

/// Minimum logical height for `EuvSplitPane` when no explicit style height override is provided.
pub(crate) const SPLIT_PANE_DEFAULT_MIN_HEIGHT: f32 = 180.0;

/// Keyboard arrow nudge step for `EuvSplitPane` accessibility resizing.
pub(crate) const SPLIT_PANE_KEY_STEP: f32 = 0.05;

/// Pointer movement threshold in logical pixels differentiating a drag from a click.
pub(crate) const SPLIT_PANE_DRAG_THRESHOLD: f32 = 3.0;

/// Maximum pixel radius between two consecutive gutter clicks to qualify as double-click reset.
pub(crate) const SPLIT_PANE_DBLCLICK_RADIUS: f32 = 8.0;

/// Default accessibility label for `EuvStack`.
pub(crate) const STACK_A11Y_LABEL: &str = "Stack layout container";

/// Default accessibility label for `EuvResponsiveGrid`.
pub(crate) const RESPONSIVE_GRID_A11Y_LABEL: &str = "Responsive grid container";

/// Default accessibility label for `EuvMasonry`.
pub(crate) const MASONRY_A11Y_LABEL: &str = "Masonry layout container";

/// Accessibility label for the `EuvSplitPane` root container.
pub(crate) const SPLIT_PANE_A11Y_LABEL: &str = "Resizable split pane";

/// Accessibility label for the interactive `EuvSplitPane` divider gutter.
pub(crate) const SPLIT_PANE_GUTTER_A11Y_LABEL: &str = "Resize split panes or double click to reset";
