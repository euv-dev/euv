use super::*;

/// Zero-cost IDE Go-to-Definition schema anchors for `InputElement`.
impl InputElement {
    /// Schema anchor for built-in `view!` element `input` — Editable single-line or multiline native text input leaf node.
    pub const fn element() {}

    /// Applies a pre-bound `Style` variable or named `style!` function call to this element.
    pub const fn style() {}

    /// Binds a reactive `move || -> Style` closure that updates this node's style.
    pub const fn bind_style() {}

    /// Captures the created `NodeId` into a mutable local binding or `NodeRefTarget`.
    pub const fn node_ref() {}

    /// Controls whether this node can receive keyboard focus (`bool`).
    pub const fn focusable() {}

    /// Registers a click handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_click() {}

    /// Registers a value change handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_change() {}

    /// Registers a scroll handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_scroll() {}

    /// Registers a pointer-down handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_pointer_down() {}

    /// Registers a pointer-move handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_pointer_move() {}

    /// Registers a pointer-up handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_pointer_up() {}

    /// Registers a pointer-enter handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_pointer_enter() {}

    /// Registers a pointer-leave handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_pointer_leave() {}

    /// Registers a pointer hover enter/leave handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_hover() {}

    /// Registers a keyboard key-down handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_key() {}

    /// Registers a focus-gained handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_focus() {}

    /// Registers a focus-lost handler (`FnMut(&UiEvent) + 'static`).
    pub const fn on_blur() {}

    /// Sets complete `A11yProps` metadata (mutually exclusive with individual a11y fields).
    pub const fn a11y() {}

    /// Sets semantic accessibility role (`A11yRole`).
    pub const fn role() {}

    /// Sets accessible screen-reader label string.
    pub const fn a11y_label() {}

    /// Sets accessible screen-reader usage hint string.
    pub const fn a11y_hint() {}

    /// Sets accessible current value string.
    pub const fn a11y_value() {}

    /// Marks node disabled in accessibility tree (`bool`).
    pub const fn a11y_disabled() {}

    /// Sets accessible checked state (`Option<bool>`).
    pub const fn a11y_checked() {}

    /// Sets initial text value (`impl Into<String>`).
    pub const fn value() {}

    /// Sets placeholder hint text shown when empty (`impl Into<String>`).
    pub const fn placeholder() {}

    /// Enables password masking (`bool`).
    pub const fn password() {}

    /// Enables multi-line editing mode (`bool`).
    pub const fn multiline() {}

    /// Disables user text editing (`bool`).
    pub const fn disabled() {}

    /// Sets initial byte caret position (`usize`).
    pub const fn caret() {}
}
