use super::*;

/// Host transport abstraction decoupling pure XDND v5 protocol logic from raw Xlib FFI calls.
pub(crate) trait XdndHost {
    /// Returns whether `source_win`'s `XdndTypeList` property contains `target_atom`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable XDND host transport.
    /// - `u64` - Drag source X11 `Window` XID.
    /// - `u64` - Interned `XdndTypeList` property atom.
    /// - `u64` - Desired MIME type atom (`text/uri-list`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `target_atom` is listed by `source_win`.
    fn type_list_contains(
        &mut self,
        source_win: u64,
        type_list_atom: u64,
        target_atom: u64,
    ) -> bool;

    /// Translates root-window physical `(root_x, root_y)` coordinates into logical client `Point` for `target_win`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable XDND host transport.
    /// - `u64` - Target X11 `Window` XID.
    /// - `i32` - Root-window X coordinate in physical pixels.
    /// - `i32` - Root-window Y coordinate in physical pixels.
    /// - `f32` - Window HiDPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Point` - Logical window-local coordinate.
    fn translate_root_to_window(
        &mut self,
        target_win: u64,
        root_x: i32,
        root_y: i32,
        scale: f32,
    ) -> Point;

    /// Sends a 32-bit X11 `ClientMessage` (such as `XdndStatus` or `XdndFinished`) to `target_win`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable XDND host transport.
    /// - `u64` - Destination X11 `Window` XID.
    /// - `u64` - `ClientMessage` atom type.
    /// - `[u64; 5]` - Five 32-bit format data words (`data.l`).
    fn send_client_message(&mut self, target_win: u64, message_type: u64, data: [u64; 5]);

    /// Requests `XdndSelection` conversion into `atoms.drop_property` for `target_win`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable XDND host transport.
    /// - `XdndAtoms` - Interned XDND protocol atoms.
    /// - `u64` - Requesting X11 `Window` XID.
    /// - `u64` - X11 server timestamp from `XdndPosition` or `XdndDrop`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the conversion request was issued.
    fn request_selection(&mut self, atoms: XdndAtoms, target_win: u64, timestamp: u64) -> bool;

    /// Reads and deletes converted `text/uri-list` selection data stored in `property` on `requestor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable XDND host transport.
    /// - `u64` - Requesting X11 `Window` XID.
    /// - `u64` - Property atom receiving converted selection bytes (`0` when conversion failed).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Raw UTF-8/lossy `text/uri-list` payload, or `None` when unavailable.
    fn read_selection_uri_list(&mut self, requestor: u64, property: u64) -> Option<String>;
}
