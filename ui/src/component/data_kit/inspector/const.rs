/// Default heading title for `EuvPropertyInspector` when omitted.
pub(crate) const INSPECTOR_DEFAULT_TITLE: &str = "Property Inspector";

/// Button label expanding every group in `EuvPropertyInspector`.
pub(crate) const INSPECTOR_EXPAND_ALL: &str = "Expand All";

/// Button label collapsing every group in `EuvPropertyInspector`.
pub(crate) const INSPECTOR_COLLAPSE_ALL: &str = "Collapse All";

/// Accessibility label for a collapsible property group header button.
pub(crate) const INSPECTOR_GROUP_TOGGLE_A11Y: &str = "Toggle property group";

/// Expanded disclosure indicator text on a property group header.
pub(crate) const INSPECTOR_GROUP_OPEN_MARK: &str = "v";

/// Collapsed disclosure indicator text on a property group header.
pub(crate) const INSPECTOR_GROUP_CLOSED_MARK: &str = ">";

/// Threshold of enum option counts above which `EuvPropertyField::Enum` uses `EuvSelect` instead of `EuvSegmented`.
pub(crate) const INSPECTOR_ENUM_SEGMENT_LIMIT: usize = 4;
