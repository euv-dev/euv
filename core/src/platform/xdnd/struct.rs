use super::*;

/// Interned X11 XDND v5 protocol atoms for a single native window display connection.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct XdndAtoms {
    /// Interned `XdndAware` atom.
    pub(crate) aware: u64,
    /// Interned `XdndEnter` atom.
    pub(crate) enter: u64,
    /// Interned `XdndPosition` atom.
    pub(crate) position: u64,
    /// Interned `XdndStatus` atom.
    pub(crate) status: u64,
    /// Interned `XdndLeave` atom.
    pub(crate) leave: u64,
    /// Interned `XdndDrop` atom.
    pub(crate) drop: u64,
    /// Interned `XdndFinished` atom.
    pub(crate) finished: u64,
    /// Interned `XdndSelection` atom.
    pub(crate) selection: u64,
    /// Interned `XdndActionCopy` atom.
    pub(crate) action_copy: u64,
    /// Interned `XdndTypeList` atom.
    pub(crate) type_list: u64,
    /// Interned `text/uri-list` atom.
    pub(crate) text_uri_list: u64,
    /// Interned private property atom receiving converted selection bytes.
    pub(crate) drop_property: u64,
}

/// Decoded X11 `ClientMessage` envelope forwarded into the pure-Rust XDND v5 state machine.
#[derive(Clone, Copy, Debug)]
pub(crate) struct XdndClientMessage {
    /// Matching EUV window identifier.
    pub(crate) wid: WindowId,
    /// Target X11 `Window` XID receiving the message.
    pub(crate) target_window: u64,
    /// Incoming `ClientMessage` atom type.
    pub(crate) message_type: u64,
    /// Five 32-bit format data words (`data.l`).
    pub(crate) data: [u64; 5],
    /// Window HiDPI scale factor.
    pub(crate) scale: f32,
}

/// Decoded X11 `SelectionNotify` envelope forwarded into the pure-Rust XDND v5 state machine.
#[derive(Clone, Copy, Debug)]
pub(crate) struct XdndSelectionNotice {
    /// Matching EUV window identifier.
    pub(crate) wid: WindowId,
    /// Requesting X11 `Window` XID.
    pub(crate) requestor: u64,
    /// Selection atom (`XdndSelection`).
    pub(crate) selection: u64,
    /// Requested MIME target atom (`text/uri-list`).
    pub(crate) target: u64,
    /// Property atom storing converted data (`0` on conversion failure).
    pub(crate) property: u64,
}

/// Per-window X11 XDND v5 drag-and-drop transfer state tracked across client messages and `SelectionNotify`.
#[derive(Clone, Debug, Default)]
pub(crate) struct XdndState {
    /// Interned XDND protocol atoms for this window.
    pub(crate) atoms: XdndAtoms,
    /// Active drag source X11 `Window` XID (`0` when idle).
    pub(crate) source_window: u64,
    /// Negotiated XDND protocol version advertised by the source window.
    pub(crate) version: u32,
    /// Whether the active drag source offers `text/uri-list`.
    pub(crate) accepts_uri_list: bool,
    /// Whether `XdndDrop` was received and final `SelectionNotify` data is pending.
    pub(crate) awaiting_drop: bool,
    /// Whether a hover selection preview request has already been issued for this drag session.
    pub(crate) hover_selection_requested: bool,
    /// Most recent logical window-local drag coordinate.
    pub(crate) last_position: Point,
    /// Cached file paths decoded during the active hover session.
    pub(crate) hovered_paths: Vec<String>,
}
