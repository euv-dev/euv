use super::*;

/// Native OS role mapping for `A11yRole` across all target platforms.
impl A11yRole {
    /// Returns the canonical PascalCase semantic role identifier string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Semantic accessibility role.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical PascalCase role name.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Group => A11Y_ROLE_STR_GROUP,
            Self::Window => A11Y_ROLE_STR_WINDOW,
            Self::Region => A11Y_ROLE_STR_REGION,
            Self::Navigation => A11Y_ROLE_STR_NAVIGATION,
            Self::Heading => A11Y_ROLE_STR_HEADING,
            Self::Text => A11Y_ROLE_STR_TEXT,
            Self::Button => A11Y_ROLE_STR_BUTTON,
            Self::TextInput => A11Y_ROLE_STR_TEXT_INPUT,
            Self::Checkbox => A11Y_ROLE_STR_CHECKBOX,
            Self::Switch => A11Y_ROLE_STR_SWITCH,
            Self::Slider => A11Y_ROLE_STR_SLIDER,
            Self::Tab => A11Y_ROLE_STR_TAB,
            Self::TabList => A11Y_ROLE_STR_TAB_LIST,
            Self::TabPanel => A11Y_ROLE_STR_TAB_PANEL,
            Self::List => A11Y_ROLE_STR_LIST,
            Self::ListItem => A11Y_ROLE_STR_LIST_ITEM,
            Self::Dialog => A11Y_ROLE_STR_DIALOG,
            Self::Alert => A11Y_ROLE_STR_ALERT,
            Self::ProgressBar => A11Y_ROLE_STR_PROGRESS_BAR,
            Self::Image => A11Y_ROLE_STR_IMAGE,
            Self::ScrollView => A11Y_ROLE_STR_SCROLL_VIEW,
            Self::Link => A11Y_ROLE_STR_LINK,
            Self::Menu => A11Y_ROLE_STR_MENU,
            Self::MenuItem => A11Y_ROLE_STR_MENU_ITEM,
            Self::Canvas => A11Y_ROLE_STR_CANVAS,
            Self::Radio => A11Y_ROLE_STR_RADIO,
            Self::RadioGroup => A11Y_ROLE_STR_RADIO_GROUP,
            Self::ComboBox => A11Y_ROLE_STR_COMBO_BOX,
            Self::Table => A11Y_ROLE_STR_TABLE,
            Self::Grid => A11Y_ROLE_STR_GRID,
            Self::Row => A11Y_ROLE_STR_ROW,
            Self::Cell => A11Y_ROLE_STR_CELL,
            Self::Tree => A11Y_ROLE_STR_TREE,
            Self::TreeItem => A11Y_ROLE_STR_TREE_ITEM,
            Self::Tooltip => A11Y_ROLE_STR_TOOLTIP,
            Self::Status => A11Y_ROLE_STR_STATUS,
            Self::Toolbar => A11Y_ROLE_STR_TOOLBAR,
            Self::Banner => A11Y_ROLE_STR_BANNER,
            Self::Main => A11Y_ROLE_STR_MAIN,
            Self::Complementary => A11Y_ROLE_STR_COMPLEMENTARY,
            Self::ContentInfo => A11Y_ROLE_STR_CONTENT_INFO,
            Self::SpinButton => A11Y_ROLE_STR_SPIN_BUTTON,
            Self::SearchBox => A11Y_ROLE_STR_SEARCH_BOX,
            Self::Separator => A11Y_ROLE_STR_SEPARATOR,
        }
    }

    /// Resolves the canonical native accessibility role or trait identifier for `platform`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Semantic accessibility role.
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Native OS role identifier (NSAccessibility, UIAccessibility, UIA, AT-SPI2, Android, or ARIA).
    #[must_use]
    pub const fn native_role_name(&self, platform: PlatformKind) -> &'static str {
        match platform {
            PlatformKind::MacOs => match *self {
                Self::Window => ROLE_MAC_WINDOW,
                Self::Region
                | Self::Navigation
                | Self::Group
                | Self::Banner
                | Self::Main
                | Self::Complementary
                | Self::ContentInfo
                | Self::TabPanel => ROLE_MAC_GROUP,
                Self::Heading | Self::Text | Self::Status => ROLE_MAC_STATIC_TEXT,
                Self::Button => ROLE_MAC_BUTTON,
                Self::TextInput | Self::SearchBox => ROLE_MAC_TEXT_FIELD,
                Self::Checkbox | Self::Switch => ROLE_MAC_CHECKBOX,
                Self::Radio | Self::Tab => ROLE_MAC_RADIO_BUTTON,
                Self::RadioGroup => ROLE_MAC_RADIO_GROUP,
                Self::Slider => ROLE_MAC_SLIDER,
                Self::TabList => ROLE_MAC_TAB_GROUP,
                Self::List => ROLE_MAC_LIST,
                Self::ListItem | Self::Row | Self::TreeItem => ROLE_MAC_ROW,
                Self::Dialog | Self::Alert => ROLE_MAC_SHEET,
                Self::ProgressBar => ROLE_MAC_PROGRESS,
                Self::Image | Self::Canvas => ROLE_MAC_IMAGE,
                Self::ScrollView => ROLE_MAC_SCROLL_AREA,
                Self::Link => ROLE_MAC_LINK,
                Self::Menu => ROLE_MAC_MENU,
                Self::MenuItem => ROLE_MAC_MENU_ITEM,
                Self::ComboBox => ROLE_MAC_COMBO_BOX,
                Self::Table => ROLE_MAC_TABLE,
                Self::Grid => ROLE_MAC_GRID,
                Self::Cell => ROLE_MAC_CELL,
                Self::Tree => ROLE_MAC_OUTLINE,
                Self::Tooltip => ROLE_MAC_HELP_TAG,
                Self::Toolbar => ROLE_MAC_TOOLBAR,
                Self::SpinButton => ROLE_MAC_INCREMENTOR,
                Self::Separator => ROLE_MAC_SPLITTER,
            },
            PlatformKind::Ios | PlatformKind::IpadOs => match *self {
                Self::Button
                | Self::Tab
                | Self::MenuItem
                | Self::Radio
                | Self::ComboBox
                | Self::TreeItem => ROLE_IOS_BUTTON,
                Self::Heading => ROLE_IOS_HEADER,
                Self::Link => ROLE_IOS_LINK,
                Self::Image | Self::Canvas => ROLE_IOS_IMAGE,
                Self::Slider | Self::ProgressBar | Self::SpinButton => ROLE_IOS_ADJUSTABLE,
                Self::SearchBox => ROLE_IOS_SEARCH_FIELD,
                Self::TabList => ROLE_IOS_TAB_BAR,
                Self::Text | Self::Alert | Self::Status | Self::Tooltip => ROLE_IOS_STATIC_TEXT,
                _ => ROLE_IOS_NONE,
            },
            PlatformKind::Windows => match *self {
                Self::Window | Self::Dialog => ROLE_WIN_WINDOW,
                Self::Button => ROLE_WIN_BUTTON,
                Self::TextInput | Self::SearchBox => ROLE_WIN_EDIT,
                Self::Checkbox | Self::Switch => ROLE_WIN_CHECKBOX,
                Self::Radio => ROLE_WIN_RADIO,
                Self::Slider => ROLE_WIN_SLIDER,
                Self::Tab => ROLE_WIN_TAB_ITEM,
                Self::TabList => ROLE_WIN_TAB,
                Self::List => ROLE_WIN_LIST,
                Self::ListItem => ROLE_WIN_LIST_ITEM,
                Self::ProgressBar => ROLE_WIN_PROGRESS,
                Self::Image | Self::Canvas => ROLE_WIN_IMAGE,
                Self::Link => ROLE_WIN_HYPERLINK,
                Self::Menu => ROLE_WIN_MENU,
                Self::MenuItem => ROLE_WIN_MENU_ITEM,
                Self::Text | Self::Heading | Self::Alert => ROLE_WIN_TEXT,
                Self::ScrollView | Self::TabPanel => ROLE_WIN_PANE,
                Self::ComboBox => ROLE_WIN_COMBO_BOX,
                Self::Table => ROLE_WIN_TABLE,
                Self::Grid => ROLE_WIN_DATA_GRID,
                Self::Row | Self::Cell => ROLE_WIN_DATA_ITEM,
                Self::Tree => ROLE_WIN_TREE,
                Self::TreeItem => ROLE_WIN_TREE_ITEM,
                Self::Tooltip => ROLE_WIN_TOOLTIP,
                Self::Status => ROLE_WIN_STATUS_BAR,
                Self::Toolbar => ROLE_WIN_TOOLBAR,
                Self::SpinButton => ROLE_WIN_SPINNER,
                Self::Separator => ROLE_WIN_SEPARATOR,
                Self::Group
                | Self::Region
                | Self::Navigation
                | Self::RadioGroup
                | Self::Banner
                | Self::Main
                | Self::Complementary
                | Self::ContentInfo => ROLE_WIN_GROUP,
            },
            PlatformKind::Linux => match *self {
                Self::Window => ROLE_ATK_FRAME,
                Self::Dialog => ROLE_ATK_DIALOG,
                Self::Alert => ROLE_ATK_ALERT,
                Self::Button => ROLE_ATK_PUSH_BUTTON,
                Self::TextInput | Self::SearchBox => ROLE_ATK_ENTRY,
                Self::Checkbox => ROLE_ATK_CHECK_BOX,
                Self::Switch => ROLE_ATK_TOGGLE_BUTTON,
                Self::Radio => ROLE_ATK_RADIO_BUTTON,
                Self::Slider => ROLE_ATK_SLIDER,
                Self::Tab => ROLE_ATK_PAGE_TAB,
                Self::TabList => ROLE_ATK_PAGE_TAB_LIST,
                Self::List => ROLE_ATK_LIST,
                Self::ListItem => ROLE_ATK_LIST_ITEM,
                Self::ProgressBar => ROLE_ATK_PROGRESS_BAR,
                Self::Image | Self::Canvas => ROLE_ATK_IMAGE,
                Self::ScrollView => ROLE_ATK_SCROLL_PANE,
                Self::Link => ROLE_ATK_LINK,
                Self::Menu => ROLE_ATK_MENU,
                Self::MenuItem => ROLE_ATK_MENU_ITEM,
                Self::Heading => ROLE_ATK_HEADING,
                Self::Text => ROLE_ATK_LABEL,
                Self::ComboBox => ROLE_ATK_COMBO_BOX,
                Self::Table | Self::Grid => ROLE_ATK_TABLE,
                Self::Row => ROLE_ATK_TABLE_ROW,
                Self::Cell => ROLE_ATK_TABLE_CELL,
                Self::Tree => ROLE_ATK_TREE,
                Self::TreeItem => ROLE_ATK_TREE_ITEM,
                Self::Tooltip => ROLE_ATK_TOOL_TIP,
                Self::Status => ROLE_ATK_STATUSBAR,
                Self::Toolbar => ROLE_ATK_TOOL_BAR,
                Self::SpinButton => ROLE_ATK_SPIN_BUTTON,
                Self::Separator => ROLE_ATK_SEPARATOR,
                Self::Navigation
                | Self::Banner
                | Self::Main
                | Self::Complementary
                | Self::ContentInfo => ROLE_ATK_LANDMARK,
                Self::Group | Self::Region | Self::RadioGroup | Self::TabPanel => ROLE_ATK_PANEL,
            },
            PlatformKind::Android | PlatformKind::Wearable => match *self {
                Self::Button | Self::MenuItem | Self::Tab => ROLE_ANDROID_BUTTON,
                Self::TextInput | Self::SearchBox | Self::SpinButton => ROLE_ANDROID_EDIT_TEXT,
                Self::Checkbox => ROLE_ANDROID_CHECKBOX,
                Self::Radio => ROLE_ANDROID_RADIO_BUTTON,
                Self::RadioGroup => ROLE_ANDROID_RADIO_GROUP,
                Self::Switch => ROLE_ANDROID_SWITCH,
                Self::Slider => ROLE_ANDROID_SEEK_BAR,
                Self::ProgressBar => ROLE_ANDROID_PROGRESS_BAR,
                Self::Image | Self::Canvas => ROLE_ANDROID_IMAGE_VIEW,
                Self::ScrollView => ROLE_ANDROID_SCROLL_VIEW,
                Self::List | Self::Tree => ROLE_ANDROID_LIST_VIEW,
                Self::Table | Self::Grid => ROLE_ANDROID_GRID_VIEW,
                Self::ComboBox => ROLE_ANDROID_SPINNER,
                Self::Text | Self::Heading | Self::Alert | Self::Link | Self::Status => {
                    ROLE_ANDROID_TEXT_VIEW
                }
                _ => ROLE_ANDROID_VIEW,
            },
            PlatformKind::HarmonyOs => match *self {
                Self::Button | Self::MenuItem => ROLE_OHOS_BUTTON,
                Self::TextInput | Self::SearchBox | Self::SpinButton => ROLE_OHOS_TEXT_INPUT,
                Self::Checkbox => ROLE_OHOS_CHECKBOX,
                Self::Radio => ROLE_OHOS_RADIO,
                Self::Switch => ROLE_OHOS_TOGGLE,
                Self::Slider => ROLE_OHOS_SLIDER,
                Self::ProgressBar => ROLE_OHOS_PROGRESS,
                Self::Image | Self::Canvas => ROLE_OHOS_IMAGE,
                Self::ScrollView => ROLE_OHOS_SCROLL,
                Self::List | Self::Tree => ROLE_OHOS_LIST,
                Self::ListItem | Self::TreeItem | Self::Row => ROLE_OHOS_LIST_ITEM,
                Self::Table | Self::Grid => ROLE_OHOS_GRID,
                Self::Dialog | Self::Alert => ROLE_OHOS_DIALOG,
                Self::Tab | Self::TabList | Self::TabPanel => ROLE_OHOS_TABS,
                Self::Menu | Self::ComboBox => ROLE_OHOS_MENU,
                Self::Separator => ROLE_OHOS_DIVIDER,
                Self::Text | Self::Heading | Self::Link | Self::Status | Self::Tooltip => {
                    ROLE_OHOS_TEXT
                }
                _ => ROLE_OHOS_COMPONENT,
            },
            PlatformKind::Terminal | PlatformKind::TerminalCli => match *self {
                Self::Window | Self::Dialog => ROLE_TUI_WINDOW,
                Self::Button | Self::MenuItem | Self::Link | Self::Tab | Self::Radio => {
                    ROLE_TUI_BUTTON
                }
                Self::TextInput
                | Self::SearchBox
                | Self::Checkbox
                | Self::Switch
                | Self::Slider
                | Self::ComboBox
                | Self::SpinButton => ROLE_TUI_INPUT,
                Self::List
                | Self::ListItem
                | Self::ScrollView
                | Self::TabList
                | Self::Menu
                | Self::Table
                | Self::Grid
                | Self::Row
                | Self::Cell
                | Self::Tree
                | Self::TreeItem => ROLE_TUI_LIST,
                Self::Text
                | Self::Heading
                | Self::Alert
                | Self::Status
                | Self::Tooltip
                | Self::ProgressBar => ROLE_TUI_TEXT,
                _ => ROLE_TUI_REGION,
            },
            PlatformKind::Web
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp
            | PlatformKind::Headless => match *self {
                Self::Window => ROLE_ARIA_APPLICATION,
                Self::Region | Self::ScrollView => ROLE_ARIA_REGION,
                Self::Navigation => ROLE_ARIA_NAVIGATION,
                Self::Heading => ROLE_ARIA_HEADING,
                Self::Text => ROLE_ARIA_PARAGRAPH,
                Self::Button => ROLE_ARIA_BUTTON,
                Self::TextInput => ROLE_ARIA_TEXTBOX,
                Self::Checkbox => ROLE_ARIA_CHECKBOX,
                Self::Switch => ROLE_ARIA_SWITCH,
                Self::Slider => ROLE_ARIA_SLIDER,
                Self::Tab => ROLE_ARIA_TAB,
                Self::TabList => ROLE_ARIA_TABLIST,
                Self::TabPanel => ROLE_ARIA_TABPANEL,
                Self::List => ROLE_ARIA_LIST,
                Self::ListItem => ROLE_ARIA_LISTITEM,
                Self::Dialog => ROLE_ARIA_DIALOG,
                Self::Alert => ROLE_ARIA_ALERT,
                Self::ProgressBar => ROLE_ARIA_PROGRESSBAR,
                Self::Image | Self::Canvas => ROLE_ARIA_IMG,
                Self::Link => ROLE_ARIA_LINK,
                Self::Menu => ROLE_ARIA_MENU,
                Self::MenuItem => ROLE_ARIA_MENUITEM,
                Self::Group => ROLE_ARIA_GROUP,
                Self::Radio => ROLE_ARIA_RADIO,
                Self::RadioGroup => ROLE_ARIA_RADIOGROUP,
                Self::ComboBox => ROLE_ARIA_COMBOBOX,
                Self::Table => ROLE_ARIA_TABLE,
                Self::Grid => ROLE_ARIA_GRID,
                Self::Row => ROLE_ARIA_ROW,
                Self::Cell => ROLE_ARIA_CELL,
                Self::Tree => ROLE_ARIA_TREE,
                Self::TreeItem => ROLE_ARIA_TREEITEM,
                Self::Tooltip => ROLE_ARIA_TOOLTIP,
                Self::Status => ROLE_ARIA_STATUS,
                Self::Toolbar => ROLE_ARIA_TOOLBAR,
                Self::Banner => ROLE_ARIA_BANNER,
                Self::Main => ROLE_ARIA_MAIN,
                Self::Complementary => ROLE_ARIA_COMPLEMENTARY,
                Self::ContentInfo => ROLE_ARIA_CONTENTINFO,
                Self::SpinButton => ROLE_ARIA_SPINBUTTON,
                Self::SearchBox => ROLE_ARIA_SEARCHBOX,
                Self::Separator => ROLE_ARIA_SEPARATOR,
            },
        }
    }
}

/// String representation helpers for `A11yLiveRegion`.
impl A11yLiveRegion {
    /// Returns the ARIA live-region token (`"off"`, `"polite"`, or `"assertive"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Live-region politeness level.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase ARIA politeness identifier.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::Off => A11Y_LIVE_OFF,
            Self::Polite => A11Y_LIVE_POLITE,
            Self::Assertive => A11Y_LIVE_ASSERTIVE,
        }
    }
}

/// Default sanitized accessibility preferences (`font_scale = 1.0`, assistive flags off).
impl Default for A11yPreferences {
    /// Creates default accessibility preferences with `font_scale = 1.0`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `A11yPreferences` snapshot.
    fn default() -> Self {
        Self::new(false, false, false, A11Y_FONT_SCALE_DEFAULT)
    }
}

/// Sanitization helpers for `A11yPreferences`.
impl A11yPreferences {
    /// Returns a copy with `font_scale` clamped to `0.5..=3.0` and NaN/Inf mapped to `1.0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raw preferences snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized preferences snapshot.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let raw_scale: f32 = self.get_font_scale();
        let scale: f32 = if raw_scale.is_finite() {
            raw_scale.clamp(A11Y_FONT_SCALE_MIN, A11Y_FONT_SCALE_MAX)
        } else {
            A11Y_FONT_SCALE_DEFAULT
        };
        Self::new(
            self.get_reduced_motion(),
            self.get_high_contrast(),
            self.get_screen_reader_active(),
            scale,
        )
    }

    /// Parses desktop accessibility preferences from environment overrides and GTK/AT-SPI2 hints.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional `EUV_REDUCED_MOTION` value.
    /// - `Option<&str>` - Optional `EUV_HIGH_CONTRAST` value.
    /// - `Option<&str>` - Optional `EUV_SCREEN_READER` value.
    /// - `Option<&str>` - Optional `GTK_THEME` value.
    /// - `Option<&str>` - Optional `GTK_MODULES` value.
    /// - `Option<&str>` - Optional `NO_AT_BRIDGE` value.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized desktop accessibility preferences.
    #[must_use]
    pub fn from_desktop_env(
        reduced_motion_env: Option<&str>,
        high_contrast_env: Option<&str>,
        screen_reader_env: Option<&str>,
        gtk_theme: Option<&str>,
        gtk_modules: Option<&str>,
        no_at_bridge: Option<&str>,
    ) -> Self {
        let is_truthy: fn(Option<&str>) -> bool = |raw: Option<&str>| -> bool {
            raw.map(str::trim).is_some_and(|val: &str| {
                val == "1"
                    || val.eq_ignore_ascii_case(A11Y_TOKEN_TRUE)
                    || val.eq_ignore_ascii_case(A11Y_TOKEN_YES)
            })
        };
        let reduced_motion: bool = is_truthy(reduced_motion_env);
        let has_hc_theme: bool = gtk_theme.is_some_and(|theme: &str| {
            theme
                .to_ascii_lowercase()
                .contains(A11Y_TOKEN_HIGH_CONTRAST)
        });
        let high_contrast: bool = is_truthy(high_contrast_env) || has_hc_theme;
        let bridge_disabled: bool = is_truthy(no_at_bridge);
        let gtk_reader: bool = !bridge_disabled
            && gtk_modules.is_some_and(|mods: &str| {
                let lower: String = mods.to_ascii_lowercase();
                lower.contains(A11Y_TOKEN_ATK_BRIDGE) || lower.contains(A11Y_TOKEN_GAIL)
            });
        let screen_reader: bool = is_truthy(screen_reader_env) || gtk_reader;
        Self::new(
            reduced_motion,
            high_contrast,
            screen_reader,
            A11Y_FONT_SCALE_DEFAULT,
        )
        .sanitized()
    }

    /// Reads desktop accessibility preferences from the current process environment and GTK/AT-SPI2 hints.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized desktop accessibility preferences.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn from_current_desktop_env() -> Self {
        let rm: Option<String> = env::var(A11Y_ENV_EUV_REDUCED_MOTION).ok();
        let hc: Option<String> = env::var(A11Y_ENV_EUV_HIGH_CONTRAST).ok();
        let sr: Option<String> = env::var(A11Y_ENV_EUV_SCREEN_READER).ok();
        let gtk_theme: Option<String> = env::var(A11Y_ENV_GTK_THEME).ok();
        let gtk_mods: Option<String> = env::var(A11Y_ENV_GTK_MODULES).ok();
        let no_at: Option<String> = env::var(A11Y_ENV_NO_AT_BRIDGE).ok();
        Self::from_desktop_env(
            rm.as_deref(),
            hc.as_deref(),
            sr.as_deref(),
            gtk_theme.as_deref(),
            gtk_mods.as_deref(),
            no_at.as_deref(),
        )
    }
}

/// Optional accessor and builder helpers for `A11yProps`.
impl A11yProps {
    /// Returns the optional checked state (`Some(true)`, `Some(false)`, or `None`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Checked state if applicable.
    #[must_use]
    pub fn checked_state(&self) -> Option<bool> {
        let Self { checked, .. } = self;
        *checked
    }

    /// Returns the optional expanded state (`Some(true)`, `Some(false)`, or `None`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Expanded state if applicable.
    #[must_use]
    pub fn expanded_state(&self) -> Option<bool> {
        let Self { expanded, .. } = self;
        *expanded
    }

    /// Returns the optional selected state (`Some(true)`, `Some(false)`, or `None`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Selected state if applicable.
    #[must_use]
    pub fn selected_state(&self) -> Option<bool> {
        let Self { selected, .. } = self;
        *selected
    }

    /// Returns the optional numeric range tuple `(min, max, now)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `(Option<f32>, Option<f32>, Option<f32>)` - Optional `(min, max, now)` numeric range values.
    #[must_use]
    pub fn value_range(&self) -> (Option<f32>, Option<f32>, Option<f32>) {
        let Self {
            value_min,
            value_max,
            value_now,
            ..
        } = self;
        (*value_min, *value_max, *value_now)
    }

    /// Returns the optional sibling set position `(pos_in_set, set_size)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `(Option<u32>, Option<u32>)` - Optional `(1-based position, total set size)`.
    #[must_use]
    pub fn set_position(&self) -> (Option<u32>, Option<u32>) {
        let Self {
            pos_in_set,
            set_size,
            ..
        } = self;
        (*pos_in_set, *set_size)
    }

    /// Returns the optional controlled target node handle (`aria-controls`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Controlled target node handle.
    #[must_use]
    pub fn controls_id(&self) -> Option<NodeId> {
        let Self { controls, .. } = self;
        *controls
    }

    /// Returns the optional description node handle (`aria-describedby`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Extended description node handle.
    #[must_use]
    pub fn described_by_id(&self) -> Option<NodeId> {
        let Self { described_by, .. } = self;
        *described_by
    }

    /// Builder setting `heading_level` (`1..=6`) on `self`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned accessibility properties.
    /// - `u8` - Heading level (`1..=6`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated accessibility properties.
    #[must_use]
    pub fn with_heading_level(mut self, level: u8) -> Self {
        let _: &mut Self = self.set_heading_level(level.clamp(1, 6));
        self
    }

    /// Builder setting numeric `(min, max, now)` bounds on `self`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned accessibility properties.
    /// - `f32` - Minimum numeric value.
    /// - `f32` - Maximum numeric value.
    /// - `f32` - Current numeric value.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated accessibility properties.
    #[must_use]
    pub fn with_value_range(mut self, min: f32, max: f32, now: f32) -> Self {
        let _: &mut Self = self
            .set_value_min(Some(min))
            .set_value_max(Some(max))
            .set_value_now(Some(now));
        self
    }

    /// Returns `true` when all optional metadata fields beyond `role`, `label`, `value`, and `disabled` hold default values.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether all supplemental accessibility fields are default.
    #[must_use]
    pub(crate) fn has_default_extended_fields(&self) -> bool {
        let Self {
            checked,
            expanded,
            selected,
            value_min,
            value_max,
            value_now,
            pos_in_set,
            set_size,
            controls,
            described_by,
            ..
        } = self;
        self.get_hint().is_empty()
            && !self.get_hidden()
            && self.get_live_region() == A11yLiveRegion::Off
            && self.get_heading_level() == 0
            && !self.get_modal()
            && !self.get_busy()
            && !self.get_readonly()
            && !self.get_required()
            && !self.get_invalid()
            && checked.is_none()
            && expanded.is_none()
            && selected.is_none()
            && value_min.is_none()
            && value_max.is_none()
            && value_now.is_none()
            && pos_in_set.is_none()
            && set_size.is_none()
            && controls.is_none()
            && described_by.is_none()
    }
}

/// Delta inspection helpers for `A11yTreeDiff`.
impl A11yTreeDiff {
    /// Returns `true` when no nodes changed, focus did not move, and no live announcements were synthesized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility diff reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the diff carries zero updates.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let Self { focus_changed, .. } = self;
        self.get_added().is_empty()
            && self.get_updated().is_empty()
            && self.get_removed().is_empty()
            && focus_changed.is_none()
            && self.get_live_announcements().is_empty()
    }

    /// Returns the optional focus transition recorded in this diff (`Some(new_focused_node)` when changed).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility diff reference.
    ///
    /// # Returns
    ///
    /// - `Option<Option<NodeId>>` - Focus transition target, if focus moved.
    #[must_use]
    pub fn focus_transition(&self) -> Option<Option<NodeId>> {
        let Self { focus_changed, .. } = self;
        *focus_changed
    }
}

/// Tree compilation and lookup methods for `A11yTree`.
impl A11yTree {
    /// Compiles an `A11yTree` snapshot directly from a laid-out `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree.
    ///
    /// # Returns
    ///
    /// - `Self` - Compiled accessibility tree ready for native OS bridges.
    #[must_use]
    pub fn from_scene(tree: &SceneTree) -> Self {
        let root: NodeId = tree.get_root();
        let focused_id: Option<NodeId> = tree.get_focus().focused_node();
        let initial_cap: usize = (tree.live_node_count() / 2).max(1);
        let mut nodes: Vec<A11yNode> = Vec::with_capacity(initial_cap);
        Self::collect_node(tree, root, root, focused_id, &mut nodes);
        Self::new(root, nodes, focused_id)
    }

    /// Synchronizes `self` in place against `tree`, avoiding per-frame `String` and `Vec` reallocations on steady-state scenes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Retained previous accessibility snapshot to update in place.
    /// - `&SceneTree` - Latest laid-out scene tree.
    ///
    /// # Returns
    ///
    /// - `A11yTreeDiff` - Incremental delta matching `A11yTree::diff(Some(prev), &next)`.
    #[must_use]
    pub fn sync_in_place(&mut self, tree: &SceneTree) -> A11yTreeDiff {
        let root: NodeId = tree.get_root();
        let mut cursor: usize = 0;
        let same_structure: bool = self.get_root() == root
            && Self::matches_exposed_preorder(tree, root, self.get_nodes(), &mut cursor)
            && cursor == self.get_nodes().len();
        if !same_structure {
            let next: Self = Self::from_scene(tree);
            let diff: A11yTreeDiff = Self::diff(Some(self), &next);
            *self = next;
            return diff;
        }
        let cur_focus: Option<NodeId> = tree.get_focus().focused_node();
        let prev_focus: Option<NodeId> = self.focused_node();
        let _: &mut Self = self.set_focused_id(cur_focus);
        let focus_changed: Option<Option<NodeId>> = if prev_focus != cur_focus {
            Some(cur_focus)
        } else {
            None
        };
        let mut updated: Vec<A11yNode> = Vec::new();
        let mut live_announcements: Vec<A11yAnnouncement> = Vec::new();
        let mut scratch_label: String = String::new();
        for a11y_node in self.get_mut_nodes().iter_mut() {
            let nid: NodeId = a11y_node.get_id();
            let Some(scene_node) = tree.get_node(nid) else {
                continue;
            };
            let new_bounds: Rect = scene_node.get_layout_box().get_bounds();
            let new_focused: bool = cur_focus == Some(nid);
            let mut node_changed: bool = false;
            if a11y_node.get_bounds() != new_bounds {
                let _: &mut A11yNode = a11y_node.set_bounds(new_bounds);
                node_changed = true;
            }
            if a11y_node.get_focused() != new_focused {
                let _: &mut A11yNode = a11y_node.set_focused(new_focused);
                node_changed = true;
            }
            let (props_changed, ann): (bool, Option<A11yAnnouncement>) =
                Self::sync_node_props_in_place(
                    tree,
                    nid,
                    root,
                    scene_node,
                    a11y_node.get_mut_props(),
                    &mut scratch_label,
                );
            if props_changed {
                node_changed = true;
            }
            if let Some(live_ann) = ann {
                live_announcements.push(live_ann);
            }
            if !Self::children_slice_matches_exposed(tree, nid, a11y_node.get_children()) {
                let children: &mut Vec<NodeId> = a11y_node.get_mut_children();
                children.clear();
                for cid in tree.children_iter(nid) {
                    if tree.get_node(cid).is_some_and(Self::is_node_exposed) {
                        children.push(cid);
                    }
                }
                node_changed = true;
            }
            if node_changed {
                updated.push(a11y_node.clone());
            }
        }
        A11yTreeDiff::new(
            Vec::new(),
            updated,
            Vec::new(),
            focus_changed,
            live_announcements,
        )
    }

    /// Checks without allocating whether the exposed scene preorder matches `existing` starting at `*cursor`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Source scene tree.
    /// - `NodeId` - Current scene node handle.
    /// - `&[A11yNode]` - Existing flat preorder node slice.
    /// - `&mut usize` - Running index into `existing`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while every exposed node matches `existing` in order.
    #[must_use]
    fn matches_exposed_preorder(
        tree: &SceneTree,
        node_id: NodeId,
        existing: &[A11yNode],
        cursor: &mut usize,
    ) -> bool {
        let Some(node) = tree.get_node(node_id) else {
            return true;
        };
        if !Self::is_node_exposed(node) {
            return true;
        }
        let Some(prev_node) = existing.get(*cursor) else {
            return false;
        };
        if prev_node.get_id() != node_id {
            return false;
        }
        *cursor = cursor.saturating_add(1);
        for cid in tree.children_iter(node_id) {
            if !Self::matches_exposed_preorder(tree, cid, existing, cursor) {
                return false;
            }
        }
        true
    }

    /// Checks without allocating whether `cached` equals the exposed child `NodeId` list of `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Source scene tree.
    /// - `NodeId` - Parent node handle.
    /// - `&[NodeId]` - Cached visible children slice.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the exposed child sequence is identical.
    #[must_use]
    fn children_slice_matches_exposed(
        tree: &SceneTree,
        node_id: NodeId,
        cached: &[NodeId],
    ) -> bool {
        let mut idx: usize = 0;
        for cid in tree.children_iter(node_id) {
            if tree.get_node(cid).is_some_and(Self::is_node_exposed) {
                if cached.get(idx).copied() != Some(cid) {
                    return false;
                }
                idx = idx.saturating_add(1);
            }
        }
        idx == cached.len()
    }

    /// Updates `target` in place to match `scene_node` with zero heap allocations when properties are unchanged.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Source scene tree.
    /// - `NodeId` - Current scene node handle.
    /// - `NodeId` - Scene root node handle.
    /// - `&SceneNode` - Source scene node reference.
    /// - `&mut A11yProps` - Retained accessibility properties to update in place.
    /// - `&mut String` - Reusable scratch buffer for inferred button descendant text.
    ///
    /// # Returns
    ///
    /// - `(bool, Option<A11yAnnouncement>)` - Whether `target` changed and any synthesized live-region announcement.
    #[must_use]
    fn sync_node_props_in_place(
        tree: &SceneTree,
        node_id: NodeId,
        root: NodeId,
        scene_node: &SceneNode,
        target: &mut A11yProps,
        scratch_label: &mut String,
    ) -> (bool, Option<A11yAnnouncement>) {
        if let Some(explicit) = scene_node.a11y_props_ref() {
            if target == explicit {
                return (false, None);
            }
            let live: A11yLiveRegion = explicit.get_live_region();
            let ann: Option<A11yAnnouncement> = if live != A11yLiveRegion::Off {
                let old_spoken: &str = Self::spoken_text(target);
                let new_spoken: &str = Self::spoken_text(explicit);
                if !new_spoken.is_empty() && new_spoken != old_spoken {
                    Some(A11yAnnouncement::new(new_spoken.to_string(), live))
                } else {
                    None
                }
            } else {
                None
            };
            *target = explicit.clone();
            return (true, ann);
        }
        let (role, expected_label, expected_value, expected_disabled): (
            A11yRole,
            &str,
            &str,
            bool,
        ) = match scene_node.get_kind() {
            NodeKind::Text(txt) => (A11yRole::Text, txt.as_str(), "", false),
            NodeKind::Input(state) => (
                A11yRole::TextInput,
                state.get_placeholder().as_str(),
                state.get_value().as_str(),
                state.get_disabled(),
            ),
            NodeKind::Image(_) => (A11yRole::Image, "", "", false),
            NodeKind::Canvas(_) => (A11yRole::Canvas, "", "", false),
            NodeKind::ScrollView => (A11yRole::ScrollView, "", "", false),
            NodeKind::Portal => (A11yRole::Dialog, "", "", false),
            NodeKind::View | NodeKind::Fragment => {
                let inferred_role: A11yRole = if node_id == root {
                    A11yRole::Window
                } else if scene_node
                    .get_handlers()
                    .handler_for(&EventKind::Click(Point::default()))
                    .is_some()
                {
                    A11yRole::Button
                } else {
                    A11yRole::Group
                };
                if inferred_role == A11yRole::Button {
                    scratch_label.clear();
                    Self::append_descendant_text(tree, node_id, 0, scratch_label);
                    (inferred_role, scratch_label.as_str(), "", false)
                } else {
                    (inferred_role, "", "", false)
                }
            }
        };
        if target.get_role() == role
            && target.get_label().as_str() == expected_label
            && target.get_value().as_str() == expected_value
            && target.get_disabled() == expected_disabled
            && target.has_default_extended_fields()
        {
            return (false, None);
        }
        let mut rebuilt: A11yProps = A11yProps::new(role, expected_label.to_string());
        if !expected_value.is_empty() {
            let _: &mut A11yProps = rebuilt.set_value(expected_value.to_string());
        }
        let _: &mut A11yProps = rebuilt.set_disabled(expected_disabled);
        *target = rebuilt;
        (true, None)
    }

    /// Returns `true` when `node` is visible (`Display != None`) and not marked `hidden` in explicit accessibility extras.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node should be exposed in `A11yTree`.
    #[must_use]
    #[inline(always)]
    fn is_node_exposed(node: &SceneNode) -> bool {
        if node.style_ref().layout_ref().get_display() == Display::None {
            return false;
        }
        !node.a11y_props_ref().is_some_and(A11yProps::get_hidden)
    }

    /// Recursively collects visible, non-hidden nodes into the flat accessibility list without cloning styles or child vectors.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree.
    /// - `NodeId` - Current node handle.
    /// - `NodeId` - Scene root node handle.
    /// - `Option<NodeId>` - Active focused node identifier.
    /// - `&mut Vec<A11yNode>` - Output accessible node vector.
    fn collect_node(
        tree: &SceneTree,
        node_id: NodeId,
        root: NodeId,
        focused_id: Option<NodeId>,
        out: &mut Vec<A11yNode>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        if node.style_ref().layout_ref().get_display() == Display::None {
            return;
        }
        let explicit_ref: Option<&A11yProps> = node.a11y_props_ref();
        if explicit_ref.is_some_and(A11yProps::get_hidden) {
            return;
        }
        let props: A11yProps = match explicit_ref {
            Some(explicit) => explicit.clone(),
            None => {
                let inferred: A11yProps = match node.get_kind() {
                    NodeKind::Text(blend_factor) => {
                        A11yProps::new(A11yRole::Text, blend_factor.clone())
                    }
                    NodeKind::Input(state) => {
                        let mut point_val: A11yProps =
                            A11yProps::new(A11yRole::TextInput, state.get_placeholder().clone());
                        point_val
                            .set_value(state.get_value().clone())
                            .set_disabled(state.get_disabled());
                        point_val
                    }
                    NodeKind::Image(_) => A11yProps::new(A11yRole::Image, String::new()),
                    NodeKind::Canvas(_) => A11yProps::new(A11yRole::Canvas, String::new()),
                    NodeKind::ScrollView => A11yProps::new(A11yRole::ScrollView, String::new()),
                    NodeKind::Portal => A11yProps::new(A11yRole::Dialog, String::new()),
                    NodeKind::View | NodeKind::Fragment => {
                        let role: A11yRole = if node_id == root {
                            A11yRole::Window
                        } else if node
                            .get_handlers()
                            .handler_for(&EventKind::Click(Point::default()))
                            .is_some()
                        {
                            A11yRole::Button
                        } else {
                            A11yRole::Group
                        };
                        let inferred_label: String = if role == A11yRole::Button {
                            Self::collect_descendant_text(tree, node_id, 0)
                        } else {
                            String::new()
                        };
                        A11yProps::new(role, inferred_label)
                    }
                };
                inferred
            }
        };
        let mut exposed_count: usize = 0;
        for cid in tree.children_iter(node_id) {
            if tree.get_node(cid).is_some_and(Self::is_node_exposed) {
                exposed_count = exposed_count.saturating_add(1);
            }
        }
        let visible_children: Vec<NodeId> = if exposed_count == 0 {
            Vec::new()
        } else {
            let mut vis: Vec<NodeId> = Vec::with_capacity(exposed_count);
            for cid in tree.children_iter(node_id) {
                if tree.get_node(cid).is_some_and(Self::is_node_exposed) {
                    vis.push(cid);
                }
            }
            vis
        };
        out.push(A11yNode::new(
            node_id,
            props,
            node.get_layout_box().get_bounds(),
            focused_id == Some(node_id),
            visible_children,
        ));
        for child_id in tree.children_iter(node_id) {
            Self::collect_node(tree, child_id, root, focused_id, out);
        }
    }

    /// Collects visible descendant `NodeKind::Text` content up to bounded depth so inferred interactive buttons expose real accessible names.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Source scene tree.
    /// - `NodeId` - Container node identifier.
    /// - `usize` - Current traversal depth.
    ///
    /// # Returns
    ///
    /// - `String` - Concatenated accessible text label.
    #[must_use]
    fn collect_descendant_text(tree: &SceneTree, node_id: NodeId, depth: usize) -> String {
        let mut exact_len: usize = 0;
        Self::measure_descendant_text_len(tree, node_id, depth, &mut exact_len);
        if exact_len == 0 {
            return String::new();
        }
        let mut out: String = String::with_capacity(exact_len);
        Self::append_descendant_text(tree, node_id, depth, &mut out);
        out
    }

    /// Computes the exact byte length of concatenated descendant accessible text so `collect_descendant_text` performs at most one allocation.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Source scene tree.
    /// - `NodeId` - Container node identifier.
    /// - `usize` - Current traversal depth.
    /// - `&mut usize` - Running exact byte length accumulator.
    fn measure_descendant_text_len(
        tree: &SceneTree,
        node_id: NodeId,
        depth: usize,
        len: &mut usize,
    ) {
        if depth > 4 {
            return;
        }
        for cid in tree.children_iter(node_id) {
            let Some(child) = tree.get_node(cid) else {
                continue;
            };
            if !Self::is_node_exposed(child) {
                continue;
            }
            if let Some(explicit) = child.a11y_props_ref() {
                let trimmed: &str = explicit.get_label().trim();
                if !trimmed.is_empty() {
                    if *len > 0 {
                        *len = len.saturating_add(1);
                    }
                    *len = len.saturating_add(trimmed.len());
                    continue;
                }
            }
            match child.get_kind() {
                NodeKind::Text(txt) => {
                    let trimmed: &str = txt.trim();
                    if !trimmed.is_empty() {
                        if *len > 0 {
                            *len = len.saturating_add(1);
                        }
                        *len = len.saturating_add(trimmed.len());
                    }
                }
                NodeKind::View | NodeKind::Fragment => {
                    Self::measure_descendant_text_len(tree, cid, depth + 1, len);
                }
                _ => {}
            }
        }
    }

    /// Appends visible descendant `NodeKind::Text` content directly into `out` without intermediate `Vec` or `String` allocations.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Source scene tree.
    /// - `NodeId` - Container node identifier.
    /// - `usize` - Current traversal depth.
    /// - `&mut String` - Destination label buffer.
    fn append_descendant_text(tree: &SceneTree, node_id: NodeId, depth: usize, out: &mut String) {
        if depth > 4 {
            return;
        }
        for cid in tree.children_iter(node_id) {
            let Some(child) = tree.get_node(cid) else {
                continue;
            };
            if !Self::is_node_exposed(child) {
                continue;
            }
            if let Some(explicit) = child.a11y_props_ref() {
                let trimmed: &str = explicit.get_label().trim();
                if !trimmed.is_empty() {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(trimmed);
                    continue;
                }
            }
            match child.get_kind() {
                NodeKind::Text(txt) => {
                    let trimmed: &str = txt.trim();
                    if !trimmed.is_empty() {
                        if !out.is_empty() {
                            out.push(' ');
                        }
                        out.push_str(trimmed);
                    }
                }
                NodeKind::View | NodeKind::Fragment => {
                    Self::append_descendant_text(tree, cid, depth + 1, out);
                }
                _ => {}
            }
        }
    }

    /// Finds an `A11yNode` by its `NodeId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility tree reference.
    /// - `NodeId` - Target scene node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&A11yNode>` - Matching accessibility node, if exposed.
    #[must_use]
    pub fn find(&self, id: NodeId) -> Option<&A11yNode> {
        self.get_nodes()
            .iter()
            .find(|node: &&A11yNode| node.get_id() == id)
    }

    /// Returns the currently focused node identifier, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility tree reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Focused accessible node identifier.
    #[must_use]
    pub fn focused_node(&self) -> Option<NodeId> {
        let Self { focused_id, .. } = self;
        *focused_id
    }

    /// Formats a compact ARIA-compatible semantic summary for Web synchronization and diagnostics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility tree reference.
    /// - `PlatformKind` - Platform whose native role identifiers should be emitted.
    ///
    /// # Returns
    ///
    /// - `String` - Newline-delimited semantic role summary.
    #[must_use]
    pub fn format_summary(&self, platform: PlatformKind) -> String {
        let mut out: String = String::with_capacity(self.get_nodes().len().saturating_mul(24));
        for node in self.get_nodes().iter() {
            let role: &str = node.get_props().get_role().native_role_name(platform);
            let label: &str = node.get_props().get_label().as_str();
            out.push_str(role);
            if !label.is_empty() {
                out.push_str(": ");
                out.push_str(label);
            }
            out.push('\n');
        }
        out
    }

    /// Computes an incremental `A11yTreeDiff` between an optional previous snapshot and `next`, including synthesized live-region announcements.
    ///
    /// # Arguments
    ///
    /// - `Option<&A11yTree>` - Previous synchronized accessibility snapshot, if any.
    /// - `&A11yTree` - Latest compiled accessibility snapshot.
    ///
    /// # Returns
    ///
    /// - `A11yTreeDiff` - Added, updated, removed nodes, focus transition, and live announcements.
    #[must_use]
    pub fn diff(prev: Option<&A11yTree>, next: &A11yTree) -> A11yTreeDiff {
        let mut added: Vec<A11yNode> = Vec::new();
        let mut updated: Vec<A11yNode> = Vec::new();
        let mut removed: Vec<NodeId> = Vec::new();
        let mut live_announcements: Vec<A11yAnnouncement> = Vec::new();
        if let Some(old) = prev {
            let old_nodes: &[A11yNode] = old.get_nodes();
            let next_nodes: &[A11yNode] = next.get_nodes();
            if old_nodes.len() == next_nodes.len()
                && old_nodes
                    .iter()
                    .zip(next_nodes.iter())
                    .all(|(lhs, rhs): (&A11yNode, &A11yNode)| lhs.get_id() == rhs.get_id())
            {
                for (old_node, node) in old_nodes.iter().zip(next_nodes.iter()) {
                    if old_node != node {
                        updated.push(node.clone());
                        let live: A11yLiveRegion = node.get_props().get_live_region();
                        if live != A11yLiveRegion::Off {
                            let old_spoken: &str = Self::spoken_text(old_node.get_props());
                            let new_spoken: &str = Self::spoken_text(node.get_props());
                            if !new_spoken.is_empty() && new_spoken != old_spoken {
                                live_announcements
                                    .push(A11yAnnouncement::new(new_spoken.to_string(), live));
                            }
                        }
                    }
                }
                let focus_changed: Option<Option<NodeId>> =
                    if old.focused_node() != next.focused_node() {
                        Some(next.focused_node())
                    } else {
                        None
                    };
                return A11yTreeDiff::new(
                    added,
                    updated,
                    removed,
                    focus_changed,
                    live_announcements,
                );
            }
        }
        let prev_map: HashMap<NodeId, &A11yNode> = match prev {
            Some(old) => old
                .get_nodes()
                .iter()
                .map(|node: &A11yNode| (node.get_id(), node))
                .collect(),
            None => HashMap::new(),
        };
        let mut next_ids: HashSet<NodeId> = HashSet::with_capacity(next.get_nodes().len());
        for node in next.get_nodes().iter() {
            let id: NodeId = node.get_id();
            let _: bool = next_ids.insert(id);
            let live: A11yLiveRegion = node.get_props().get_live_region();
            match prev_map.get(&id) {
                None => {
                    added.push(node.clone());
                    if live != A11yLiveRegion::Off {
                        let spoken: &str = Self::spoken_text(node.get_props());
                        if !spoken.is_empty() {
                            live_announcements
                                .push(A11yAnnouncement::new(spoken.to_string(), live));
                        }
                    }
                }
                Some(old_node) => {
                    if *old_node != node {
                        updated.push(node.clone());
                        if live != A11yLiveRegion::Off {
                            let old_spoken: &str = Self::spoken_text(old_node.get_props());
                            let new_spoken: &str = Self::spoken_text(node.get_props());
                            if !new_spoken.is_empty() && new_spoken != old_spoken {
                                live_announcements
                                    .push(A11yAnnouncement::new(new_spoken.to_string(), live));
                            }
                        }
                    }
                }
            }
        }
        if let Some(old) = prev {
            for old_node in old.get_nodes().iter() {
                if !next_ids.contains(&old_node.get_id()) {
                    removed.push(old_node.get_id());
                }
            }
        }
        let prev_focus: Option<NodeId> = prev.and_then(A11yTree::focused_node);
        let next_focus: Option<NodeId> = next.focused_node();
        let focus_changed: Option<Option<NodeId>> = if prev.is_none() || prev_focus != next_focus {
            Some(next_focus)
        } else {
            None
        };
        A11yTreeDiff::new(added, updated, removed, focus_changed, live_announcements)
    }

    /// Appends a base-10 unsigned 32-bit integer into `out` without allocating an intermediate `String`.
    ///
    /// # Arguments
    ///
    /// - `&mut String` - Destination UTF-8 buffer.
    /// - `u32` - Unsigned integer to format.
    #[inline]
    fn push_u32_decimal(out: &mut String, mut value: u32) {
        if value == 0 {
            out.push('0');
            return;
        }
        let mut buf: [u8; 10] = [0u8; 10];
        let mut pos: usize = buf.len();
        while value > 0 {
            pos -= 1;
            buf[pos] = b'0' + (value % 10) as u8;
            value /= 10;
        }
        if let Ok(digits) = from_utf8(&buf[pos..]) {
            out.push_str(digits);
        }
    }

    /// Serializes this accessibility tree into a compact deterministic JSON payload for native OS bridges (iOS, Android, HarmonyOS, Linux).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility tree reference.
    /// - `PlatformKind` - Platform whose native role identifiers are included.
    ///
    /// # Returns
    ///
    /// - `String` - Deterministic UTF-8 JSON snapshot string.
    #[must_use]
    pub fn to_bridge_json(&self, platform: PlatformKind) -> String {
        let mut out: String =
            String::with_capacity(self.get_nodes().len().saturating_mul(160) + 64);
        out.push_str(A11Y_JSON_PREFIX);
        Self::push_u32_decimal(&mut out, self.get_root().get_index());
        out.push_str(A11Y_JSON_FOCUSED_PREFIX);
        match self.focused_node() {
            Some(fid) => Self::push_u32_decimal(&mut out, fid.get_index()),
            None => out.push_str(A11Y_JSON_NULL),
        }
        out.push_str(A11Y_JSON_NODES_PREFIX);
        for (idx, node) in self.get_nodes().iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            Self::push_node_json(&mut out, node, platform);
        }
        out.push_str(A11Y_JSON_SUFFIX);
        out
    }

    /// Appends a single `A11yNode` JSON object onto `out` for full snapshots and incremental diffs.
    ///
    /// # Arguments
    ///
    /// - `&mut String` - Destination JSON output buffer.
    /// - `&A11yNode` - Accessibility node to serialize.
    /// - `PlatformKind` - Platform whose native role identifier is emitted.
    pub(crate) fn push_node_json(out: &mut String, node: &A11yNode, platform: PlatformKind) {
        let props: &A11yProps = node.get_props();
        let bounds: Rect = node.get_bounds();
        out.push_str(A11Y_JSON_NODE_ID);
        Self::push_u32_decimal(out, node.get_id().get_index());
        out.push_str(A11Y_JSON_ROLE);
        out.push_str(props.get_role().as_str());
        out.push_str(A11Y_JSON_NATIVE_ROLE);
        out.push_str(props.get_role().native_role_name(platform));
        out.push_str(A11Y_JSON_LABEL);
        Self::push_json_escaped(out, props.get_label());
        out.push_str(A11Y_JSON_HINT);
        Self::push_json_escaped(out, props.get_hint());
        out.push_str(A11Y_JSON_VALUE);
        Self::push_json_escaped(out, props.get_value());
        out.push_str(A11Y_JSON_LIVE);
        out.push_str(props.get_live_region().as_str());
        out.push_str(A11Y_JSON_FOCUSED);
        out.push_str(if node.get_focused() {
            A11Y_JSON_TRUE
        } else {
            A11Y_JSON_FALSE
        });
        out.push_str(A11Y_JSON_DISABLED);
        out.push_str(if props.get_disabled() {
            A11Y_JSON_TRUE
        } else {
            A11Y_JSON_FALSE
        });
        out.push_str(A11Y_JSON_MODAL);
        out.push_str(if props.get_modal() {
            A11Y_JSON_TRUE
        } else {
            A11Y_JSON_FALSE
        });
        out.push_str(A11Y_JSON_HEADING);
        Self::push_u32_decimal(out, props.get_heading_level() as u32);
        out.push_str(A11Y_JSON_CHECKED);
        Self::push_opt_bool(out, props.checked_state());
        out.push_str(A11Y_JSON_EXPANDED);
        Self::push_opt_bool(out, props.expanded_state());
        out.push_str(A11Y_JSON_SELECTED);
        Self::push_opt_bool(out, props.selected_state());
        out.push_str(A11Y_JSON_BOUNDS);
        let _: fmt::Result = fmt::Write::write_fmt(
            out,
            format_args!(
                "{:.1},{:.1},{:.1},{:.1}",
                bounds.get_x(),
                bounds.get_y(),
                bounds.get_width(),
                bounds.get_height()
            ),
        );
        out.push_str(A11Y_JSON_CHILDREN);
        for (c_idx, child_id) in node.get_children().iter().enumerate() {
            if c_idx > 0 {
                out.push(',');
            }
            Self::push_u32_decimal(out, child_id.get_index());
        }
        out.push_str(A11Y_JSON_SUFFIX);
    }

    /// Selects the primary spoken string from `props` (`label` if non-empty, otherwise `value`).
    ///
    /// # Arguments
    ///
    /// - `&A11yProps` - Accessibility properties reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Non-empty spoken label or value slice.
    #[must_use]
    fn spoken_text(props: &A11yProps) -> &str {
        let lbl: &str = props.get_label().trim();
        if !lbl.is_empty() {
            lbl
        } else {
            props.get_value().trim()
        }
    }

    /// Appends a JSON-escaped representation of `raw` onto `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut String` - Destination JSON buffer.
    /// - `&str` - Raw UTF-8 string slice.
    fn push_json_escaped(out: &mut String, raw: &str) {
        for ch in raw.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => out.push(' '),
                c => out.push(c),
            }
        }
    }

    /// Appends a JSON nullable boolean literal onto `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut String` - Destination JSON buffer.
    /// - `Option<bool>` - Optional boolean state.
    fn push_opt_bool(out: &mut String, val: Option<bool>) {
        match val {
            Some(true) => out.push_str(A11Y_JSON_TRUE),
            Some(false) => out.push_str(A11Y_JSON_FALSE),
            None => out.push_str(A11Y_JSON_NULL),
        }
    }
}

/// Native accessibility bridge protocol resolution for `A11yBridgeTarget`.
impl A11yBridgeTarget {
    /// Selects the canonical native accessibility bridge target for `platform`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `Self` - Native bridge protocol identifier.
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::MacOs | PlatformKind::Ios | PlatformKind::IpadOs => Self::NsAccessibility,
            PlatformKind::Windows => Self::UiAutomation,
            PlatformKind::Linux => Self::AtSpi2,
            PlatformKind::Android => Self::AndroidAccessibility,
            PlatformKind::HarmonyOs => Self::HarmonyAccessibility,
            PlatformKind::Web
            | PlatformKind::Wearable
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp
            | PlatformKind::Terminal
            | PlatformKind::TerminalCli
            | PlatformKind::Headless => Self::WebAriaShadow,
        }
    }

    /// Returns the wire-protocol bridge name string for this target.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge target reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical native bridge protocol string.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::NsAccessibility => A11Y_BRIDGE_TARGET_NS,
            Self::UiAutomation => A11Y_BRIDGE_TARGET_UIA,
            Self::AtSpi2 => A11Y_BRIDGE_TARGET_ATSPI,
            Self::AndroidAccessibility => A11Y_BRIDGE_TARGET_ANDROID,
            Self::HarmonyAccessibility => A11Y_BRIDGE_TARGET_HARMONY,
            Self::WebAriaShadow => A11Y_BRIDGE_TARGET_WEB_ARIA,
        }
    }
}

/// Incremental JSON patch serialization for `A11yTreeDiff`.
impl A11yTreeDiff {
    /// Serializes only added, updated, removed nodes, focus transition, and live announcements into a compact O(delta) bridge patch payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility diff reference.
    /// - `PlatformKind` - Platform whose native bridge and role identifiers are emitted.
    ///
    /// # Returns
    ///
    /// - `String` - Deterministic UTF-8 incremental JSON patch payload.
    #[must_use]
    pub fn to_bridge_patch_json(&self, platform: PlatformKind) -> String {
        let cap: usize = (self.get_added().len() + self.get_updated().len()).saturating_mul(160)
            + self.get_removed().len().saturating_mul(8)
            + 96;
        let mut out: String = String::with_capacity(cap);
        out.push_str(A11Y_PATCH_JSON_PREFIX);
        out.push_str(A11yBridgeTarget::for_platform(platform).as_str());
        out.push_str(A11Y_PATCH_JSON_ADDED);
        for (idx, node) in self.get_added().iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            A11yTree::push_node_json(&mut out, node, platform);
        }
        out.push_str(A11Y_PATCH_JSON_UPDATED);
        for (idx, node) in self.get_updated().iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            A11yTree::push_node_json(&mut out, node, platform);
        }
        out.push_str(A11Y_PATCH_JSON_REMOVED);
        for (idx, node_id) in self.get_removed().iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str(&node_id.get_index().to_string());
        }
        out.push_str(A11Y_PATCH_JSON_FOCUS);
        match self.focus_transition() {
            Some(Some(fid)) => out.push_str(&fid.get_index().to_string()),
            Some(None) | None => out.push_str(A11Y_JSON_NULL),
        }
        out.push_str(A11Y_PATCH_JSON_ANNOUNCE);
        for (idx, ann) in self.get_live_announcements().iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str(A11Y_PATCH_JSON_MSG_PREFIX);
            out.push_str(ann.get_politeness().as_str());
            out.push_str(A11Y_PATCH_JSON_MSG_BODY);
            A11yTree::push_json_escaped(&mut out, ann.get_message());
            out.push_str(A11Y_PATCH_JSON_MSG_END);
        }
        out.push_str(A11Y_PATCH_JSON_END);
        out
    }
}

/// Stateful O(delta) accessibility bridge synchronization for `A11yBridgeSync`.
impl A11yBridgeSync {
    /// Synchronizes `tree` against the cached snapshot, returning a full bridge JSON on first mount, an incremental JSON patch on mutation, or `None` on steady frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge synchronizer.
    /// - `&SceneTree` - Active retained scene tree.
    /// - `PlatformKind` - Target platform selecting native roles and bridge protocol.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Bridge JSON payload when work is needed, or `None` when nothing changed.
    pub fn sync_scene(&mut self, tree: &SceneTree, platform: PlatformKind) -> Option<String> {
        let Self {
            snapshot,
            full_sync_count,
            incremental_patch_count,
            skipped_noop_frames,
            bytes_saved_vs_full,
        } = self;
        match snapshot {
            None => {
                let fresh: A11yTree = A11yTree::from_scene(tree);
                let json: String = fresh.to_bridge_json(platform);
                *snapshot = Some(fresh);
                *full_sync_count = full_sync_count.saturating_add(1);
                Some(json)
            }
            Some(cached) => {
                let diff: A11yTreeDiff = cached.sync_in_place(tree);
                let est_full_bytes: u64 = (cached.get_nodes().len() as u64).saturating_mul(160);
                if diff.is_empty() {
                    *skipped_noop_frames = skipped_noop_frames.saturating_add(1);
                    *bytes_saved_vs_full = bytes_saved_vs_full.saturating_add(est_full_bytes);
                    return None;
                }
                let patch: String = diff.to_bridge_patch_json(platform);
                let patch_len: u64 = patch.len() as u64;
                *incremental_patch_count = incremental_patch_count.saturating_add(1);
                *bytes_saved_vs_full =
                    bytes_saved_vs_full.saturating_add(est_full_bytes.saturating_sub(patch_len));
                Some(patch)
            }
        }
    }

    /// Resets the cached accessibility snapshot so the next `sync_scene` emits a fresh full snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge synchronizer.
    pub fn reset(&mut self) {
        let Self { snapshot, .. } = self;
        *snapshot = None;
    }
}

/// Semantic HTML tag classification helpers for `A11yDomTag`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
/// Inherent implementation of [`A11yDomTag`].
impl A11yDomTag {
    /// Maps an `A11yRole` to its canonical Web ARIA DOM mirror HTML tag category.
    ///
    /// # Arguments
    ///
    /// - `A11yRole` - Semantic accessibility role.
    ///
    /// # Returns
    ///
    /// - `Self` - Target HTML tag category (`Div`, `Button`, or `Input`).
    #[must_use]
    pub(crate) const fn from_role(role: A11yRole) -> Self {
        match role {
            A11yRole::Button
            | A11yRole::Tab
            | A11yRole::MenuItem
            | A11yRole::Switch
            | A11yRole::Checkbox
            | A11yRole::Radio
            | A11yRole::Link => Self::Button,
            A11yRole::TextInput | A11yRole::SearchBox | A11yRole::Slider | A11yRole::SpinButton => {
                Self::Input
            }
            _ => Self::Div,
        }
    }
}

/// Inspection helpers for `A11yDomReconcilePlan`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
/// Inherent implementation of [`A11yDomReconcilePlan`].
impl A11yDomReconcilePlan {
    /// Returns `true` when the reconciliation plan requires zero DOM removals, creations, attribute patches, or child reorders.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reconciliation plan reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when no DOM mutations are needed.
    #[must_use]
    pub(crate) fn is_noop(&self) -> bool {
        self.get_remove().is_empty()
            && self.get_create().is_empty()
            && self.get_patch_in_place().is_empty()
            && self.get_reorder_parents().is_empty()
    }
}

/// Incremental Web ARIA DOM mirror planning for `A11yTree`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
/// Inherent implementation of [`A11yTree`].
impl A11yTree {
    /// Computes the minimal DOM reconciliation plan transforming `mounted` into `self` using `diff`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Latest compiled accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental diff between the previous snapshot and `self`.
    /// - `&HashMap<NodeId, A11yDomTag>` - Currently mounted DOM elements and their HTML tag categories.
    /// - `bool` - Whether `#euv-a11y-root` has already completed its initial full sync.
    ///
    /// # Returns
    ///
    /// - `A11yDomReconcilePlan` - Minimal ordered sets of removals, creations, in-place patches, and parent child-order reconciliations.
    #[must_use]
    pub(crate) fn plan_dom_reconcile(
        &self,
        diff: &A11yTreeDiff,
        mounted: &HashMap<NodeId, A11yDomTag>,
        initialized: bool,
    ) -> A11yDomReconcilePlan {
        if initialized
            && diff.get_added().is_empty()
            && diff.get_updated().is_empty()
            && diff.get_removed().is_empty()
        {
            return A11yDomReconcilePlan::default();
        }
        let nodes: &[A11yNode] = self.get_nodes().as_slice();
        let mut by_id: HashMap<NodeId, &A11yNode> = HashMap::with_capacity(nodes.len());
        for node in nodes.iter() {
            let _: Option<&A11yNode> = by_id.insert(node.get_id(), node);
        }
        let mut parent_of: HashMap<NodeId, Option<NodeId>> = HashMap::with_capacity(nodes.len());
        for node in nodes.iter() {
            let parent_id: NodeId = node.get_id();
            if A11yDomTag::from_role(node.get_props().get_role()) != A11yDomTag::Input {
                for &child_id in node.get_children().iter() {
                    if child_id != parent_id && by_id.contains_key(&child_id) {
                        let _: &mut Option<NodeId> =
                            parent_of.entry(child_id).or_insert(Some(parent_id));
                    }
                }
            }
        }
        let mut remove: Vec<NodeId> = Vec::new();
        let mut create: Vec<NodeId> = Vec::new();
        let mut patch_in_place: Vec<NodeId> = Vec::new();
        let mut reorder_parents: Vec<Option<NodeId>> = Vec::new();
        let mut seen_remove: HashSet<NodeId> = HashSet::new();
        let mut seen_create: HashSet<NodeId> = HashSet::new();
        let mut seen_patch: HashSet<NodeId> = HashSet::new();
        let mut seen_reorder: HashSet<Option<NodeId>> = HashSet::new();
        if !initialized {
            let mut stale_ids: Vec<NodeId> = Vec::new();
            for (&mounted_id, &mounted_tag) in mounted.iter() {
                let needs_remove: bool = match by_id.get(&mounted_id) {
                    None => true,
                    Some(node) => A11yDomTag::from_role(node.get_props().get_role()) != mounted_tag,
                };
                if needs_remove {
                    stale_ids.push(mounted_id);
                }
            }
            stale_ids.sort_by_key(|id: &NodeId| (id.get_index(), id.get_generation()));
            for rem_id in stale_ids.into_iter() {
                if seen_remove.insert(rem_id) {
                    remove.push(rem_id);
                }
            }
            for node in nodes.iter() {
                let id: NodeId = node.get_id();
                let desired_tag: A11yDomTag = A11yDomTag::from_role(node.get_props().get_role());
                if mounted.get(&id) == Some(&desired_tag) {
                    if seen_patch.insert(id) {
                        patch_in_place.push(id);
                    }
                } else if seen_create.insert(id) {
                    create.push(id);
                }
            }
            if (!nodes.is_empty() || !mounted.is_empty()) && seen_reorder.insert(None) {
                reorder_parents.push(None);
            }
            for node in nodes.iter() {
                if A11yDomTag::from_role(node.get_props().get_role()) != A11yDomTag::Input
                    && !node.get_children().is_empty()
                {
                    let key: Option<NodeId> = Some(node.get_id());
                    if seen_reorder.insert(key) {
                        reorder_parents.push(key);
                    }
                }
            }
            return A11yDomReconcilePlan {
                remove,
                create,
                patch_in_place,
                reorder_parents,
            };
        }
        for &rem_id in diff.get_removed().iter() {
            if mounted.contains_key(&rem_id)
                && !by_id.contains_key(&rem_id)
                && seen_remove.insert(rem_id)
            {
                remove.push(rem_id);
            }
        }
        for added_node in diff.get_added().iter() {
            let id: NodeId = added_node.get_id();
            let Some(node) = by_id.get(&id).copied() else {
                continue;
            };
            let desired_tag: A11yDomTag = A11yDomTag::from_role(node.get_props().get_role());
            if mounted.get(&id) == Some(&desired_tag) {
                if seen_patch.insert(id) {
                    patch_in_place.push(id);
                }
            } else {
                if mounted.contains_key(&id) && seen_remove.insert(id) {
                    remove.push(id);
                }
                if seen_create.insert(id) {
                    create.push(id);
                }
            }
            let parent_key: Option<NodeId> = parent_of.get(&id).copied().flatten();
            if seen_reorder.insert(parent_key) {
                reorder_parents.push(parent_key);
            }
            if desired_tag != A11yDomTag::Input && !node.get_children().is_empty() {
                let self_key: Option<NodeId> = Some(id);
                if seen_reorder.insert(self_key) {
                    reorder_parents.push(self_key);
                }
            }
        }
        for upd_node in diff.get_updated().iter() {
            let id: NodeId = upd_node.get_id();
            if seen_create.contains(&id) {
                continue;
            }
            let Some(node) = by_id.get(&id).copied() else {
                continue;
            };
            let desired_tag: A11yDomTag = A11yDomTag::from_role(node.get_props().get_role());
            match mounted.get(&id).copied() {
                Some(old_tag) if old_tag == desired_tag => {
                    if seen_patch.insert(id) {
                        patch_in_place.push(id);
                    }
                    if desired_tag != A11yDomTag::Input && !node.get_children().is_empty() {
                        let self_key: Option<NodeId> = Some(id);
                        if seen_reorder.insert(self_key) {
                            reorder_parents.push(self_key);
                        }
                    }
                }
                Some(_) => {
                    if seen_remove.insert(id) {
                        remove.push(id);
                    }
                    if seen_create.insert(id) {
                        create.push(id);
                    }
                    let parent_key: Option<NodeId> = parent_of.get(&id).copied().flatten();
                    if seen_reorder.insert(parent_key) {
                        reorder_parents.push(parent_key);
                    }
                    if desired_tag != A11yDomTag::Input && !node.get_children().is_empty() {
                        let self_key: Option<NodeId> = Some(id);
                        if seen_reorder.insert(self_key) {
                            reorder_parents.push(self_key);
                        }
                    }
                }
                None => {
                    if seen_create.insert(id) {
                        create.push(id);
                    }
                    let parent_key: Option<NodeId> = parent_of.get(&id).copied().flatten();
                    if seen_reorder.insert(parent_key) {
                        reorder_parents.push(parent_key);
                    }
                    if desired_tag != A11yDomTag::Input && !node.get_children().is_empty() {
                        let self_key: Option<NodeId> = Some(id);
                        if seen_reorder.insert(self_key) {
                            reorder_parents.push(self_key);
                        }
                    }
                }
            }
        }
        A11yDomReconcilePlan {
            remove,
            create,
            patch_in_place,
            reorder_parents,
        }
    }
}
