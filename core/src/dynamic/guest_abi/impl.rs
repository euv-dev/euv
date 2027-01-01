use super::*;

/// Human-readable diagnostic formatting for `GuestAbiError`.
impl fmt::Display for GuestAbiError {
    /// Formats a Guest ABI v2 validation or codec error into `f`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error value to format.
    /// - `&mut Formatter<'_>` - Target formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting result.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "invalid Guest ABI wire magic header"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported Guest ABI wire version {version}")
            }
            Self::UnexpectedEof => write!(f, "unexpected end of Guest ABI wire payload"),
            Self::TrailingBytes(count) => {
                write!(
                    f,
                    "unexpected {count} trailing bytes in Guest ABI wire payload"
                )
            }
            Self::InvalidUtf8 => write!(f, "invalid UTF-8 string in Guest ABI wire payload"),
            Self::InvalidTag { kind, tag } => {
                write!(f, "invalid {kind} discriminant tag {tag}")
            }
            Self::NonFiniteFloat(field) => {
                write!(f, "non-finite or out-of-range float for {field}")
            }
            Self::LimitExceeded {
                kind,
                actual,
                limit,
            } => {
                write!(f, "{kind} count/size {actual} exceeded limit {limit}")
            }
            Self::UnbalancedClipStack(depth) => {
                write!(f, "unbalanced DisplayList clip stack depth {depth}")
            }
            Self::ImageDimensionMismatch {
                width,
                height,
                byte_len,
            } => {
                write!(
                    f,
                    "image byte length {byte_len} does not match {width}x{height} RGBA8"
                )
            }
            Self::UnresolvedImageHandle(image_id) => {
                write!(f, "unresolved host image handle {image_id}")
            }
            Self::InvalidJson(msg) => write!(f, "invalid Guest ABI JSON payload: {msg}"),
        }
    }
}

/// Standard `Error` marker implementation for `GuestAbiError`.
impl Error for GuestAbiError {}

/// JSON wire serialization helpers for `GuestHostInit`.
impl GuestHostInit {
    /// Serializes this host initialization descriptor into canonical UTF-8 JSON bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Initialization descriptor to serialize.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, GuestAbiError>` - Encoded JSON byte buffer.
    pub fn encode_json(&self) -> Result<Vec<u8>, GuestAbiError> {
        match to_string(self) {
            Ok(json) => Ok(json.into_bytes()),
            Err(err) => Err(GuestAbiError::InvalidJson(err.to_string())),
        }
    }

    /// Deserializes a `GuestHostInit` descriptor from UTF-8 JSON bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - UTF-8 JSON input bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Decoded initialization descriptor.
    pub fn decode_json(bytes: &[u8]) -> Result<Self, GuestAbiError> {
        let text: &str = match from_utf8(bytes) {
            Ok(value) => value,
            Err(_) => return Err(GuestAbiError::InvalidUtf8),
        };
        match from_str(text) {
            Ok(init) => Ok(init),
            Err(err) => Err(GuestAbiError::InvalidJson(err.to_string())),
        }
    }
}

/// Wire framing helpers for `GuestUpdaterCommand`.
impl GuestUpdaterCommand {
    /// Encodes this updater command into a `GUEST_WIN_CMD_UPDATER_ACTION`-tagged payload for `euv_host::push_window_command`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Updater command to serialize.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, GuestAbiError>` - Tagged binary payload ready for `push_window_command`.
    pub fn encode_window_command(&self) -> Result<Vec<u8>, GuestAbiError> {
        let json: Vec<u8> = match to_string(self) {
            Ok(text) => text.into_bytes(),
            Err(err) => return Err(GuestAbiError::InvalidJson(err.to_string())),
        };
        let mut out: Vec<u8> = Vec::with_capacity(1 + json.len());
        out.push(GUEST_WIN_CMD_UPDATER_ACTION);
        out.extend_from_slice(&json);
        Ok(out)
    }

    /// Decodes a `GUEST_WIN_CMD_UPDATER_ACTION`-tagged payload received from `euv_host::push_window_command`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw window-command payload bytes.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded updater command when the payload tag and JSON body are valid.
    #[must_use]
    pub fn decode_window_command(payload: &[u8]) -> Option<Self> {
        if payload.first().copied() != Some(GUEST_WIN_CMD_UPDATER_ACTION) {
            return None;
        }
        let text: &str = from_utf8(&payload[1..]).ok()?;
        from_str(text).ok()
    }
}

/// JSON wire serialization helpers for `GuestUpdaterSyncState`.
impl GuestUpdaterSyncState {
    /// Serializes this synchronized updater snapshot into canonical UTF-8 JSON bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Synchronized updater state to encode.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, GuestAbiError>` - UTF-8 JSON payload bytes.
    pub fn encode_json(&self) -> Result<Vec<u8>, GuestAbiError> {
        match to_string(self) {
            Ok(json) => Ok(json.into_bytes()),
            Err(err) => Err(GuestAbiError::InvalidJson(err.to_string())),
        }
    }

    /// Deserializes a `GuestUpdaterSyncState` from UTF-8 JSON bytes received on `GUEST_CHANNEL_UPDATER_SYNC`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - UTF-8 JSON payload bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Decoded synchronized updater snapshot.
    pub fn decode_json(bytes: &[u8]) -> Result<Self, GuestAbiError> {
        let text: &str = match from_utf8(bytes) {
            Ok(value) => value,
            Err(_) => return Err(GuestAbiError::InvalidUtf8),
        };
        match from_str(text) {
            Ok(parsed) => Ok(parsed),
            Err(err) => Err(GuestAbiError::InvalidJson(err.to_string())),
        }
    }
}

/// Bit-packing helpers for `GuestTickOutcome`.
impl GuestTickOutcome {
    /// Packs `next_wakeup_ms` (low 32 bits) and `flags` (high 32 bits) into a single `u64`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Outcome to pack.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed ABI v2 `euv_app_tick` return word.
    #[must_use]
    pub const fn pack_u64(&self) -> u64 {
        let Self {
            next_wakeup_ms,
            flags,
        } = *self;
        ((flags as u64) << 32) | (next_wakeup_ms as u64)
    }

    /// Unpacks a raw ABI v2 `euv_app_tick` return word into a typed `GuestTickOutcome`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Raw packed 64-bit return word.
    ///
    /// # Returns
    ///
    /// - `Self` - Unpacked tick scheduling outcome.
    #[must_use]
    pub const fn unpack_u64(raw: u64) -> Self {
        Self {
            next_wakeup_ms: (raw & 0xffff_ffff) as u32,
            flags: (raw >> 32) as u32,
        }
    }

    /// Returns `true` when `GUEST_TICK_FLAG_NEEDS_RENDER` is set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Outcome to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a new frame render is requested.
    #[must_use]
    pub const fn needs_render(&self) -> bool {
        let Self { flags, .. } = *self;
        (flags & GUEST_TICK_FLAG_NEEDS_RENDER) != 0
    }

    /// Returns `true` when `GUEST_TICK_FLAG_ANIMATING` is set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Outcome to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether continuous animation ticks are active.
    #[must_use]
    pub const fn is_animating(&self) -> bool {
        let Self { flags, .. } = *self;
        (flags & GUEST_TICK_FLAG_ANIMATING) != 0
    }
}

/// Compact binary wire serialization helpers for `GuestSwapEnvelope`.
impl GuestSwapEnvelope {
    /// Encodes this swap envelope into compact little-endian binary bytes with `EUVS` header.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Swap envelope to encode.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, GuestAbiError>` - Validated binary envelope bytes.
    pub fn encode_bytes(&self) -> Result<Vec<u8>, GuestAbiError> {
        let Self {
            schema_version,
            app_version,
            state_bytes,
            active_streams,
        } = self;
        if state_bytes.len() > GUEST_SWAP_MAX_STATE_BYTES {
            return Err(GuestAbiError::LimitExceeded {
                kind: ABI_FIELD_SWAP_STATE_BYTES,
                actual: state_bytes.len(),
                limit: GUEST_SWAP_MAX_STATE_BYTES,
            });
        }
        if active_streams.len() > GUEST_SWAP_MAX_STREAMS {
            return Err(GuestAbiError::LimitExceeded {
                kind: ABI_FIELD_SWAP_ACTIVE_STREAMS,
                actual: active_streams.len(),
                limit: GUEST_SWAP_MAX_STREAMS,
            });
        }
        let mut out: Vec<u8> = Vec::with_capacity(32 + app_version.len() + state_bytes.len());
        out.extend_from_slice(&GUEST_SWAP_ENVELOPE_MAGIC);
        out.extend_from_slice(&GUEST_SWAP_ENVELOPE_VERSION.to_le_bytes());
        out.extend_from_slice(&schema_version.to_le_bytes());
        DisplayListWireCodec::write_str(app_version, &mut out)?;
        DisplayListWireCodec::write_bytes(
            state_bytes,
            GUEST_SWAP_MAX_STATE_BYTES,
            ABI_FIELD_SWAP_STATE_BYTES,
            &mut out,
        )?;
        let stream_count: u32 = match u32::try_from(active_streams.len()) {
            Ok(count) => count,
            Err(_) => {
                return Err(GuestAbiError::LimitExceeded {
                    kind: ABI_FIELD_SWAP_ACTIVE_STREAMS,
                    actual: active_streams.len(),
                    limit: GUEST_SWAP_MAX_STREAMS,
                });
            }
        };
        out.extend_from_slice(&stream_count.to_le_bytes());
        for stream in active_streams {
            out.extend_from_slice(&stream.get_stream_id().to_le_bytes());
            DisplayListWireCodec::write_str(stream.get_kind(), &mut out)?;
            DisplayListWireCodec::write_str(stream.get_resume_cursor(), &mut out)?;
        }
        Ok(out)
    }

    /// Decodes and validates a binary `GuestSwapEnvelope` emitted by `euv_app_snapshot_state`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded swap envelope bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Validated swap envelope.
    pub fn decode_bytes(bytes: &[u8]) -> Result<Self, GuestAbiError> {
        let mut cursor: WireCursor<'_> = WireCursor::new(bytes);
        let magic: [u8; 4] = cursor.read_array4()?;
        if magic != GUEST_SWAP_ENVELOPE_MAGIC {
            return Err(GuestAbiError::InvalidMagic);
        }
        let version: u16 = cursor.read_u16()?;
        if version != GUEST_SWAP_ENVELOPE_VERSION {
            return Err(GuestAbiError::UnsupportedVersion(version));
        }
        let schema_version: u32 = cursor.read_u32()?;
        let app_version: String = cursor.read_string(4_096, "swap_app_version")?;
        let state_bytes: Vec<u8> =
            cursor.read_bytes(GUEST_SWAP_MAX_STATE_BYTES, ABI_FIELD_SWAP_STATE_BYTES)?;
        let stream_count: usize = cursor.read_u32()? as usize;
        if stream_count > GUEST_SWAP_MAX_STREAMS {
            return Err(GuestAbiError::LimitExceeded {
                kind: ABI_FIELD_SWAP_ACTIVE_STREAMS,
                actual: stream_count,
                limit: GUEST_SWAP_MAX_STREAMS,
            });
        }
        let mut active_streams: Vec<GuestStreamHandle> = Vec::with_capacity(stream_count);
        for _ in 0..stream_count {
            let stream_id: u64 = cursor.read_u64()?;
            let kind: String = cursor.read_string(4_096, "stream_kind")?;
            let resume_cursor: String = cursor.read_string(16_384, "stream_cursor")?;
            active_streams.push(GuestStreamHandle::new(stream_id, kind, resume_cursor));
        }
        cursor.ensure_eof()?;
        Ok(Self {
            schema_version,
            app_version,
            state_bytes,
            active_streams,
        })
    }
}

/// Bounds-checked little-endian binary reader methods for `WireCursor`.
impl<'a> WireCursor<'a> {
    /// Creates a new cursor positioned at byte offset `0`.
    ///
    /// # Arguments
    ///
    /// - `&'a [u8]` - Source wire byte slice.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized wire cursor.
    #[must_use]
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    /// Returns the number of unread bytes remaining in this wire cursor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cursor reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Remaining unread byte count.
    #[must_use]
    pub(crate) const fn remaining(&self) -> usize {
        let Self { bytes, pos } = self;
        bytes.len().saturating_sub(*pos)
    }

    /// Reads an exact slice of `len` bytes without panicking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `usize` - Number of bytes to read.
    ///
    /// # Returns
    ///
    /// - `Result<&'a [u8], GuestAbiError>` - Borrowed slice of length `len`.
    pub(crate) fn read_exact(&mut self, len: usize) -> Result<&'a [u8], GuestAbiError> {
        let Self { bytes, pos } = self;
        let end: usize = pos.checked_add(len).ok_or(GuestAbiError::UnexpectedEof)?;
        let slice: &'a [u8] = bytes.get(*pos..end).ok_or(GuestAbiError::UnexpectedEof)?;
        *pos = end;
        Ok(slice)
    }

    /// Reads a fixed 4-byte array.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<[u8; 4], GuestAbiError>` - Next 4 bytes.
    pub(crate) fn read_array4(&mut self) -> Result<[u8; 4], GuestAbiError> {
        let slice: &'a [u8] = self.read_exact(4)?;
        Ok([slice[0], slice[1], slice[2], slice[3]])
    }

    /// Reads a single unsigned byte.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<u8, GuestAbiError>` - Next byte.
    pub(crate) fn read_u8(&mut self) -> Result<u8, GuestAbiError> {
        let slice: &'a [u8] = self.read_exact(1)?;
        Ok(slice[0])
    }

    /// Reads a strictly validated boolean byte (`0` or `1`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `&'static str` - Logical field name for error reporting.
    ///
    /// # Returns
    ///
    /// - `Result<bool, GuestAbiError>` - Decoded boolean value.
    pub(crate) fn read_bool(&mut self, kind: &'static str) -> Result<bool, GuestAbiError> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(GuestAbiError::InvalidTag {
                kind,
                tag: u32::from(other),
            }),
        }
    }

    /// Reads a little-endian `u16`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<u16, GuestAbiError>` - Decoded 16-bit unsigned integer.
    pub(crate) fn read_u16(&mut self) -> Result<u16, GuestAbiError> {
        let slice: &'a [u8] = self.read_exact(2)?;
        Ok(u16::from_le_bytes([slice[0], slice[1]]))
    }

    /// Reads a little-endian `u32`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<u32, GuestAbiError>` - Decoded 32-bit unsigned integer.
    pub(crate) fn read_u32(&mut self) -> Result<u32, GuestAbiError> {
        let slice: &'a [u8] = self.read_exact(4)?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    /// Reads a little-endian `i32`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<i32, GuestAbiError>` - Decoded 32-bit signed integer.
    pub(crate) fn read_i32(&mut self) -> Result<i32, GuestAbiError> {
        let slice: &'a [u8] = self.read_exact(4)?;
        Ok(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    /// Reads a little-endian `u64`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<u64, GuestAbiError>` - Decoded 64-bit unsigned integer.
    pub(crate) fn read_u64(&mut self) -> Result<u64, GuestAbiError> {
        let slice: &'a [u8] = self.read_exact(8)?;
        Ok(u64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]))
    }

    /// Reads a finite IEEE-754 little-endian `f32`, rejecting `NaN` and infinities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `&'static str` - Logical field name for diagnostics.
    ///
    /// # Returns
    ///
    /// - `Result<f32, GuestAbiError>` - Validated finite `f32`.
    pub(crate) fn read_f32_finite(&mut self, field: &'static str) -> Result<f32, GuestAbiError> {
        let bits: u32 = self.read_u32()?;
        let value: f32 = f32::from_bits(bits);
        if !value.is_finite() {
            return Err(GuestAbiError::NonFiniteFloat(field));
        }
        Ok(value)
    }

    /// Reads a `u32`-length-prefixed byte vector enforcing `limit`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `usize` - Maximum accepted byte length.
    /// - `&'static str` - Logical field name for error reporting.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, GuestAbiError>` - Decoded byte vector.
    pub(crate) fn read_bytes(
        &mut self,
        limit: usize,
        kind: &'static str,
    ) -> Result<Vec<u8>, GuestAbiError> {
        let len: usize = self.read_u32()? as usize;
        if len > limit {
            return Err(GuestAbiError::LimitExceeded {
                kind,
                actual: len,
                limit,
            });
        }
        let slice: &'a [u8] = self.read_exact(len)?;
        Ok(slice.to_vec())
    }

    /// Reads a `u32`-length-prefixed UTF-8 string slice borrowing directly from the wire buffer while enforcing `limit`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `usize` - Maximum accepted UTF-8 byte length.
    /// - `&'static str` - Logical field name for error reporting.
    ///
    /// # Returns
    ///
    /// - `Result<&'a str, GuestAbiError>` - Validated borrowed UTF-8 slice.
    pub(crate) fn read_str_slice(
        &mut self,
        limit: usize,
        kind: &'static str,
    ) -> Result<&'a str, GuestAbiError> {
        let len: usize = self.read_u32()? as usize;
        if len > limit {
            return Err(GuestAbiError::LimitExceeded {
                kind,
                actual: len,
                limit,
            });
        }
        let slice: &'a [u8] = self.read_exact(len)?;
        match from_utf8(slice) {
            Ok(value) => Ok(value),
            Err(_) => Err(GuestAbiError::InvalidUtf8),
        }
    }

    /// Reads a `u32`-length-prefixed UTF-8 string enforcing `limit`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `usize` - Maximum accepted UTF-8 byte length.
    /// - `&'static str` - Logical field name for error reporting.
    ///
    /// # Returns
    ///
    /// - `Result<String, GuestAbiError>` - Validated UTF-8 string.
    pub(crate) fn read_string(
        &mut self,
        limit: usize,
        kind: &'static str,
    ) -> Result<String, GuestAbiError> {
        let text: &str = self.read_str_slice(limit, kind)?;
        Ok(text.to_string())
    }

    /// Reads an RGBA `Color`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<Color, GuestAbiError>` - Decoded color.
    pub(crate) fn read_color(&mut self) -> Result<Color, GuestAbiError> {
        let rgba: [u8; 4] = self.read_array4()?;
        Ok(Color::new(rgba[0], rgba[1], rgba[2], rgba[3]))
    }

    /// Reads a finite 2D `Point`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `&'static str` - Logical field prefix for error diagnostics.
    ///
    /// # Returns
    ///
    /// - `Result<Point, GuestAbiError>` - Decoded 2D point.
    pub(crate) fn read_point(&mut self, field: &'static str) -> Result<Point, GuestAbiError> {
        let x: f32 = self.read_f32_finite(field)?;
        let y: f32 = self.read_f32_finite(field)?;
        Ok(Point::new(x, y))
    }

    /// Reads a finite axis-aligned `Rect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `&'static str` - Logical field prefix for error diagnostics.
    ///
    /// # Returns
    ///
    /// - `Result<Rect, GuestAbiError>` - Decoded rectangle.
    pub(crate) fn read_rect(&mut self, field: &'static str) -> Result<Rect, GuestAbiError> {
        let x: f32 = self.read_f32_finite(field)?;
        let y: f32 = self.read_f32_finite(field)?;
        let width: f32 = self.read_f32_finite(field)?;
        let height: f32 = self.read_f32_finite(field)?;
        Ok(Rect::new(x, y, width, height))
    }

    /// Reads finite per-corner `CornerRadius` values.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<CornerRadius, GuestAbiError>` - Decoded corner radii.
    pub(crate) fn read_corner_radius(&mut self) -> Result<CornerRadius, GuestAbiError> {
        let tl: f32 = self.read_f32_finite(ABI_FIELD_CORNER_RADIUS)?;
        let tr: f32 = self.read_f32_finite(ABI_FIELD_CORNER_RADIUS)?;
        let br: f32 = self.read_f32_finite(ABI_FIELD_CORNER_RADIUS)?;
        let bl: f32 = self.read_f32_finite(ABI_FIELD_CORNER_RADIUS)?;
        Ok(CornerRadius::new(tl, tr, br, bl))
    }

    /// Reads a `Border` specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<Border, GuestAbiError>` - Decoded border.
    pub(crate) fn read_border(&mut self) -> Result<Border, GuestAbiError> {
        let width: f32 = self.read_f32_finite(ABI_FIELD_BORDER_WIDTH)?;
        let color: Color = self.read_color()?;
        Ok(Border::new(width, color))
    }

    /// Reads a `Shadow` specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<Shadow, GuestAbiError>` - Decoded shadow.
    pub(crate) fn read_shadow(&mut self) -> Result<Shadow, GuestAbiError> {
        let offset_x: f32 = self.read_f32_finite(ABI_FIELD_SHADOW_OFFSET_X)?;
        let offset_y: f32 = self.read_f32_finite(ABI_FIELD_SHADOW_OFFSET_Y)?;
        let blur_radius: f32 = self.read_f32_finite("shadow_blur")?;
        let spread_radius: f32 = self.read_f32_finite("shadow_spread")?;
        let color: Color = self.read_color()?;
        Ok(Shadow::new(
            offset_x,
            offset_y,
            blur_radius,
            spread_radius,
            color,
        ))
    }

    /// Reads a `LinearGradient` specification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<LinearGradient, GuestAbiError>` - Decoded two-stop linear gradient.
    pub(crate) fn read_linear_gradient(&mut self) -> Result<LinearGradient, GuestAbiError> {
        let angle_deg: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_ANGLE)?;
        let start_color: Color = self.read_color()?;
        let end_color: Color = self.read_color()?;
        Ok(LinearGradient::new(angle_deg, start_color, end_color))
    }

    /// Reads a `RadialGradient` structure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<RadialGradient, GuestAbiError>` - Decoded two-stop radial gradient.
    pub(crate) fn read_radial_gradient(&mut self) -> Result<RadialGradient, GuestAbiError> {
        let center_x: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_CENTER_X)?;
        let center_y: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_CENTER_Y)?;
        let radius: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_RADIUS)?;
        let inner_color: Color = self.read_color()?;
        let outer_color: Color = self.read_color()?;
        Ok(RadialGradient::new(
            center_x,
            center_y,
            radius,
            inner_color,
            outer_color,
        ))
    }

    /// Reads a `ConicGradient` structure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<ConicGradient, GuestAbiError>` - Decoded two-stop conic gradient.
    pub(crate) fn read_conic_gradient(&mut self) -> Result<ConicGradient, GuestAbiError> {
        let center_x: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_CENTER_X)?;
        let center_y: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_CENTER_Y)?;
        let start_angle_deg: f32 = self.read_f32_finite(ABI_FIELD_GRADIENT_ANGLE)?;
        let start_color: Color = self.read_color()?;
        let end_color: Color = self.read_color()?;
        Ok(ConicGradient::new(
            center_x,
            center_y,
            start_angle_deg,
            start_color,
            end_color,
        ))
    }

    /// Reads a `StrokeDash` structure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<StrokeDash, GuestAbiError>` - Decoded repeating dash pattern.
    pub(crate) fn read_stroke_dash(&mut self) -> Result<StrokeDash, GuestAbiError> {
        let dash_len: f32 = self.read_f32_finite(ABI_FIELD_DASH_LEN)?;
        let gap_len: f32 = self.read_f32_finite(ABI_FIELD_DASH_GAP)?;
        let phase: f32 = self.read_f32_finite(ABI_FIELD_DASH_PHASE)?;
        Ok(StrokeDash::new(dash_len, gap_len, phase))
    }

    /// Reads a `SafeAreaInsets` structure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<SafeAreaInsets, GuestAbiError>` - Decoded safe-area insets.
    pub(crate) fn read_safe_area(&mut self) -> Result<SafeAreaInsets, GuestAbiError> {
        let top: f32 = self.read_f32_finite(ABI_FIELD_SAFE_AREA)?;
        let right: f32 = self.read_f32_finite(ABI_FIELD_SAFE_AREA)?;
        let bottom: f32 = self.read_f32_finite(ABI_FIELD_SAFE_AREA)?;
        let left: f32 = self.read_f32_finite(ABI_FIELD_SAFE_AREA)?;
        Ok(SafeAreaInsets::new(top, right, bottom, left))
    }

    /// Reads a `TextStyle` wire record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<TextStyle, GuestAbiError>` - Decoded typography style.
    pub(crate) fn read_text_style(&mut self) -> Result<TextStyle, GuestAbiError> {
        let family_tag: u8 = self.read_u8()?;
        let family: FontFamily = match family_tag {
            0 => FontFamily::Sans,
            1 => FontFamily::Monospace,
            2 => FontFamily::Serif,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "FontFamily",
                    tag: u32::from(other),
                });
            }
        };
        let font_size: f32 = self.read_f32_finite(ABI_FIELD_TEXT_FONT_SIZE)?;
        let weight_tag: u8 = self.read_u8()?;
        let weight: FontWeight = match weight_tag {
            0 => FontWeight::Light,
            1 => FontWeight::Normal,
            2 => FontWeight::Medium,
            3 => FontWeight::SemiBold,
            4 => FontWeight::Bold,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "FontWeight",
                    tag: u32::from(other),
                });
            }
        };
        let line_height: f32 = self.read_f32_finite(ABI_FIELD_TEXT_LINE_HEIGHT)?;
        let letter_spacing: f32 = self.read_f32_finite(ABI_FIELD_TEXT_LETTER_SPACING)?;
        let align_tag: u8 = self.read_u8()?;
        let align: TextAlign = match align_tag {
            0 => TextAlign::Left,
            1 => TextAlign::Center,
            2 => TextAlign::Right,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "TextAlign",
                    tag: u32::from(other),
                });
            }
        };
        let overflow_tag: u8 = self.read_u8()?;
        let overflow: TextOverflow = match overflow_tag {
            0 => TextOverflow::Wrap,
            1 => TextOverflow::Clip,
            2 => TextOverflow::Ellipsis,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "TextOverflow",
                    tag: u32::from(other),
                });
            }
        };
        let color: Color = self.read_color()?;
        let style_flags: u8 = self.read_u8()?;
        let italic: bool = (style_flags & 1) != 0;
        let underline: bool = (style_flags & 2) != 0;
        let strikethrough: bool = (style_flags & 4) != 0;
        let has_selection_color: bool = (style_flags & 8) != 0;
        let select_tag: u8 = self.read_u8()?;
        let text_select: Option<TextSelectMode> = match select_tag {
            0 => None,
            1 => Some(TextSelectMode::None),
            2 => Some(TextSelectMode::SelectAndCopy),
            3 => Some(TextSelectMode::All),
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "TextSelectMode",
                    tag: u32::from(other),
                });
            }
        };
        let selection_color: Option<Color> = if has_selection_color {
            Some(self.read_color()?)
        } else {
            None
        };
        let mut style: TextStyle = TextStyle::default();
        style
            .set_family(family)
            .set_font_size(font_size)
            .set_weight(weight)
            .set_line_height(line_height)
            .set_letter_spacing(letter_spacing)
            .set_align(align)
            .set_overflow(overflow)
            .set_color(color)
            .set_italic(italic)
            .set_underline(underline)
            .set_strikethrough(strikethrough)
            .set_text_select(text_select)
            .set_selection_color(selection_color);
        Ok(style)
    }

    /// Reads an inline RGBA8 image payload or resolves a host image handle via `resolve_image`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cursor.
    /// - `&mut F` - Host image handle lookup callback.
    ///
    /// # Returns
    ///
    /// - `Result<ImageBuffer, GuestAbiError>` - Validated decoded `ImageBuffer`.
    pub(crate) fn read_image_buffer<F>(
        &mut self,
        resolve_image: &mut F,
    ) -> Result<ImageBuffer, GuestAbiError>
    where
        F: FnMut(u64) -> Option<ImageBuffer>,
    {
        let mode: u8 = self.read_u8()?;
        match mode {
            DRAW_IMAGE_MODE_INLINE => {
                let width: u32 = self.read_u32()?;
                let height: u32 = self.read_u32()?;
                let pixels: Vec<u8> =
                    self.read_bytes(DISPLAY_LIST_MAX_IMAGE_BYTES, ABI_FIELD_IMAGE_PIXELS)?;
                let expected: usize = (width as usize)
                    .checked_mul(height as usize)
                    .and_then(|px: usize| px.checked_mul(4))
                    .ok_or(GuestAbiError::ImageDimensionMismatch {
                        width,
                        height,
                        byte_len: pixels.len(),
                    })?;
                if pixels.len() != expected {
                    return Err(GuestAbiError::ImageDimensionMismatch {
                        width,
                        height,
                        byte_len: pixels.len(),
                    });
                }
                Ok(ImageBuffer::new(width, height, pixels))
            }
            DRAW_IMAGE_MODE_HANDLE => {
                let image_id: u64 = self.read_u64()?;
                resolve_image(image_id).ok_or(GuestAbiError::UnresolvedImageHandle(image_id))
            }
            other => Err(GuestAbiError::InvalidTag {
                kind: "DrawImageMode",
                tag: u32::from(other),
            }),
        }
    }

    /// Verifies that no unconsumed trailing bytes remain in the wire buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cursor to check.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` at exact EOF, `Err(TrailingBytes)` otherwise.
    pub(crate) fn ensure_eof(&self) -> Result<(), GuestAbiError> {
        let Self { bytes, pos } = self;
        let rem: usize = bytes.len().saturating_sub(*pos);
        if rem > 0 {
            return Err(GuestAbiError::TrailingBytes(rem));
        }
        Ok(())
    }
}

/// Compact little-endian binary codec covering all 17 `DrawCommand` variants in `DisplayList`.
impl DisplayListWireCodec {
    /// Writes a finite `f32` in little-endian IEEE-754 bytes.
    ///
    /// # Arguments
    ///
    /// - `f32` - Floating-point value to encode.
    /// - `&'static str` - Logical field name for diagnostics.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_f32(
        value: f32,
        field: &'static str,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        if !value.is_finite() {
            return Err(GuestAbiError::NonFiniteFloat(field));
        }
        out.extend_from_slice(&value.to_bits().to_le_bytes());
        Ok(())
    }

    /// Writes a `Color` as 4 RGBA bytes.
    ///
    /// # Arguments
    ///
    /// - `Color` - Color value to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    pub(crate) fn write_color(color: Color, out: &mut Vec<u8>) {
        out.extend_from_slice(&[
            color.get_red(),
            color.get_green(),
            color.get_blue(),
            color.get_alpha(),
        ]);
    }

    /// Writes a 2D `Point`.
    ///
    /// # Arguments
    ///
    /// - `Point` - Point value to encode.
    /// - `&'static str` - Logical field name.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_point(
        point: Point,
        field: &'static str,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(point.get_x(), field, out)?;
        Self::write_f32(point.get_y(), field, out)
    }

    /// Writes a `Rect`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Rectangle value to encode.
    /// - `&'static str` - Logical field name.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_rect(
        rect: Rect,
        field: &'static str,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(rect.get_x(), field, out)?;
        Self::write_f32(rect.get_y(), field, out)?;
        Self::write_f32(rect.get_width(), field, out)?;
        Self::write_f32(rect.get_height(), field, out)
    }

    /// Writes a `CornerRadius`.
    ///
    /// # Arguments
    ///
    /// - `CornerRadius` - Corner radii to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_corner_radius(
        radius: CornerRadius,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(radius.get_top_left(), ABI_FIELD_CORNER_RADIUS, out)?;
        Self::write_f32(radius.get_top_right(), ABI_FIELD_CORNER_RADIUS, out)?;
        Self::write_f32(radius.get_bottom_right(), ABI_FIELD_CORNER_RADIUS, out)?;
        Self::write_f32(radius.get_bottom_left(), ABI_FIELD_CORNER_RADIUS, out)
    }

    /// Writes a `Border`.
    ///
    /// # Arguments
    ///
    /// - `Border` - Border value to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_border(border: Border, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        Self::write_f32(border.get_width(), ABI_FIELD_BORDER_WIDTH, out)?;
        Self::write_color(border.get_color(), out);
        Ok(())
    }

    /// Writes a `Shadow`.
    ///
    /// # Arguments
    ///
    /// - `Shadow` - Drop-shadow parameters to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_shadow(shadow: Shadow, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        Self::write_f32(shadow.get_offset_x(), ABI_FIELD_SHADOW_OFFSET_X, out)?;
        Self::write_f32(shadow.get_offset_y(), ABI_FIELD_SHADOW_OFFSET_Y, out)?;
        Self::write_f32(shadow.get_blur_radius(), "shadow_blur", out)?;
        Self::write_f32(shadow.get_spread_radius(), "shadow_spread", out)?;
        Self::write_color(shadow.get_color(), out);
        Ok(())
    }

    /// Writes a `LinearGradient`.
    ///
    /// # Arguments
    ///
    /// - `LinearGradient` - Gradient specification to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_linear_gradient(
        gradient: LinearGradient,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(gradient.get_angle_deg(), ABI_FIELD_GRADIENT_ANGLE, out)?;
        Self::write_color(gradient.get_start_color(), out);
        Self::write_color(gradient.get_end_color(), out);
        Ok(())
    }

    /// Writes a `RadialGradient` value.
    ///
    /// # Arguments
    ///
    /// - `RadialGradient` - Radial gradient to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_radial_gradient(
        gradient: RadialGradient,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(gradient.get_center_x(), ABI_FIELD_GRADIENT_CENTER_X, out)?;
        Self::write_f32(gradient.get_center_y(), ABI_FIELD_GRADIENT_CENTER_Y, out)?;
        Self::write_f32(gradient.get_radius(), ABI_FIELD_GRADIENT_RADIUS, out)?;
        Self::write_color(gradient.get_inner_color(), out);
        Self::write_color(gradient.get_outer_color(), out);
        Ok(())
    }

    /// Writes a `ConicGradient` value.
    ///
    /// # Arguments
    ///
    /// - `ConicGradient` - Conic gradient to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_conic_gradient(
        gradient: ConicGradient,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(gradient.get_center_x(), ABI_FIELD_GRADIENT_CENTER_X, out)?;
        Self::write_f32(gradient.get_center_y(), ABI_FIELD_GRADIENT_CENTER_Y, out)?;
        Self::write_f32(
            gradient.get_start_angle_deg(),
            ABI_FIELD_GRADIENT_ANGLE,
            out,
        )?;
        Self::write_color(gradient.get_start_color(), out);
        Self::write_color(gradient.get_end_color(), out);
        Ok(())
    }

    /// Writes a `StrokeDash` value.
    ///
    /// # Arguments
    ///
    /// - `StrokeDash` - Dash pattern to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_stroke_dash(
        dash: StrokeDash,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(dash.get_dash_len(), ABI_FIELD_DASH_LEN, out)?;
        Self::write_f32(dash.get_gap_len(), ABI_FIELD_DASH_GAP, out)?;
        Self::write_f32(dash.get_phase(), ABI_FIELD_DASH_PHASE, out)
    }

    /// Writes a `SafeAreaInsets` value.
    ///
    /// # Arguments
    ///
    /// - `SafeAreaInsets` - Safe-area insets to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_safe_area(
        insets: SafeAreaInsets,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        Self::write_f32(insets.get_top(), ABI_FIELD_SAFE_AREA, out)?;
        Self::write_f32(insets.get_right(), ABI_FIELD_SAFE_AREA, out)?;
        Self::write_f32(insets.get_bottom(), ABI_FIELD_SAFE_AREA, out)?;
        Self::write_f32(insets.get_left(), ABI_FIELD_SAFE_AREA, out)
    }

    /// Writes a `u32`-length-prefixed byte slice enforcing `limit`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Payload bytes to encode.
    /// - `usize` - Maximum permitted byte length.
    /// - `&'static str` - Logical field name for diagnostics.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_bytes(
        bytes: &[u8],
        limit: usize,
        kind: &'static str,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        if bytes.len() > limit {
            return Err(GuestAbiError::LimitExceeded {
                kind,
                actual: bytes.len(),
                limit,
            });
        }
        let len: u32 = match u32::try_from(bytes.len()) {
            Ok(value) => value,
            Err(_) => {
                return Err(GuestAbiError::LimitExceeded {
                    kind,
                    actual: bytes.len(),
                    limit,
                });
            }
        };
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(bytes);
        Ok(())
    }

    /// Writes a `u32`-length-prefixed UTF-8 string enforcing `DISPLAY_LIST_MAX_TEXT_BYTES`.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_str(text: &str, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        Self::write_bytes(
            text.as_bytes(),
            DISPLAY_LIST_MAX_TEXT_BYTES,
            "text_bytes",
            out,
        )
    }

    /// Encodes a `TextStyle` into the Guest ABI v2 binary format shared with `measure_text`.
    ///
    /// # Arguments
    ///
    /// - `&TextStyle` - Typography style to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub fn encode_text_style(style: &TextStyle, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        let family_tag: u8 = match style.get_family() {
            FontFamily::Sans => 0,
            FontFamily::Monospace => 1,
            FontFamily::Serif => 2,
        };
        out.push(family_tag);
        Self::write_f32(style.get_font_size(), ABI_FIELD_TEXT_FONT_SIZE, out)?;
        let weight_tag: u8 = match style.get_weight() {
            FontWeight::Light => 0,
            FontWeight::Normal => 1,
            FontWeight::Medium => 2,
            FontWeight::SemiBold => 3,
            FontWeight::Bold => 4,
        };
        out.push(weight_tag);
        Self::write_f32(style.get_line_height(), ABI_FIELD_TEXT_LINE_HEIGHT, out)?;
        Self::write_f32(
            style.get_letter_spacing(),
            ABI_FIELD_TEXT_LETTER_SPACING,
            out,
        )?;
        let align_tag: u8 = match style.get_align() {
            TextAlign::Left => 0,
            TextAlign::Center => 1,
            TextAlign::Right => 2,
        };
        out.push(align_tag);
        let overflow_tag: u8 = match style.get_overflow() {
            TextOverflow::Wrap => 0,
            TextOverflow::Clip => 1,
            TextOverflow::Ellipsis => 2,
        };
        out.push(overflow_tag);
        Self::write_color(style.get_color(), out);
        let sel_color: Option<Color> = style.selection_color();
        let mut style_flags: u8 = 0;
        if style.get_italic() {
            style_flags |= 1;
        }
        if style.get_underline() {
            style_flags |= 2;
        }
        if style.get_strikethrough() {
            style_flags |= 4;
        }
        if sel_color.is_some() {
            style_flags |= 8;
        }
        out.push(style_flags);
        let select_tag: u8 = match style.text_select_mode() {
            None => 0,
            Some(TextSelectMode::None) => 1,
            Some(TextSelectMode::SelectAndCopy) => 2,
            Some(TextSelectMode::All) => 3,
        };
        out.push(select_tag);
        if let Some(highlight) = sel_color {
            Self::write_color(highlight, out);
        }
        Ok(())
    }

    /// Decodes a standalone binary `TextStyle` buffer produced by `encode_text_style`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded `TextStyle` wire bytes.
    ///
    /// # Returns
    ///
    /// - `Result<TextStyle, GuestAbiError>` - Validated typography style.
    pub fn decode_text_style(bytes: &[u8]) -> Result<TextStyle, GuestAbiError> {
        let mut cursor: WireCursor<'_> = WireCursor::new(bytes);
        let style: TextStyle = cursor.read_text_style()?;
        cursor.ensure_eof()?;
        Ok(style)
    }

    /// Writes an inline RGBA8 `ImageBuffer` payload verifying dimension consistency.
    ///
    /// # Arguments
    ///
    /// - `&ImageBuffer` - Image buffer to encode inline.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_image_inline(
        buffer: &ImageBuffer,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        let width: u32 = buffer.get_width();
        let height: u32 = buffer.get_height();
        let pixels: &[u8] = buffer.get_pixels();
        let expected: usize = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px: usize| px.checked_mul(4))
            .ok_or(GuestAbiError::ImageDimensionMismatch {
                width,
                height,
                byte_len: pixels.len(),
            })?;
        if pixels.len() != expected {
            return Err(GuestAbiError::ImageDimensionMismatch {
                width,
                height,
                byte_len: pixels.len(),
            });
        }
        out.push(DRAW_IMAGE_MODE_INLINE);
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        Self::write_bytes(
            pixels,
            DISPLAY_LIST_MAX_IMAGE_BYTES,
            ABI_FIELD_IMAGE_PIXELS,
            out,
        )
    }

    /// Writes an image payload using a host handle when `lookup_handle` matches, or inline RGBA8 bytes otherwise.
    ///
    /// # Arguments
    ///
    /// - `&ImageBuffer` - Image buffer to encode.
    /// - `&mut F` - Optional host handle lookup callback.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub(crate) fn write_image_with_lookup<F>(
        buffer: &ImageBuffer,
        lookup_handle: &mut F,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError>
    where
        F: FnMut(&ImageBuffer) -> Option<u64>,
    {
        if let Some(image_id) = lookup_handle(buffer) {
            out.push(DRAW_IMAGE_MODE_HANDLE);
            out.extend_from_slice(&image_id.to_le_bytes());
            return Ok(());
        }
        Self::write_image_inline(buffer, out)
    }

    /// Encodes a complete `DisplayList` (all 17 `DrawCommand` variants + metadata) into `out` with inline image pixels.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Source display list to serialize.
    /// - `&mut Vec<u8>` - Destination byte buffer (cleared before writing).
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` on success, or validation error.
    pub fn encode(list: &DisplayList, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        Self::encode_with_handle_lookup(list, out, |_buffer: &ImageBuffer| None)
    }

    /// Encodes a complete `DisplayList` into `out`, substituting host image handles whenever `lookup_handle` returns `Some(id)`.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Source display list to serialize.
    /// - `&mut Vec<u8>` - Destination byte buffer (cleared before writing).
    /// - `F` - Callback mapping `ImageBuffer` references to host-registered `u64` image handles.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` on success, or validation error.
    pub fn encode_with_handle_lookup<F>(
        list: &DisplayList,
        out: &mut Vec<u8>,
        mut lookup_handle: F,
    ) -> Result<(), GuestAbiError>
    where
        F: FnMut(&ImageBuffer) -> Option<u64>,
    {
        let commands: &[DrawCommand] = list.get_commands();
        let cmd_count: u32 = match u32::try_from(commands.len()) {
            Ok(count) => count,
            Err(_) => {
                return Err(GuestAbiError::LimitExceeded {
                    kind: ABI_FIELD_DISPLAY_LIST_COMMANDS,
                    actual: commands.len(),
                    limit: DISPLAY_LIST_MAX_COMMANDS as usize,
                });
            }
        };
        if cmd_count > DISPLAY_LIST_MAX_COMMANDS {
            return Err(GuestAbiError::LimitExceeded {
                kind: ABI_FIELD_DISPLAY_LIST_COMMANDS,
                actual: commands.len(),
                limit: DISPLAY_LIST_MAX_COMMANDS as usize,
            });
        }
        let viewport: Size = list.get_viewport();
        let scale: f32 = list.get_scale_factor();
        if !viewport.get_width().is_finite()
            || !viewport.get_height().is_finite()
            || viewport.get_width() < 0.0
            || viewport.get_height() < 0.0
        {
            return Err(GuestAbiError::NonFiniteFloat("viewport"));
        }
        if !scale.is_finite() || scale <= 0.0 {
            return Err(GuestAbiError::NonFiniteFloat("scale_factor"));
        }
        let portal_split: usize = list.get_portal_split_index().min(commands.len());
        let portal_split_u32: u32 = portal_split as u32;
        out.clear();
        out.reserve(32 + commands.len() * 32);
        out.extend_from_slice(&DISPLAY_LIST_WIRE_MAGIC);
        out.extend_from_slice(&DISPLAY_LIST_WIRE_VERSION.to_le_bytes());
        let header_flags: u16 = if list.get_direct_gpu_scene_enabled() {
            DISPLAY_LIST_FLAG_DIRECT_GPU_SCENE
        } else {
            0
        };
        out.extend_from_slice(&header_flags.to_le_bytes());
        Self::write_f32(viewport.get_width(), "viewport_width", out)?;
        Self::write_f32(viewport.get_height(), ABI_FIELD_VIEWPORT_HEIGHT, out)?;
        Self::write_f32(scale, "scale_factor", out)?;
        out.extend_from_slice(&portal_split_u32.to_le_bytes());
        out.extend_from_slice(&cmd_count.to_le_bytes());
        for command in commands {
            match command {
                DrawCommand::Clear(color) => {
                    out.push(DRAW_OP_CLEAR);
                    Self::write_color(*color, out);
                }
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    border,
                } => {
                    out.push(DRAW_OP_FILL_ROUNDED_RECT);
                    Self::write_rect(*rect, "fill_rect", out)?;
                    Self::write_color(*color, out);
                    Self::write_corner_radius(*radius, out)?;
                    Self::write_border(*border, out)?;
                }
                DrawCommand::LinearGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    out.push(DRAW_OP_LINEAR_GRADIENT_RECT);
                    Self::write_rect(*rect, ABI_FIELD_GRADIENT_RECT, out)?;
                    Self::write_linear_gradient(*gradient, out)?;
                    Self::write_corner_radius(*radius, out)?;
                }
                DrawCommand::RadialGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    out.push(DRAW_OP_RADIAL_GRADIENT_RECT);
                    Self::write_rect(*rect, ABI_FIELD_RADIAL_GRADIENT_RECT, out)?;
                    Self::write_radial_gradient(*gradient, out)?;
                    Self::write_corner_radius(*radius, out)?;
                }
                DrawCommand::ConicGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    out.push(DRAW_OP_CONIC_GRADIENT_RECT);
                    Self::write_rect(*rect, ABI_FIELD_CONIC_GRADIENT_RECT, out)?;
                    Self::write_conic_gradient(*gradient, out)?;
                    Self::write_corner_radius(*radius, out)?;
                }
                DrawCommand::BoxShadow {
                    rect,
                    radius,
                    shadow,
                } => {
                    out.push(DRAW_OP_BOX_SHADOW);
                    Self::write_rect(*rect, ABI_FIELD_SHADOW_RECT, out)?;
                    Self::write_corner_radius(*radius, out)?;
                    Self::write_shadow(*shadow, out)?;
                }
                DrawCommand::BackdropBlur {
                    rect,
                    radius,
                    blur_radius,
                } => {
                    out.push(DRAW_OP_BACKDROP_BLUR);
                    Self::write_rect(*rect, ABI_FIELD_BLUR_RECT, out)?;
                    Self::write_corner_radius(*radius, out)?;
                    Self::write_f32(*blur_radius, ABI_FIELD_BLUR_RADIUS, out)?;
                }
                DrawCommand::TextRun { rect, text, style } => {
                    out.push(DRAW_OP_TEXT_RUN);
                    Self::write_rect(*rect, ABI_FIELD_TEXT_RECT, out)?;
                    Self::write_str(text, out)?;
                    Self::encode_text_style(style, out)?;
                }
                DrawCommand::TextCaret {
                    text_rect,
                    content_rect,
                    text,
                    style,
                    caret_height,
                    color,
                    multiline,
                } => {
                    out.push(DRAW_OP_TEXT_CARET);
                    Self::write_rect(*text_rect, ABI_FIELD_CARET_TEXT_RECT, out)?;
                    Self::write_rect(*content_rect, ABI_FIELD_CARET_CONTENT_RECT, out)?;
                    Self::write_str(text, out)?;
                    Self::encode_text_style(style, out)?;
                    Self::write_f32(*caret_height, ABI_FIELD_CARET_HEIGHT, out)?;
                    Self::write_color(*color, out);
                    out.push(u8::from(*multiline));
                }
                DrawCommand::Image {
                    rect,
                    buffer,
                    radius,
                    opacity,
                } => {
                    out.push(DRAW_OP_IMAGE);
                    Self::write_rect(*rect, ABI_FIELD_IMAGE_RECT, out)?;
                    Self::write_image_with_lookup(buffer, &mut lookup_handle, out)?;
                    Self::write_corner_radius(*radius, out)?;
                    Self::write_f32(*opacity, ABI_FIELD_IMAGE_OPACITY, out)?;
                }
                DrawCommand::SharedImage {
                    rect,
                    width,
                    height,
                    pixels,
                    radius,
                    opacity,
                } => {
                    let expected: usize = (*width as usize)
                        .checked_mul(*height as usize)
                        .and_then(|px: usize| px.checked_mul(4))
                        .ok_or(GuestAbiError::ImageDimensionMismatch {
                            width: *width,
                            height: *height,
                            byte_len: pixels.len(),
                        })?;
                    if pixels.len() != expected {
                        return Err(GuestAbiError::ImageDimensionMismatch {
                            width: *width,
                            height: *height,
                            byte_len: pixels.len(),
                        });
                    }
                    out.push(DRAW_OP_SHARED_IMAGE);
                    Self::write_rect(*rect, ABI_FIELD_SHARED_IMAGE_RECT, out)?;
                    out.extend_from_slice(&width.to_le_bytes());
                    out.extend_from_slice(&height.to_le_bytes());
                    Self::write_bytes(
                        pixels.as_slice(),
                        DISPLAY_LIST_MAX_IMAGE_BYTES,
                        ABI_FIELD_SHARED_IMAGE_PIXELS,
                        out,
                    )?;
                    Self::write_corner_radius(*radius, out)?;
                    Self::write_f32(*opacity, ABI_FIELD_SHARED_IMAGE_OPACITY, out)?;
                }
                DrawCommand::Line {
                    from,
                    to,
                    color,
                    width,
                } => {
                    out.push(DRAW_OP_LINE);
                    Self::write_point(*from, ABI_FIELD_LINE_FROM, out)?;
                    Self::write_point(*to, ABI_FIELD_LINE_TO, out)?;
                    Self::write_color(*color, out);
                    Self::write_f32(*width, ABI_FIELD_LINE_WIDTH, out)?;
                }
                DrawCommand::DashedLine {
                    from,
                    to,
                    color,
                    width,
                    dash,
                } => {
                    out.push(DRAW_OP_DASHED_LINE);
                    Self::write_point(*from, ABI_FIELD_LINE_FROM, out)?;
                    Self::write_point(*to, ABI_FIELD_LINE_TO, out)?;
                    Self::write_color(*color, out);
                    Self::write_f32(*width, ABI_FIELD_LINE_WIDTH, out)?;
                    Self::write_stroke_dash(*dash, out)?;
                }
                DrawCommand::Circle {
                    center,
                    radius,
                    color,
                } => {
                    out.push(DRAW_OP_CIRCLE);
                    Self::write_point(*center, "circle_center", out)?;
                    Self::write_f32(*radius, "circle_radius", out)?;
                    Self::write_color(*color, out);
                }
                DrawCommand::Triangle { p0, p1, p2, color } => {
                    out.push(DRAW_OP_TRIANGLE);
                    Self::write_point(*p0, ABI_FIELD_TRIANGLE_P0, out)?;
                    Self::write_point(*p1, ABI_FIELD_TRIANGLE_P1, out)?;
                    Self::write_point(*p2, ABI_FIELD_TRIANGLE_P2, out)?;
                    Self::write_color(*color, out);
                }
                DrawCommand::SpriteRegion {
                    rect,
                    buffer,
                    src_rect,
                    tint,
                } => {
                    out.push(DRAW_OP_SPRITE_REGION);
                    Self::write_rect(*rect, ABI_FIELD_SPRITE_RECT, out)?;
                    Self::write_image_with_lookup(buffer, &mut lookup_handle, out)?;
                    Self::write_rect(*src_rect, ABI_FIELD_SPRITE_SRC_RECT, out)?;
                    Self::write_color(*tint, out);
                }
                DrawCommand::ExternalSurface { rect, radius } => {
                    out.push(DRAW_OP_EXTERNAL_SURFACE);
                    Self::write_rect(*rect, ABI_FIELD_EXTERNAL_SURFACE_RECT, out)?;
                    Self::write_corner_radius(*radius, out)?;
                }
                DrawCommand::PushClip(rect) => {
                    out.push(DRAW_OP_PUSH_CLIP);
                    Self::write_rect(*rect, ABI_FIELD_CLIP_RECT, out)?;
                }
                DrawCommand::PushRoundedClip { rect, radius } => {
                    out.push(DRAW_OP_PUSH_ROUNDED_CLIP);
                    Self::write_rect(*rect, ABI_FIELD_ROUNDED_CLIP_RECT, out)?;
                    Self::write_corner_radius(*radius, out)?;
                }
                DrawCommand::PopClip => {
                    out.push(DRAW_OP_POP_CLIP);
                }
            }
        }
        Ok(())
    }

    /// Decodes a binary `DisplayList` frame into `out` without resolving external host image handles.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Binary wire frame bytes.
    /// - `&mut DisplayList` - Destination display list (updated atomically only on valid decode).
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` on valid decode, error leaving `out` unchanged otherwise.
    pub fn decode_into(bytes: &[u8], out: &mut DisplayList) -> Result<(), GuestAbiError> {
        Self::decode_into_with_resolver(bytes, out, |_image_id: u64| None)
    }

    /// Decodes a binary `DisplayList` frame into `out`, resolving host image handles through `resolve_image`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Binary wire frame bytes.
    /// - `&mut DisplayList` - Destination display list (updated atomically only on valid decode).
    /// - `F` - Callback mapping host-registered `u64` image handles to `ImageBuffer`.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` on valid decode, error leaving `out` unchanged otherwise.
    pub fn decode_into_with_resolver<F>(
        bytes: &[u8],
        out: &mut DisplayList,
        mut resolve_image: F,
    ) -> Result<(), GuestAbiError>
    where
        F: FnMut(u64) -> Option<ImageBuffer>,
    {
        if bytes.len() > DISPLAY_LIST_MAX_WIRE_BYTES {
            return Err(GuestAbiError::LimitExceeded {
                kind: ABI_FIELD_DISPLAY_LIST_WIRE,
                actual: bytes.len(),
                limit: DISPLAY_LIST_MAX_WIRE_BYTES,
            });
        }
        let mut cursor: WireCursor<'_> = WireCursor::new(bytes);
        let magic: [u8; 4] = cursor.read_array4()?;
        if magic != DISPLAY_LIST_WIRE_MAGIC {
            return Err(GuestAbiError::InvalidMagic);
        }
        let version: u16 = cursor.read_u16()?;
        if version != DISPLAY_LIST_WIRE_VERSION {
            return Err(GuestAbiError::UnsupportedVersion(version));
        }
        let header_flags: u16 = cursor.read_u16()?;
        let viewport_w: f32 = cursor.read_f32_finite("viewport_width")?;
        let viewport_h: f32 = cursor.read_f32_finite(ABI_FIELD_VIEWPORT_HEIGHT)?;
        let scale_factor: f32 = cursor.read_f32_finite("scale_factor")?;
        if viewport_w < 0.0 || viewport_h < 0.0 {
            return Err(GuestAbiError::NonFiniteFloat("viewport"));
        }
        if scale_factor <= 0.0 {
            return Err(GuestAbiError::NonFiniteFloat("scale_factor"));
        }
        let portal_split_index: u32 = cursor.read_u32()?;
        let cmd_count: u32 = cursor.read_u32()?;
        if cmd_count > DISPLAY_LIST_MAX_COMMANDS {
            return Err(GuestAbiError::LimitExceeded {
                kind: ABI_FIELD_DISPLAY_LIST_COMMANDS,
                actual: cmd_count as usize,
                limit: DISPLAY_LIST_MAX_COMMANDS as usize,
            });
        }
        if portal_split_index > cmd_count {
            return Err(GuestAbiError::LimitExceeded {
                kind: "portal_split_index",
                actual: portal_split_index as usize,
                limit: cmd_count as usize,
            });
        }
        let res: Result<(), GuestAbiError> = WIRE_DECODE_SCRATCH.with(
            |cell: &RefCell<(Vec<DrawCommand>, Vec<String>)>| -> Result<(), GuestAbiError> {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    let pair: &mut (Vec<DrawCommand>, Vec<String>) = &mut guard;
                    let (decoded, str_pool): (&mut Vec<DrawCommand>, &mut Vec<String>) =
                        (&mut pair.0, &mut pair.1);
                    Self::decode_commands_with_scratch(
                        &mut cursor,
                        (viewport_w, viewport_h, scale_factor),
                        (header_flags, portal_split_index, cmd_count),
                        decoded,
                        str_pool,
                        out,
                        &mut resolve_image,
                    )
                } else {
                    let mut local_cmds: Vec<DrawCommand> = Vec::new();
                    let mut local_pool: Vec<String> = Vec::new();
                    Self::decode_commands_with_scratch(
                        &mut cursor,
                        (viewport_w, viewport_h, scale_factor),
                        (header_flags, portal_split_index, cmd_count),
                        &mut local_cmds,
                        &mut local_pool,
                        out,
                        &mut resolve_image,
                    )
                }
            },
        );
        res
    }

    /// Reuses a pooled `String` buffer from `pool` when available, eliminating per-frame heap allocations during wire decoding.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<String>` - Reusable string capacity pool.
    /// - `&str` - Validated UTF-8 source slice from the wire buffer.
    ///
    /// # Returns
    ///
    /// - `String` - Reused or freshly allocated string containing `src`.
    fn alloc_wire_string(pool: &mut Vec<String>, src: &str) -> String {
        if src.is_empty() {
            return String::new();
        }
        let len: usize = pool.len();
        if len > 0 {
            let need: usize = src.len();
            if pool[len - 1].capacity() >= need
                && let Some(mut reused) = pool.pop()
            {
                reused.clear();
                reused.push_str(src);
                return reused;
            }
            for idx in (0..len.saturating_sub(1)).rev() {
                if pool[idx].capacity() >= need {
                    let mut reused: String = pool.swap_remove(idx);
                    reused.clear();
                    reused.push_str(src);
                    return reused;
                }
            }
            if let Some(mut reused) = pool.pop() {
                reused.clear();
                reused.push_str(src);
                return reused;
            }
        }
        let mut fresh: String = String::with_capacity(src.len().max(64));
        fresh.push_str(src);
        fresh
    }

    /// Drains `decoded` back to empty while salvaging owned text buffers into `pool`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<DrawCommand>` - Partially decoded command buffer to drain.
    /// - `&mut Vec<String>` - Reusable string capacity pool.
    fn recycle_wire_commands(decoded: &mut Vec<DrawCommand>, pool: &mut Vec<String>) {
        for cmd in decoded.drain(..) {
            match cmd {
                DrawCommand::TextRun { mut text, .. } | DrawCommand::TextCaret { mut text, .. }
                    if text.capacity() > 0 && pool.len() < DISPLAY_LIST_STRING_POOL_CAP =>
                {
                    text.clear();
                    pool.push(text);
                }
                _ => {}
            }
        }
    }

    /// Decodes `cmd_count` wire commands into reusable `decoded` and `str_pool` scratch buffers and commits atomically into `out` on success.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Positioned binary wire cursor after header fields.
    /// - `(f32, f32, f32)` - `(viewport_w, viewport_h, scale_factor)`.
    /// - `(u16, u32, u32)` - `(header_flags, portal_split_index, cmd_count)`.
    /// - `&mut Vec<DrawCommand>` - Reusable scratch command buffer.
    /// - `&mut Vec<String>` - Reusable scratch text buffer pool.
    /// - `&mut DisplayList` - Destination display list (untouched on error).
    /// - `&mut F` - Image handle resolver callback.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` when all commands validate and commit cleanly.
    fn decode_commands_with_scratch<F>(
        cursor: &mut WireCursor<'_>,
        viewport_spec: (f32, f32, f32),
        header_spec: (u16, u32, u32),
        decoded: &mut Vec<DrawCommand>,
        str_pool: &mut Vec<String>,
        out: &mut DisplayList,
        resolve_image: &mut F,
    ) -> Result<(), GuestAbiError>
    where
        F: FnMut(u64) -> Option<ImageBuffer>,
    {
        let (viewport_w, viewport_h, scale_factor): (f32, f32, f32) = viewport_spec;
        let (header_flags, portal_split_index, cmd_count): (u16, u32, u32) = header_spec;
        Self::recycle_wire_commands(decoded, str_pool);
        let need_cmds: usize = cmd_count as usize;
        if decoded.capacity() < need_cmds {
            decoded.reserve(need_cmds - decoded.len());
        }
        let decode_res: Result<(), GuestAbiError> = (|| -> Result<(), GuestAbiError> {
            let mut clip_depth: u32 = 0;
            for _ in 0..cmd_count {
                let op: u8 = cursor.read_u8()?;
                let cmd: DrawCommand = match op {
                    DRAW_OP_CLEAR => DrawCommand::Clear(cursor.read_color()?),
                    DRAW_OP_FILL_ROUNDED_RECT => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_FILL_RECT)?;
                        let color: Color = cursor.read_color()?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        let border: Border = cursor.read_border()?;
                        DrawCommand::FillRoundedRect {
                            rect,
                            color,
                            radius,
                            border,
                        }
                    }
                    DRAW_OP_LINEAR_GRADIENT_RECT => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_GRADIENT_RECT)?;
                        let gradient: LinearGradient = cursor.read_linear_gradient()?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        DrawCommand::LinearGradientRect {
                            rect,
                            gradient,
                            radius,
                        }
                    }
                    DRAW_OP_RADIAL_GRADIENT_RECT => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_RADIAL_GRADIENT_RECT)?;
                        let gradient: RadialGradient = cursor.read_radial_gradient()?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        DrawCommand::RadialGradientRect {
                            rect,
                            gradient,
                            radius,
                        }
                    }
                    DRAW_OP_CONIC_GRADIENT_RECT => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_CONIC_GRADIENT_RECT)?;
                        let gradient: ConicGradient = cursor.read_conic_gradient()?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        DrawCommand::ConicGradientRect {
                            rect,
                            gradient,
                            radius,
                        }
                    }
                    DRAW_OP_BOX_SHADOW => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_SHADOW_RECT)?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        let shadow: Shadow = cursor.read_shadow()?;
                        DrawCommand::BoxShadow {
                            rect,
                            radius,
                            shadow,
                        }
                    }
                    DRAW_OP_BACKDROP_BLUR => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_BLUR_RECT)?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        let blur_radius: f32 = cursor.read_f32_finite(ABI_FIELD_BLUR_RADIUS)?;
                        DrawCommand::BackdropBlur {
                            rect,
                            radius,
                            blur_radius,
                        }
                    }
                    DRAW_OP_TEXT_RUN => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_TEXT_RECT)?;
                        let text_slice: &str = cursor
                            .read_str_slice(DISPLAY_LIST_MAX_TEXT_BYTES, ABI_FIELD_TEXT_RUN)?;
                        let text: String = Self::alloc_wire_string(str_pool, text_slice);
                        let style: TextStyle = cursor.read_text_style()?;
                        DrawCommand::TextRun { rect, text, style }
                    }
                    DRAW_OP_TEXT_CARET => {
                        let text_rect: Rect = cursor.read_rect(ABI_FIELD_CARET_TEXT_RECT)?;
                        let content_rect: Rect = cursor.read_rect(ABI_FIELD_CARET_CONTENT_RECT)?;
                        let text_slice: &str = cursor
                            .read_str_slice(DISPLAY_LIST_MAX_TEXT_BYTES, ABI_FIELD_CARET_TEXT)?;
                        let text: String = Self::alloc_wire_string(str_pool, text_slice);
                        let style: TextStyle = cursor.read_text_style()?;
                        let caret_height: f32 = cursor.read_f32_finite(ABI_FIELD_CARET_HEIGHT)?;
                        let color: Color = cursor.read_color()?;
                        let multiline: bool = cursor.read_bool(ABI_FIELD_CARET_MULTILINE)?;
                        DrawCommand::TextCaret {
                            text_rect,
                            content_rect,
                            text,
                            style,
                            caret_height,
                            color,
                            multiline,
                        }
                    }
                    DRAW_OP_IMAGE => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_IMAGE_RECT)?;
                        let buffer: ImageBuffer = cursor.read_image_buffer(&mut *resolve_image)?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        let opacity: f32 = cursor.read_f32_finite(ABI_FIELD_IMAGE_OPACITY)?;
                        DrawCommand::Image {
                            rect,
                            buffer,
                            radius,
                            opacity,
                        }
                    }
                    DRAW_OP_SHARED_IMAGE => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_SHARED_IMAGE_RECT)?;
                        let width: u32 = cursor.read_u32()?;
                        let height: u32 = cursor.read_u32()?;
                        let pixels_vec: Vec<u8> = cursor.read_bytes(
                            DISPLAY_LIST_MAX_IMAGE_BYTES,
                            ABI_FIELD_SHARED_IMAGE_PIXELS,
                        )?;
                        let expected: usize = (width as usize)
                            .checked_mul(height as usize)
                            .and_then(|px: usize| px.checked_mul(4))
                            .ok_or(GuestAbiError::ImageDimensionMismatch {
                                width,
                                height,
                                byte_len: pixels_vec.len(),
                            })?;
                        if pixels_vec.len() != expected {
                            return Err(GuestAbiError::ImageDimensionMismatch {
                                width,
                                height,
                                byte_len: pixels_vec.len(),
                            });
                        }
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        let opacity: f32 =
                            cursor.read_f32_finite(ABI_FIELD_SHARED_IMAGE_OPACITY)?;
                        DrawCommand::SharedImage {
                            rect,
                            width,
                            height,
                            pixels: Arc::new(pixels_vec),
                            radius,
                            opacity,
                        }
                    }
                    DRAW_OP_LINE => {
                        let from: Point = cursor.read_point(ABI_FIELD_LINE_FROM)?;
                        let to: Point = cursor.read_point(ABI_FIELD_LINE_TO)?;
                        let color: Color = cursor.read_color()?;
                        let width: f32 = cursor.read_f32_finite(ABI_FIELD_LINE_WIDTH)?;
                        DrawCommand::Line {
                            from,
                            to,
                            color,
                            width,
                        }
                    }
                    DRAW_OP_DASHED_LINE => {
                        let from: Point = cursor.read_point(ABI_FIELD_LINE_FROM)?;
                        let to: Point = cursor.read_point(ABI_FIELD_LINE_TO)?;
                        let color: Color = cursor.read_color()?;
                        let width: f32 = cursor.read_f32_finite(ABI_FIELD_LINE_WIDTH)?;
                        let dash: StrokeDash = cursor.read_stroke_dash()?;
                        DrawCommand::DashedLine {
                            from,
                            to,
                            color,
                            width,
                            dash,
                        }
                    }
                    DRAW_OP_CIRCLE => {
                        let center: Point = cursor.read_point(ABI_FIELD_CIRCLE_CENTER)?;
                        let radius: f32 = cursor.read_f32_finite(ABI_FIELD_CIRCLE_RADIUS)?;
                        let color: Color = cursor.read_color()?;
                        DrawCommand::Circle {
                            center,
                            radius,
                            color,
                        }
                    }
                    DRAW_OP_TRIANGLE => {
                        let p0: Point = cursor.read_point(ABI_FIELD_TRIANGLE_P0)?;
                        let p1: Point = cursor.read_point(ABI_FIELD_TRIANGLE_P1)?;
                        let p2: Point = cursor.read_point(ABI_FIELD_TRIANGLE_P2)?;
                        let color: Color = cursor.read_color()?;
                        DrawCommand::Triangle { p0, p1, p2, color }
                    }
                    DRAW_OP_SPRITE_REGION => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_SPRITE_RECT)?;
                        let buffer: ImageBuffer = cursor.read_image_buffer(&mut *resolve_image)?;
                        let src_rect: Rect = cursor.read_rect(ABI_FIELD_SPRITE_SRC_RECT)?;
                        let tint: Color = cursor.read_color()?;
                        DrawCommand::SpriteRegion {
                            rect,
                            buffer,
                            src_rect,
                            tint,
                        }
                    }
                    DRAW_OP_EXTERNAL_SURFACE => {
                        let rect: Rect = cursor.read_rect(ABI_FIELD_EXTERNAL_SURFACE_RECT)?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        DrawCommand::ExternalSurface { rect, radius }
                    }
                    DRAW_OP_PUSH_CLIP => {
                        clip_depth += 1;
                        if clip_depth > DISPLAY_LIST_MAX_CLIP_DEPTH {
                            return Err(GuestAbiError::LimitExceeded {
                                kind: ABI_FIELD_CLIP_DEPTH,
                                actual: clip_depth as usize,
                                limit: DISPLAY_LIST_MAX_CLIP_DEPTH as usize,
                            });
                        }
                        DrawCommand::PushClip(cursor.read_rect(ABI_FIELD_CLIP_RECT)?)
                    }
                    DRAW_OP_PUSH_ROUNDED_CLIP => {
                        clip_depth += 1;
                        if clip_depth > DISPLAY_LIST_MAX_CLIP_DEPTH {
                            return Err(GuestAbiError::LimitExceeded {
                                kind: ABI_FIELD_CLIP_DEPTH,
                                actual: clip_depth as usize,
                                limit: DISPLAY_LIST_MAX_CLIP_DEPTH as usize,
                            });
                        }
                        let rect: Rect = cursor.read_rect(ABI_FIELD_ROUNDED_CLIP_RECT)?;
                        let radius: CornerRadius = cursor.read_corner_radius()?;
                        DrawCommand::PushRoundedClip { rect, radius }
                    }
                    DRAW_OP_POP_CLIP => {
                        if clip_depth == 0 {
                            return Err(GuestAbiError::UnbalancedClipStack(-1));
                        }
                        clip_depth -= 1;
                        DrawCommand::PopClip
                    }
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: ABI_FIELD_DRAW_COMMAND,
                            tag: u32::from(other),
                        });
                    }
                };
                decoded.push(cmd);
            }
            if clip_depth != 0 {
                return Err(GuestAbiError::UnbalancedClipStack(clip_depth as i32));
            }
            cursor.ensure_eof()?;
            Ok(())
        })();
        if let Err(err) = decode_res {
            Self::recycle_wire_commands(decoded, str_pool);
            return Err(err);
        }
        out.reset(Size::new(viewport_w, viewport_h), scale_factor);
        out.set_direct_gpu_scene_enabled((header_flags & DISPLAY_LIST_FLAG_DIRECT_GPU_SCENE) != 0);
        out.accept_wire_commands(decoded, str_pool);
        out.set_portal_split_index(portal_split_index as usize);
        Ok(())
    }
}

/// Compact little-endian binary codec covering all `GuestHostEvent`, `WindowEvent`, and `SystemEvent` variants.
impl GuestHostEventCodec {
    /// Encodes `Modifiers` as a single bitmask byte.
    ///
    /// # Arguments
    ///
    /// - `Modifiers` - Modifier flags to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    fn write_modifiers(modifiers: Modifiers, out: &mut Vec<u8>) {
        let mut bits: u8 = 0;
        if modifiers.get_shift() {
            bits |= 1;
        }
        if modifiers.get_ctrl() {
            bits |= 2;
        }
        if modifiers.get_alt() {
            bits |= 4;
        }
        if modifiers.get_meta() {
            bits |= 8;
        }
        out.push(bits);
    }

    /// Decodes `Modifiers` from a bitmask byte.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<Modifiers, GuestAbiError>` - Decoded modifier state.
    fn read_modifiers(cursor: &mut WireCursor<'_>) -> Result<Modifiers, GuestAbiError> {
        let bits: u8 = cursor.read_u8()?;
        Ok(Modifiers::new(
            (bits & 1) != 0,
            (bits & 2) != 0,
            (bits & 4) != 0,
            (bits & 8) != 0,
        ))
    }

    /// Encodes a `PointerEvent`.
    ///
    /// # Arguments
    ///
    /// - `PointerEvent` - Pointer event to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    fn write_pointer_event(event: PointerEvent, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        out.extend_from_slice(&event.get_pointer_id().to_le_bytes());
        let dev: u8 = match event.get_device() {
            PointerDevice::Mouse => 0,
            PointerDevice::Touch => 1,
            PointerDevice::Stylus => 2,
        };
        out.push(dev);
        DisplayListWireCodec::write_point(event.get_position(), ABI_FIELD_POINTER_POS, out)?;
        let btn: u8 = match event.get_button() {
            PointerButton::Primary => 0,
            PointerButton::Secondary => 1,
            PointerButton::Auxiliary => 2,
        };
        out.push(btn);
        DisplayListWireCodec::write_f32(event.get_pressure(), ABI_FIELD_POINTER_PRESSURE, out)?;
        Self::write_modifiers(event.get_modifiers(), out);
        if let Some(raw_delta) = event.get_raw_delta() {
            out.push(1);
            DisplayListWireCodec::write_point(raw_delta, ABI_FIELD_POINTER_RAW_DELTA, out)?;
        } else {
            out.push(0);
        }
        Ok(())
    }

    /// Decodes a `PointerEvent`.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<PointerEvent, GuestAbiError>` - Decoded pointer event.
    fn read_pointer_event(cursor: &mut WireCursor<'_>) -> Result<PointerEvent, GuestAbiError> {
        let pointer_id: u64 = cursor.read_u64()?;
        let device: PointerDevice = match cursor.read_u8()? {
            0 => PointerDevice::Mouse,
            1 => PointerDevice::Touch,
            2 => PointerDevice::Stylus,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "PointerDevice",
                    tag: u32::from(other),
                });
            }
        };
        let position: Point = cursor.read_point(ABI_FIELD_POINTER_POS)?;
        let button: PointerButton = match cursor.read_u8()? {
            0 => PointerButton::Primary,
            1 => PointerButton::Secondary,
            2 => PointerButton::Auxiliary,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "PointerButton",
                    tag: u32::from(other),
                });
            }
        };
        let pressure: f32 = cursor.read_f32_finite(ABI_FIELD_POINTER_PRESSURE)?;
        let modifiers: Modifiers = Self::read_modifiers(cursor)?;
        let mut pe: PointerEvent =
            PointerEvent::new(pointer_id, device, position, button, pressure, modifiers);
        if cursor.remaining() > 0 {
            let has_raw: bool = cursor.read_bool(ABI_FIELD_POINTER_RAW_DELTA)?;
            if has_raw {
                let raw_delta: Point = cursor.read_point(ABI_FIELD_POINTER_RAW_DELTA)?;
                pe.set_raw_delta(Some(raw_delta));
            }
        }
        Ok(pe)
    }

    /// Encodes a `KeyEvent`.
    ///
    /// # Arguments
    ///
    /// - `KeyEvent` - Keyboard event to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    fn write_key_event(event: KeyEvent, out: &mut Vec<u8>) {
        match event.get_code() {
            KeyCode::Unknown => out.push(0),
            KeyCode::Enter => out.push(1),
            KeyCode::Escape => out.push(2),
            KeyCode::Back => out.push(3),
            KeyCode::Tab => out.push(4),
            KeyCode::Backspace => out.push(5),
            KeyCode::Delete => out.push(6),
            KeyCode::Space => out.push(7),
            KeyCode::ArrowUp => out.push(8),
            KeyCode::ArrowDown => out.push(9),
            KeyCode::ArrowLeft => out.push(10),
            KeyCode::ArrowRight => out.push(11),
            KeyCode::Home => out.push(12),
            KeyCode::End => out.push(13),
            KeyCode::PageUp => out.push(14),
            KeyCode::PageDown => out.push(15),
            KeyCode::Character(ch) => {
                out.push(16);
                out.extend_from_slice(&(ch as u32).to_le_bytes());
            }
            KeyCode::Insert => out.push(17),
            KeyCode::CapsLock => out.push(18),
            KeyCode::PrintScreen => out.push(19),
            KeyCode::F1 => out.push(20),
            KeyCode::F2 => out.push(21),
            KeyCode::F3 => out.push(22),
            KeyCode::F4 => out.push(23),
            KeyCode::F5 => out.push(24),
            KeyCode::F6 => out.push(25),
            KeyCode::F7 => out.push(26),
            KeyCode::F8 => out.push(27),
            KeyCode::F9 => out.push(28),
            KeyCode::F10 => out.push(29),
            KeyCode::F11 => out.push(30),
            KeyCode::F12 => out.push(31),
            KeyCode::Numpad0 => out.push(32),
            KeyCode::Numpad1 => out.push(33),
            KeyCode::Numpad2 => out.push(34),
            KeyCode::Numpad3 => out.push(35),
            KeyCode::Numpad4 => out.push(36),
            KeyCode::Numpad5 => out.push(37),
            KeyCode::Numpad6 => out.push(38),
            KeyCode::Numpad7 => out.push(39),
            KeyCode::Numpad8 => out.push(40),
            KeyCode::Numpad9 => out.push(41),
            KeyCode::NumpadAdd => out.push(42),
            KeyCode::NumpadSubtract => out.push(43),
            KeyCode::NumpadMultiply => out.push(44),
            KeyCode::NumpadDivide => out.push(45),
            KeyCode::NumpadDecimal => out.push(46),
            KeyCode::NumpadEnter => out.push(47),
            KeyCode::MediaPlayPause => out.push(48),
            KeyCode::MediaStop => out.push(49),
            KeyCode::MediaNextTrack => out.push(50),
            KeyCode::MediaPrevTrack => out.push(51),
            KeyCode::VolumeUp => out.push(52),
            KeyCode::VolumeDown => out.push(53),
            KeyCode::VolumeMute => out.push(54),
        }
        Self::write_modifiers(event.get_modifiers(), out);
        out.push(u8::from(event.get_repeat()));
    }

    /// Decodes a `KeyEvent`.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<KeyEvent, GuestAbiError>` - Decoded keyboard event.
    fn read_key_event(cursor: &mut WireCursor<'_>) -> Result<KeyEvent, GuestAbiError> {
        let code: KeyCode = match cursor.read_u8()? {
            0 => KeyCode::Unknown,
            1 => KeyCode::Enter,
            2 => KeyCode::Escape,
            3 => KeyCode::Back,
            4 => KeyCode::Tab,
            5 => KeyCode::Backspace,
            6 => KeyCode::Delete,
            7 => KeyCode::Space,
            8 => KeyCode::ArrowUp,
            9 => KeyCode::ArrowDown,
            10 => KeyCode::ArrowLeft,
            11 => KeyCode::ArrowRight,
            12 => KeyCode::Home,
            13 => KeyCode::End,
            14 => KeyCode::PageUp,
            15 => KeyCode::PageDown,
            16 => {
                let scalar: u32 = cursor.read_u32()?;
                let ch: char = char::from_u32(scalar).ok_or(GuestAbiError::InvalidTag {
                    kind: "KeyCode::Character",
                    tag: scalar,
                })?;
                KeyCode::Character(ch)
            }
            17 => KeyCode::Insert,
            18 => KeyCode::CapsLock,
            19 => KeyCode::PrintScreen,
            20 => KeyCode::F1,
            21 => KeyCode::F2,
            22 => KeyCode::F3,
            23 => KeyCode::F4,
            24 => KeyCode::F5,
            25 => KeyCode::F6,
            26 => KeyCode::F7,
            27 => KeyCode::F8,
            28 => KeyCode::F9,
            29 => KeyCode::F10,
            30 => KeyCode::F11,
            31 => KeyCode::F12,
            32 => KeyCode::Numpad0,
            33 => KeyCode::Numpad1,
            34 => KeyCode::Numpad2,
            35 => KeyCode::Numpad3,
            36 => KeyCode::Numpad4,
            37 => KeyCode::Numpad5,
            38 => KeyCode::Numpad6,
            39 => KeyCode::Numpad7,
            40 => KeyCode::Numpad8,
            41 => KeyCode::Numpad9,
            42 => KeyCode::NumpadAdd,
            43 => KeyCode::NumpadSubtract,
            44 => KeyCode::NumpadMultiply,
            45 => KeyCode::NumpadDivide,
            46 => KeyCode::NumpadDecimal,
            47 => KeyCode::NumpadEnter,
            48 => KeyCode::MediaPlayPause,
            49 => KeyCode::MediaStop,
            50 => KeyCode::MediaNextTrack,
            51 => KeyCode::MediaPrevTrack,
            52 => KeyCode::VolumeUp,
            53 => KeyCode::VolumeDown,
            54 => KeyCode::VolumeMute,
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "KeyCode",
                    tag: u32::from(other),
                });
            }
        };
        let modifiers: Modifiers = Self::read_modifiers(cursor)?;
        let repeat: bool = cursor.read_bool("key_repeat")?;
        Ok(KeyEvent::new(code, modifiers, repeat))
    }

    /// Encodes a `SystemEvent` into `out`.
    ///
    /// # Arguments
    ///
    /// - `&SystemEvent` - System event to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    fn write_system_event(event: &SystemEvent, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        match event {
            SystemEvent::Appear => out.push(0),
            SystemEvent::Disappear => out.push(1),
            SystemEvent::Foreground => out.push(2),
            SystemEvent::Background => out.push(3),
            SystemEvent::Inactive => out.push(4),
            SystemEvent::Terminate => out.push(5),
            SystemEvent::FocusChanged(focused) => {
                out.push(6);
                out.push(u8::from(*focused));
            }
            SystemEvent::Resize {
                width,
                height,
                scale_factor,
            } => {
                out.push(7);
                DisplayListWireCodec::write_f32(*width, ABI_FIELD_SYSTEM_RESIZE_WIDTH, out)?;
                DisplayListWireCodec::write_f32(*height, ABI_FIELD_SYSTEM_RESIZE_HEIGHT, out)?;
                DisplayListWireCodec::write_f32(*scale_factor, ABI_FIELD_SYSTEM_RESIZE_SCALE, out)?;
            }
            SystemEvent::SafeAreaChanged(insets) => {
                out.push(8);
                DisplayListWireCodec::write_safe_area(*insets, out)?;
            }
            SystemEvent::OrientationChanged(orientation) => {
                out.push(9);
                let tag: u8 = match orientation {
                    ScreenOrientation::Portrait => 0,
                    ScreenOrientation::Landscape => 1,
                    ScreenOrientation::PortraitUpsideDown => 2,
                    ScreenOrientation::LandscapeLeft => 3,
                    ScreenOrientation::LandscapeRight => 4,
                };
                out.push(tag);
            }
            SystemEvent::ThemeChanged(mode) => {
                out.push(10);
                let tag: u8 = match mode {
                    ThemeMode::Light => 0,
                    ThemeMode::Dark => 1,
                };
                out.push(tag);
            }
            SystemEvent::LocaleChanged(locale) => {
                out.push(11);
                DisplayListWireCodec::write_str(locale, out)?;
            }
            SystemEvent::KeyboardVisibilityChanged { visible, height } => {
                out.push(12);
                out.push(u8::from(*visible));
                DisplayListWireCodec::write_f32(*height, ABI_FIELD_KEYBOARD_HEIGHT, out)?;
            }
            SystemEvent::MemoryWarning(pressure) => {
                out.push(13);
                let tag: u8 = match pressure {
                    MemoryPressure::Normal => 0,
                    MemoryPressure::Warning => 1,
                    MemoryPressure::Critical => 2,
                };
                out.push(tag);
            }
            SystemEvent::LowPowerModeChanged(low_power) => {
                out.push(14);
                out.push(u8::from(*low_power));
            }
            SystemEvent::NetworkStatusChanged(status) => {
                out.push(15);
                let tag: u8 = match status {
                    NetworkStatus::Online => 0,
                    NetworkStatus::Offline => 1,
                    NetworkStatus::Wifi => 2,
                    NetworkStatus::Cellular => 3,
                    NetworkStatus::Unknown => 4,
                };
                out.push(tag);
            }
            SystemEvent::BackPressed => out.push(16),
            SystemEvent::DeepLink(url) => {
                out.push(17);
                DisplayListWireCodec::write_str(url, out)?;
            }
            SystemEvent::ClipboardChanged => out.push(18),
            SystemEvent::DeviceMotion(sample) => {
                out.push(19);
                DisplayListWireCodec::write_f32(sample.get_gravity_x(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_gravity_y(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_gravity_z(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(
                    sample.get_linear_accel_x(),
                    ABI_FIELD_MOTION,
                    out,
                )?;
                DisplayListWireCodec::write_f32(
                    sample.get_linear_accel_y(),
                    ABI_FIELD_MOTION,
                    out,
                )?;
                DisplayListWireCodec::write_f32(
                    sample.get_linear_accel_z(),
                    ABI_FIELD_MOTION,
                    out,
                )?;
                DisplayListWireCodec::write_f32(sample.get_gyro_x(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_gyro_y(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_gyro_z(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_pitch_rad(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_roll_rad(), ABI_FIELD_MOTION, out)?;
                DisplayListWireCodec::write_f32(sample.get_yaw_rad(), ABI_FIELD_MOTION, out)?;
                out.extend_from_slice(&sample.get_timestamp_ns().to_le_bytes());
                out.push(u8::from(sample.get_sensor_active()));
            }
            SystemEvent::A11yPreferencesChanged(prefs) => {
                let clean: A11yPreferences = prefs.sanitized();
                out.push(20);
                out.push(u8::from(clean.get_reduced_motion()));
                out.push(u8::from(clean.get_high_contrast()));
                out.push(u8::from(clean.get_screen_reader_active()));
                DisplayListWireCodec::write_f32(clean.get_font_scale(), ABI_FIELD_A11Y, out)?;
            }
            SystemEvent::A11yActionRequested(target, action) => {
                out.push(21);
                out.extend_from_slice(&target.get_index().to_le_bytes());
                out.extend_from_slice(&target.get_generation().to_le_bytes());
                match action {
                    A11yAction::Click => out.push(0),
                    A11yAction::Focus => out.push(1),
                    A11yAction::Blur => out.push(2),
                    A11yAction::SetValue(val) => {
                        out.push(3);
                        DisplayListWireCodec::write_str(val, out)?;
                    }
                    A11yAction::Increment => out.push(4),
                    A11yAction::Decrement => out.push(5),
                    A11yAction::ScrollBy(dx, dy) => {
                        out.push(6);
                        DisplayListWireCodec::write_f32(*dx, ABI_FIELD_A11Y, out)?;
                        DisplayListWireCodec::write_f32(*dy, ABI_FIELD_A11Y, out)?;
                    }
                    A11yAction::Dismiss => out.push(7),
                }
            }
            SystemEvent::FileDrop(drop_evt) => {
                out.push(22);
                Self::write_file_drop_event(drop_evt, out)?;
            }
        }
        Ok(())
    }

    /// Encodes a `FileDropEvent` payload into `out`.
    ///
    /// # Arguments
    ///
    /// - `&FileDropEvent` - External file drag-and-drop payload to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    fn write_file_drop_event(
        drop_evt: &FileDropEvent,
        out: &mut Vec<u8>,
    ) -> Result<(), GuestAbiError> {
        match drop_evt {
            FileDropEvent::Cancelled => out.push(0),
            FileDropEvent::Hovered(paths, pos) => {
                out.push(1);
                DisplayListWireCodec::write_f32(pos.get_x(), ABI_FIELD_POINTER_POS, out)?;
                DisplayListWireCodec::write_f32(pos.get_y(), ABI_FIELD_POINTER_POS, out)?;
                let count: u32 = paths.len().min(256) as u32;
                out.extend_from_slice(&count.to_le_bytes());
                for path in paths.iter().take(count as usize) {
                    DisplayListWireCodec::write_str(path, out)?;
                }
            }
            FileDropEvent::Dropped(paths, pos) => {
                out.push(2);
                DisplayListWireCodec::write_f32(pos.get_x(), ABI_FIELD_POINTER_POS, out)?;
                DisplayListWireCodec::write_f32(pos.get_y(), ABI_FIELD_POINTER_POS, out)?;
                let count: u32 = paths.len().min(256) as u32;
                out.extend_from_slice(&count.to_le_bytes());
                for path in paths.iter().take(count as usize) {
                    DisplayListWireCodec::write_str(path, out)?;
                }
            }
        }
        Ok(())
    }

    /// Decodes a `FileDropEvent` payload from `cursor`.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Mutable wire cursor.
    ///
    /// # Returns
    ///
    /// - `Result<FileDropEvent, GuestAbiError>` - Decoded file drop event.
    fn read_file_drop_event(cursor: &mut WireCursor<'_>) -> Result<FileDropEvent, GuestAbiError> {
        let sub_tag: u8 = cursor.read_u8()?;
        match sub_tag {
            0 => Ok(FileDropEvent::Cancelled),
            1 | 2 => {
                let px: f32 = cursor.read_f32_finite(ABI_FIELD_POINTER_POS)?;
                let py: f32 = cursor.read_f32_finite(ABI_FIELD_POINTER_POS)?;
                let count: usize = (cursor.read_u32()? as usize).min(256);
                let mut paths: Vec<String> = Vec::with_capacity(count);
                for _ in 0..count {
                    paths.push(cursor.read_string(4_096, ABI_FIELD_FILE_DROP_PATH)?);
                }
                if sub_tag == 1 {
                    Ok(FileDropEvent::Hovered(paths, Point::new(px, py)))
                } else {
                    Ok(FileDropEvent::Dropped(paths, Point::new(px, py)))
                }
            }
            other => Err(GuestAbiError::InvalidTag {
                kind: ABI_FIELD_FILE_DROP_EVENT,
                tag: u32::from(other),
            }),
        }
    }

    /// Decodes a `SystemEvent` from `cursor`.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<SystemEvent, GuestAbiError>` - Decoded system event.
    fn read_system_event(cursor: &mut WireCursor<'_>) -> Result<SystemEvent, GuestAbiError> {
        match cursor.read_u8()? {
            0 => Ok(SystemEvent::Appear),
            1 => Ok(SystemEvent::Disappear),
            2 => Ok(SystemEvent::Foreground),
            3 => Ok(SystemEvent::Background),
            4 => Ok(SystemEvent::Inactive),
            5 => Ok(SystemEvent::Terminate),
            6 => Ok(SystemEvent::FocusChanged(cursor.read_bool("focus")?)),
            7 => {
                let width: f32 = cursor.read_f32_finite(ABI_FIELD_SYSTEM_RESIZE_WIDTH)?;
                let height: f32 = cursor.read_f32_finite(ABI_FIELD_SYSTEM_RESIZE_HEIGHT)?;
                let scale_factor: f32 = cursor.read_f32_finite(ABI_FIELD_SYSTEM_RESIZE_SCALE)?;
                Ok(SystemEvent::Resize {
                    width,
                    height,
                    scale_factor,
                })
            }
            8 => Ok(SystemEvent::SafeAreaChanged(cursor.read_safe_area()?)),
            9 => {
                let orientation: ScreenOrientation = match cursor.read_u8()? {
                    0 => ScreenOrientation::Portrait,
                    1 => ScreenOrientation::Landscape,
                    2 => ScreenOrientation::PortraitUpsideDown,
                    3 => ScreenOrientation::LandscapeLeft,
                    4 => ScreenOrientation::LandscapeRight,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: "ScreenOrientation",
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(SystemEvent::OrientationChanged(orientation))
            }
            10 => {
                let mode: ThemeMode = match cursor.read_u8()? {
                    0 => ThemeMode::Light,
                    1 => ThemeMode::Dark,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: ABI_FIELD_THEMEMODE,
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(SystemEvent::ThemeChanged(mode))
            }
            11 => Ok(SystemEvent::LocaleChanged(
                cursor.read_string(256, "locale")?,
            )),
            12 => {
                let visible: bool = cursor.read_bool("keyboard_visible")?;
                let height: f32 = cursor.read_f32_finite(ABI_FIELD_KEYBOARD_HEIGHT)?;
                Ok(SystemEvent::KeyboardVisibilityChanged { visible, height })
            }
            13 => {
                let pressure: MemoryPressure = match cursor.read_u8()? {
                    0 => MemoryPressure::Normal,
                    1 => MemoryPressure::Warning,
                    2 => MemoryPressure::Critical,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: "MemoryPressure",
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(SystemEvent::MemoryWarning(pressure))
            }
            14 => Ok(SystemEvent::LowPowerModeChanged(
                cursor.read_bool("low_power")?,
            )),
            15 => {
                let status: NetworkStatus = match cursor.read_u8()? {
                    0 => NetworkStatus::Online,
                    1 => NetworkStatus::Offline,
                    2 => NetworkStatus::Wifi,
                    3 => NetworkStatus::Cellular,
                    4 => NetworkStatus::Unknown,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: "NetworkStatus",
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(SystemEvent::NetworkStatusChanged(status))
            }
            16 => Ok(SystemEvent::BackPressed),
            17 => Ok(SystemEvent::DeepLink(
                cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "deep_link")?,
            )),
            18 => Ok(SystemEvent::ClipboardChanged),
            19 => {
                let gravity_x: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let gravity_y: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let gravity_z: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let linear_accel_x: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let linear_accel_y: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let linear_accel_z: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let gyro_x: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let gyro_y: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let gyro_z: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let pitch_rad: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let roll_rad: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let yaw_rad: f32 = cursor.read_f32_finite(ABI_FIELD_MOTION)?;
                let timestamp_ns: u64 = cursor.read_u64()?;
                let sensor_active: bool = cursor.read_bool("sensor_active")?;
                let mut sample: DeviceMotionSample = DeviceMotionSample::default();
                sample
                    .set_gravity_x(gravity_x)
                    .set_gravity_y(gravity_y)
                    .set_gravity_z(gravity_z)
                    .set_linear_accel_x(linear_accel_x)
                    .set_linear_accel_y(linear_accel_y)
                    .set_linear_accel_z(linear_accel_z)
                    .set_gyro_x(gyro_x)
                    .set_gyro_y(gyro_y)
                    .set_gyro_z(gyro_z)
                    .set_pitch_rad(pitch_rad)
                    .set_roll_rad(roll_rad)
                    .set_yaw_rad(yaw_rad)
                    .set_timestamp_ns(timestamp_ns)
                    .set_sensor_active(sensor_active);
                Ok(SystemEvent::DeviceMotion(sample))
            }
            20 => {
                let rm: bool = cursor.read_bool(ABI_FIELD_A11Y)?;
                let hc: bool = cursor.read_bool(ABI_FIELD_A11Y)?;
                let sr: bool = cursor.read_bool(ABI_FIELD_A11Y)?;
                let scale: f32 = cursor.read_f32_finite(ABI_FIELD_A11Y)?;
                Ok(SystemEvent::A11yPreferencesChanged(
                    A11yPreferences::new(rm, hc, sr, scale).sanitized(),
                ))
            }
            21 => {
                let idx: u32 = cursor.read_u32()?;
                let generation: u32 = cursor.read_u32()?;
                let target: NodeId = NodeId::new(idx, generation);
                let act_tag: u8 = cursor.read_u8()?;
                let action: A11yAction = match act_tag {
                    0 => A11yAction::Click,
                    1 => A11yAction::Focus,
                    2 => A11yAction::Blur,
                    3 => A11yAction::SetValue(
                        cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, ABI_FIELD_A11Y)?,
                    ),
                    4 => A11yAction::Increment,
                    5 => A11yAction::Decrement,
                    6 => {
                        let dx: f32 = cursor.read_f32_finite(ABI_FIELD_A11Y)?;
                        let dy: f32 = cursor.read_f32_finite(ABI_FIELD_A11Y)?;
                        A11yAction::ScrollBy(dx, dy)
                    }
                    7 => A11yAction::Dismiss,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: ABI_FIELD_A11Y,
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(SystemEvent::A11yActionRequested(target, action))
            }
            22 => Ok(SystemEvent::FileDrop(Self::read_file_drop_event(cursor)?)),
            other => Err(GuestAbiError::InvalidTag {
                kind: "SystemEvent",
                tag: u32::from(other),
            }),
        }
    }

    /// Encodes a `WindowEvent` into `out`.
    ///
    /// # Arguments
    ///
    /// - `&WindowEvent` - Window event to encode.
    /// - `&mut Vec<u8>` - Target output buffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    fn write_window_event(event: &WindowEvent, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        match event {
            WindowEvent::Resized(win, w, h, scale) => {
                out.push(0);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                out.extend_from_slice(&w.to_le_bytes());
                out.extend_from_slice(&h.to_le_bytes());
                DisplayListWireCodec::write_f32(*scale, ABI_FIELD_WINDOW_RESIZE_SCALE, out)?;
            }
            WindowEvent::SafeAreaChanged(win, insets) => {
                out.push(1);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                DisplayListWireCodec::write_safe_area(*insets, out)?;
            }
            WindowEvent::ThemeChanged(win, mode) => {
                out.push(2);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                let tag: u8 = match mode {
                    ThemeMode::Light => 0,
                    ThemeMode::Dark => 1,
                };
                out.push(tag);
            }
            WindowEvent::Focused(win, focused) => {
                out.push(3);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                out.push(u8::from(*focused));
            }
            WindowEvent::CloseRequested(win) => {
                out.push(4);
                out.extend_from_slice(&win.get_value().to_le_bytes());
            }
            WindowEvent::PointerDown(win, pe) => {
                out.push(5);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                Self::write_pointer_event(*pe, out)?;
            }
            WindowEvent::PointerMove(win, pe) => {
                out.push(6);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                Self::write_pointer_event(*pe, out)?;
            }
            WindowEvent::PointerUp(win, pe) => {
                out.push(7);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                Self::write_pointer_event(*pe, out)?;
            }
            WindowEvent::PointerLeave(win) => {
                out.push(8);
                out.extend_from_slice(&win.get_value().to_le_bytes());
            }
            WindowEvent::PointerCancel(win, pointer_id) => {
                out.push(9);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                out.extend_from_slice(&pointer_id.to_le_bytes());
            }
            WindowEvent::Scroll(win, delta) => {
                out.push(10);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                DisplayListWireCodec::write_point(*delta, ABI_FIELD_SCROLL_DELTA, out)?;
            }
            WindowEvent::KeyDown(win, ke) => {
                out.push(11);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                Self::write_key_event(*ke, out);
            }
            WindowEvent::KeyUp(win, ke) => {
                out.push(12);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                Self::write_key_event(*ke, out);
            }
            WindowEvent::TextInput(win, text) => {
                out.push(13);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                DisplayListWireCodec::write_str(text, out)?;
            }
            WindowEvent::Ime(win, ime) => {
                out.push(14);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                match ime {
                    ImeEvent::Enabled => out.push(0),
                    ImeEvent::Preedit(text, range) => {
                        out.push(1);
                        DisplayListWireCodec::write_str(text, out)?;
                        match range {
                            Some((start, end)) => {
                                out.push(1);
                                out.extend_from_slice(&(*start as u32).to_le_bytes());
                                out.extend_from_slice(&(*end as u32).to_le_bytes());
                            }
                            None => out.push(0),
                        }
                    }
                    ImeEvent::Commit(text) => {
                        out.push(2);
                        DisplayListWireCodec::write_str(text, out)?;
                    }
                    ImeEvent::Disabled => out.push(3),
                }
            }
            WindowEvent::Lifecycle(life) => {
                out.push(15);
                let tag: u8 = match life {
                    LifecycleEvent::Resumed => 0,
                    LifecycleEvent::Paused => 1,
                    LifecycleEvent::LowMemory => 2,
                    LifecycleEvent::Terminated => 3,
                };
                out.push(tag);
            }
            WindowEvent::RedrawRequested(win) => {
                out.push(16);
                out.extend_from_slice(&win.get_value().to_le_bytes());
            }
            WindowEvent::DeepLink(link) => {
                out.push(17);
                DisplayListWireCodec::write_str(link.get_raw_url(), out)?;
                DisplayListWireCodec::write_str(link.get_scheme(), out)?;
                DisplayListWireCodec::write_str(link.get_host(), out)?;
                DisplayListWireCodec::write_str(link.get_path(), out)?;
                let mut pairs: Vec<(&String, &String)> = link.get_query().iter().collect();
                pairs.sort_by(|left: &(&String, &String), right: &(&String, &String)| {
                    left.0.cmp(right.0)
                });
                let count: u32 = match u32::try_from(pairs.len()) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(GuestAbiError::LimitExceeded {
                            kind: ABI_FIELD_DEEP_LINK_QUERY,
                            actual: pairs.len(),
                            limit: 4_096,
                        });
                    }
                };
                out.extend_from_slice(&count.to_le_bytes());
                for (key, val) in pairs {
                    DisplayListWireCodec::write_str(key, out)?;
                    DisplayListWireCodec::write_str(val, out)?;
                }
            }
            WindowEvent::System(sys) => {
                out.push(18);
                Self::write_system_event(sys, out)?;
            }
            WindowEvent::FileDrop(win, drop_evt) => {
                out.push(19);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                Self::write_file_drop_event(drop_evt, out)?;
            }
            WindowEvent::Gamepad(win, gp_evt) => {
                out.push(20);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                match gp_evt {
                    GamepadEvent::Connected { id, name } => {
                        out.push(0);
                        out.extend_from_slice(&id.to_le_bytes());
                        DisplayListWireCodec::write_str(name, out)?;
                    }
                    GamepadEvent::Disconnected { id } => {
                        out.push(1);
                        out.extend_from_slice(&id.to_le_bytes());
                    }
                    GamepadEvent::Button {
                        id,
                        button,
                        pressed,
                        value,
                    } => {
                        out.push(2);
                        out.extend_from_slice(&id.to_le_bytes());
                        out.push(*button as u8);
                        out.push(u8::from(*pressed));
                        out.extend_from_slice(&value.to_le_bytes());
                    }
                    GamepadEvent::Axis { id, axis, value } => {
                        out.push(3);
                        out.extend_from_slice(&id.to_le_bytes());
                        out.push(*axis as u8);
                        out.extend_from_slice(&value.to_le_bytes());
                    }
                }
            }
            WindowEvent::PointerLockChanged(win, locked) => {
                out.push(21);
                out.extend_from_slice(&win.get_value().to_le_bytes());
                out.push(u8::from(*locked));
            }
        }
        Ok(())
    }

    /// Decodes a `WindowEvent` from `cursor`.
    ///
    /// # Arguments
    ///
    /// - `&mut WireCursor<'_>` - Mutable cursor.
    ///
    /// # Returns
    ///
    /// - `Result<WindowEvent, GuestAbiError>` - Decoded window event.
    fn read_window_event(cursor: &mut WireCursor<'_>) -> Result<WindowEvent, GuestAbiError> {
        match cursor.read_u8()? {
            0 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let w: u32 = cursor.read_u32()?;
                let h: u32 = cursor.read_u32()?;
                let scale: f32 = cursor.read_f32_finite(ABI_FIELD_WINDOW_RESIZE_SCALE)?;
                Ok(WindowEvent::Resized(win, w, h, scale))
            }
            1 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let insets: SafeAreaInsets = cursor.read_safe_area()?;
                Ok(WindowEvent::SafeAreaChanged(win, insets))
            }
            2 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let mode: ThemeMode = match cursor.read_u8()? {
                    0 => ThemeMode::Light,
                    1 => ThemeMode::Dark,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: ABI_FIELD_THEMEMODE,
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(WindowEvent::ThemeChanged(win, mode))
            }
            3 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let focused: bool = cursor.read_bool("window_focused")?;
                Ok(WindowEvent::Focused(win, focused))
            }
            4 => Ok(WindowEvent::CloseRequested(WindowId::new(
                cursor.read_u64()?,
            ))),
            5 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                Ok(WindowEvent::PointerDown(
                    win,
                    Self::read_pointer_event(cursor)?,
                ))
            }
            6 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                Ok(WindowEvent::PointerMove(
                    win,
                    Self::read_pointer_event(cursor)?,
                ))
            }
            7 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                Ok(WindowEvent::PointerUp(
                    win,
                    Self::read_pointer_event(cursor)?,
                ))
            }
            8 => Ok(WindowEvent::PointerLeave(WindowId::new(cursor.read_u64()?))),
            9 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let pointer_id: u64 = cursor.read_u64()?;
                Ok(WindowEvent::PointerCancel(win, pointer_id))
            }
            10 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let delta: Point = cursor.read_point(ABI_FIELD_SCROLL_DELTA)?;
                Ok(WindowEvent::Scroll(win, delta))
            }
            11 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                Ok(WindowEvent::KeyDown(win, Self::read_key_event(cursor)?))
            }
            12 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                Ok(WindowEvent::KeyUp(win, Self::read_key_event(cursor)?))
            }
            13 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let text: String = cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "text_input")?;
                Ok(WindowEvent::TextInput(win, text))
            }
            14 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let ime: ImeEvent = match cursor.read_u8()? {
                    0 => ImeEvent::Enabled,
                    1 => {
                        let text: String =
                            cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "ime_preedit")?;
                        let has_range: bool = cursor.read_bool("ime_has_range")?;
                        let range: Option<(usize, usize)> = if has_range {
                            let start: usize = cursor.read_u32()? as usize;
                            let end: usize = cursor.read_u32()? as usize;
                            Some((start, end))
                        } else {
                            None
                        };
                        ImeEvent::Preedit(text, range)
                    }
                    2 => {
                        let text: String =
                            cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "ime_commit")?;
                        ImeEvent::Commit(text)
                    }
                    3 => ImeEvent::Disabled,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: "ImeEvent",
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(WindowEvent::Ime(win, ime))
            }
            15 => {
                let life: LifecycleEvent = match cursor.read_u8()? {
                    0 => LifecycleEvent::Resumed,
                    1 => LifecycleEvent::Paused,
                    2 => LifecycleEvent::LowMemory,
                    3 => LifecycleEvent::Terminated,
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: "LifecycleEvent",
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(WindowEvent::Lifecycle(life))
            }
            16 => Ok(WindowEvent::RedrawRequested(WindowId::new(
                cursor.read_u64()?,
            ))),
            17 => {
                let raw_url: String =
                    cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "deep_link_raw")?;
                let scheme: String = cursor.read_string(256, "deep_link_scheme")?;
                let host: String = cursor.read_string(4_096, "deep_link_host")?;
                let path: String = cursor.read_string(16_384, "deep_link_path")?;
                let count: usize = cursor.read_u32()? as usize;
                if count > 4_096 {
                    return Err(GuestAbiError::LimitExceeded {
                        kind: ABI_FIELD_DEEP_LINK_QUERY,
                        actual: count,
                        limit: 4_096,
                    });
                }
                let mut query: HashMap<String, String> = HashMap::with_capacity(count);
                for _ in 0..count {
                    let key: String = cursor.read_string(4_096, "deep_link_key")?;
                    let val: String = cursor.read_string(16_384, "deep_link_val")?;
                    query.insert(key, val);
                }
                Ok(WindowEvent::DeepLink(DeepLinkEvent::new(
                    raw_url, scheme, host, path, query,
                )))
            }
            18 => Ok(WindowEvent::System(Self::read_system_event(cursor)?)),
            19 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let drop_evt: FileDropEvent = Self::read_file_drop_event(cursor)?;
                Ok(WindowEvent::FileDrop(win, drop_evt))
            }
            20 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let sub_tag: u8 = cursor.read_u8()?;
                let id: u32 = cursor.read_u32()?;
                let gp_evt: GamepadEvent = match sub_tag {
                    0 => {
                        let name: String = cursor.read_string(256, ABI_FIELD_GAMEPAD_NAME)?;
                        GamepadEvent::Connected { id, name }
                    }
                    1 => GamepadEvent::Disconnected { id },
                    2 => {
                        let btn_tag: u8 = cursor.read_u8()?;
                        let button: GamepadButton = match btn_tag {
                            0 => GamepadButton::South,
                            1 => GamepadButton::East,
                            2 => GamepadButton::West,
                            3 => GamepadButton::North,
                            4 => GamepadButton::LeftBumper,
                            5 => GamepadButton::RightBumper,
                            6 => GamepadButton::LeftTrigger,
                            7 => GamepadButton::RightTrigger,
                            8 => GamepadButton::Select,
                            9 => GamepadButton::Start,
                            10 => GamepadButton::LeftStick,
                            11 => GamepadButton::RightStick,
                            12 => GamepadButton::DPadUp,
                            13 => GamepadButton::DPadDown,
                            14 => GamepadButton::DPadLeft,
                            _ => GamepadButton::DPadRight,
                        };
                        let pressed: bool = cursor.read_u8()? != 0;
                        let value: f32 = cursor.read_f32_finite(ABI_FIELD_GAMEPAD_EVENT)?;
                        GamepadEvent::Button {
                            id,
                            button,
                            pressed,
                            value,
                        }
                    }
                    3 => {
                        let axis_tag: u8 = cursor.read_u8()?;
                        let axis: GamepadAxis = match axis_tag {
                            0 => GamepadAxis::LeftStickX,
                            1 => GamepadAxis::LeftStickY,
                            2 => GamepadAxis::RightStickX,
                            3 => GamepadAxis::RightStickY,
                            4 => GamepadAxis::LeftTrigger,
                            _ => GamepadAxis::RightTrigger,
                        };
                        let value: f32 = cursor.read_f32_finite(ABI_FIELD_GAMEPAD_EVENT)?;
                        GamepadEvent::Axis { id, axis, value }
                    }
                    other => {
                        return Err(GuestAbiError::InvalidTag {
                            kind: ABI_FIELD_GAMEPAD_EVENT,
                            tag: u32::from(other),
                        });
                    }
                };
                Ok(WindowEvent::Gamepad(win, gp_evt))
            }
            21 => {
                let win: WindowId = WindowId::new(cursor.read_u64()?);
                let locked: bool = cursor.read_bool(ABI_FIELD_POINTER_LOCK)?;
                Ok(WindowEvent::PointerLockChanged(win, locked))
            }
            other => Err(GuestAbiError::InvalidTag {
                kind: "WindowEvent",
                tag: u32::from(other),
            }),
        }
    }

    /// Encodes a `GuestHostEvent` into compact little-endian binary bytes with `EUVE` header.
    ///
    /// # Arguments
    ///
    /// - `&GuestHostEvent` - Event envelope to encode.
    /// - `&mut Vec<u8>` - Destination byte buffer (cleared before writing).
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - Encoding result.
    pub fn encode(event: &GuestHostEvent, out: &mut Vec<u8>) -> Result<(), GuestAbiError> {
        out.clear();
        out.extend_from_slice(&GUEST_EVENT_WIRE_MAGIC);
        out.extend_from_slice(&GUEST_EVENT_WIRE_VERSION.to_le_bytes());
        match event {
            GuestHostEvent::Window(win_event) => {
                out.push(EVENT_TAG_WINDOW);
                Self::write_window_event(win_event, out)?;
            }
            GuestHostEvent::System(sys_event) => {
                out.push(EVENT_TAG_SYSTEM);
                Self::write_system_event(sys_event, out)?;
            }
            GuestHostEvent::HttpChunk {
                request_id,
                status,
                headers_json,
                chunk,
                done,
            } => {
                out.push(EVENT_TAG_HTTP_CHUNK);
                out.extend_from_slice(&request_id.to_le_bytes());
                out.extend_from_slice(&status.to_le_bytes());
                DisplayListWireCodec::write_str(headers_json, out)?;
                DisplayListWireCodec::write_bytes(
                    chunk,
                    GUEST_EVENT_MAX_PAYLOAD_BYTES,
                    ABI_FIELD_HTTP_CHUNK,
                    out,
                )?;
                out.push(u8::from(*done));
            }
            GuestHostEvent::HttpError {
                request_id,
                message,
            } => {
                out.push(EVENT_TAG_HTTP_ERROR);
                out.extend_from_slice(&request_id.to_le_bytes());
                DisplayListWireCodec::write_str(message, out)?;
            }
            GuestHostEvent::ExecOutput {
                proc_id,
                is_stderr,
                data,
            } => {
                out.push(EVENT_TAG_EXEC_OUTPUT);
                out.extend_from_slice(&proc_id.to_le_bytes());
                out.push(u8::from(*is_stderr));
                DisplayListWireCodec::write_bytes(
                    data,
                    GUEST_EVENT_MAX_PAYLOAD_BYTES,
                    ABI_FIELD_EXEC_OUTPUT,
                    out,
                )?;
            }
            GuestHostEvent::ExecExit { proc_id, exit_code } => {
                out.push(EVENT_TAG_EXEC_EXIT);
                out.extend_from_slice(&proc_id.to_le_bytes());
                out.extend_from_slice(&exit_code.to_le_bytes());
            }
            GuestHostEvent::StorageResult { op_id, ok, payload } => {
                out.push(EVENT_TAG_STORAGE_RESULT);
                out.extend_from_slice(&op_id.to_le_bytes());
                out.push(u8::from(*ok));
                DisplayListWireCodec::write_bytes(
                    payload,
                    GUEST_EVENT_MAX_PAYLOAD_BYTES,
                    ABI_FIELD_STORAGE_RESULT,
                    out,
                )?;
            }
            GuestHostEvent::FsResult { op_id, ok, payload } => {
                out.push(EVENT_TAG_FS_RESULT);
                out.extend_from_slice(&op_id.to_le_bytes());
                out.push(u8::from(*ok));
                DisplayListWireCodec::write_bytes(
                    payload,
                    GUEST_EVENT_MAX_PAYLOAD_BYTES,
                    ABI_FIELD_FS_RESULT,
                    out,
                )?;
            }
            GuestHostEvent::AudioEvent {
                handle,
                kind,
                position_ms,
            } => {
                out.push(EVENT_TAG_AUDIO_EVENT);
                out.extend_from_slice(&handle.to_le_bytes());
                out.extend_from_slice(&kind.to_le_bytes());
                out.extend_from_slice(&position_ms.to_le_bytes());
            }
            GuestHostEvent::ClipboardData { request_id, text } => {
                out.push(EVENT_TAG_CLIPBOARD_DATA);
                out.extend_from_slice(&request_id.to_le_bytes());
                DisplayListWireCodec::write_str(text, out)?;
            }
            GuestHostEvent::Custom { channel, payload } => {
                out.push(EVENT_TAG_CUSTOM);
                DisplayListWireCodec::write_str(channel, out)?;
                DisplayListWireCodec::write_bytes(
                    payload,
                    GUEST_EVENT_MAX_PAYLOAD_BYTES,
                    ABI_FIELD_CUSTOM_PAYLOAD,
                    out,
                )?;
            }
        }
        Ok(())
    }

    /// Decodes a binary `GuestHostEvent` envelope produced by `encode`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded binary event bytes.
    ///
    /// # Returns
    ///
    /// - `Result<GuestHostEvent, GuestAbiError>` - Validated decoded host event.
    pub fn decode(bytes: &[u8]) -> Result<GuestHostEvent, GuestAbiError> {
        let mut cursor: WireCursor<'_> = WireCursor::new(bytes);
        let magic: [u8; 4] = cursor.read_array4()?;
        if magic != GUEST_EVENT_WIRE_MAGIC {
            return Err(GuestAbiError::InvalidMagic);
        }
        let version: u16 = cursor.read_u16()?;
        if version != GUEST_EVENT_WIRE_VERSION {
            return Err(GuestAbiError::UnsupportedVersion(version));
        }
        let event: GuestHostEvent = match cursor.read_u8()? {
            EVENT_TAG_WINDOW => GuestHostEvent::Window(Self::read_window_event(&mut cursor)?),
            EVENT_TAG_SYSTEM => GuestHostEvent::System(Self::read_system_event(&mut cursor)?),
            EVENT_TAG_HTTP_CHUNK => {
                let request_id: u64 = cursor.read_u64()?;
                let status: u16 = cursor.read_u16()?;
                let headers_json: String =
                    cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "http_headers")?;
                let chunk: Vec<u8> =
                    cursor.read_bytes(GUEST_EVENT_MAX_PAYLOAD_BYTES, ABI_FIELD_HTTP_CHUNK)?;
                let done: bool = cursor.read_bool("http_done")?;
                GuestHostEvent::HttpChunk {
                    request_id,
                    status,
                    headers_json,
                    chunk,
                    done,
                }
            }
            EVENT_TAG_HTTP_ERROR => {
                let request_id: u64 = cursor.read_u64()?;
                let message: String =
                    cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "http_error")?;
                GuestHostEvent::HttpError {
                    request_id,
                    message,
                }
            }
            EVENT_TAG_EXEC_OUTPUT => {
                let proc_id: u64 = cursor.read_u64()?;
                let is_stderr: bool = cursor.read_bool("exec_stderr")?;
                let data: Vec<u8> =
                    cursor.read_bytes(GUEST_EVENT_MAX_PAYLOAD_BYTES, ABI_FIELD_EXEC_OUTPUT)?;
                GuestHostEvent::ExecOutput {
                    proc_id,
                    is_stderr,
                    data,
                }
            }
            EVENT_TAG_EXEC_EXIT => {
                let proc_id: u64 = cursor.read_u64()?;
                let exit_code: i32 = cursor.read_i32()?;
                GuestHostEvent::ExecExit { proc_id, exit_code }
            }
            EVENT_TAG_STORAGE_RESULT => {
                let op_id: u64 = cursor.read_u64()?;
                let ok: bool = cursor.read_bool("storage_ok")?;
                let payload: Vec<u8> =
                    cursor.read_bytes(GUEST_EVENT_MAX_PAYLOAD_BYTES, ABI_FIELD_STORAGE_RESULT)?;
                GuestHostEvent::StorageResult { op_id, ok, payload }
            }
            EVENT_TAG_FS_RESULT => {
                let op_id: u64 = cursor.read_u64()?;
                let ok: bool = cursor.read_bool("fs_ok")?;
                let payload: Vec<u8> =
                    cursor.read_bytes(GUEST_EVENT_MAX_PAYLOAD_BYTES, ABI_FIELD_FS_RESULT)?;
                GuestHostEvent::FsResult { op_id, ok, payload }
            }
            EVENT_TAG_AUDIO_EVENT => {
                let handle: u64 = cursor.read_u64()?;
                let kind: u32 = cursor.read_u32()?;
                let position_ms: u64 = cursor.read_u64()?;
                GuestHostEvent::AudioEvent {
                    handle,
                    kind,
                    position_ms,
                }
            }
            EVENT_TAG_CLIPBOARD_DATA => {
                let request_id: u64 = cursor.read_u64()?;
                let text: String = cursor.read_string(DISPLAY_LIST_MAX_TEXT_BYTES, "clipboard")?;
                GuestHostEvent::ClipboardData { request_id, text }
            }
            EVENT_TAG_CUSTOM => {
                let channel: String = cursor.read_string(4_096, "custom_channel")?;
                let payload: Vec<u8> =
                    cursor.read_bytes(GUEST_EVENT_MAX_PAYLOAD_BYTES, ABI_FIELD_CUSTOM_PAYLOAD)?;
                GuestHostEvent::Custom { channel, payload }
            }
            other => {
                return Err(GuestAbiError::InvalidTag {
                    kind: "GuestHostEvent",
                    tag: u32::from(other),
                });
            }
        };
        cursor.ensure_eof()?;
        Ok(event)
    }
}
