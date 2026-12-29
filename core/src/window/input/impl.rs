use super::*;

/// Convenience constructors for `PointerEvent`.
impl PointerEvent {
    /// Creates a primary mouse pointer event at logical `(x, y)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Self` - Mouse pointer event.
    #[must_use]
    pub fn mouse(pos_x: f32, pos_y: f32) -> Self {
        Self::new(
            0,
            PointerDevice::Mouse,
            Point::new(pos_x, pos_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        )
    }

    /// Creates a touch pointer event for `finger_id` at logical `(x, y)`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Touch contact identifier.
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Self` - Touch pointer event.
    #[must_use]
    pub fn touch(finger_id: u64, pos_x: f32, pos_y: f32) -> Self {
        Self::new(
            finger_id,
            PointerDevice::Touch,
            Point::new(pos_x, pos_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        )
    }
}

/// Classification and W3C KeyboardEvent code mapping helpers for `KeyCode`.
impl KeyCode {
    /// Maps a W3C `KeyboardEvent.code` string into a normalized cross-platform `KeyCode`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Platform or browser physical key code string.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized `KeyCode` (`KeyCode::Unknown` when unrecognized).
    #[must_use]
    pub fn from_web_code(code: &str) -> Self {
        match code {
            INPUT_KEY_CODE_ENTER => Self::Enter,
            INPUT_KEY_CODE_ESCAPE => Self::Escape,
            "Tab" => Self::Tab,
            INPUT_KEY_CODE_BACKSPACE => Self::Backspace,
            INPUT_KEY_CODE_DELETE => Self::Delete,
            INPUT_KEY_CODE_SPACE => Self::Space,
            INPUT_KEY_CODE_ARROW_UP => Self::ArrowUp,
            INPUT_KEY_CODE_ARROW_DOWN => Self::ArrowDown,
            INPUT_KEY_CODE_ARROW_LEFT => Self::ArrowLeft,
            INPUT_KEY_CODE_ARROW_RIGHT => Self::ArrowRight,
            INPUT_KEY_CODE_HOME => Self::Home,
            "End" => Self::End,
            INPUT_KEY_CODE_PAGE_UP => Self::PageUp,
            INPUT_KEY_CODE_PAGE_DOWN => Self::PageDown,
            INPUT_KEY_CODE_INSERT => Self::Insert,
            INPUT_KEY_CODE_CAPS_LOCK => Self::CapsLock,
            INPUT_KEY_CODE_PRINT_SCREEN => Self::PrintScreen,
            "F1" => Self::F1,
            "F2" => Self::F2,
            "F3" => Self::F3,
            "F4" => Self::F4,
            "F5" => Self::F5,
            "F6" => Self::F6,
            "F7" => Self::F7,
            "F8" => Self::F8,
            "F9" => Self::F9,
            INPUT_KEY_CODE_F10 => Self::F10,
            INPUT_KEY_CODE_F11 => Self::F11,
            INPUT_KEY_CODE_F12 => Self::F12,
            INPUT_KEY_CODE_NUMPAD_ADD => Self::NumpadAdd,
            INPUT_KEY_CODE_NUMPAD_SUBTRACT => Self::NumpadSubtract,
            INPUT_KEY_CODE_NUMPAD_MULTIPLY => Self::NumpadMultiply,
            INPUT_KEY_CODE_NUMPAD_DIVIDE => Self::NumpadDivide,
            INPUT_KEY_CODE_NUMPAD_DECIMAL => Self::NumpadDecimal,
            INPUT_KEY_CODE_NUMPAD_ENTER => Self::NumpadEnter,
            INPUT_KEY_CODE_MEDIA_PLAY_PAUSE => Self::MediaPlayPause,
            INPUT_KEY_CODE_MEDIA_STOP => Self::MediaStop,
            INPUT_KEY_CODE_MEDIA_NEXT => Self::MediaNextTrack,
            INPUT_KEY_CODE_MEDIA_PREV => Self::MediaPrevTrack,
            INPUT_KEY_CODE_VOLUME_UP => Self::VolumeUp,
            INPUT_KEY_CODE_VOLUME_DOWN => Self::VolumeDown,
            INPUT_KEY_CODE_VOLUME_MUTE => Self::VolumeMute,
            other => {
                if let Some(digit) = other.strip_prefix(INPUT_KEY_CODE_PREFIX_NUMPAD) {
                    match digit {
                        "0" => Self::Numpad0,
                        "1" => Self::Numpad1,
                        "2" => Self::Numpad2,
                        "3" => Self::Numpad3,
                        "4" => Self::Numpad4,
                        "5" => Self::Numpad5,
                        "6" => Self::Numpad6,
                        "7" => Self::Numpad7,
                        "8" => Self::Numpad8,
                        "9" => Self::Numpad9,
                        _ => Self::Unknown,
                    }
                } else {
                    Self::Unknown
                }
            }
        }
    }

    /// Returns `true` when this key is a function key (`F1`..`F12`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Key code reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `F1` through `F12`.
    #[must_use]
    pub const fn is_function_key(&self) -> bool {
        matches!(
            self,
            Self::F1
                | Self::F2
                | Self::F3
                | Self::F4
                | Self::F5
                | Self::F6
                | Self::F7
                | Self::F8
                | Self::F9
                | Self::F10
                | Self::F11
                | Self::F12
        )
    }

    /// Returns `true` when this key originates from the numeric keypad.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Key code reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Numpad*` keys.
    #[must_use]
    pub const fn is_numpad(&self) -> bool {
        matches!(
            self,
            Self::Numpad0
                | Self::Numpad1
                | Self::Numpad2
                | Self::Numpad3
                | Self::Numpad4
                | Self::Numpad5
                | Self::Numpad6
                | Self::Numpad7
                | Self::Numpad8
                | Self::Numpad9
                | Self::NumpadAdd
                | Self::NumpadSubtract
                | Self::NumpadMultiply
                | Self::NumpadDivide
                | Self::NumpadDecimal
                | Self::NumpadEnter
        )
    }

    /// Returns `true` when this key is a hardware media or volume transport key.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Key code reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for media and volume keys.
    #[must_use]
    pub const fn is_media_key(&self) -> bool {
        matches!(
            self,
            Self::MediaPlayPause
                | Self::MediaStop
                | Self::MediaNextTrack
                | Self::MediaPrevTrack
                | Self::VolumeUp
                | Self::VolumeDown
                | Self::VolumeMute
        )
    }
}

/// Cross-platform RFC 2483 / RFC 8089 `text/uri-list` and `file://` URI decoding helpers for `FileDropEvent`.
impl FileDropEvent {
    /// Decodes a single ASCII hexadecimal nibble (`0-9`, `a-f`, `A-F`) into its 4-bit value.
    ///
    /// # Arguments
    ///
    /// - `u8` - ASCII byte to decode.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Decoded nibble in `0..=15`, or `None` for non-hex bytes.
    #[must_use]
    const fn decode_hex_nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    /// Parses an RFC 2483 `text/uri-list` (or single `file://` URI) into decoded local filesystem path strings.
    ///
    /// Handles CRLF/LF line endings, `#` comment lines, case-insensitive `file:///` and `file://localhost/`
    /// authorities, RFC 3986 `%XX` UTF-8 percent-decoding, and Windows drive-letter URIs (`file:///C:/...`),
    /// while ignoring non-`file://` schemes and remote host authorities.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `text/uri-list` or `file://` URI text supplied by the host OS.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Decoded local filesystem paths in delivery order.
    #[must_use]
    pub fn parse_file_uri_list(raw: &str) -> Vec<String> {
        let mut paths: Vec<String> = Vec::new();
        let scheme_len: usize = FILE_URI_SCHEME_PREFIX.len();
        for raw_line in raw.lines() {
            let trimmed: &str = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.len() <= scheme_len {
                continue;
            }
            let Some(prefix) = trimmed.get(..scheme_len) else {
                continue;
            };
            if !prefix.eq_ignore_ascii_case(FILE_URI_SCHEME_PREFIX) {
                continue;
            }
            let after_scheme: &str = &trimmed[scheme_len..];
            let encoded_path: &str = if after_scheme.starts_with('/') {
                after_scheme
            } else {
                let Some(slash_idx) = after_scheme.find('/') else {
                    continue;
                };
                let host: &str = &after_scheme[..slash_idx];
                if !host.is_empty() && !host.eq_ignore_ascii_case(FILE_URI_LOCALHOST) {
                    continue;
                }
                &after_scheme[slash_idx..]
            };
            let no_frag: &str = encoded_path.split('#').next().unwrap_or(encoded_path);
            let clean_encoded: &str = no_frag.split('?').next().unwrap_or(no_frag);
            let raw_bytes: &[u8] = clean_encoded.as_bytes();
            let mut decoded_bytes: Vec<u8> = Vec::with_capacity(raw_bytes.len());
            let mut idx: usize = 0;
            while idx < raw_bytes.len() {
                if raw_bytes[idx] == b'%'
                    && idx + 2 < raw_bytes.len()
                    && let (Some(hi), Some(lo)) = (
                        Self::decode_hex_nibble(raw_bytes[idx + 1]),
                        Self::decode_hex_nibble(raw_bytes[idx + 2]),
                    )
                {
                    decoded_bytes.push((hi << 4) | lo);
                    idx += 3;
                } else {
                    decoded_bytes.push(raw_bytes[idx]);
                    idx += 1;
                }
            }
            let decoded: String = String::from_utf8_lossy(&decoded_bytes).into_owned();
            let normalized: String = {
                let b: &[u8] = decoded.as_bytes();
                if b.len() >= 4
                    && b[0] == b'/'
                    && b[1].is_ascii_alphabetic()
                    && b[2] == b':'
                    && (b[3] == b'/' || b[3] == b'\\')
                {
                    decoded[1..].to_string()
                } else {
                    decoded
                }
            };
            if !normalized.is_empty() {
                paths.push(normalized);
            }
        }
        paths
    }
}
