use super::*;

/// Pure-Rust XDND v5 atom interning helper decoupled from Xlib FFI.
impl XdndAtoms {
    /// Interns all twelve XDND v5 protocol atoms using caller-supplied `intern`.
    ///
    /// # Arguments
    ///
    /// - `InternFn` - Closure mapping NUL-terminated XDND atom names to numeric X11 atom IDs.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated `XdndAtoms` table.
    #[must_use]
    pub(crate) fn intern_with<InternFn>(mut intern: InternFn) -> Self
    where
        InternFn: FnMut(&str) -> u64,
    {
        Self {
            aware: intern(ATOM_XDND_AWARE),
            enter: intern(ATOM_XDND_ENTER),
            position: intern(ATOM_XDND_POSITION),
            status: intern(ATOM_XDND_STATUS),
            leave: intern(ATOM_XDND_LEAVE),
            drop: intern(ATOM_XDND_DROP),
            finished: intern(ATOM_XDND_FINISHED),
            selection: intern(ATOM_XDND_SELECTION),
            action_copy: intern(ATOM_XDND_ACTION_COPY),
            type_list: intern(ATOM_XDND_TYPE_LIST),
            text_uri_list: intern(ATOM_TEXT_URI_LIST),
            drop_property: intern(ATOM_EUV_XDND_PROPERTY),
        }
    }
}

/// Pure-Rust XDND v5 protocol state machine shared by Linux X11 runtime and cross-platform unit tests.
impl XdndState {
    /// Creates an idle `XdndState` bound to interned `atoms`.
    ///
    /// # Arguments
    ///
    /// - `XdndAtoms` - Interned XDND protocol atoms for the target window.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized idle XDND session state.
    #[must_use]
    pub(crate) fn from_atoms(atoms: XdndAtoms) -> Self {
        Self {
            atoms,
            ..Self::default()
        }
    }

    /// Returns whether `XdndAware` was successfully interned for this window.
    ///
    /// # Arguments
    ///
    /// - `&Self` - XDND state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `atoms.aware` is non-zero.
    #[must_use]
    pub(crate) fn is_aware(&self) -> bool {
        let Self { atoms, .. } = self;
        atoms.aware != 0
    }

    /// Decodes the XDND protocol version byte from `XdndEnter` `data[1]`.
    ///
    /// # Arguments
    ///
    /// - `u64` - `XdndEnter` flags word (`data.l[1]`).
    ///
    /// # Returns
    ///
    /// - `u32` - Advertised XDND protocol version (`0..=255`).
    #[must_use]
    pub(crate) const fn decode_enter_version(flags: u64) -> u32 {
        ((flags >> 24) & 0xFF) as u32
    }

    /// Unpacks signed 16-bit root-window `(x, y)` coordinates from `XdndPosition` `data[2]`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Packed `(x << 16) | (y & 0xFFFF)` word (`data.l[2]`).
    ///
    /// # Returns
    ///
    /// - `(i32, i32)` - Signed `(root_x, root_y)` coordinates in physical pixels.
    #[must_use]
    pub(crate) const fn decode_packed_coords(packed: u64) -> (i32, i32) {
        let root_x: i32 = ((packed >> 16) & 0xFFFF) as i16 as i32;
        let root_y: i32 = (packed & 0xFFFF) as i16 as i32;
        (root_x, root_y)
    }

    /// Clamps invalid or non-positive HiDPI scale factors to `1.0`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Raw window scale factor.
    ///
    /// # Returns
    ///
    /// - `f32` - Positive finite scale factor (`1.0` fallback).
    #[must_use]
    pub(crate) fn sanitize_scale(scale: f32) -> f32 {
        if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        }
    }

    /// Checks whether a 64-bit native-endian X11 `XdndTypeList` property byte slice contains `target_atom`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw 32-bit-format Xlib property bytes (each atom stored as `u64` on LP64).
    /// - `u64` - Desired MIME type atom (`text/uri-list`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `target_atom` appears in `raw`.
    #[must_use]
    pub(crate) fn type_list_bytes_contains(raw: &[u8], target_atom: u64) -> bool {
        raw.as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .any(|chunk: &[u8; 8]| u64::from_ne_bytes(*chunk) == target_atom)
    }

    /// Decodes raw `XdndSelection` `text/uri-list` property bytes into UTF-8 text.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw 8-bit Xlib selection property bytes.
    ///
    /// # Returns
    ///
    /// - `String` - Lossy UTF-8 string ready for `FileDropEvent::parse_file_uri_list`.
    #[must_use]
    pub(crate) fn decode_uri_list_bytes(raw: &[u8]) -> String {
        String::from_utf8_lossy(raw).into_owned()
    }

    /// Resets active XDND drag-session fields while preserving interned window atoms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable XDND session state.
    pub(crate) fn reset_session(&mut self) {
        let Self {
            source_window,
            accepts_uri_list,
            awaiting_drop,
            hover_selection_requested,
            hovered_paths,
            ..
        } = self;
        *source_window = 0;
        *accepts_uri_list = false;
        *awaiting_drop = false;
        *hover_selection_requested = false;
        hovered_paths.clear();
    }

    /// Processes an incoming XDND `ClientMessage` (`XdndEnter`, `XdndPosition`, `XdndLeave`, `XdndDrop`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable per-window XDND session state.
    /// - `&mut HostType` - XDND host transport implementation.
    /// - `XdndClientMessage` - Incoming `ClientMessage` envelope.
    /// - `&mut Vec<WindowEvent>` - Output queue receiving translated `WindowEvent::FileDrop` events.
    pub(crate) fn handle_client_message<HostType>(
        &mut self,
        host: &mut HostType,
        msg: XdndClientMessage,
        out_events: &mut Vec<WindowEvent>,
    ) where
        HostType: XdndHost,
    {
        let atoms: XdndAtoms = {
            let Self { atoms, .. } = self;
            *atoms
        };
        if msg.message_type == atoms.enter && atoms.enter != 0 {
            let source_win: u64 = msg.data[0];
            let negotiated_ver: u32 = Self::decode_enter_version(msg.data[1]);
            let has_type_list: bool = (msg.data[1] & 1) != 0;
            let mut accepts: bool = atoms.text_uri_list != 0
                && (msg.data[2] == atoms.text_uri_list
                    || msg.data[3] == atoms.text_uri_list
                    || msg.data[4] == atoms.text_uri_list);
            if !accepts && has_type_list {
                accepts = host.type_list_contains(source_win, atoms.type_list, atoms.text_uri_list);
            }
            self.reset_session();
            let Self {
                source_window,
                version,
                accepts_uri_list,
                ..
            } = self;
            *source_window = source_win;
            *version = negotiated_ver;
            *accepts_uri_list = accepts;
        } else if msg.message_type == atoms.position && atoms.position != 0 {
            let source_win: u64 = msg.data[0];
            let (root_x, root_y): (i32, i32) = Self::decode_packed_coords(msg.data[2]);
            let timestamp: u64 = msg.data[3];
            let pos: Point =
                host.translate_root_to_window(msg.target_window, root_x, root_y, msg.scale);
            let Self {
                source_window,
                accepts_uri_list,
                hover_selection_requested,
                last_position,
                hovered_paths,
                ..
            } = self;
            *source_window = source_win;
            *last_position = pos;
            let accepted: bool = *accepts_uri_list;
            let accepted_action: u64 = if accepted { atoms.action_copy } else { 0 };
            let status_data: [u64; 5] = [
                msg.target_window,
                u64::from(accepted),
                0,
                0,
                accepted_action,
            ];
            host.send_client_message(source_win, atoms.status, status_data);
            if accepted {
                if !hovered_paths.is_empty() {
                    out_events.push(WindowEvent::FileDrop(
                        msg.wid,
                        FileDropEvent::Hovered(hovered_paths.clone(), pos),
                    ));
                } else if !*hover_selection_requested
                    && host.request_selection(atoms, msg.target_window, timestamp)
                {
                    *hover_selection_requested = true;
                } else {
                    out_events.push(WindowEvent::FileDrop(
                        msg.wid,
                        FileDropEvent::Hovered(Vec::new(), pos),
                    ));
                }
            }
        } else if msg.message_type == atoms.leave && atoms.leave != 0 {
            let was_active: bool = {
                let Self {
                    source_window,
                    accepts_uri_list,
                    ..
                } = self;
                *source_window != 0 || *accepts_uri_list
            };
            self.reset_session();
            if was_active {
                out_events.push(WindowEvent::FileDrop(msg.wid, FileDropEvent::Cancelled));
            }
        } else if msg.message_type == atoms.drop && atoms.drop != 0 {
            let source_win: u64 = msg.data[0];
            let timestamp: u64 = msg.data[2];
            let accepted: bool = {
                let Self {
                    source_window,
                    accepts_uri_list,
                    ..
                } = self;
                *source_window = source_win;
                *accepts_uri_list
            };
            if accepted && host.request_selection(atoms, msg.target_window, timestamp) {
                let Self { awaiting_drop, .. } = self;
                *awaiting_drop = true;
            } else {
                let fin_data: [u64; 5] = [msg.target_window, 0, 0, 0, 0];
                host.send_client_message(source_win, atoms.finished, fin_data);
                self.reset_session();
            }
        }
    }

    /// Processes an incoming `SelectionNotify` carrying converted `XdndSelection` `text/uri-list` data.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable per-window XDND session state.
    /// - `&mut HostType` - XDND host transport implementation.
    /// - `XdndSelectionNotice` - Incoming `SelectionNotify` envelope.
    /// - `&mut Vec<WindowEvent>` - Output queue receiving `Hovered` or `Dropped` events.
    pub(crate) fn handle_selection_notify<HostType>(
        &mut self,
        host: &mut HostType,
        notice: XdndSelectionNotice,
        out_events: &mut Vec<WindowEvent>,
    ) where
        HostType: XdndHost,
    {
        let (atoms, pos, is_drop, source_win, negotiated_ver): (XdndAtoms, Point, bool, u64, u32) = {
            let Self {
                atoms,
                last_position,
                awaiting_drop,
                source_window,
                version,
                ..
            } = self;
            (
                *atoms,
                *last_position,
                *awaiting_drop,
                *source_window,
                *version,
            )
        };
        if notice.selection != atoms.selection || notice.target != atoms.text_uri_list {
            return;
        }
        let paths: Vec<String> = host
            .read_selection_uri_list(notice.requestor, notice.property)
            .map(|raw: String| FileDropEvent::parse_file_uri_list(&raw))
            .unwrap_or_default();
        if is_drop {
            let supports_v5_flags: bool = negotiated_ver >= 5;
            let has_paths: bool = !paths.is_empty();
            let accepted: u64 = u64::from(supports_v5_flags && has_paths);
            let action: u64 = if supports_v5_flags && has_paths {
                atoms.action_copy
            } else {
                0
            };
            let fin_data: [u64; 5] = [notice.requestor, accepted, action, 0, 0];
            host.send_client_message(source_win, atoms.finished, fin_data);
            self.reset_session();
            if has_paths {
                out_events.push(WindowEvent::FileDrop(
                    notice.wid,
                    FileDropEvent::Dropped(paths, pos),
                ));
            }
        } else if !paths.is_empty() {
            let Self { hovered_paths, .. } = self;
            *hovered_paths = paths.clone();
            out_events.push(WindowEvent::FileDrop(
                notice.wid,
                FileDropEvent::Hovered(paths, pos),
            ));
        }
    }
}
