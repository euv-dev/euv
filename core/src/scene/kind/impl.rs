use super::*;

/// Value equality for `ImageBuffer` with O(1) identity and shared-storage fast paths.
impl PartialEq for ImageBuffer {
    /// Compares two image buffers by dimensions and RGBA8 pixel content, short-circuiting on matching image ID or shared `Arc` storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left-hand image buffer.
    /// - `&Self` - Right-hand image buffer.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both buffers have identical dimensions and pixel bytes.
    fn eq(&self, other: &Self) -> bool {
        if self.get_width() != other.get_width() || self.get_height() != other.get_height() {
            return false;
        }
        if self.get_id() != 0 && self.get_id() == other.get_id() {
            return true;
        }
        Arc::ptr_eq(self.pixels_arc(), other.pixels_arc())
            || self.pixels_slice() == other.pixels_slice()
    }
}

/// Reflexive equality marker for `ImageBuffer`.
impl Eq for ImageBuffer {}

/// Helper operations for `ImageBuffer` and `InputNodeState`.
impl ImageBuffer {
    /// Constructs a zero-copy shared RGBA8 `ImageBuffer` and assigns a unique monotonic identifier.
    ///
    /// # Arguments
    ///
    /// - `u32` - Width in pixels.
    /// - `u32` - Height in pixels.
    /// - `ParamValue` - Packed RGBA8 pixel storage convertible into `Arc<[u8]>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated zero-copy `ImageBuffer`.
    #[must_use]
    pub fn new<ParamValue>(width: u32, height: u32, pixels: ParamValue) -> Self
    where
        ParamValue: Into<Arc<[u8]>>,
    {
        let id: u64 = NEXT_IMAGE_ID.fetch_add(1, Ordering::Relaxed);
        let shared: Arc<[u8]> = pixels.into();
        Self {
            id,
            width,
            height,
            pixels: shared,
        }
    }

    /// Returns a borrowed slice over the packed RGBA8 pixel bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source image buffer.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Packed RGBA8 pixel slice.
    #[must_use]
    pub fn get_pixels(&self) -> &[u8] {
        self.pixels.as_ref()
    }

    /// Returns a borrowed slice over the packed RGBA8 pixel bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source image buffer.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Packed RGBA8 pixel slice.
    #[must_use]
    pub fn pixels_slice(&self) -> &[u8] {
        self.get_pixels()
    }

    /// Returns a borrowed reference to the underlying shared `Arc<[u8]>` pixel storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source image buffer.
    ///
    /// # Returns
    ///
    /// - `&Arc<[u8]>` - Shared atomic reference-counted pixel slice.
    #[must_use]
    pub fn pixels_arc(&self) -> &Arc<[u8]> {
        let Self { pixels, .. } = self;
        pixels
    }

    /// Creates a solid-color RGBA8 image buffer for icons, placeholders, or tests.
    ///
    /// # Arguments
    ///
    /// - `u32` - Width in pixels.
    /// - `u32` - Height in pixels.
    /// - `Color` - Fill color.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated `ImageBuffer`.
    #[must_use]
    pub fn solid(width: u32, height: u32, color: Color) -> Self {
        let count: usize = (width as usize).saturating_mul(height as usize);
        let rgba: [u8; 4] = color.to_rgba_bytes();
        let mut pixels: Vec<u8> = Vec::with_capacity(count.saturating_mul(4));
        for _ in 0..count {
            pixels.extend_from_slice(&rgba);
        }
        Self::new(width, height, pixels)
    }
}

/// Text editing and fluent construction helpers for `InputNodeState`.
impl InputNodeState {
    /// Constructs an `InputNodeState` with the given text, placeholder, caret byte offset, and flags.
    ///
    /// # Arguments
    ///
    /// - `String` - Initial UTF-8 input value.
    /// - `String` - Placeholder text displayed when `value` is empty.
    /// - `usize` - Initial caret byte offset (snapped to a valid UTF-8 char boundary).
    /// - `bool` - Whether characters are masked as a password field.
    /// - `bool` - Whether multi-line editing is enabled.
    /// - `bool` - Whether user editing is disabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed `InputNodeState` with no active selection.
    #[must_use]
    pub fn new(
        value: String,
        placeholder: String,
        caret: usize,
        password: bool,
        multiline: bool,
        disabled: bool,
    ) -> Self {
        let clamped_caret: usize = Self::snap_utf8_boundary(value.as_str(), caret);
        Self {
            value,
            placeholder,
            caret: clamped_caret,
            selection_anchor: None,
            preedit: String::new(),
            preedit_cursor: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            password,
            multiline,
            disabled,
        }
    }

    /// Replaces the input value while preserving mid-string caret offsets (snapped to UTF-8 boundaries), advancing end-aligned carets, and clearing stale selections.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `String` - Replacement UTF-8 input value.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable reference for fluent chaining.
    pub fn set_value(&mut self, value: String) -> &mut Self {
        let was_at_end: bool = self.caret >= self.value.len();
        self.value = value;
        if was_at_end {
            self.caret = self.value.len();
        } else {
            self.caret = Self::snap_utf8_boundary(self.value.as_str(), self.caret);
        }
        self.selection_anchor = None;
        self.set_preedit(String::new());
        self.set_preedit_cursor(None);
        self
    }

    /// Snaps an arbitrary byte index `idx` downward to the nearest valid extended grapheme cluster boundary in `text_value`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Candidate byte index.
    ///
    /// # Returns
    ///
    /// - `usize` - Valid extended grapheme cluster boundary `<= text_value.len()`.
    #[must_use]
    fn snap_utf8_boundary(text_value: &str, idx: usize) -> usize {
        snap_grapheme_boundary(text_value, idx)
    }

    /// Returns `true` when `ch` is treated as part of a word for word-wise navigation and deletion.
    ///
    /// # Arguments
    ///
    /// - `char` - Unicode scalar value to classify.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for alphanumeric characters or underscores.
    #[must_use]
    fn is_word_char(ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_'
    }

    /// Classifies one extended grapheme cluster into word (`1`), whitespace (`2`), emoji (`3`), or punctuation (`4`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Extended grapheme cluster slice.
    ///
    /// # Returns
    ///
    /// - `u8` - Cluster class discriminant (`1` = word, `2` = whitespace, `3` = emoji, `4` = punctuation/symbol).
    #[must_use]
    fn grapheme_word_kind(cluster: &str) -> u8 {
        if cluster.chars().all(char::is_whitespace) {
            return 2;
        }
        if is_emoji_presentation_cluster(cluster) {
            return 3;
        }
        if cluster.chars().next().is_some_and(Self::is_word_char) {
            1
        } else {
            4
        }
    }

    /// Counts extended grapheme clusters in `slice`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 slice.
    ///
    /// # Returns
    ///
    /// - `usize` - Total extended grapheme cluster count.
    #[must_use]
    pub(crate) fn grapheme_count(slice: &str) -> usize {
        let mut count: usize = 0;
        let mut pos: usize = 0;
        while pos < slice.len() {
            let next: usize = next_grapheme_boundary(slice, pos);
            if next <= pos {
                break;
            }
            count += 1;
            pos = next;
        }
        count
    }

    /// Returns the Unicode scalar `char` count preceding the `grapheme_idx`-th extended grapheme cluster in `slice`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 slice.
    /// - `usize` - Zero-based extended grapheme cluster index.
    ///
    /// # Returns
    ///
    /// - `usize` - Equivalent Unicode scalar index in `0..=slice.chars().count()`.
    #[must_use]
    pub(crate) fn char_index_for_grapheme_index(slice: &str, grapheme_idx: usize) -> usize {
        let mut seen: usize = 0;
        let mut pos: usize = 0;
        while seen < grapheme_idx && pos < slice.len() {
            let next: usize = next_grapheme_boundary(slice, pos);
            if next <= pos {
                break;
            }
            pos = next;
            seen += 1;
        }
        slice[..pos].chars().count()
    }

    /// Returns the displayed sample text (`placeholder`, password-masked `*` clusters, or `value` with inline `preedit` spliced at the caret) for layout sizing.
    ///
    /// # Returns
    ///
    /// - `Cow<'_, str>` - Borrowed slice when neither masked nor composing, or an owned string when masked or splicing active `preedit`.
    #[must_use]
    pub(crate) fn layout_sample(&self) -> Cow<'_, str> {
        let raw_val: &str = self.get_value().as_str();
        if self.get_password() {
            if raw_val.is_empty() {
                Cow::Borrowed(self.get_placeholder().as_str())
            } else {
                Cow::Owned("*".repeat(Self::grapheme_count(raw_val)))
            }
        } else if !self.get_preedit().is_empty() {
            let split_at: usize = self.clamped_caret_byte();
            let preedit: &str = self.get_preedit().as_str();
            let mut merged: String = String::with_capacity(raw_val.len() + preedit.len());
            merged.push_str(&raw_val[..split_at]);
            merged.push_str(preedit);
            merged.push_str(&raw_val[split_at..]);
            Cow::Owned(merged)
        } else if raw_val.is_empty() {
            Cow::Borrowed(self.get_placeholder().as_str())
        } else {
            Cow::Borrowed(raw_val)
        }
    }

    /// Returns the displayed prefix preceding the caret, optionally appending active unmasked `preedit` up to `preedit_cursor`.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, includes active unmasked `preedit` text up to its cursor end byte.
    ///
    /// # Returns
    ///
    /// - `String` - Effective prefix text preceding the visible caret.
    #[must_use]
    pub(crate) fn caret_prefix_with_preedit(&self, include_preedit: bool) -> String {
        let raw_val: &str = self.get_value().as_str();
        let split_at: usize = self.clamped_caret_byte();
        let preedit: &str = self.get_preedit().as_str();
        if self.get_password() {
            "*".repeat(Self::grapheme_count(&raw_val[..split_at]))
        } else if include_preedit && !preedit.is_empty() {
            let mut pe_end: usize = self
                .get_preedit_cursor()
                .map(|(_, end_b): (usize, usize)| end_b.min(preedit.len()))
                .unwrap_or(preedit.len());
            while pe_end > 0 && !preedit.is_char_boundary(pe_end) {
                pe_end -= 1;
            }
            let mut combined: String = String::with_capacity(split_at + pe_end);
            combined.push_str(&raw_val[..split_at]);
            combined.push_str(&preedit[..pe_end]);
            combined
        } else {
            raw_val[..split_at].to_string()
        }
    }

    /// Converts a 0-based extended grapheme cluster index inside `slice` into its UTF-8 byte offset.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - 0-based extended grapheme cluster index.
    ///
    /// # Returns
    ///
    /// - `usize` - Corresponding UTF-8 byte offset in `0..=slice.len()`.
    #[must_use]
    fn byte_offset_for_grapheme_index(slice: &str, grapheme_idx: usize) -> usize {
        let mut pos: usize = 0;
        let mut idx: usize = 0;
        while pos < slice.len() && idx < grapheme_idx {
            let next: usize = next_grapheme_boundary(slice, pos);
            if next <= pos {
                break;
            }
            pos = next;
            idx += 1;
        }
        pos
    }

    /// Returns the previous extended grapheme cluster boundary strictly before `pos` (or `0` when at start).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Current byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Preceding extended grapheme cluster byte offset.
    #[must_use]
    fn prev_char_boundary(text_value: &str, pos: usize) -> usize {
        prev_grapheme_boundary(text_value, pos)
    }

    /// Returns the next extended grapheme cluster boundary strictly after `pos` (or `text_value.len()` when at end).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Current byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Following extended grapheme cluster byte offset.
    #[must_use]
    fn next_char_boundary(text_value: &str, pos: usize) -> usize {
        next_grapheme_boundary(text_value, pos)
    }

    /// Returns the byte offset of the previous word boundary before `pos`, respecting extended grapheme clusters.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Current caret byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Target extended grapheme boundary byte offset.
    #[must_use]
    fn prev_word_boundary(text_value: &str, pos: usize) -> usize {
        let mut cursor: usize = Self::snap_utf8_boundary(text_value, pos);
        let mut seen_non_ws: bool = false;
        let mut target_kind: u8 = 0;
        let mut out: usize = 0;
        while cursor > 0 {
            let prev: usize = prev_grapheme_boundary(text_value, cursor);
            let cluster: &str = &text_value[prev..cursor];
            let kind: u8 = Self::grapheme_word_kind(cluster);
            if !seen_non_ws {
                if kind == 2 {
                    cursor = prev;
                    continue;
                }
                seen_non_ws = true;
                target_kind = kind;
                out = prev;
                if kind == 3 {
                    break;
                }
                cursor = prev;
                continue;
            }
            if kind == 2 || kind != target_kind {
                break;
            }
            out = prev;
            cursor = prev;
        }
        out
    }

    /// Returns the byte offset of the next word boundary after `pos`, respecting extended grapheme clusters.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Current caret byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Target extended grapheme boundary byte offset.
    #[must_use]
    fn next_word_boundary(text_value: &str, pos: usize) -> usize {
        let mut cursor: usize = Self::snap_utf8_boundary(text_value, pos);
        let total: usize = text_value.len();
        let mut seen_non_ws: bool = false;
        let mut target_kind: u8 = 0;
        while cursor < total {
            let next: usize = next_grapheme_boundary(text_value, cursor);
            let cluster: &str = &text_value[cursor..next];
            let kind: u8 = Self::grapheme_word_kind(cluster);
            if !seen_non_ws {
                if kind == 2 {
                    cursor = next;
                    continue;
                }
                seen_non_ws = true;
                target_kind = kind;
                cursor = next;
                if kind == 3 {
                    return cursor;
                }
                continue;
            }
            if kind == 2 || kind != target_kind {
                return cursor;
            }
            cursor = next;
        }
        total
    }

    /// Returns the byte offset of the start of the line containing `pos`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Current caret byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Byte offset immediately after the preceding `'\n'`, or `0`.
    #[must_use]
    fn line_start_offset(text_value: &str, pos: usize) -> usize {
        let safe_pos: usize = Self::snap_utf8_boundary(text_value, pos);
        text_value[..safe_pos]
            .rfind('\n')
            .map(|idx: usize| idx + 1)
            .unwrap_or(0)
    }

    /// Returns the byte offset of the end of the line containing `pos` (before `'\n'` or at `s.len()`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - Current caret byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Byte offset of the next `'\n'`, or `s.len()`.
    #[must_use]
    fn line_end_offset(text_value: &str, pos: usize) -> usize {
        let safe_pos: usize = Self::snap_utf8_boundary(text_value, pos);
        text_value[safe_pos..]
            .find('\n')
            .map(|rel: usize| safe_pos + rel)
            .unwrap_or(text_value.len())
    }

    /// Converts a Unicode scalar index `char_idx` inside `s` into its UTF-8 byte offset.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string.
    /// - `usize` - 0-based character index.
    ///
    /// # Returns
    ///
    /// - `usize` - Corresponding UTF-8 byte offset in `0..=s.len()`.
    #[must_use]
    fn byte_offset_for_char_index(text_value: &str, char_idx: usize) -> usize {
        text_value
            .char_indices()
            .nth(char_idx)
            .map(|(idx, _): (usize, char)| idx)
            .unwrap_or(text_value.len())
    }

    /// Creates an enabled single-line `InputNodeState` initialized with `value` and caret at the end.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Initial input text value.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready `InputNodeState`.
    #[must_use]
    pub fn text<TextValue>(value: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let text_value: String = value.into();
        let caret: usize = text_value.len();
        Self::new(text_value, String::new(), caret, false, false, false)
    }

    /// Sets placeholder text displayed when the input value is empty.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input state.
    /// - `TextValue` - Placeholder text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input state.
    #[must_use]
    pub fn with_placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }

    /// Toggles masked password rendering.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input state.
    /// - `bool` - Password mode flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input state.
    #[must_use]
    pub fn with_password(mut self, password: bool) -> Self {
        self.set_password(password);
        self
    }

    /// Toggles multi-line text editing.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input state.
    /// - `bool` - Multiline flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input state.
    #[must_use]
    pub fn with_multiline(mut self, multiline: bool) -> Self {
        self.set_multiline(multiline);
        self
    }

    /// Toggles disabled state preventing user edits.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input state.
    /// - `bool` - Disabled flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input state.
    #[must_use]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Clamps `caret` and `selection_anchor` to valid UTF-8 char boundaries inside `value`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn clamp_caret(&mut self) {
        let clamped_caret: usize = Self::snap_utf8_boundary(self.get_value(), self.get_caret());
        self.set_caret(clamped_caret);
        if let Some(anchor) = self.get_selection_anchor() {
            let clamped_anchor: usize = Self::snap_utf8_boundary(self.get_value(), anchor);
            if clamped_anchor == clamped_caret {
                self.set_selection_anchor(None);
            } else {
                self.set_selection_anchor(Some(clamped_anchor));
            }
        }
    }

    /// Returns the clamped UTF-8 byte offset of the caret inside `value`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Valid UTF-8 char boundary byte offset in `0..=value.len()`.
    #[must_use]
    pub fn clamped_caret_byte(&self) -> usize {
        Self::snap_utf8_boundary(self.get_value(), self.get_caret())
    }

    /// Returns the 0-based Unicode scalar character index of the caret inside `value`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Caret character index in `0..=value.chars().count()`.
    #[must_use]
    pub fn caret_char_index(&self) -> usize {
        let pos: usize = self.clamped_caret_byte();
        self.get_value()[..pos].chars().count()
    }

    /// Returns the sorted `(start_byte, end_byte)` range of the active selection, or `None` when collapsed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - Sorted valid UTF-8 byte bounds `(start, end)` with `start < end`.
    #[must_use]
    pub fn selection_byte_range(&self) -> Option<(usize, usize)> {
        let anchor_opt: Option<usize> = self.get_selection_anchor();
        let anchor_raw: usize = anchor_opt?;
        let anchor: usize = Self::snap_utf8_boundary(self.get_value(), anchor_raw);
        let caret: usize = self.clamped_caret_byte();
        if anchor == caret {
            None
        } else if anchor < caret {
            Some((anchor, caret))
        } else {
            Some((caret, anchor))
        }
    }

    /// Returns the sorted `(start_char, end_char)` Unicode scalar range (or grapheme cluster range when password-masked) of the active selection, or `None` when collapsed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - Sorted character bounds `(start_char, end_char)` with `start_char < end_char`.
    #[must_use]
    pub fn selection_char_range(&self) -> Option<(usize, usize)> {
        let (start_b, end_b): (usize, usize) = self.selection_byte_range()?;
        let text_value: &str = self.get_value().as_str();
        let (start_c, end_c): (usize, usize) = if self.get_password() {
            (
                Self::grapheme_count(&text_value[..start_b]),
                Self::grapheme_count(&text_value[..end_b]),
            )
        } else {
            (
                text_value[..start_b].chars().count(),
                text_value[..end_b].chars().count(),
            )
        };
        if start_c < end_c {
            Some((start_c, end_c))
        } else {
            None
        }
    }

    /// Returns the currently selected UTF-8 slice (or `None` when empty or password-masked).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Selected UTF-8 text slice safe to copy to the clipboard.
    #[must_use]
    pub fn selected_text(&self) -> Option<&str> {
        if self.get_password() {
            return None;
        }
        let (start_b, end_b): (usize, usize) = self.selection_byte_range()?;
        Some(&self.get_value()[start_b..end_b])
    }

    /// Returns the slice of `rendered_text` preceding the caret for `DrawCommand::TextCaret` glyph measurement.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `&'a str` - Displayed text (`value`, or masked `"***"` for password inputs).
    ///
    /// # Returns
    ///
    /// - `&'a str` - UTF-8 prefix slice ending at the caret position.
    #[must_use]
    pub fn caret_prefix_for_display<'a>(&self, rendered_text: &'a str) -> &'a str {
        if self.get_password() {
            let pos: usize = self.clamped_caret_byte();
            let clusters_before: usize = Self::grapheme_count(&self.get_value()[..pos]);
            let byte_end: usize = Self::byte_offset_for_char_index(rendered_text, clusters_before);
            return &rendered_text[..byte_end];
        }
        let pos: usize = Self::snap_utf8_boundary(rendered_text, self.get_caret());
        &rendered_text[..pos]
    }

    /// Collapses any active selection without moving the caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a non-empty selection was cleared.
    pub fn clear_selection(&mut self) -> bool {
        let had_selection: bool = self.selection_byte_range().is_some();
        self.set_selection_anchor(None);
        had_selection
    }

    /// Selects the entire input text value and moves the caret to the end.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when non-empty text was selected.
    pub fn select_all(&mut self) -> bool {
        let len: usize = self.get_value().len();
        if len == 0 {
            self.set_caret(0);
            self.set_selection_anchor(None);
            return false;
        }
        self.set_selection_anchor(Some(0));
        self.set_caret(len);
        true
    }

    /// Deletes the active selection range if present and collapses the caret to its start.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when text was deleted.
    pub fn delete_selection(&mut self) -> bool {
        if self.get_disabled() {
            return false;
        }
        let Some((start_b, end_b)) = self.selection_byte_range() else {
            self.set_selection_anchor(None);
            return false;
        };
        self.get_mut_value().replace_range(start_b..end_b, "");
        self.set_caret(start_b);
        self.set_selection_anchor(None);
        true
    }

    /// Records the current `(value, caret)` snapshot onto the bounded undo history and clears redo history.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    fn push_undo_snapshot(&mut self) {
        let cur_caret: usize = self.clamped_caret_byte();
        let cur_val: String = self.get_value().clone();
        let Self {
            undo_stack,
            redo_stack,
            ..
        } = self;
        if undo_stack
            .last()
            .is_some_and(|(prev_val, prev_caret): &(String, usize)| {
                *prev_val == cur_val && *prev_caret == cur_caret
            })
        {
            return;
        }
        if undo_stack.len() >= 64 {
            let _: (String, usize) = undo_stack.remove(0);
        }
        undo_stack.push((cur_val, cur_caret));
        redo_stack.clear();
    }

    /// Restores the previous edit snapshot onto the input value and caret, saving the current state for redo.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an undo snapshot was restored.
    pub fn undo(&mut self) -> bool {
        if self.get_disabled() {
            return false;
        }
        let popped_opt: Option<(String, usize)> = {
            let Self { undo_stack, .. } = self;
            undo_stack.pop()
        };
        let Some((prev_val, prev_caret)) = popped_opt else {
            return false;
        };
        let cur_caret: usize = self.clamped_caret_byte();
        let cur_val: String = self.get_value().clone();
        {
            let Self { redo_stack, .. } = self;
            if redo_stack.len() >= 64 {
                let _: (String, usize) = redo_stack.remove(0);
            }
            redo_stack.push((cur_val, cur_caret));
        }
        let _: &mut Self = self.set_value(prev_val);
        let safe_caret: usize = Self::snap_utf8_boundary(self.get_value(), prev_caret);
        let _: &mut Self = self.set_caret(safe_caret);
        let _: &mut Self = self.set_selection_anchor(None);
        true
    }

    /// Re-applies the most recently undone edit snapshot onto the input value and caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a redo snapshot was restored.
    pub fn redo(&mut self) -> bool {
        if self.get_disabled() {
            return false;
        }
        let popped_opt: Option<(String, usize)> = {
            let Self { redo_stack, .. } = self;
            redo_stack.pop()
        };
        let Some((next_val, next_caret)) = popped_opt else {
            return false;
        };
        let cur_caret: usize = self.clamped_caret_byte();
        let cur_val: String = self.get_value().clone();
        {
            let Self { undo_stack, .. } = self;
            if undo_stack.len() >= 64 {
                let _: (String, usize) = undo_stack.remove(0);
            }
            undo_stack.push((cur_val, cur_caret));
        }
        let _: &mut Self = self.set_value(next_val);
        let safe_caret: usize = Self::snap_utf8_boundary(self.get_value(), next_caret);
        let _: &mut Self = self.set_caret(safe_caret);
        let _: &mut Self = self.set_selection_anchor(None);
        true
    }

    /// Selects the word (or whitespace/symbol run) containing `char_idx` (double-click behavior).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `usize` - 0-based Unicode scalar index clicked by the user.
    pub fn select_word_at_char(&mut self, char_idx: usize) {
        let text: &str = self.get_value().as_str();
        if text.is_empty() {
            let _: &mut Self = self.set_caret(0);
            let _: &mut Self = self.set_selection_anchor(None);
            return;
        }
        let mut clusters: Vec<(usize, usize, u8)> = Vec::new();
        let mut pos: usize = 0;
        while pos < text.len() {
            let next: usize = next_grapheme_boundary(text, pos);
            if next <= pos {
                break;
            }
            let kind: u8 = Self::grapheme_word_kind(&text[pos..next]);
            clusters.push((pos, next, kind));
            pos = next;
        }
        if clusters.is_empty() {
            let _: &mut Self = self.set_caret(0);
            let _: &mut Self = self.set_selection_anchor(None);
            return;
        }
        let raw_byte: usize = Self::byte_offset_for_char_index(text, char_idx);
        let target_byte: usize = if raw_byte >= text.len() {
            clusters[clusters.len() - 1].0
        } else {
            Self::snap_utf8_boundary(text, raw_byte)
        };
        let clamped_idx: usize = clusters
            .iter()
            .position(|&(s, e, _): &(usize, usize, u8)| target_byte >= s && target_byte < e)
            .unwrap_or(clusters.len() - 1);
        let target_kind: u8 = clusters[clamped_idx].2;
        if target_kind == 3 {
            let (start_b, end_b, _): (usize, usize, u8) = clusters[clamped_idx];
            let _: &mut Self = self.set_selection_anchor(Some(start_b));
            let _: &mut Self = self.set_caret(end_b);
            return;
        }
        let mut start_i: usize = clamped_idx;
        while start_i > 0 && clusters[start_i - 1].2 == target_kind {
            start_i -= 1;
        }
        let mut end_i: usize = clamped_idx + 1;
        while end_i < clusters.len() && clusters[end_i].2 == target_kind {
            end_i += 1;
        }
        let start_b: usize = clusters[start_i].0;
        let end_b: usize = clusters[end_i - 1].1;
        let _: &mut Self = self.set_selection_anchor(Some(start_b));
        let _: &mut Self = self.set_caret(end_b);
    }

    /// Selects the entire line containing `char_idx` (or the full value in single-line inputs, matching triple-click behavior).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `usize` - 0-based Unicode scalar index clicked by the user.
    pub fn select_line_at_char(&mut self, char_idx: usize) {
        if !self.get_multiline() {
            let _: bool = self.select_all();
            return;
        }
        let target_b: usize = Self::byte_offset_for_char_index(self.get_value(), char_idx);
        let line_start: usize = Self::line_start_offset(self.get_value(), target_b);
        let line_end: usize = Self::line_end_offset(self.get_value(), target_b);
        if line_start == line_end {
            let _: &mut Self = self.set_selection_anchor(None);
            let _: &mut Self = self.set_caret(line_start);
        } else {
            let _: &mut Self = self.set_selection_anchor(Some(line_start));
            let _: &mut Self = self.set_caret(line_end);
        }
    }

    /// Cuts the active selection, returning the copied text (when non-password) and deleting it from `value`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cut UTF-8 text if a copyable selection was active.
    pub fn cut_selected(&mut self) -> Option<String> {
        if self.get_disabled() || self.get_password() {
            return None;
        }
        let cut: String = self.selected_text()?.to_string();
        self.push_undo_snapshot();
        let _: bool = self.delete_selection();
        Some(cut)
    }

    /// Updates caret to `target_byte`, either extending/starting a selection or collapsing it.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `usize` - Destination UTF-8 byte offset.
    /// - `bool` - When `true`, preserves or initializes `selection_anchor` from the prior caret.
    fn move_caret_to(&mut self, target_byte: usize, extend_selection: bool) {
        let cur: usize = self.clamped_caret_byte();
        let next: usize = Self::snap_utf8_boundary(self.get_value(), target_byte);
        if extend_selection {
            let anchor: usize = self
                .get_selection_anchor()
                .map(|alpha_val: usize| Self::snap_utf8_boundary(self.get_value(), alpha_val))
                .unwrap_or(cur);
            if anchor == next {
                self.set_selection_anchor(None);
            } else {
                self.set_selection_anchor(Some(anchor));
            }
        } else {
            self.set_selection_anchor(None);
        }
        self.set_caret(next);
    }

    /// Places the caret at a 0-based Unicode scalar character index (used for pointer clicks inside an input).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `usize` - Target character index in `0..=value.chars().count()`.
    /// - `bool` - When `true`, extends the active selection to `char_idx`.
    pub fn set_caret_char_index(&mut self, char_idx: usize, extend_selection: bool) {
        let target: usize = Self::byte_offset_for_char_index(self.get_value(), char_idx);
        self.move_caret_to(target, extend_selection);
    }

    /// Builds the bijective list of logical grapheme-boundary byte offsets in `line_str` ordered visually left-to-right per UAX #9 L2.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single logical line slice (without embedded newlines).
    ///
    /// # Returns
    ///
    /// - `Vec<usize>` - Unique UTF-8 byte offsets in `0..=line_str.len()` ordered from visual left to visual right.
    #[must_use]
    pub(crate) fn bidi_line_visual_stops(line_str: &str) -> Vec<usize> {
        let (_, _, visual_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
            compute_bidi_levels(line_str, None);
        let line_len: usize = line_str.len();
        let mut stops: Vec<usize> = Vec::with_capacity(line_str.chars().count() + 1);
        for run in visual_runs.iter() {
            let r_start: usize = run.get_byte_start();
            let r_end: usize = run.get_byte_end();
            let run_str: &str = &line_str[r_start..r_end];
            let is_end_run: bool = r_end == line_len;
            if run.get_is_rtl() {
                let mut bounds: Vec<usize> = Vec::new();
                let mut b_idx: usize = 0;
                while b_idx < run_str.len() {
                    bounds.push(r_start + b_idx);
                    b_idx = next_grapheme_boundary(run_str, b_idx);
                }
                if is_end_run {
                    stops.push(line_len);
                }
                for &b_off in bounds.iter().rev() {
                    stops.push(b_off);
                }
            } else {
                let mut b_idx: usize = 0;
                while b_idx < run_str.len() {
                    stops.push(r_start + b_idx);
                    b_idx = next_grapheme_boundary(run_str, b_idx);
                }
                if is_end_run {
                    stops.push(line_len);
                }
            }
        }
        stops
    }

    /// Computes the logical visual caret X offset and total line width for a BiDi/complex line at logical byte offset `caret_byte`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single logical line slice (without embedded newlines).
    /// - `usize` - Logical UTF-8 byte offset of the caret within `line_str`.
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Tuple `(caret_x_logical, line_width_logical)` relative to the line's aligned origin.
    #[must_use]
    pub(crate) fn bidi_line_caret_x(
        line_str: &str,
        caret_byte: usize,
        style: TextStyle,
    ) -> (f32, f32) {
        let clamped: usize = Self::snap_utf8_boundary(line_str, caret_byte);
        let (_, _, visual_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
            compute_bidi_levels(line_str, None);
        if visual_runs.is_empty() {
            return (0.0, 0.0);
        }
        let line_len: usize = line_str.len();
        let mut pen_x: f32 = 0.0;
        let mut caret_x: f32 = 0.0;
        for run in visual_runs.iter() {
            let r_start: usize = run.get_byte_start();
            let r_end: usize = run.get_byte_end();
            let run_str: &str = &line_str[r_start..r_end];
            let is_rtl: bool = run.get_is_rtl();
            let shaped: ShapedGlyphRun = shape_native_line(run_str, style, is_rtl);
            let advs: &[f32] = shaped.get_cluster_advances().as_slice();
            let run_w: f32 = shaped.get_total_width();
            let in_run: bool = clamped >= r_start && clamped < r_end;
            let at_end: bool = clamped == line_len && r_end == line_len;
            if in_run {
                let target_rel: usize = clamped - r_start;
                let mut prefix_w: f32 = 0.0;
                let mut b_idx: usize = 0;
                let mut c_idx: usize = 0;
                while b_idx < target_rel {
                    prefix_w += advs.get(c_idx).copied().unwrap_or(0.0);
                    b_idx = next_grapheme_boundary(run_str, b_idx);
                    c_idx += 1;
                }
                caret_x = if is_rtl {
                    pen_x + (run_w - prefix_w).max(0.0)
                } else {
                    pen_x + prefix_w
                };
            } else if at_end {
                caret_x = if is_rtl { pen_x } else { pen_x + run_w };
            }
            pen_x += run_w;
        }
        (caret_x, pen_x)
    }

    /// Computes logical BiDi caret offset, active line width, and vertical offset inside an input text box (single-line or multiline wrapped).
    ///
    /// # Arguments
    ///
    /// - `&str` - Full displayed input text (including active inline preedit if any).
    /// - `usize` - Logical UTF-8 byte offset of the caret within `full_text`.
    /// - `TextStyle` - Active typography style.
    /// - `(f32, f32, bool)` - Tuple `(text_avail_w, caret_h, multiline)`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Tuple `(caret_x_in_line, line_width, vertical_offset)` in logical pixels.
    #[must_use]
    pub(crate) fn bidi_caret_offset_in_box(
        full_text: &str,
        caret_byte: usize,
        style: TextStyle,
        opts: (f32, f32, bool),
    ) -> (f32, f32, f32) {
        let (text_avail_w, caret_h, multiline): (f32, f32, bool) = opts;
        let clamped_byte: usize = Self::snap_utf8_boundary(full_text, caret_byte);
        if !multiline {
            let mut clip_style: TextStyle = style;
            let _: &mut TextStyle = clip_style.set_overflow(TextOverflow::Clip);
            let (caret_x, line_w): (f32, f32) =
                Self::bidi_line_caret_x(full_text, clamped_byte, clip_style);
            return (caret_x, line_w, 0.0);
        }
        let layout: TextLayoutResult =
            DeterministicTextMeasurer.measure(full_text, style, Some(text_avail_w.max(1.0)));
        let ranges: Vec<(usize, usize, f32)> = map_text_lines_to_char_ranges(full_text, &layout);
        let line_h: f32 = layout.get_line_height_px().max(1.0);
        let caret_char: usize = full_text[..clamped_byte].chars().count();
        let mut cur_line: usize = ranges.len().saturating_sub(1);
        for (idx, &(start, _, _)) in ranges.iter().enumerate() {
            if caret_char < start {
                cur_line = idx.saturating_sub(1);
                break;
            }
        }
        let (l_start, _, _): (usize, usize, f32) = ranges[cur_line];
        let line_str: &str = layout.get_lines()[cur_line].get_text().as_str();
        let rel_chars: usize = caret_char.saturating_sub(l_start);
        let rel_byte: usize = Self::byte_offset_for_char_index(line_str, rel_chars);
        let (caret_x, line_w): (f32, f32) = Self::bidi_line_caret_x(line_str, rel_byte, style);
        let y_off: f32 = (cur_line as f32) * line_h + ((line_h - caret_h) * 0.5).max(0.0);
        (caret_x, line_w, y_off)
    }

    /// Computes the next logical byte offset when moving visually left or right on a BiDi line (crossing into adjacent lines at visual edges).
    ///
    /// # Arguments
    ///
    /// - `(usize, usize, usize)` - Tuple `(cur_byte, line_start, line_end)` within `value`.
    /// - `(bool, bool)` - Tuple `(right, to_edge)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Destination UTF-8 byte offset within `value`.
    #[must_use]
    fn step_visual_horizontal(&self, span: (usize, usize, usize), flags: (bool, bool)) -> usize {
        let (cur, line_start, line_end): (usize, usize, usize) = span;
        let (right, to_edge): (bool, bool) = flags;
        let text: &str = self.get_value().as_str();
        let line_str: &str = &text[line_start..line_end];
        let stops: Vec<usize> = Self::bidi_line_visual_stops(line_str);
        if to_edge {
            let edge_rel: usize = if right {
                stops.last().copied().unwrap_or(0)
            } else {
                stops.first().copied().unwrap_or(0)
            };
            return line_start + edge_rel;
        }
        let cur_rel: usize = snap_grapheme_boundary(line_str, cur - line_start);
        let idx: usize = stops
            .iter()
            .position(|&byte_off: &usize| byte_off == cur_rel)
            .unwrap_or(0);
        if right {
            if idx + 1 < stops.len() {
                return line_start + stops[idx + 1];
            }
            if line_end < text.len() {
                let next_start: usize = line_end + 1;
                let next_end: usize = Self::line_end_offset(text, next_start);
                let next_line: &str = &text[next_start..next_end];
                if text_has_bidi_or_complex(next_line) {
                    let next_stops: Vec<usize> = Self::bidi_line_visual_stops(next_line);
                    return next_start + next_stops.first().copied().unwrap_or(0);
                }
                return next_start;
            }
            return cur;
        }
        if idx > 0 {
            return line_start + stops[idx - 1];
        }
        if line_start > 0 {
            let prev_end: usize = line_start - 1;
            let prev_start: usize = Self::line_start_offset(text, prev_end);
            let prev_line: &str = &text[prev_start..prev_end];
            if text_has_bidi_or_complex(prev_line) {
                let prev_stops: Vec<usize> = Self::bidi_line_visual_stops(prev_line);
                return prev_start + prev_stops.last().copied().unwrap_or(0);
            }
            return prev_end;
        }
        cur
    }

    /// Moves the caret horizontally left (`right == false`) or right (`right == true`), using UAX #9 visual stepping on BiDi lines and logical stepping for pure LTR or word boundaries.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to move right, `false` to move left.
    /// - `bool` - When `true`, jumps to the adjacent logical word boundary.
    /// - `bool` - When `true`, jumps to the line edge.
    /// - `bool` - When `true`, extends the active selection.
    fn move_horizontal(&mut self, right: bool, word: bool, to_edge: bool, extend_selection: bool) {
        if !extend_selection
            && !word
            && !to_edge
            && let Some((start_b, end_b)) = self.selection_byte_range()
        {
            let mut target: usize = if right { end_b } else { start_b };
            if !self.get_password() {
                let text: &str = self.get_value().as_str();
                let line_start: usize = Self::line_start_offset(text, start_b);
                let line_end: usize = Self::line_end_offset(text, start_b);
                if end_b <= line_end {
                    let line_str: &str = &text[line_start..line_end];
                    if text_has_bidi_or_complex(line_str) {
                        let stops: Vec<usize> = Self::bidi_line_visual_stops(line_str);
                        let pos_s: Option<usize> = stops
                            .iter()
                            .position(|&byte_off: &usize| byte_off == start_b - line_start);
                        let pos_e: Option<usize> = stops
                            .iter()
                            .position(|&byte_off: &usize| byte_off == end_b - line_start);
                        if let (Some(ps), Some(pe)) = (pos_s, pos_e) {
                            let start_is_right: bool = ps > pe;
                            target = if right == start_is_right {
                                start_b
                            } else {
                                end_b
                            };
                        }
                    }
                }
            }
            self.set_caret(target);
            self.set_selection_anchor(None);
            return;
        }
        let cur: usize = self.clamped_caret_byte();
        let text: &str = self.get_value().as_str();
        let target: usize = if word {
            if right {
                Self::next_word_boundary(text, cur)
            } else {
                Self::prev_word_boundary(text, cur)
            }
        } else {
            let line_start: usize = Self::line_start_offset(text, cur);
            let line_end: usize = Self::line_end_offset(text, cur);
            let line_str: &str = &text[line_start..line_end];
            if !self.get_password() && text_has_bidi_or_complex(line_str) {
                self.step_visual_horizontal((cur, line_start, line_end), (right, to_edge))
            } else if to_edge {
                if right { line_end } else { line_start }
            } else if right {
                Self::next_char_boundary(text, cur)
            } else {
                Self::prev_char_boundary(text, cur)
            }
        };
        self.move_caret_to(target, extend_selection);
    }

    /// Moves the caret left by one visual cluster, one logical word (`word`), or to line start (`to_line_start`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `bool` - When `true`, jumps to the previous word boundary.
    /// - `bool` - When `true`, jumps to the start of the current line.
    /// - `bool` - When `true`, extends the active selection.
    pub fn move_left(&mut self, word: bool, to_line_start: bool, extend_selection: bool) {
        self.move_horizontal(false, word, to_line_start, extend_selection);
    }

    /// Moves the caret right by one visual cluster, one logical word (`word`), or to line end (`to_line_end`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `bool` - When `true`, jumps to the next word boundary.
    /// - `bool` - When `true`, jumps to the end of the current line.
    /// - `bool` - When `true`, extends the active selection.
    pub fn move_right(&mut self, word: bool, to_line_end: bool, extend_selection: bool) {
        self.move_horizontal(true, word, to_line_end, extend_selection);
    }

    /// Moves the caret to the start of the current line, or to the start of the full text when `full_start` is `true`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `bool` - When `true`, jumps to byte `0` across all lines.
    /// - `bool` - When `true`, extends the active selection.
    pub fn move_home(&mut self, full_start: bool, extend_selection: bool) {
        let cur: usize = self.clamped_caret_byte();
        let target: usize = if full_start {
            0
        } else {
            Self::line_start_offset(self.get_value(), cur)
        };
        self.move_caret_to(target, extend_selection);
    }

    /// Moves the caret to the end of the current line, or to the end of the full text when `full_end` is `true`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `bool` - When `true`, jumps to `value.len()` across all lines.
    /// - `bool` - When `true`, extends the active selection.
    pub fn move_end(&mut self, full_end: bool, extend_selection: bool) {
        let cur: usize = self.clamped_caret_byte();
        let target: usize = if full_end {
            self.get_value().len()
        } else {
            Self::line_end_offset(self.get_value(), cur)
        };
        self.move_caret_to(target, extend_selection);
    }

    /// Moves the caret up one line (preserving column in multiline inputs) or to start in single-line inputs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `bool` - When `true`, extends the active selection.
    pub fn move_up(&mut self, extend_selection: bool) {
        if !self.get_multiline() {
            self.move_caret_to(0, extend_selection);
            return;
        }
        let text_value: &str = self.get_value().as_str();
        let cur: usize = self.clamped_caret_byte();
        let line_start: usize = Self::line_start_offset(text_value, cur);
        if line_start == 0 {
            self.move_caret_to(0, extend_selection);
            return;
        }
        let col_graphemes: usize = Self::grapheme_count(&text_value[line_start..cur]);
        let prev_line_end: usize = line_start - 1;
        let prev_line_start: usize = Self::line_start_offset(text_value, prev_line_end);
        let prev_line: &str = &text_value[prev_line_start..prev_line_end];
        let rel: usize = Self::byte_offset_for_grapheme_index(prev_line, col_graphemes);
        self.move_caret_to(prev_line_start + rel, extend_selection);
    }

    /// Moves the caret down one line (preserving column in multiline inputs) or to end in single-line inputs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `bool` - When `true`, extends the active selection.
    pub fn move_down(&mut self, extend_selection: bool) {
        if !self.get_multiline() {
            let end_b: usize = self.get_value().len();
            self.move_caret_to(end_b, extend_selection);
            return;
        }
        let text_value: &str = self.get_value().as_str();
        let cur: usize = self.clamped_caret_byte();
        let line_start: usize = Self::line_start_offset(text_value, cur);
        let line_end: usize = Self::line_end_offset(text_value, cur);
        if line_end >= text_value.len() {
            self.move_caret_to(text_value.len(), extend_selection);
            return;
        }
        let col_graphemes: usize = Self::grapheme_count(&text_value[line_start..cur]);
        let next_line_start: usize = line_end + 1;
        let next_line_end: usize = Self::line_end_offset(text_value, next_line_start);
        let next_line: &str = &text_value[next_line_start..next_line_end];
        let rel: usize = Self::byte_offset_for_grapheme_index(next_line, col_graphemes);
        self.move_caret_to(next_line_start + rel, extend_selection);
    }

    /// Moves the caret up or down by one soft-wrapped visual line using `style` and `wrap_width`, preserving horizontal `goal_x` across consecutive vertical steps.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to move down one visual line, `false` to move up.
    /// - `bool` - When `true`, extends the active selection.
    /// - `TextStyle` - Active typography style matching layout measurement.
    /// - `f32` - Available logical wrap width in pixels.
    /// - `Option<f32>` - Previously captured horizontal goal coordinate in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Horizontal goal coordinate to preserve for the next vertical step, or `None` when delegated to single-line or empty fallback movement.
    pub fn move_vertical_wrapped(
        &mut self,
        down: bool,
        extend_selection: bool,
        style: TextStyle,
        wrap_width: f32,
        goal_x: Option<f32>,
    ) -> Option<f32> {
        let valid_w: bool = wrap_width.is_finite() && wrap_width > 0.0;
        let needs_fallback: bool = !self.get_multiline() || self.get_value().is_empty();
        if needs_fallback || !valid_w {
            if down {
                self.move_down(extend_selection);
            } else {
                self.move_up(extend_selection);
            }
            return None;
        }
        let text: &str = self.get_value().as_str();
        let cur_byte: usize = self.clamped_caret_byte();
        let cur_char: usize = text[..cur_byte].chars().count();
        let eff_w: f32 = wrap_width.max(1.0);
        let layout: TextLayoutResult = DeterministicTextMeasurer.measure(text, style, Some(eff_w));
        let ranges: Vec<(usize, usize, f32)> = map_text_lines_to_char_ranges(text, &layout);
        if ranges.is_empty() {
            return None;
        }
        let line_h: f32 = layout.get_line_height_px().max(1.0);
        let box_rect: Rect = Rect::new(0.0, 0.0, eff_w, line_h * (ranges.len() as f32));
        let mut cur_line: usize = ranges.len().saturating_sub(1);
        for (idx, &(start, _, _)) in ranges.iter().enumerate() {
            if cur_char < start {
                cur_line = idx.saturating_sub(1);
                break;
            }
        }
        let target_x: f32 = match goal_x {
            Some(gx) if gx.is_finite() => gx,
            _ => {
                let (l_start, l_end, l_w): (usize, usize, f32) = ranges[cur_line];
                let origin_x: f32 = line_aligned_origin_x(box_rect, l_w, style.get_align());
                let line_slice: &str = extract_char_range(text, l_start, l_end);
                let prefix_w: f32 = if text_has_bidi_or_complex(line_slice) {
                    let rel_chars: usize = cur_char.saturating_sub(l_start);
                    let rel_byte: usize = Self::byte_offset_for_char_index(line_slice, rel_chars);
                    Self::bidi_line_caret_x(line_slice, rel_byte, style).0
                } else {
                    let prefix: &str = extract_char_range(text, l_start, cur_char);
                    if prefix.is_empty() {
                        0.0
                    } else {
                        DeterministicTextMeasurer
                            .measure_size(prefix, style, None)
                            .get_width()
                    }
                };
                origin_x + prefix_w
            }
        };
        if down && cur_line + 1 >= ranges.len() {
            let end_b: usize = text.len();
            self.move_caret_to(end_b, extend_selection);
            return Some(target_x);
        }
        if !down && cur_line == 0 {
            self.move_caret_to(0, extend_selection);
            return Some(target_x);
        }
        let next_line: usize = if down { cur_line + 1 } else { cur_line - 1 };
        let probe: Point = Point::new(target_x, (next_line as f32 + 0.5) * line_h);
        let next_char: usize = hit_test_text_char(text, style, box_rect, probe);
        self.set_caret_char_index(next_char, extend_selection);
        Some(target_x)
    }

    /// Inserts `text` at the current caret position (replacing any active selection) and advances the caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `&str` - UTF-8 text to insert.
    pub fn insert_str(&mut self, text: &str) {
        if self.get_disabled() || text.is_empty() {
            return;
        }
        self.push_undo_snapshot();
        let _: bool = self.delete_selection();
        let pos: usize = self.clamped_caret_byte();
        self.get_mut_value().insert_str(pos, text);
        self.set_caret(pos + text.len());
        self.set_selection_anchor(None);
    }

    /// Removes the active selection or the single Unicode scalar immediately preceding the caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn backspace(&mut self) {
        if self.get_disabled() {
            return;
        }
        if self.selection_byte_range().is_some() {
            self.push_undo_snapshot();
            let _: bool = self.delete_selection();
            return;
        }
        let pos: usize = self.clamped_caret_byte();
        if pos == 0 {
            return;
        }
        self.push_undo_snapshot();
        let prev_char_start: usize = Self::prev_char_boundary(self.get_value(), pos);
        self.get_mut_value().replace_range(prev_char_start..pos, "");
        self.set_caret(prev_char_start);
        self.set_selection_anchor(None);
    }

    /// Removes the active selection or the word immediately preceding the caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn backspace_word(&mut self) {
        if self.get_disabled() {
            return;
        }
        if self.selection_byte_range().is_some() {
            self.push_undo_snapshot();
            let _: bool = self.delete_selection();
            return;
        }
        let pos: usize = self.clamped_caret_byte();
        if pos == 0 {
            return;
        }
        self.push_undo_snapshot();
        let prev_word: usize = Self::prev_word_boundary(self.get_value(), pos);
        self.get_mut_value().replace_range(prev_word..pos, "");
        self.set_caret(prev_word);
        self.set_selection_anchor(None);
    }

    /// Removes the active selection or all characters from the start of the current line up to the caret (`Cmd+Backspace` on macOS).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn backspace_to_line_start(&mut self) {
        if self.get_disabled() {
            return;
        }
        if self.selection_byte_range().is_some() {
            self.push_undo_snapshot();
            let _: bool = self.delete_selection();
            return;
        }
        let pos: usize = self.clamped_caret_byte();
        if pos == 0 {
            return;
        }
        let line_start: usize = Self::line_start_offset(self.get_value(), pos);
        let remove_from: usize = if line_start == pos {
            Self::prev_char_boundary(self.get_value(), pos)
        } else {
            line_start
        };
        self.push_undo_snapshot();
        self.get_mut_value().replace_range(remove_from..pos, "");
        self.set_caret(remove_from);
        self.set_selection_anchor(None);
    }

    /// Removes the active selection or the single Unicode scalar immediately following the caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn delete_forward(&mut self) {
        if self.get_disabled() {
            return;
        }
        if self.selection_byte_range().is_some() {
            self.push_undo_snapshot();
            let _: bool = self.delete_selection();
            return;
        }
        let pos: usize = self.clamped_caret_byte();
        if pos >= self.get_value().len() {
            return;
        }
        self.push_undo_snapshot();
        let next_char_end: usize = Self::next_char_boundary(self.get_value(), pos);
        self.get_mut_value().replace_range(pos..next_char_end, "");
        self.set_caret(pos);
        self.set_selection_anchor(None);
    }

    /// Removes the active selection or the word immediately following the caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn delete_word_forward(&mut self) {
        if self.get_disabled() {
            return;
        }
        if self.selection_byte_range().is_some() {
            self.push_undo_snapshot();
            let _: bool = self.delete_selection();
            return;
        }
        let pos: usize = self.clamped_caret_byte();
        if pos >= self.get_value().len() {
            return;
        }
        self.push_undo_snapshot();
        let next_word: usize = Self::next_word_boundary(self.get_value(), pos);
        self.get_mut_value().replace_range(pos..next_word, "");
        self.set_caret(pos);
        self.set_selection_anchor(None);
    }

    /// Removes the active selection or all characters from the caret to the end of the current line (`Cmd+Delete` on macOS).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn delete_to_line_end(&mut self) {
        if self.get_disabled() {
            return;
        }
        if self.selection_byte_range().is_some() {
            self.push_undo_snapshot();
            let _: bool = self.delete_selection();
            return;
        }
        let pos: usize = self.clamped_caret_byte();
        if pos >= self.get_value().len() {
            return;
        }
        let line_end: usize = Self::line_end_offset(self.get_value(), pos);
        let remove_to: usize = if line_end == pos {
            Self::next_char_boundary(self.get_value(), pos)
        } else {
            line_end
        };
        self.push_undo_snapshot();
        self.get_mut_value().replace_range(pos..remove_to, "");
        self.set_caret(pos);
        self.set_selection_anchor(None);
    }
}
