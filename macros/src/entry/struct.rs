use super::*;

/// Parsed attribute configuration for `#[euv(title = "...", width = ..., height = ..., render = ..., headless = ..., fullscreen = ...)]`.
pub(crate) struct EuvAttrArgs {
    /// Optional window or document title literal.
    pub(crate) title: Option<LitStr>,
    /// Optional initial logical window width.
    pub(crate) width: Option<LitInt>,
    /// Optional initial logical window height.
    pub(crate) height: Option<LitInt>,
    /// Optional render pipeline selection.
    pub(crate) render: Option<EntryRenderMode>,
    /// Optional headless mode flag.
    pub(crate) headless: Option<LitBool>,
    /// Optional borderless fullscreen presentation flag.
    pub(crate) fullscreen: Option<LitBool>,
    /// Optional pure ABI v2 guest-wasm flag suppressing `wasm_bindgen(start)` emission.
    pub(crate) guest: Option<LitBool>,
    /// Span of the first provided window/runtime option for diagnostics.
    pub(crate) first_opt_span: Option<Span>,
}
