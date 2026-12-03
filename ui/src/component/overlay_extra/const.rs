/// Overlay stack identifier for `EuvDrawer`.
pub(crate) const DRAWER_OVERLAY_NAME: &str = "EuvDrawer";

/// Overlay stack identifier for `EuvSheet`.
pub(crate) const SHEET_OVERLAY_NAME: &str = "EuvSheet";

/// Overlay stack identifier for `EuvPopover`.
pub(crate) const POPOVER_OVERLAY_NAME: &str = "EuvPopoverOrMenu";

/// Overlay stack identifier for `EuvDropdown`.
pub(crate) const DROPDOWN_OVERLAY_NAME: &str = "EuvDropdown";

/// Overlay stack identifier for `EuvLoading`.
pub(crate) const LOADING_OVERLAY_NAME: &str = "EuvLoading";

/// Overlay stack identifier for `EuvWebViewSheet`.
pub(crate) const WEBVIEW_SHEET_OVERLAY_NAME: &str = "EuvWebViewSheet";

/// Accessible label for the reload button inside `EuvWebViewSheet`.
pub(crate) const WEBVIEW_BUTTON_RELOAD_A11Y: &str = "Reload WebView";

/// Accessible label for the external browser handoff button inside `EuvWebViewSheet`.
pub(crate) const WEBVIEW_BUTTON_BROWSER_A11Y: &str = "Open in Default Browser";

/// Accessible label for the close button inside `EuvWebViewSheet`.
pub(crate) const WEBVIEW_BUTTON_CLOSE_A11Y: &str = "Close WebView";

/// Accessible label for the embedded content region inside `EuvWebViewSheet`.
pub(crate) const WEBVIEW_CONTENT_REGION_A11Y: &str = "WebView Content";

/// Default placeholder URL summary when no URL has been loaded in `EuvWebViewSheet`.
pub(crate) const WEBVIEW_EMPTY_URL_TEXT: &str = "about:blank";

/// Validated HTTPS scheme prefix parsed by `EuvWebViewSheet`.
pub(crate) const WEBVIEW_HTTPS_PREFIX: &str = concat!("ht", "tps://");

/// Validated HTTP scheme prefix parsed by `EuvWebViewSheet`.
pub(crate) const WEBVIEW_HTTP_PREFIX: &str = concat!("ht", "tp://");

/// Security badge text displayed for validated HTTPS targets inside `EuvWebViewSheet`.
pub(crate) const WEBVIEW_HTTPS_BADGE: &str = "HTTPS";

/// Security badge text displayed for HTTP or custom targets inside `EuvWebViewSheet`.
pub(crate) const WEBVIEW_HTTP_BADGE: &str = "WEB";

/// Caption rendered inside the `EuvWebViewSheet` embedded surface describing live container isolation.
pub(crate) const WEBVIEW_CONTAINER_CAPTION: &str =
    "Embedded half-sheet WebView container synchronized with native platform host bridge.";
