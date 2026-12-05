/// Overlay stack identifier registered while `EuvMultiSelect` is open.
pub(crate) const MULTI_SELECT_OVERLAY_NAME: &str = "MultiSelect";

/// Default placeholder shown when `EuvMultiSelect` has no selected tags.
pub(crate) const MULTI_SELECT_DEFAULT_PLACEHOLDER: &str = "Select options";

/// Search field placeholder inside `EuvMultiSelect` popover.
pub(crate) const MULTI_SELECT_SEARCH_PLACEHOLDER: &str = "Filter options...";

/// Accessibility label for `EuvMultiSelect` trigger.
pub(crate) const MULTI_SELECT_TRIGGER_A11Y: &str = "Multi-select dropdown";

/// Action label for selecting every option in `EuvMultiSelect`.
pub(crate) const MULTI_SELECT_ACTION_ALL: &str = "Select All";

/// Action label for clearing all selections in `EuvMultiSelect`.
pub(crate) const MULTI_SELECT_ACTION_CLEAR: &str = "Clear All";

/// Empty filter state caption inside `EuvMultiSelect`.
pub(crate) const MULTI_SELECT_EMPTY_TEXT: &str = "No matching options";

/// Overlay stack identifier registered while `EuvRichSelect` is open.
pub(crate) const RICH_SELECT_OVERLAY_NAME: &str = "RichSelect";

/// Default placeholder shown when `EuvRichSelect` has no matching active option.
pub(crate) const RICH_SELECT_DEFAULT_PLACEHOLDER: &str = "Select an option";

/// Accessibility label for `EuvRichSelect` trigger.
pub(crate) const RICH_SELECT_TRIGGER_A11Y: &str = "Rich option selector";

/// Overlay stack identifier registered while `EuvCascader` is open.
pub(crate) const CASCADER_OVERLAY_NAME: &str = "Cascader";

/// Default placeholder shown when `EuvCascader` has no selected path.
pub(crate) const CASCADER_DEFAULT_PLACEHOLDER: &str = "Select hierarchy path";

/// Accessibility label for `EuvCascader` trigger.
pub(crate) const CASCADER_TRIGGER_A11Y: &str = "Hierarchical cascader";

/// Accessibility label for `EuvCascader` clear button.
pub(crate) const CASCADER_CLEAR_A11Y: &str = "Clear selection";

/// Breadcrumb segment separator rendered inside `EuvCascader`.
pub(crate) const CASCADER_BREADCRUMB_SEP: &str = " / ";

/// Default source pane heading in `EuvTransfer`.
pub(crate) const TRANSFER_DEFAULT_SOURCE_TITLE: &str = "Available";

/// Default target pane heading in `EuvTransfer`.
pub(crate) const TRANSFER_DEFAULT_TARGET_TITLE: &str = "Selected";

/// Search placeholder shown inside each `EuvTransfer` pane.
pub(crate) const TRANSFER_SEARCH_PLACEHOLDER: &str = "Search items...";

/// Button label moving checked source items to target pane.
pub(crate) const TRANSFER_MOVE_RIGHT_LABEL: &str = ">";

/// Button label moving checked target items back to source pane.
pub(crate) const TRANSFER_MOVE_LEFT_LABEL: &str = "<";

/// Accessibility label for moving items to the target pane.
pub(crate) const TRANSFER_MOVE_RIGHT_A11Y: &str = "Move selected to target";

/// Accessibility label for moving items back to the source pane.
pub(crate) const TRANSFER_MOVE_LEFT_A11Y: &str = "Move selected to source";

/// Empty pane caption inside `EuvTransfer`.
pub(crate) const TRANSFER_EMPTY_PANE_TEXT: &str = "No items";

/// Compact glyph for chip remove / clear triggers.
pub(crate) const SELECTOR_GLYPH_REMOVE: &str = "x";

/// Compact glyph for branch drill-down arrows.
pub(crate) const SELECTOR_GLYPH_BRANCH: &str = ">";

/// Compact glyph for checked state markers.
pub(crate) const SELECTOR_GLYPH_CHECK: &str = "✓";

/// Compact glyph for unchecked state markers.
pub(crate) const SELECTOR_GLYPH_EMPTY: &str = "";

/// Opacity applied to disabled selector controls and items.
pub(crate) const SELECTOR_DISABLED_OPACITY: f32 = 0.55;

/// Default maximum visible selected chips before collapsing into `+N`.
pub(crate) const MULTI_SELECT_DEFAULT_MAX_TAGS: usize = 3;

/// Diameter of leading color swatches in `EuvRichSelect` in logical pixels.
pub(crate) const RICH_SELECT_SWATCH_SIZE: f32 = 14.0;
