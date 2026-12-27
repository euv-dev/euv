/// Cross-platform semantic accessibility role mapped to native OS screen readers and ARIA.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum A11yRole {
    /// Generic grouping container.
    #[default]
    Group,
    /// Top-level application window.
    Window,
    /// Landmark region.
    Region,
    /// Primary navigation landmark.
    Navigation,
    /// Section heading.
    Heading,
    /// Static readable text.
    Text,
    /// Interactive push button.
    Button,
    /// Editable text input field.
    TextInput,
    /// Two-state checkbox control.
    Checkbox,
    /// Two-state toggle switch control.
    Switch,
    /// Continuous numeric range slider.
    Slider,
    /// Individual tab trigger.
    Tab,
    /// Tab strip container.
    TabList,
    /// Ordered or virtualized list container.
    List,
    /// Single row inside a list.
    ListItem,
    /// Modal dialog or sheet overlay.
    Dialog,
    /// Live status alert banner.
    Alert,
    /// Progress indicator bar.
    ProgressBar,
    /// Bitmap or vector image.
    Image,
    /// Scrollable viewport container.
    ScrollView,
    /// Hyperlink or route navigation trigger.
    Link,
    /// Popup menu container.
    Menu,
    /// Actionable menu item.
    MenuItem,
    /// Custom graphics or game canvas.
    Canvas,
    /// Mutually exclusive radio option inside a radio group.
    Radio,
    /// Container grouping mutually exclusive radio options.
    RadioGroup,
    /// Editable or selectable dropdown combo box control.
    ComboBox,
    /// Structured data table landmark.
    Table,
    /// Interactive 2D data grid.
    Grid,
    /// Single row inside a table, grid, or treegrid.
    Row,
    /// Single cell inside a table or grid row.
    Cell,
    /// Hierarchical collapsible tree view.
    Tree,
    /// Individual node inside a hierarchical tree.
    TreeItem,
    /// Contextual popup tooltip description.
    Tooltip,
    /// Non-interruptive live status readout.
    Status,
    /// Horizontal or vertical cluster of tool buttons.
    Toolbar,
    /// Top-level site or application header banner landmark.
    Banner,
    /// Primary content landmark of the current view.
    Main,
    /// Supporting secondary landmark such as an inspector or sidebar.
    Complementary,
    /// Footer content information landmark.
    ContentInfo,
    /// Numeric stepper or spin-button input.
    SpinButton,
    /// Dedicated search text field.
    SearchBox,
    /// Visual or semantic divider separating sections.
    Separator,
    /// Content panel associated with an active tab.
    TabPanel,
}

/// Screen reader live announcement politeness level.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum A11yLiveRegion {
    /// No automatic screen reader announcement.
    #[default]
    Off,
    /// Announced when the screen reader finishes current speech.
    Polite,
    /// Interrupts current speech immediately for urgent alerts.
    Assertive,
}

/// Semantic assistive-technology action invoked by VoiceOver, TalkBack, UIA, AT-SPI2, or ARIA.
#[derive(Clone, Debug, PartialEq)]
pub enum A11yAction {
    /// Activate or press the element.
    Click,
    /// Move keyboard and assistive focus to the element.
    Focus,
    /// Remove focus from the element.
    Blur,
    /// Replace editable text value directly.
    SetValue(String),
    /// Increment an adjustable control such as a slider or stepper.
    Increment,
    /// Decrement an adjustable control such as a slider or stepper.
    Decrement,
    /// Scroll a viewport by logical `(dx, dy)` deltas.
    ScrollBy(f32, f32),
    /// Dismiss an active modal, sheet, or popover overlay.
    Dismiss,
}

/// Native OS or browser accessibility tree bridge protocol receiving incremental `A11yTreeDiff` patches.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum A11yBridgeTarget {
    /// macOS / iOS / iPadOS `NSAccessibility` / `UIAccessibility` native bridge.
    NsAccessibility,
    /// Windows UI Automation (`IRawElementProviderSimple`) native bridge.
    UiAutomation,
    /// Linux ATK / `AT-SPI2` D-Bus accessibility bridge.
    AtSpi2,
    /// Android `AccessibilityNodeProvider` / `AccessibilityNodeInfo` bridge.
    AndroidAccessibility,
    /// HarmonyOS ArkUI Accessibility Extension bridge.
    HarmonyAccessibility,
    /// Web DOM ARIA shadow tree diff bridge.
    #[default]
    WebAriaShadow,
}

/// Semantic HTML element tag category used by the incremental Web ARIA shadow DOM mirror.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum A11yDomTag {
    /// Generic container or non-interactive semantic element (`<div>`).
    Div,
    /// Interactive button-like element (`<button type="button">`).
    Button,
    /// Editable or adjustable input element (`<input>`).
    Input,
}
