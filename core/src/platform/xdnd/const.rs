/// XDND atom name advertising drag-and-drop version support on an X11 window.
pub(crate) const ATOM_XDND_AWARE: &str = "XdndAware\0";

/// XDND client message atom delivered when a drag enters an X11 window.
pub(crate) const ATOM_XDND_ENTER: &str = "XdndEnter\0";

/// XDND client message atom carrying cursor coordinates while dragging over an X11 window.
pub(crate) const ATOM_XDND_POSITION: &str = "XdndPosition\0";

/// XDND client message atom replying with drop acceptance and action to the drag source.
pub(crate) const ATOM_XDND_STATUS: &str = "XdndStatus\0";

/// XDND client message atom delivered when a drag exits an X11 window without dropping.
pub(crate) const ATOM_XDND_LEAVE: &str = "XdndLeave\0";

/// XDND client message atom delivered when the user releases a drag over an X11 window.
pub(crate) const ATOM_XDND_DROP: &str = "XdndDrop\0";

/// XDND client message atom acknowledging selection completion back to the drag source.
pub(crate) const ATOM_XDND_FINISHED: &str = "XdndFinished\0";

/// XDND selection atom used to request dragged file URIs via `XConvertSelection`.
pub(crate) const ATOM_XDND_SELECTION: &str = "XdndSelection\0";

/// XDND action atom indicating copy semantics for dragged external files.
pub(crate) const ATOM_XDND_ACTION_COPY: &str = "XdndActionCopy\0";

/// XDND window property atom storing extended MIME type lists when more than three types are offered.
pub(crate) const ATOM_XDND_TYPE_LIST: &str = "XdndTypeList\0";

/// MIME type atom for RFC 2483 `text/uri-list` file drag payloads.
pub(crate) const ATOM_TEXT_URI_LIST: &str = "text/uri-list\0";

/// Private window property atom receiving converted `XdndSelection` bytes on our X11 window.
pub(crate) const ATOM_EUV_XDND_PROPERTY: &str = "EUV_XDND_SELECTION\0";

/// Supported XDND protocol version (`5`) published in `XdndAware`.
pub(crate) const XDND_PROTOCOL_VERSION: u64 = 5;
