/// Overlay stack identifier registered while `EuvAutocomplete` popup is open.
pub(crate) const AUTOCOMPLETE_OVERLAY_NAME: &str = "Autocomplete";

/// Default placeholder for `EuvAutocomplete`.
pub(crate) const AUTOCOMPLETE_DEFAULT_PLACEHOLDER: &str = "Type to search...";

/// Default fallback caption when `EuvAutocomplete` finds zero matches.
pub(crate) const AUTOCOMPLETE_DEFAULT_EMPTY: &str = "No matching suggestions";

/// Default maximum suggestion count displayed by `EuvAutocomplete`.
pub(crate) const AUTOCOMPLETE_DEFAULT_MAX_RESULTS: usize = 8;

/// Accessibility label fallback for `EuvAutocomplete`.
pub(crate) const AUTOCOMPLETE_A11Y_LABEL: &str = "Autocomplete input";

/// Default placeholder for `EuvSearchBar`.
pub(crate) const SEARCH_BAR_DEFAULT_PLACEHOLDER: &str = "Search...";

/// Accessibility label fallback for `EuvSearchBar`.
pub(crate) const SEARCH_BAR_A11Y_LABEL: &str = "Search input";

/// Accessibility label for the `EuvSearchBar` clear button.
pub(crate) const SEARCH_BAR_CLEAR_A11Y: &str = "Clear search";

/// Clear icon glyph rendered inside `EuvSearchBar`.
pub(crate) const INPUT_GLYPH_CLEAR: &str = "x";

/// Overlay stack identifier registered while `EuvMentionInput` popup is open.
pub(crate) const MENTION_OVERLAY_NAME: &str = "MentionInput";

/// Default placeholder for `EuvMentionInput`.
pub(crate) const MENTION_DEFAULT_PLACEHOLDER: &str = "Write a message or type @ to mention...";

/// Accessibility label fallback for `EuvMentionInput`.
pub(crate) const MENTION_A11Y_LABEL: &str = "Mention input";

/// Default trigger character activating `EuvMentionInput` candidate suggestions.
pub(crate) const MENTION_DEFAULT_TRIGGER: char = '@';

/// Empty-match caption inside `EuvMentionInput` candidate popup.
pub(crate) const MENTION_EMPTY_CANDIDATES: &str = "No matching mentions";

/// Fallback avatar monogram when a mention candidate has an empty label and handle.
pub(crate) const MENTION_FALLBACK_INITIALS: &str = "??";

/// Default height of a multiline `EuvMentionInput` composer in logical pixels.
pub(crate) const MENTION_MULTILINE_HEIGHT: f32 = 88.0;

/// Opacity applied to disabled input controls.
pub(crate) const INPUT_DISABLED_OPACITY: f32 = 0.55;
