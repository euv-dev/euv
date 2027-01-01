use super::*;

/// Blank default cell (`' '`, width `1`, default terminal attributes).
impl Default for TerminalCell {
    /// Creates a blank space terminal cell.
    ///
    /// # Returns
    ///
    /// - `Self` - Blank cell.
    fn default() -> Self {
        Self::blank()
    }
}

/// Construction, grapheme-cluster storage, and style inspection helpers for `TerminalCell`.
impl TerminalCell {
    /// Creates an empty single-column space cell with default attributes.
    ///
    /// # Returns
    ///
    /// - `Self` - Blank cell.
    #[must_use]
    pub const fn blank() -> Self {
        Self {
            ch: ' ',
            width: 1,
            fg: None,
            bg: None,
            bold: false,
            reverse: false,
            underline: false,
            tail_len: 0,
            tail_utf8: [0; TERMINAL_CELL_TAIL_CAPACITY],
        }
    }

    /// Creates a trailing continuation cell (`width == 0`) paired with a wide character lead cell.
    ///
    /// # Arguments
    ///
    /// - `Option<Color>` - Inherited foreground color.
    /// - `Option<Color>` - Inherited background color.
    /// - `bool` - Inherited bold flag.
    /// - `bool` - Inherited reverse-video flag.
    /// - `bool` - Inherited underline flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-width continuation cell.
    #[must_use]
    pub const fn continuation(
        fg: Option<Color>,
        bg: Option<Color>,
        bold: bool,
        reverse: bool,
        underline: bool,
    ) -> Self {
        Self {
            ch: '\0',
            width: 0,
            fg,
            bg,
            bold,
            reverse,
            underline,
            tail_len: 0,
            tail_utf8: [0; TERMINAL_CELL_TAIL_CAPACITY],
        }
    }

    /// Creates a styled single-scalar character cell with explicit display width and ANSI flags.
    ///
    /// # Arguments
    ///
    /// - `char` - Character scalar value.
    /// - `u8` - Display width (`1` or `2`).
    /// - `Option<Color>` - Optional foreground color.
    /// - `Option<Color>` - Optional background color.
    /// - `bool` - Bold flag.
    /// - `bool` - Reverse-video flag.
    /// - `bool` - Underline flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed styled cell.
    #[must_use]
    pub const fn styled(
        ch: char,
        width: u8,
        fg: Option<Color>,
        bg: Option<Color>,
        bold: bool,
        reverse: bool,
        underline: bool,
    ) -> Self {
        Self {
            ch,
            width,
            fg,
            bg,
            bold,
            reverse,
            underline,
            tail_len: 0,
            tail_utf8: [0; TERMINAL_CELL_TAIL_CAPACITY],
        }
    }

    /// Creates a styled cell from an Extended Grapheme Cluster (retaining combining marks, variation selectors, and ZWJ emoji inline without heap allocation).
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty Extended Grapheme Cluster slice.
    /// - `u8` - Precomputed display width (`1` or `2`).
    /// - `Self` - Style template supplying colors and SGR emphasis flags.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed grapheme cell.
    #[must_use]
    pub fn from_grapheme(cluster: &str, width: u8, style: Self) -> Self {
        let mut iter: Chars<'_> = cluster.chars();
        let Some(first) = iter.next() else {
            return Self::blank();
        };
        let tail_str: &str = &cluster[first.len_utf8()..];
        let mut tail_utf8: [u8; TERMINAL_CELL_TAIL_CAPACITY] = [0; TERMINAL_CELL_TAIL_CAPACITY];
        let mut tail_len: usize = 0;
        for ch in tail_str.chars() {
            let mut enc: [u8; 4] = [0; 4];
            let encoded: &str = ch.encode_utf8(&mut enc);
            let bytes: &[u8] = encoded.as_bytes();
            if tail_len + bytes.len() > TERMINAL_CELL_TAIL_CAPACITY {
                break;
            }
            tail_utf8[tail_len..(tail_len + bytes.len())].copy_from_slice(bytes);
            tail_len += bytes.len();
        }
        Self {
            ch: first,
            width,
            fg: style.fg_color(),
            bg: style.bg_color(),
            bold: style.get_bold(),
            reverse: style.get_reverse(),
            underline: style.get_underline(),
            tail_len: tail_len as u8,
            tail_utf8,
        }
    }

    /// Returns the inline UTF-8 tail bytes for combining/ZWJ scalars attached to `ch`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Valid UTF-8 tail byte slice (empty for single-scalar cells).
    #[must_use]
    pub fn tail_bytes(&self) -> &[u8] {
        let Self {
            tail_len,
            tail_utf8,
            ..
        } = self;
        let len: usize = (*tail_len as usize).min(TERMINAL_CELL_TAIL_CAPACITY);
        &tail_utf8[..len]
    }

    /// Appends the complete Extended Grapheme Cluster stored in this cell into `out`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell reference.
    /// - `&mut String` - Destination UTF-8 output buffer.
    pub fn push_grapheme_to(&self, out: &mut String) {
        let ch: char = self.get_ch();
        if ch == '\x1b' || ch == '\0' {
            return;
        }
        out.push(ch);
        let tail: &[u8] = self.tail_bytes();
        if !tail.is_empty()
            && let Ok(text) = from_utf8(tail)
        {
            out.push_str(text);
        }
    }

    /// Returns the optional 24-bit foreground color.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell reference.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Foreground color when specified.
    #[must_use]
    pub const fn fg_color(&self) -> Option<Color> {
        let Self { fg, .. } = *self;
        fg
    }

    /// Returns the optional 24-bit background color.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell reference.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Background color when specified.
    #[must_use]
    pub const fn bg_color(&self) -> Option<Color> {
        let Self { bg, .. } = *self;
        bg
    }

    /// Returns `true` when this cell is the trailing half of a wide character.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff `width == 0`.
    #[must_use]
    pub const fn is_continuation(&self) -> bool {
        let Self { width, .. } = *self;
        width == 0
    }

    /// Returns `true` when this cell is the leading cell of a double-width character.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff `width == 2`.
    #[must_use]
    pub const fn is_wide_lead(&self) -> bool {
        let Self { width, .. } = *self;
        width == 2
    }

    /// Returns `true` when two cells share identical SGR styling attributes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - First cell reference.
    /// - `&Self` - Second cell reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when foreground, background, bold, reverse, and underline match.
    #[must_use]
    pub fn same_style(&self, other: &Self) -> bool {
        self.fg_color() == other.fg_color()
            && self.bg_color() == other.bg_color()
            && self.get_bold() == other.get_bold()
            && self.get_reverse() == other.get_reverse()
            && self.get_underline() == other.get_underline()
    }
}

/// Accessors for `TerminalFrameFingerprint`.
impl TerminalFrameFingerprint {
    /// Returns the focused scene node handle recorded in this fingerprint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Fingerprint reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Focused node identifier, if any.
    #[must_use]
    pub const fn focused_node(&self) -> Option<NodeId> {
        let Self { focused, .. } = *self;
        focused
    }
}

/// Accessors and constructors for `TerminalWriteResult`.
impl TerminalWriteResult {
    /// Returns the optional write error message when `status != CliWriteStatus::Written`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Write result reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error description if present.
    #[must_use]
    pub fn error_message(&self) -> Option<&str> {
        let Self { error_message, .. } = self;
        error_message.as_deref()
    }
}

/// Grid allocation, grapheme-aware wide-char-safe writing, row hashing, box drawing, and plain-text serialization for `TerminalCellGrid`.
impl TerminalCellGrid {
    /// Allocates a blank `cols x rows` terminal cell grid (clamped to at least `1 x 1`).
    ///
    /// # Arguments
    ///
    /// - `u16` - Column count.
    /// - `u16` - Row count.
    ///
    /// # Returns
    ///
    /// - `Self` - Blank grid with precomputed blank row hashes.
    #[must_use]
    pub fn allocate(cols: u16, rows: u16) -> Self {
        let clamped_cols: u16 = cols.max(TERMINAL_MIN_COLS);
        let clamped_rows: u16 = rows.max(TERMINAL_MIN_ROWS);
        let total: usize = (clamped_cols as usize).saturating_mul(clamped_rows as usize);
        let rows_usize: usize = clamped_rows as usize;
        let cells: Vec<TerminalCell> = vec![TerminalCell::blank(); total];
        let blank_hash: u64 = TERMINAL_FNV_OFFSET_BASIS;
        Self {
            cols: clamped_cols,
            rows: clamped_rows,
            cells,
            row_hashes: vec![blank_hash; rows_usize],
            dirty_rows: vec![false; rows_usize],
            row_written_cols: vec![0; rows_usize],
            row_has_wide: vec![false; rows_usize],
            blank_row_hash: blank_hash,
        }
    }

    /// Resizes and clears the grid to `cols x rows`, reusing existing allocation capacity when dimensions match.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Target column count.
    /// - `u16` - Target row count.
    pub fn reset(&mut self, cols: u16, rows: u16) {
        let clamped_cols: u16 = cols.max(TERMINAL_MIN_COLS);
        let clamped_rows: u16 = rows.max(TERMINAL_MIN_ROWS);
        let total: usize = (clamped_cols as usize).saturating_mul(clamped_rows as usize);
        let rows_usize: usize = clamped_rows as usize;
        let cols_usize: usize = clamped_cols as usize;
        let same_shape: bool = self.get_cols() == clamped_cols
            && self.get_rows() == clamped_rows
            && self.get_cells().len() == total
            && self.get_row_hashes().len() == rows_usize
            && self.get_dirty_rows().len() == rows_usize
            && self.get_row_written_cols().len() == rows_usize
            && self.get_row_has_wide().len() == rows_usize;
        if same_shape {
            let blank_hash: u64 = self.get_blank_row_hash();
            let Self {
                cells,
                row_hashes,
                dirty_rows,
                row_written_cols,
                row_has_wide,
                ..
            } = self;
            for row in 0..rows_usize {
                if dirty_rows[row] {
                    let written: usize = (row_written_cols[row] as usize).min(cols_usize);
                    if written > 0 {
                        let start: usize = row * cols_usize;
                        cells[start..(start + written)].fill(TerminalCell::blank());
                    }
                    row_hashes[row] = blank_hash;
                    dirty_rows[row] = false;
                    row_written_cols[row] = 0;
                    row_has_wide[row] = false;
                }
            }
            return;
        }
        self.set_cols(clamped_cols);
        self.set_rows(clamped_rows);
        let cells: &mut Vec<TerminalCell> = self.get_mut_cells();
        if cells.len() == total {
            cells.fill(TerminalCell::blank());
        } else {
            cells.clear();
            cells.resize(total, TerminalCell::blank());
        }
        let blank_hash: u64 = TERMINAL_FNV_OFFSET_BASIS;
        self.set_blank_row_hash(blank_hash);
        let row_hashes: &mut Vec<u64> = self.get_mut_row_hashes();
        if row_hashes.len() == rows_usize {
            row_hashes.fill(blank_hash);
        } else {
            row_hashes.clear();
            row_hashes.resize(rows_usize, blank_hash);
        }
        let dirty_rows: &mut Vec<bool> = self.get_mut_dirty_rows();
        if dirty_rows.len() == rows_usize {
            dirty_rows.fill(false);
        } else {
            dirty_rows.clear();
            dirty_rows.resize(rows_usize, false);
        }
        let row_written_cols: &mut Vec<u16> = self.get_mut_row_written_cols();
        if row_written_cols.len() == rows_usize {
            row_written_cols.fill(0);
        } else {
            row_written_cols.clear();
            row_written_cols.resize(rows_usize, 0);
        }
        let row_has_wide: &mut Vec<bool> = self.get_mut_row_has_wide();
        if row_has_wide.len() == rows_usize {
            row_has_wide.fill(false);
        } else {
            row_has_wide.clear();
            row_has_wide.resize(rows_usize, false);
        }
    }

    /// Recomputes FNV-1a row hashes only for rows written during the current projection pass.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    pub fn finalize_row_hashes(&mut self) {
        let cols: usize = self.get_cols() as usize;
        let rows: usize = self.get_rows() as usize;
        let Self {
            cells,
            row_hashes,
            dirty_rows,
            row_written_cols,
            ..
        } = self;
        for row in 0..rows {
            if !dirty_rows.get(row).copied().unwrap_or(false) {
                continue;
            }
            let start: usize = row * cols;
            let written: usize =
                (row_written_cols.get(row).copied().unwrap_or(cols as u16) as usize).min(cols);
            let end: usize = (start + written).min(cells.len());
            if let Some(slot) = row_hashes.get_mut(row) {
                *slot = hash_terminal_row(&cells[start..end]);
            }
        }
    }

    /// Returns total number of character cells in the grid.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Total cell count (`cols * rows`).
    #[must_use]
    pub fn total_cells(&self) -> usize {
        self.get_cells().len()
    }

    /// Returns the flat vector index for `(col, row)` if within grid bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid reference.
    /// - `u16` - Zero-based column coordinate.
    /// - `u16` - Zero-based row coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Linear cell index if in bounds.
    #[must_use]
    fn cell_index(&self, col: u16, row: u16) -> Option<usize> {
        let cols: u16 = self.get_cols();
        let rows: u16 = self.get_rows();
        if col >= cols || row >= rows {
            return None;
        }
        Some((row as usize) * (cols as usize) + (col as usize))
    }

    /// Marks `row` as modified up to exclusive column `written_end` for incremental clear, hash, and diff scans.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Zero-based row coordinate.
    /// - `u16` - Exclusive rightmost column mutated on `row`.
    /// - `bool` - Whether a double-width cell was written on `row`.
    fn mark_row_written(&mut self, row: u16, written_end: u16, wrote_wide: bool) {
        let row_idx: usize = row as usize;
        let Self {
            dirty_rows,
            row_written_cols,
            row_has_wide,
            ..
        } = self;
        if let Some(flag) = dirty_rows.get_mut(row_idx) {
            *flag = true;
        }
        if let Some(end_col) = row_written_cols.get_mut(row_idx)
            && written_end > *end_col
        {
            *end_col = written_end;
        }
        if wrote_wide && let Some(wide_flag) = row_has_wide.get_mut(row_idx) {
            *wide_flag = true;
        }
    }

    /// Marks `row` as modified for incremental hash recomputation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Zero-based row coordinate.
    fn mark_row_dirty(&mut self, row: u16) {
        if let Some(flag) = self.get_mut_dirty_rows().get_mut(row as usize) {
            *flag = true;
        }
    }

    /// Reads the `TerminalCell` stored at `(col, row)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid reference.
    /// - `u16` - Zero-based column coordinate.
    /// - `u16` - Zero-based row coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<TerminalCell>` - Cell copy if within bounds.
    #[must_use]
    pub fn cell(&self, col: u16, row: u16) -> Option<TerminalCell> {
        let idx: usize = self.cell_index(col, row)?;
        self.get_cells().get(idx).copied()
    }

    /// Clears both cells of any wide-character pair occupying `(col, row)` before overwriting that coordinate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Zero-based column coordinate.
    /// - `u16` - Zero-based row coordinate.
    fn clear_wide_conflict(&mut self, col: u16, row: u16) {
        let Some(existing) = self.cell(col, row) else {
            return;
        };
        if existing.is_continuation() && col > 0 {
            if let Some(lead_idx) = self.cell_index(col - 1, row)
                && let Some(slot) = self.get_mut_cells().get_mut(lead_idx)
            {
                *slot = TerminalCell::blank();
            }
            if let Some(cur_idx) = self.cell_index(col, row)
                && let Some(slot) = self.get_mut_cells().get_mut(cur_idx)
            {
                *slot = TerminalCell::blank();
            }
            self.mark_row_dirty(row);
        } else if existing.is_wide_lead() {
            if let Some(trail_idx) = self.cell_index(col.saturating_add(1), row)
                && let Some(slot) = self.get_mut_cells().get_mut(trail_idx)
            {
                *slot = TerminalCell::blank();
            }
            if let Some(cur_idx) = self.cell_index(col, row)
                && let Some(slot) = self.get_mut_cells().get_mut(cur_idx)
            {
                *slot = TerminalCell::blank();
            }
            self.mark_row_dirty(row);
        }
    }

    /// Writes a single narrow or wide `TerminalCell` at `(col, row)`, cleanly clearing overwritten wide neighbors and clipping cleanly at the right edge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Zero-based column coordinate.
    /// - `u16` - Zero-based row coordinate.
    /// - `TerminalCell` - Cell value to write.
    ///
    /// # Returns
    ///
    /// - `u16` - Number of columns consumed (`0`, `1`, or `2`).
    pub fn put_cell(&mut self, col: u16, row: u16, cell: TerminalCell) -> u16 {
        let cols: u16 = self.get_cols();
        let rows: u16 = self.get_rows();
        if col >= cols || row >= rows || cell.is_continuation() {
            return 0;
        }
        if cell.is_wide_lead() {
            if col.saturating_add(1) >= cols {
                self.clear_wide_conflict(col, row);
                if let Some(idx) = self.cell_index(col, row)
                    && let Some(slot) = self.get_mut_cells().get_mut(idx)
                {
                    *slot = TerminalCell::blank();
                }
                self.mark_row_written(row, col.saturating_add(1), false);
                return 0;
            }
            self.clear_wide_conflict(col, row);
            self.clear_wide_conflict(col + 1, row);
            if let Some(lead_idx) = self.cell_index(col, row)
                && let Some(slot) = self.get_mut_cells().get_mut(lead_idx)
            {
                *slot = cell;
            }
            if let Some(trail_idx) = self.cell_index(col + 1, row)
                && let Some(slot) = self.get_mut_cells().get_mut(trail_idx)
            {
                *slot = TerminalCell::continuation(
                    cell.fg_color(),
                    cell.bg_color(),
                    cell.get_bold(),
                    cell.get_reverse(),
                    cell.get_underline(),
                );
            }
            self.mark_row_written(row, col.saturating_add(2), true);
            return 2;
        }
        self.clear_wide_conflict(col, row);
        if let Some(idx) = self.cell_index(col, row)
            && let Some(slot) = self.get_mut_cells().get_mut(idx)
        {
            *slot = cell;
        }
        self.mark_row_written(row, col.saturating_add(1), false);
        1
    }

    /// Writes a printable ASCII slice directly into `row` starting at `col`, avoiding grapheme segmentation while preserving wide-character cleanup.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Starting zero-based column coordinate.
    /// - `u16` - Target zero-based row coordinate.
    /// - `&[u8]` - Printable ASCII byte slice (`0x20..=0x7E`, already truncated to fit row width).
    /// - `TerminalCell` - Style template supplying colors and SGR emphasis flags.
    ///
    /// # Returns
    ///
    /// - `u16` - Number of columns written.
    fn write_printable_ascii_run(
        &mut self,
        col: u16,
        row: u16,
        bytes: &[u8],
        style_cell: TerminalCell,
    ) -> u16 {
        let cols: usize = self.get_cols() as usize;
        let rows: usize = self.get_rows() as usize;
        let col_usize: usize = col as usize;
        let row_usize: usize = row as usize;
        if col_usize >= cols || row_usize >= rows || bytes.is_empty() {
            return 0;
        }
        let write_len: usize = bytes.len().min(cols - col_usize);
        let row_start: usize = row_usize * cols;
        let mut base: TerminalCell = TerminalCell::styled(
            ' ',
            1,
            style_cell.fg_color(),
            style_cell.bg_color(),
            style_cell.get_bold(),
            style_cell.get_reverse(),
            style_cell.get_underline(),
        );
        let Self {
            cells,
            dirty_rows,
            row_written_cols,
            row_has_wide,
            ..
        } = self;
        let row_slice: &mut [TerminalCell] = &mut cells[row_start..(row_start + cols)];
        let has_wide: bool = row_has_wide.get(row_usize).copied().unwrap_or(true);
        if has_wide {
            for (offset, byte) in bytes[..write_len].iter().copied().enumerate() {
                let idx: usize = col_usize + offset;
                let existing_w: u8 = row_slice[idx].get_width();
                if existing_w == 0 && idx > 0 {
                    row_slice[idx - 1] = TerminalCell::blank();
                } else if existing_w == 2 && idx + 1 < cols {
                    row_slice[idx + 1] = TerminalCell::blank();
                }
                base.set_ch(byte as char);
                row_slice[idx] = base;
            }
        } else {
            let dst_slice: &mut [TerminalCell] = &mut row_slice[col_usize..(col_usize + write_len)];
            for (dst, byte) in dst_slice.iter_mut().zip(bytes[..write_len].iter().copied()) {
                base.set_ch(byte as char);
                *dst = base;
            }
        }
        if let Some(flag) = dirty_rows.get_mut(row_usize) {
            *flag = true;
        }
        let end_col: u16 = (col_usize + write_len) as u16;
        if let Some(written) = row_written_cols.get_mut(row_usize)
            && end_col > *written
        {
            *written = end_col;
        }
        write_len as u16
    }

    /// Writes UTF-8 `text` onto `row` starting at `col` within `max_cols`, preserving Extended Grapheme Clusters (CJK wide glyphs, combining marks, ZWJ emoji) and clean right-edge truncation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Starting zero-based column coordinate.
    /// - `u16` - Target zero-based row coordinate.
    /// - `u16` - Maximum display columns allowed for this write.
    /// - `&str` - UTF-8 text slice to write.
    /// - `TerminalCell` - Style template supplying foreground, background, bold, reverse, and underline flags.
    ///
    /// # Returns
    ///
    /// - `u16` - Total display columns written.
    pub fn write_styled_text(
        &mut self,
        col: u16,
        row: u16,
        max_cols: u16,
        text: &str,
        style_cell: TerminalCell,
    ) -> u16 {
        let cols: u16 = self.get_cols();
        let rows: u16 = self.get_rows();
        if col >= cols || row >= rows || max_cols == 0 {
            return 0;
        }
        let limit: u16 = max_cols.min(cols.saturating_sub(col));
        let raw_bytes: &[u8] = text.as_bytes();
        let check_len: usize = raw_bytes.len().min(limit as usize);
        if text.is_ascii()
            && raw_bytes[..check_len]
                .iter()
                .all(|blue_val: &u8| (0x20..=0x7E).contains(blue_val))
        {
            return self.write_printable_ascii_run(col, row, &raw_bytes[..check_len], style_cell);
        }
        let mut used: u16 = 0;
        let mut rest: &str = text;
        while let Some((cluster, next_rest)) = next_grapheme_cluster(rest) {
            rest = next_rest;
            if cluster.starts_with('\n') || cluster.starts_with('\r') {
                break;
            }
            let width: u8 = grapheme_display_width(cluster);
            if width == 0 {
                continue;
            }
            let w_u16: u16 = width as u16;
            if used.saturating_add(w_u16) > limit {
                break;
            }
            let cell: TerminalCell = TerminalCell::from_grapheme(cluster, width, style_cell);
            let consumed: u16 = self.put_cell(col + used, row, cell);
            if consumed == 0 {
                break;
            }
            used = used.saturating_add(consumed);
        }
        used
    }

    /// Writes UTF-8 `text` onto `row` starting at `col` using default terminal style within `max_cols`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Starting zero-based column coordinate.
    /// - `u16` - Target zero-based row coordinate.
    /// - `u16` - Maximum display columns allowed.
    /// - `&str` - UTF-8 text slice to write.
    ///
    /// # Returns
    ///
    /// - `u16` - Total display columns written.
    pub fn write_text(&mut self, col: u16, row: u16, max_cols: u16, text: &str) -> u16 {
        self.write_styled_text(col, row, max_cols, text, TerminalCell::blank())
    }

    /// Draws a Unicode box-drawing border frame covering `[x, x + w) x [y, y + h)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable grid.
    /// - `u16` - Left column coordinate.
    /// - `u16` - Top row coordinate.
    /// - `u16` - Box width in columns.
    /// - `u16` - Box height in rows.
    /// - `TerminalCell` - Style template supplying foreground, background, bold, and reverse flags.
    pub fn draw_box(
        &mut self,
        pos_x: u16,
        pos_y: u16,
        width_val: u16,
        height_val: u16,
        style_cell: TerminalCell,
    ) {
        if width_val < 2 || height_val < 2 {
            return;
        }
        let right: u16 = pos_x.saturating_add(width_val - 1);
        let bottom: u16 = pos_y.saturating_add(height_val - 1);
        let fg: Option<Color> = style_cell.fg_color();
        let bg: Option<Color> = style_cell.bg_color();
        let bold: bool = style_cell.get_bold();
        let rev: bool = style_cell.get_reverse();
        let ul: bool = style_cell.get_underline();
        let _: u16 = self.put_cell(
            pos_x,
            pos_y,
            TerminalCell::styled(TERMINAL_BOX_TOP_LEFT, 1, fg, bg, bold, rev, ul),
        );
        let _: u16 = self.put_cell(
            right,
            pos_y,
            TerminalCell::styled(TERMINAL_BOX_TOP_RIGHT, 1, fg, bg, bold, rev, ul),
        );
        let _: u16 = self.put_cell(
            pos_x,
            bottom,
            TerminalCell::styled(TERMINAL_BOX_BOTTOM_LEFT, 1, fg, bg, bold, rev, ul),
        );
        let _: u16 = self.put_cell(
            right,
            bottom,
            TerminalCell::styled(TERMINAL_BOX_BOTTOM_RIGHT, 1, fg, bg, bold, rev, ul),
        );
        let horiz: TerminalCell =
            TerminalCell::styled(TERMINAL_BOX_HORIZONTAL, 1, fg, bg, bold, rev, ul);
        let mut cx: u16 = pos_x + 1;
        while cx < right {
            let _: u16 = self.put_cell(cx, pos_y, horiz);
            let _: u16 = self.put_cell(cx, bottom, horiz);
            cx += 1;
        }
        let vert: TerminalCell =
            TerminalCell::styled(TERMINAL_BOX_VERTICAL, 1, fg, bg, bold, rev, ul);
        let mut cy: u16 = pos_y + 1;
        while cy < bottom {
            let _: u16 = self.put_cell(pos_x, cy, vert);
            let _: u16 = self.put_cell(right, cy, vert);
            cy += 1;
        }
    }

    /// Serializes the grid into clean UTF-8 lines with full Extended Grapheme Clusters and zero ANSI escape sequences for piped CLI stdout.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid reference.
    ///
    /// # Returns
    ///
    /// - `String` - Plain-text UTF-8 representation trimmed of trailing whitespace per line and trailing blank lines.
    #[must_use]
    pub fn to_plain_text(&self) -> String {
        let cols: usize = self.get_cols() as usize;
        let rows: usize = self.get_rows() as usize;
        let cells: &[TerminalCell] = self.get_cells().as_slice();
        let mut lines: Vec<String> = Vec::with_capacity(rows);
        for row in 0..rows {
            let start: usize = row * cols;
            let end: usize = (start + cols).min(cells.len());
            let mut line: String = String::with_capacity(cols);
            for cell in &cells[start..end] {
                if cell.is_continuation() {
                    continue;
                }
                cell.push_grapheme_to(&mut line);
            }
            let trimmed_len: usize = line.trim_end().len();
            line.truncate(trimmed_len);
            lines.push(line);
        }
        while let Some(last) = lines.last() {
            if last.is_empty() {
                let _: Option<String> = lines.pop();
            } else {
                break;
            }
        }
        lines.join("\n")
    }
}

/// Session lifecycle entry and idempotent ANSI state restoration for `TerminalSessionGuard`.
impl TerminalSessionGuard {
    /// Builds the escape sequence required to enter the configured interactive terminal modes.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to enter the alternate screen buffer.
    /// - `bool` - Whether to hide the terminal cursor.
    /// - `bool` - Whether to enable raw bracketed input mode.
    ///
    /// # Returns
    ///
    /// - `String` - Concatenated ANSI enter sequence.
    #[must_use]
    pub fn build_enter_sequence(alt_screen: bool, cursor_hidden: bool, raw_mode: bool) -> String {
        let mut out: String = String::new();
        if alt_screen {
            out.push_str(ANSI_ENTER_ALT_SCREEN);
        }
        if cursor_hidden {
            out.push_str(ANSI_HIDE_CURSOR);
        }
        if raw_mode {
            out.push_str(ANSI_ENTER_RAW_MODES);
        }
        out
    }

    /// Builds the escape sequence required to cleanly restore terminal state upon exit or unwind.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether alternate screen mode was entered.
    /// - `bool` - Whether cursor visibility was hidden.
    /// - `bool` - Whether raw input modes were enabled.
    ///
    /// # Returns
    ///
    /// - `String` - Concatenated ANSI restoration sequence.
    #[must_use]
    pub fn build_restore_sequence(alt_screen: bool, cursor_hidden: bool, raw_mode: bool) -> String {
        let mut out: String = String::from(ANSI_RESET_STYLE);
        if raw_mode {
            out.push_str(ANSI_LEAVE_RAW_MODES);
        }
        if cursor_hidden {
            out.push_str(ANSI_SHOW_CURSOR);
        }
        if alt_screen {
            out.push_str(ANSI_LEAVE_ALT_SCREEN);
        }
        out
    }

    /// Enters an interactive terminal session writing enter/restore sequences to an optional capture buffer.
    ///
    /// # Arguments
    ///
    /// - `bool` - Enter alternate screen buffer.
    /// - `bool` - Hide terminal cursor.
    /// - `bool` - Enable raw input tracking modes.
    /// - `Option<Rc<RefCell<String>>>` - Optional capture buffer for deterministic testing or virtual PTYs.
    ///
    /// # Returns
    ///
    /// - `Self` - Active RAII session guard.
    #[must_use]
    pub fn enter_captured(
        alt_screen: bool,
        cursor_hidden: bool,
        raw_mode: bool,
        sink: Option<Rc<RefCell<String>>>,
    ) -> Self {
        let enter_seq: String = Self::build_enter_sequence(alt_screen, cursor_hidden, raw_mode);
        if let Some(buf) = sink.as_ref()
            && let Ok(mut guard) = buf.try_borrow_mut()
        {
            guard.push_str(&enter_seq);
        }
        Self {
            alt_screen,
            cursor_hidden,
            raw_mode,
            restored: false,
            write_to_stdout: false,
            sink,
        }
    }

    /// Enters an interactive terminal session flushing enter and restore sequences directly to stdout on native targets.
    ///
    /// # Arguments
    ///
    /// - `bool` - Enter alternate screen buffer.
    /// - `bool` - Hide terminal cursor.
    /// - `bool` - Enable raw input tracking modes.
    ///
    /// # Returns
    ///
    /// - `Self` - Active RAII session guard bound to stdout.
    #[must_use]
    pub fn enter_stdout(alt_screen: bool, cursor_hidden: bool, raw_mode: bool) -> Self {
        let enter_seq: String = Self::build_enter_sequence(alt_screen, cursor_hidden, raw_mode);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut stdout: io::Stdout = io::stdout();
            let _: io::Result<()> = stdout.write_all(enter_seq.as_bytes());
            let _: io::Result<()> = stdout.flush();
        }
        #[cfg(target_arch = "wasm32")]
        let _: &String = &enter_seq;
        Self {
            alt_screen,
            cursor_hidden,
            raw_mode,
            restored: false,
            write_to_stdout: true,
            sink: None,
        }
    }

    /// Restores terminal state immediately if not already restored and returns the emitted ANSI sequence.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable session guard.
    ///
    /// # Returns
    ///
    /// - `String` - Restoration escape sequence emitted (empty if already restored).
    pub fn restore_now(&mut self) -> String {
        if self.get_restored() {
            return String::new();
        }
        self.set_restored(true);
        let seq: String = Self::build_restore_sequence(
            self.get_alt_screen(),
            self.get_cursor_hidden(),
            self.get_raw_mode(),
        );
        let write_stdout: bool = self.get_write_to_stdout();
        let Self { sink, .. } = self;
        if let Some(buf) = sink.as_ref()
            && let Ok(mut guard) = buf.try_borrow_mut()
        {
            guard.push_str(&seq);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if write_stdout {
            let mut stdout: io::Stdout = io::stdout();
            let _: io::Result<()> = stdout.write_all(seq.as_bytes());
            let _: io::Result<()> = stdout.flush();
        }
        #[cfg(target_arch = "wasm32")]
        let _: bool = write_stdout;
        seq
    }
}

/// Guaranteed RAII restoration of cursor, raw mode, and alternate screen on normal exit or panic unwind.
impl Drop for TerminalSessionGuard {
    /// Restores terminal modes automatically when the guard leaves scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable session guard being dropped.
    fn drop(&mut self) {
        let _: String = self.restore_now();
    }
}

/// Default `TerminalRenderer` enabling DEC Mode 2026 synchronized frame updates for flicker-free differential TUI presentation.
impl Default for TerminalRenderer {
    /// Creates a fresh `TerminalRenderer` with DEC Mode 2026 synchronized output enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized terminal renderer.
    fn default() -> Self {
        Self {
            previous: TerminalCellGrid::default(),
            previous_valid: false,
            current: TerminalCellGrid::default(),
            last_fingerprint: None,
            tracked_scroll_nodes: Vec::new(),
            ansi_scratch: String::new(),
            last_cols: 0,
            last_rows: 0,
            frames_rendered: 0,
            skipped_idle_frames: 0,
            last_projected_rows: 0,
            sync_output_mode: true,
            exit_requested: false,
            last_input_at: None,
            total_bytes_written: 0,
            backpressure_events: 0,
            batched_flush_count: 0,
            last_telemetry: TerminalNonGpuTelemetry::default(),
        }
    }
}

/// Double-buffered semantic scene projection, zero-work idle short-circuit, virtualized scroll projection, and coalesced ANSI diff encoding for `TerminalRenderer`.
impl TerminalRenderer {
    /// Creates a fresh `TerminalRenderer` with explicit DEC Mode 2026 synchronized output toggle.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether DEC Mode 2026 begin/end sequences wrap non-empty interactive frames.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured terminal renderer.
    #[must_use]
    pub fn with_sync_output(enabled: bool) -> Self {
        let mut renderer: Self = Self::default();
        renderer.set_sync_output_mode(enabled);
        renderer
    }

    /// Returns `true` when the persistent previous-frame back buffer has been allocated and holds a committed interactive frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal renderer reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff a committed previous grid exists (always `false` in `StaticPlainText`-only runs).
    #[must_use]
    pub fn has_previous_frame(&self) -> bool {
        self.get_previous_valid() && !self.get_previous().get_cells().is_empty()
    }

    /// Returns the last committed frame fingerprint used for O(1) idle short-circuiting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal renderer reference.
    ///
    /// # Returns
    ///
    /// - `Option<TerminalFrameFingerprint>` - Cached frame fingerprint if valid.
    #[must_use]
    pub const fn last_fingerprint(&self) -> Option<TerminalFrameFingerprint> {
        let Self {
            last_fingerprint, ..
        } = *self;
        last_fingerprint
    }

    /// Marks the previous-frame back buffer invalid without deallocating its storage, forcing a clean full synchronization on the next interactive render.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    pub fn invalidate(&mut self) {
        self.set_previous_valid(false);
        let Self {
            last_fingerprint, ..
        } = self;
        *last_fingerprint = None;
    }

    /// Computes an O(1) (plus O(#scroll_views)) frame fingerprint capturing scene revision, focus, caret blink, input caret offset, scroll offsets, viewport dimensions, and mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal renderer reference.
    /// - `&SceneTree` - Retained UI scene tree.
    /// - `u16` - Clamped terminal column count.
    /// - `u16` - Clamped terminal row count.
    /// - `TerminalRenderMode` - Active render mode.
    ///
    /// # Returns
    ///
    /// - `TerminalFrameFingerprint` - Frame fingerprint for idle detection.
    #[must_use]
    fn compute_fingerprint(
        &self,
        tree: &SceneTree,
        cols: u16,
        rows: u16,
        mode: TerminalRenderMode,
    ) -> TerminalFrameFingerprint {
        let focused: Option<NodeId> = tree.get_focus().focused_node();
        let focused_caret_offset: usize = focused
            .and_then(|id: NodeId| tree.get_node(id))
            .map(|node: &SceneNode| match node.get_kind() {
                NodeKind::Input(input_state) => input_state.get_caret(),
                _ => 0,
            })
            .unwrap_or(0);
        let mut scroll_hash: u64 = TERMINAL_FNV_OFFSET_BASIS;
        for scroll_id in self.get_tracked_scroll_nodes().iter().copied() {
            if let Some(node) = tree.get_node(scroll_id) {
                let off: Point = node.get_layout_box().get_scroll_offset();
                scroll_hash = fnv1a_mix_u64(scroll_hash, off.get_x().to_bits() as u64);
                scroll_hash = fnv1a_mix_u64(scroll_hash, off.get_y().to_bits() as u64);
            }
        }
        TerminalFrameFingerprint {
            scene_revision: tree.get_revision(),
            focused,
            caret_visible: tree.get_caret_visible(),
            focused_caret_offset,
            scroll_hash,
            cols,
            rows,
            mode,
        }
    }

    /// Projects `tree` into a `cols x rows` character grid and returns either coalesced ANSI TUI diffs (committing via zero-clone double-buffer `swap`) or zero-ANSI static plain text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained UI scene tree to project.
    /// - `u16` - Terminal viewport width in columns.
    /// - `u16` - Terminal viewport height in rows.
    /// - `TerminalRenderMode` - Interactive TUI diff mode or static plain-text CLI mode.
    ///
    /// # Returns
    ///
    /// - `(String, TerminalDiffStats)` - Rendered UTF-8 terminal payload and cell-diff telemetry.
    pub fn render_tree(
        &mut self,
        tree: &SceneTree,
        cols: u16,
        rows: u16,
        mode: TerminalRenderMode,
    ) -> (String, TerminalDiffStats) {
        let clamped_cols: u16 = cols.max(TERMINAL_MIN_COLS);
        let clamped_rows: u16 = rows.max(TERMINAL_MIN_ROWS);
        let total_cells: usize = (clamped_cols as usize).saturating_mul(clamped_rows as usize);
        if mode == TerminalRenderMode::InteractiveTui {
            let fp: TerminalFrameFingerprint =
                self.compute_fingerprint(tree, clamped_cols, clamped_rows, mode);
            if self.get_previous_valid() && self.last_fingerprint() == Some(fp) {
                self.set_last_projected_rows(0);
                let next_skipped: u64 = self.get_skipped_idle_frames().saturating_add(1);
                self.set_skipped_idle_frames(next_skipped);
                let next_frames: u64 = self.get_frames_rendered().wrapping_add(1);
                self.set_frames_rendered(next_frames);
                return (
                    String::new(),
                    TerminalDiffStats::new(total_cells, 0, 0, true, false),
                );
            }
        }
        let stats: TerminalDiffStats =
            self.project_and_encode_into_scratch(tree, clamped_cols, clamped_rows, mode);
        let output: String = self.get_ansi_scratch().clone();
        self.commit_after_write(tree, clamped_cols, clamped_rows, mode);
        (output, stats)
    }

    /// Projects `tree` into a `cols x rows` character grid and returns a zero-allocation borrowed view of the encoded ANSI or plain-text payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained UI scene tree to project.
    /// - `u16` - Terminal viewport width in columns.
    /// - `u16` - Terminal viewport height in rows.
    /// - `TerminalRenderMode` - Interactive TUI diff mode or static plain-text CLI mode.
    ///
    /// # Returns
    ///
    /// - `(&str, TerminalDiffStats)` - Borrowed UTF-8 terminal payload and cell-diff telemetry.
    pub fn render_tree_borrowed(
        &mut self,
        tree: &SceneTree,
        cols: u16,
        rows: u16,
        mode: TerminalRenderMode,
    ) -> (&str, TerminalDiffStats) {
        let clamped_cols: u16 = cols.max(TERMINAL_MIN_COLS);
        let clamped_rows: u16 = rows.max(TERMINAL_MIN_ROWS);
        let total_cells: usize = (clamped_cols as usize).saturating_mul(clamped_rows as usize);
        if mode == TerminalRenderMode::InteractiveTui {
            let fp: TerminalFrameFingerprint =
                self.compute_fingerprint(tree, clamped_cols, clamped_rows, mode);
            if self.get_previous_valid() && self.last_fingerprint() == Some(fp) {
                self.set_last_projected_rows(0);
                let next_skipped: u64 = self.get_skipped_idle_frames().saturating_add(1);
                self.set_skipped_idle_frames(next_skipped);
                let next_frames: u64 = self.get_frames_rendered().wrapping_add(1);
                self.set_frames_rendered(next_frames);
                self.get_mut_ansi_scratch().clear();
                return (
                    self.get_ansi_scratch().as_str(),
                    TerminalDiffStats::new(total_cells, 0, 0, true, false),
                );
            }
        }
        let stats: TerminalDiffStats =
            self.project_and_encode_into_scratch(tree, clamped_cols, clamped_rows, mode);
        self.commit_after_write(tree, clamped_cols, clamped_rows, mode);
        (self.get_ansi_scratch().as_str(), stats)
    }

    /// Projects `tree`, encodes the batched output into an internal scratch buffer, flushes it in one write call to `writer`, and swaps double-buffer ownership ONLY when writing succeeds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained UI scene tree to project.
    /// - `u16` - Terminal viewport width in columns.
    /// - `u16` - Terminal viewport height in rows.
    /// - `TerminalRenderMode` - Interactive TUI diff mode or static plain-text CLI mode.
    /// - `&mut WriterType` - Output writer receiving the single batched write.
    ///
    /// # Returns
    ///
    /// - `TerminalWriteResult` - Write status, diff stats, and whether double-buffer ownership was swapped.
    pub fn render_tree_to_writer<WriterType>(
        &mut self,
        tree: &SceneTree,
        cols: u16,
        rows: u16,
        mode: TerminalRenderMode,
        writer: &mut WriterType,
    ) -> TerminalWriteResult
    where
        WriterType: Write,
    {
        let clamped_cols: u16 = cols.max(TERMINAL_MIN_COLS);
        let clamped_rows: u16 = rows.max(TERMINAL_MIN_ROWS);
        let total_cells: usize = (clamped_cols as usize).saturating_mul(clamped_rows as usize);
        if mode == TerminalRenderMode::InteractiveTui {
            let fp: TerminalFrameFingerprint =
                self.compute_fingerprint(tree, clamped_cols, clamped_rows, mode);
            if self.get_previous_valid() && self.last_fingerprint() == Some(fp) {
                self.set_last_projected_rows(0);
                let next_skipped: u64 = self.get_skipped_idle_frames().saturating_add(1);
                self.set_skipped_idle_frames(next_skipped);
                let next_frames: u64 = self.get_frames_rendered().wrapping_add(1);
                self.set_frames_rendered(next_frames);
                let telemetry: TerminalNonGpuTelemetry = TerminalNonGpuTelemetry {
                    mode,
                    gpu_routing_opted_out: true,
                    uses_screen_hz: false,
                    input_to_output_ms: None,
                    flush_latency_ms: 0.0,
                    bytes_written: 0,
                    total_bytes_written: self.get_total_bytes_written(),
                    changed_cells: 0,
                    unchanged_frame_skipped: true,
                    backpressure_events: self.get_backpressure_events(),
                    batched_flush_count: self.get_batched_flush_count(),
                };
                self.set_last_telemetry(telemetry);
                return TerminalWriteResult {
                    status: CliWriteStatus::Written,
                    stats: TerminalDiffStats::new(total_cells, 0, 0, true, false),
                    swapped: false,
                    error_message: None,
                    telemetry,
                };
            }
        }
        let stats: TerminalDiffStats =
            self.project_and_encode_into_scratch(tree, clamped_cols, clamped_rows, mode);
        let payload_bytes: &[u8] = self.get_ansi_scratch().as_bytes();
        let mut bytes_written: u64 = 0;
        let mut flush_latency_ms: f64 = 0.0;
        let mut bp_delta: u64 = 0;
        let mut flushed_batch: bool = false;
        if !payload_bytes.is_empty() {
            let flush_start: MonotonicInstant = MonotonicInstant::now();
            match write_all_with_backpressure(writer, payload_bytes) {
                Ok((written, bp_events)) => {
                    flush_latency_ms = flush_start.elapsed_ms();
                    bytes_written = written;
                    bp_delta = bp_events;
                    flushed_batch = true;
                }
                Err((err, written, bp_events)) => {
                    flush_latency_ms = flush_start.elapsed_ms();
                    let status: CliWriteStatus = classify_io_error(&err);
                    let next_total: u64 = self.get_total_bytes_written().saturating_add(written);
                    let next_bp: u64 = self
                        .get_backpressure_events()
                        .saturating_add(bp_events)
                        .saturating_add(1);
                    self.set_total_bytes_written(next_total);
                    self.set_backpressure_events(next_bp);
                    let telemetry: TerminalNonGpuTelemetry = TerminalNonGpuTelemetry {
                        mode,
                        gpu_routing_opted_out: true,
                        uses_screen_hz: false,
                        input_to_output_ms: self.take_input_to_output_ms(),
                        flush_latency_ms,
                        bytes_written: written,
                        total_bytes_written: next_total,
                        changed_cells: stats.get_changed_cells(),
                        unchanged_frame_skipped: false,
                        backpressure_events: next_bp,
                        batched_flush_count: self.get_batched_flush_count(),
                    };
                    self.set_last_telemetry(telemetry);
                    self.invalidate();
                    return TerminalWriteResult {
                        status,
                        stats,
                        swapped: false,
                        error_message: Some(err.to_string()),
                        telemetry,
                    };
                }
            }
        }
        let next_total: u64 = self.get_total_bytes_written().saturating_add(bytes_written);
        let next_bp: u64 = self.get_backpressure_events().saturating_add(bp_delta);
        let next_batches: u64 = self
            .get_batched_flush_count()
            .saturating_add(u64::from(flushed_batch));
        self.set_total_bytes_written(next_total);
        self.set_backpressure_events(next_bp);
        self.set_batched_flush_count(next_batches);
        let input_to_output_ms: Option<f64> = self.take_input_to_output_ms();
        let telemetry: TerminalNonGpuTelemetry = TerminalNonGpuTelemetry {
            mode,
            gpu_routing_opted_out: true,
            uses_screen_hz: false,
            input_to_output_ms,
            flush_latency_ms,
            bytes_written,
            total_bytes_written: next_total,
            changed_cells: stats.get_changed_cells(),
            unchanged_frame_skipped: stats.get_is_idle(),
            backpressure_events: next_bp,
            batched_flush_count: next_batches,
        };
        self.set_last_telemetry(telemetry);
        let swapped: bool = self.commit_after_write(tree, clamped_cols, clamped_rows, mode);
        TerminalWriteResult {
            status: CliWriteStatus::Written,
            stats,
            swapped,
            error_message: None,
            telemetry,
        }
    }

    /// Projects `tree` into `current` and encodes the payload into `ansi_scratch` without mutating `previous`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained UI scene tree.
    /// - `u16` - Clamped terminal columns.
    /// - `u16` - Clamped terminal rows.
    /// - `TerminalRenderMode` - Active render mode.
    ///
    /// # Returns
    ///
    /// - `TerminalDiffStats` - Per-frame cell diff telemetry.
    fn project_and_encode_into_scratch(
        &mut self,
        tree: &SceneTree,
        clamped_cols: u16,
        clamped_rows: u16,
        mode: TerminalRenderMode,
    ) -> TerminalDiffStats {
        self.get_mut_current().reset(clamped_cols, clamped_rows);
        self.get_mut_tracked_scroll_nodes().clear();
        let focused: Option<NodeId> = tree.get_focus().focused_node();
        let mut cursor_y: u16 = 0;
        let root_region: TerminalRegion =
            TerminalRegion::new(0, clamped_cols, clamped_rows, focused);
        self.project_node(tree, tree.get_root(), root_region, &mut cursor_y);
        self.set_last_projected_rows(cursor_y as usize);
        self.get_mut_current().finalize_row_hashes();
        let total_cells: usize = self.get_current().total_cells();
        self.get_mut_ansi_scratch().clear();
        match mode {
            TerminalRenderMode::StaticPlainText => {
                let plain: String = self.get_current().to_plain_text();
                let bytes: usize = plain.len();
                self.get_mut_ansi_scratch().push_str(&plain);
                TerminalDiffStats::new(total_cells, total_cells, bytes, false, true)
            }
            TerminalRenderMode::InteractiveTui => {
                let resized_or_first: bool = !self.get_previous_valid()
                    || self.get_last_cols() != clamped_cols
                    || self.get_last_rows() != clamped_rows
                    || self.get_previous().total_cells() != total_cells;
                if resized_or_first {
                    self.encode_full_frame_into_scratch();
                    let bytes: usize = self.get_ansi_scratch().len();
                    TerminalDiffStats::new(total_cells, total_cells, bytes, false, true)
                } else {
                    self.encode_diff_frame_into_scratch()
                }
            }
        }
    }

    /// Commits double-buffer ownership via zero-clone `swap` after a confirmed interactive write (leaving `previous` untouched in `StaticPlainText` mode).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Rendered scene tree.
    /// - `u16` - Clamped terminal columns.
    /// - `u16` - Clamped terminal rows.
    /// - `TerminalRenderMode` - Active render mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `current` and `previous` were swapped.
    fn commit_after_write(
        &mut self,
        tree: &SceneTree,
        clamped_cols: u16,
        clamped_rows: u16,
        mode: TerminalRenderMode,
    ) -> bool {
        self.set_last_cols(clamped_cols);
        self.set_last_rows(clamped_rows);
        let next_frames: u64 = self.get_frames_rendered().wrapping_add(1);
        self.set_frames_rendered(next_frames);
        if mode == TerminalRenderMode::StaticPlainText {
            self.set_previous_valid(false);
            let Self {
                last_fingerprint, ..
            } = self;
            *last_fingerprint = None;
            return false;
        }
        let fp: TerminalFrameFingerprint =
            self.compute_fingerprint(tree, clamped_cols, clamped_rows, mode);
        let Self {
            previous,
            current,
            previous_valid,
            last_fingerprint,
            ..
        } = self;
        swap(current, previous);
        let target_cells: usize = (clamped_cols as usize).saturating_mul(clamped_rows as usize);
        if current.total_cells() != target_cells {
            current.reset(clamped_cols, clamped_rows);
        }
        *previous_valid = true;
        *last_fingerprint = Some(fp);
        true
    }

    /// Processes a terminal keyboard event (`Tab`, `Shift+Tab`, arrows, `Enter`, `Escape`, `Ctrl+C`) against `tree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&mut SceneTree` - Retained UI scene tree to update focus, scroll, or activation on.
    /// - `KeyEvent` - Normalized keyboard event.
    ///
    /// # Returns
    ///
    /// - `TerminalNavAction` - Resulting focus, scroll, activation, or exit action.
    pub fn handle_key(&mut self, tree: &mut SceneTree, key: KeyEvent) -> TerminalNavAction {
        let code: KeyCode = key.get_code();
        let mods: Modifiers = key.get_modifiers();
        if code == KeyCode::Escape
            || (mods.get_ctrl()
                && matches!(code, KeyCode::Character('c') | KeyCode::Character('C')))
        {
            self.set_exit_requested(true);
            return TerminalNavAction::ExitRequested;
        }
        if code == KeyCode::Tab {
            let focusables: Vec<NodeId> = Self::collect_focusables(tree);
            if focusables.is_empty() {
                return TerminalNavAction::Ignored;
            }
            let current: Option<NodeId> = tree.get_focus().focused_node();
            let next_target: NodeId = match current
                .and_then(|cur: NodeId| focusables.iter().position(|id: &NodeId| *id == cur))
            {
                Some(idx) => {
                    let next_idx: usize = if mods.get_shift() {
                        if idx == 0 {
                            focusables.len() - 1
                        } else {
                            idx - 1
                        }
                    } else {
                        (idx + 1) % focusables.len()
                    };
                    focusables[next_idx]
                }
                None => {
                    if mods.get_shift() {
                        focusables[focusables.len() - 1]
                    } else {
                        focusables[0]
                    }
                }
            };
            let callbacks: Vec<(EventHandler, Event)> = tree.update_focus(Some(next_target));
            for (handler, ui_event) in callbacks.into_iter() {
                if let Ok(mut callback_fn) = handler.try_borrow_mut() {
                    callback_fn(&ui_event);
                }
            }
            return TerminalNavAction::FocusMoved(next_target);
        }
        if code == KeyCode::ArrowDown || code == KeyCode::ArrowUp {
            let delta_rows: i16 = if code == KeyCode::ArrowDown { 1 } else { -1 };
            if let Some(scroll_id) = Self::find_first_scroll_view(tree) {
                let current_y: f32 = tree
                    .get_node(scroll_id)
                    .map(|scene_node: &SceneNode| {
                        scene_node.get_layout_box().get_scroll_offset().get_y()
                    })
                    .unwrap_or(0.0);
                let next_y: f32 =
                    (current_y + (delta_rows as f32) * TERMINAL_SCROLL_STEP_PX).max(0.0);
                tree.set_scroll_offset(scroll_id, Point::new(0.0, next_y));
                return TerminalNavAction::Scrolled(delta_rows);
            }
            return TerminalNavAction::Ignored;
        }
        if code == KeyCode::Enter {
            if let Some(target) = tree.get_focus().focused_node() {
                let click_kind: EventKind = EventKind::Click(Point::default());
                let handler_opt: Option<EventHandler> = tree
                    .get_node(target)
                    .and_then(|node: &SceneNode| node.get_handlers().handler_for(&click_kind));
                if let Some(handler) = handler_opt {
                    let click_ev: Event = Event::new(target, click_kind);
                    let tripper_opt: Option<Rc<ErrorBoundaryTripper>> =
                        if tree.has_error_boundaries() {
                            tree.find_enclosing_error_boundary(target)
                        } else {
                            None
                        };
                    if let Some(tripper) = tripper_opt {
                        let exec_res: Result<(), String> =
                            with_active_error_boundary(tripper.clone(), || {
                                run_isolated(|| {
                                    if let Ok(mut handler_cb) = handler.try_borrow_mut() {
                                        handler_cb(&click_ev);
                                    }
                                })
                            });
                        if let Err(err_msg) = exec_res {
                            if is_scene_borrowed() {
                                queue_pending_paint_fault(tripper, err_msg);
                            } else {
                                tripper.trip(FaultOrigin::UserCallback, err_msg);
                            }
                        }
                    } else if let Ok(mut handler_cb) = handler.try_borrow_mut() {
                        handler_cb(&click_ev);
                    }
                }
                return TerminalNavAction::Activated(target);
            }
            return TerminalNavAction::Ignored;
        }
        TerminalNavAction::Ignored
    }

    /// Collects all visible focusable or clickable node handles in pre-order traversal.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Ordered focus ring candidates.
    #[must_use]
    fn collect_focusables(tree: &SceneTree) -> Vec<NodeId> {
        let mut out: Vec<NodeId> = Vec::new();
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        while let Some(id) = stack.pop() {
            let Some(node) = tree.get_node(id) else {
                continue;
            };
            if node.style_ref().get_layout().get_display() == Display::None
                || node.style_ref().get_paint().get_opacity() <= 0.0
            {
                continue;
            }
            if Self::is_focusable_or_interactive(node) {
                out.push(id);
            }
            for child in tree.children_iter(id).rev() {
                stack.push(child);
            }
        }
        out
    }

    /// Finds the first visible `NodeKind::ScrollView` node in pre-order traversal.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - First visible scroll container handle.
    #[must_use]
    fn find_first_scroll_view(tree: &SceneTree) -> Option<NodeId> {
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        while let Some(id) = stack.pop() {
            let Some(node) = tree.get_node(id) else {
                continue;
            };
            if node.style_ref().get_layout().get_display() == Display::None {
                continue;
            }
            if matches!(node.get_kind(), NodeKind::ScrollView) {
                return Some(id);
            }
            for child in tree.children_iter(id).rev() {
                stack.push(child);
            }
        }
        None
    }

    /// Returns `true` when `node` should participate in terminal focus and clickable affordances.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node is focusable or interactive.
    #[must_use]
    fn is_focusable_or_interactive(node: &SceneNode) -> bool {
        node.get_interaction().get_focusable()
            || matches!(node.get_kind(), NodeKind::Input(_))
            || Self::is_clickable_node(node)
    }

    /// Returns `true` when `node` acts as a clickable button or interactive trigger.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node has click semantics.
    #[must_use]
    fn is_clickable_node(node: &SceneNode) -> bool {
        node.get_handlers()
            .handler_for(&EventKind::Click(Point::default()))
            .is_some()
            || node.style_ref().get_paint().get_cursor() == CursorIcon::Pointer
            || node
                .a11y_props()
                .is_some_and(|alpha_val: A11yProps| alpha_val.get_role() == A11yRole::Button)
    }

    /// Returns `true` when a child node is visible for terminal projection.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree.
    /// - `NodeId` - Candidate node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff node exists, `display != None`, and `opacity > 0.0`.
    #[must_use]
    fn is_node_visible(tree: &SceneTree, node_id: NodeId) -> bool {
        tree.get_node(node_id)
            .is_some_and(|scene_node: &SceneNode| {
                scene_node.style_ref().get_layout().get_display() != Display::None
                    && scene_node.style_ref().get_paint().get_opacity() > 0.0
            })
    }

    /// Collects direct/descendant display label text for a clickable container button.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree.
    /// - `NodeId` - Button container node identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved button caption text.
    #[must_use]
    fn collect_button_label(tree: &SceneTree, node_id: NodeId) -> String {
        let Some(node) = tree.get_node(node_id) else {
            return String::new();
        };
        let mut parts: Vec<String> = Vec::new();
        let mut stack: Vec<NodeId> = tree.children_iter(node_id).rev().collect();
        while let Some(cid) = stack.pop() {
            let Some(child) = tree.get_node(cid) else {
                continue;
            };
            if child.style_ref().get_layout().get_display() == Display::None {
                continue;
            }
            if let NodeKind::Text(text) = child.get_kind() {
                let trimmed: &str = text.trim();
                if !trimmed.is_empty() {
                    parts.push(trimmed.to_string());
                }
            }
            for grand in tree.children_iter(cid).rev() {
                stack.push(grand);
            }
        }
        if !parts.is_empty() {
            return parts.join(" ");
        }
        node.a11y_props()
            .map(|alpha_val: A11yProps| alpha_val.get_label().clone())
            .unwrap_or_default()
    }

    /// Projects a single scene node subtree into the current `TerminalCellGrid` using terminal character coordinates directly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target node handle to project.
    /// - `TerminalRegion` - Active character-grid region and focus context.
    /// - `&mut u16` - Mutable current row cursor advanced as content is laid out.
    fn project_node(
        &mut self,
        tree: &SceneTree,
        node_id: NodeId,
        region: TerminalRegion,
        pos_y: &mut u16,
    ) {
        let pos_x: u16 = region.get_x();
        let avail_w: u16 = region.get_width();
        let max_y: u16 = region.get_max_y();
        let focused: Option<NodeId> = region.get_focused();
        if *pos_y >= max_y || avail_w == 0 {
            return;
        }
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let text_style: TextStyle = style.get_text();
        if layout.get_display() == Display::None || paint.get_opacity() <= 0.0 {
            return;
        }
        let is_focused: bool = focused == Some(node_id) || node.get_interaction().get_focused();
        let is_bold: bool = matches!(
            text_style.get_weight(),
            FontWeight::SemiBold | FontWeight::Bold
        );
        let fg: Option<Color> = Some(text_style.get_color());
        let bg: Option<Color> = paint.background_color();
        let template: TerminalCell = TerminalCell::styled(
            ' ',
            1,
            fg,
            bg,
            is_bold,
            is_focused,
            text_style.get_underline(),
        );
        match node.get_kind() {
            NodeKind::Text(content) => {
                if Self::is_clickable_node(node) {
                    let display_str: String = if is_focused {
                        format!("> [ {content} ]")
                    } else {
                        format!("[ {content} ]")
                    };
                    self.write_wrapped_text(region, pos_y, &display_str, template);
                } else {
                    self.write_wrapped_text(region, pos_y, content.as_str(), template);
                }
            }
            NodeKind::Input(input_state) => {
                let inner: String = if input_state.get_value().is_empty() {
                    input_state.get_placeholder().clone()
                } else if input_state.get_password() {
                    let count: usize = input_state.get_value().chars().count();
                    "*".repeat(count)
                } else {
                    input_state.get_value().clone()
                };
                let formatted: String = if is_focused {
                    if tree.get_caret_visible() {
                        format!("> [ {inner}| ]")
                    } else {
                        format!("> [ {inner}  ]")
                    }
                } else {
                    format!("[ {inner} ]")
                };
                let _: u16 = self
                    .get_mut_current()
                    .write_styled_text(pos_x, *pos_y, avail_w, &formatted, template);
                *pos_y = pos_y.saturating_add(1);
            }
            NodeKind::Image(img) => {
                let alt: String = node
                    .a11y_props()
                    .map(|alpha_val: A11yProps| alpha_val.get_label().clone())
                    .filter(|text_value: &String| !text_value.is_empty())
                    .map(|label_str: String| {
                        format!("{TERMINAL_IMAGE_FALLBACK_PREFIX}{label_str}]")
                    })
                    .unwrap_or_else(|| {
                        format!(
                            "{TERMINAL_IMAGE_DIM_PREFIX}{}x{}]",
                            img.get_width(),
                            img.get_height()
                        )
                    });
                let _: u16 = self
                    .get_mut_current()
                    .write_styled_text(pos_x, *pos_y, avail_w, &alt, template);
                *pos_y = pos_y.saturating_add(1);
            }
            NodeKind::Canvas(_) => {
                let alt: String = node
                    .a11y_props()
                    .map(|first_val: A11yProps| first_val.get_label().clone())
                    .filter(|content_text: &String| !content_text.is_empty())
                    .map(|label_text: String| {
                        format!("{TERMINAL_CANVAS_FALLBACK_PREFIX}{label_text}]")
                    })
                    .unwrap_or_else(|| TERMINAL_CANVAS_FALLBACK.to_string());
                let _: u16 = self
                    .get_mut_current()
                    .write_styled_text(pos_x, *pos_y, avail_w, &alt, template);
                *pos_y = pos_y.saturating_add(1);
            }
            NodeKind::Fragment => {
                for child_id in tree.children_iter(node_id) {
                    if *pos_y >= max_y {
                        break;
                    }
                    self.project_node(tree, child_id, region, pos_y);
                }
            }
            NodeKind::ScrollView => {
                self.project_scroll_view(tree, node_id, region, pos_y);
            }
            NodeKind::View | NodeKind::Portal => {
                let is_root: bool = node_id == tree.get_root();
                if !is_root && Self::is_clickable_node(node) {
                    let caption: String = Self::collect_button_label(tree, node_id);
                    if !caption.is_empty() {
                        let formatted: String = if is_focused {
                            format!("> [ {caption} ]")
                        } else {
                            format!("[ {caption} ]")
                        };
                        let _: u16 = self
                            .get_mut_current()
                            .write_styled_text(pos_x, *pos_y, avail_w, &formatted, template);
                        *pos_y = pos_y.saturating_add(1);
                        return;
                    }
                }
                let has_border: bool = !is_root
                    && (paint.get_border().get_width() > 0.0
                        || matches!(node.get_kind(), NodeKind::Portal))
                    && avail_w >= 4
                    && max_y.saturating_sub(*pos_y) >= 3;
                if has_border {
                    let top_y: u16 = *pos_y;
                    let inner_region: TerminalRegion = TerminalRegion::new(
                        pos_x.saturating_add(1),
                        avail_w.saturating_sub(2),
                        max_y.saturating_sub(1),
                        focused,
                    );
                    let mut child_y: u16 = top_y.saturating_add(1);
                    self.project_children_flow(tree, node_id, node, inner_region, &mut child_y);
                    let box_h: u16 = child_y
                        .saturating_sub(top_y)
                        .saturating_add(1)
                        .max(3)
                        .min(max_y.saturating_sub(top_y));
                    let border_cell: TerminalCell = TerminalCell::styled(
                        ' ',
                        1,
                        Some(paint.get_border().get_color()),
                        bg,
                        false,
                        is_focused,
                        false,
                    );
                    self.get_mut_current()
                        .draw_box(pos_x, top_y, avail_w, box_h, border_cell);
                    *pos_y = top_y.saturating_add(box_h);
                } else {
                    self.project_children_flow(tree, node_id, node, region, pos_y);
                }
            }
        }
    }

    /// Projects children of a container respecting row, column, and grid directions directly in character columns.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Container scene node handle.
    /// - `&SceneNode` - Container scene node.
    /// - `TerminalRegion` - Active character-grid region and focus context.
    /// - `&mut u16` - Mutable current row cursor.
    fn project_children_flow(
        &mut self,
        tree: &SceneTree,
        node_id: NodeId,
        node: &SceneNode,
        region: TerminalRegion,
        pos_y: &mut u16,
    ) {
        let pos_x: u16 = region.get_x();
        let avail_w: u16 = region.get_width();
        let max_y: u16 = region.get_max_y();
        let focused: Option<NodeId> = region.get_focused();
        let layout: LayoutStyle = node.style_ref().get_layout();
        let is_row: bool = matches!(
            layout.get_flex_direction(),
            FlexDirection::Row | FlexDirection::RowReverse
        ) && layout.get_display() == Display::Flex;
        if is_row {
            let visible_count: usize = tree
                .children_iter(node_id)
                .filter(|cid: &NodeId| Self::is_node_visible(tree, *cid))
                .count();
            if visible_count > 1 && avail_w >= (visible_count as u16).saturating_mul(2) {
                let count: u16 = visible_count as u16;
                let total_gaps: u16 = count.saturating_sub(1).saturating_mul(TERMINAL_ROW_GAP);
                let slot_w: u16 = avail_w.saturating_sub(total_gaps) / count;
                if slot_w >= 2 {
                    let row_start_y: u16 = *pos_y;
                    let mut max_child_end: u16 = row_start_y;
                    let mut visible_idx: usize = 0;
                    for child_id in tree.children_iter(node_id) {
                        if !Self::is_node_visible(tree, child_id) {
                            continue;
                        }
                        let cx: u16 =
                            pos_x.saturating_add((visible_idx as u16).saturating_mul(slot_w + 1));
                        let rem_w: u16 = avail_w.saturating_sub(cx.saturating_sub(pos_x));
                        let col_w: u16 = if visible_idx + 1 == visible_count {
                            rem_w
                        } else {
                            slot_w.min(rem_w)
                        };
                        let mut cy: u16 = row_start_y;
                        let child_region: TerminalRegion =
                            TerminalRegion::new(cx, col_w, max_y, focused);
                        self.project_node(tree, child_id, child_region, &mut cy);
                        if cy > max_child_end {
                            max_child_end = cy;
                        }
                        visible_idx += 1;
                    }
                    *pos_y = max_child_end;
                    return;
                }
            }
        }
        for child_id in tree.children_iter(node_id) {
            if *pos_y >= max_y {
                break;
            }
            if Self::is_node_visible(tree, child_id) {
                self.project_node(tree, child_id, region, pos_y);
            }
        }
    }

    /// Projects a `NodeKind::ScrollView` container with zero-allocation visible-range virtualization and a Unicode scrollbar rail.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Scroll container node handle.
    /// - `TerminalRegion` - Active character-grid region and focus context.
    /// - `&mut u16` - Mutable current row cursor.
    fn project_scroll_view(
        &mut self,
        tree: &SceneTree,
        node_id: NodeId,
        region: TerminalRegion,
        pos_y: &mut u16,
    ) {
        self.get_mut_tracked_scroll_nodes().push(node_id);
        let pos_x: u16 = region.get_x();
        let avail_w: u16 = region.get_width();
        let max_y: u16 = region.get_max_y();
        let focused: Option<NodeId> = region.get_focused();
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let total_visible: usize = tree
            .children_iter(node_id)
            .filter(|cid: &NodeId| Self::is_node_visible(tree, *cid))
            .count();
        let avail_h: u16 = max_y.saturating_sub(*pos_y);
        if avail_h == 0 || total_visible == 0 {
            return;
        }
        let scroll_y: f32 = node.get_layout_box().get_scroll_offset().get_y().max(0.0);
        let skip_items: usize = ((scroll_y / TERMINAL_SCROLL_STEP_PX).floor() as usize)
            .min(total_visible.saturating_sub(1));
        let needs_rail: bool = total_visible > (avail_h as usize) && avail_w >= 3;
        let inner_w: u16 = if needs_rail {
            avail_w.saturating_sub(1)
        } else {
            avail_w
        };
        let child_region: TerminalRegion = TerminalRegion::new(pos_x, inner_w, max_y, focused);
        let start_y: u16 = *pos_y;
        let mut seen_visible: usize = 0;
        for child_id in tree.children_iter(node_id) {
            if !Self::is_node_visible(tree, child_id) {
                continue;
            }
            if seen_visible < skip_items {
                seen_visible += 1;
                continue;
            }
            if *pos_y >= max_y {
                break;
            }
            self.project_node(tree, child_id, child_region, pos_y);
            seen_visible += 1;
        }
        if needs_rail {
            let rail_x: u16 = pos_x.saturating_add(inner_w);
            let total_items: usize = total_visible.max(1);
            let thumb_offset: u16 = ((skip_items * (avail_h as usize)) / total_items)
                .min((avail_h - 1) as usize) as u16;
            for offset in 0..avail_h {
                let glyph: char = if offset == thumb_offset {
                    TERMINAL_SCROLL_THUMB
                } else {
                    TERMINAL_SCROLL_TRACK
                };
                let _: u16 = self.get_mut_current().put_cell(
                    rail_x,
                    start_y.saturating_add(offset),
                    TerminalCell::styled(glyph, 1, None, None, false, false, false),
                );
            }
        }
    }

    /// Writes `text` wrapped across consecutive terminal rows within `region` by Extended Grapheme Clusters without breaking CJK wide glyphs or ZWJ emoji sequences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    /// - `TerminalRegion` - Active character-grid region.
    /// - `&mut u16` - Mutable current row cursor.
    /// - `&str` - UTF-8 text to wrap.
    /// - `TerminalCell` - Style template cell.
    fn write_wrapped_text(
        &mut self,
        region: TerminalRegion,
        pos_y: &mut u16,
        text: &str,
        template: TerminalCell,
    ) {
        let pos_x: u16 = region.get_x();
        let avail_w: u16 = region.get_width();
        let max_y: u16 = region.get_max_y();
        if *pos_y >= max_y || avail_w == 0 {
            return;
        }
        let mut wrote_any_line: bool = false;
        for raw_line in text.split('\n') {
            if *pos_y >= max_y {
                break;
            }
            if raw_line.is_empty() {
                *pos_y = pos_y.saturating_add(1);
                wrote_any_line = true;
                continue;
            }
            let raw_bytes: &[u8] = raw_line.as_bytes();
            if raw_line.is_ascii()
                && raw_bytes
                    .iter()
                    .all(|blue_val: &u8| (0x20..=0x7E).contains(blue_val))
            {
                let chunk_len: usize = avail_w as usize;
                let mut offset: usize = 0;
                while offset < raw_bytes.len() {
                    if *pos_y >= max_y {
                        return;
                    }
                    let end: usize = (offset + chunk_len).min(raw_bytes.len());
                    let _: u16 = self.get_mut_current().write_printable_ascii_run(
                        pos_x,
                        *pos_y,
                        &raw_bytes[offset..end],
                        template,
                    );
                    offset = end;
                    if offset < raw_bytes.len() {
                        *pos_y = pos_y.saturating_add(1);
                    }
                }
                *pos_y = pos_y.saturating_add(1);
                wrote_any_line = true;
                continue;
            }
            let mut cur_col: u16 = 0;
            let mut rest: &str = raw_line;
            while let Some((cluster, next_rest)) = next_grapheme_cluster(rest) {
                rest = next_rest;
                if cluster.starts_with('\r') {
                    continue;
                }
                let width: u8 = grapheme_display_width(cluster);
                if width == 0 {
                    continue;
                }
                let w_u16: u16 = width as u16;
                if w_u16 > avail_w {
                    continue;
                }
                if cur_col.saturating_add(w_u16) > avail_w {
                    *pos_y = pos_y.saturating_add(1);
                    if *pos_y >= max_y {
                        return;
                    }
                    cur_col = 0;
                }
                let cell: TerminalCell = TerminalCell::from_grapheme(cluster, width, template);
                let consumed: u16 = self
                    .get_mut_current()
                    .put_cell(pos_x + cur_col, *pos_y, cell);
                cur_col = cur_col.saturating_add(consumed);
            }
            *pos_y = pos_y.saturating_add(1);
            wrote_any_line = true;
        }
        if !wrote_any_line {
            *pos_y = pos_y.saturating_add(1);
        }
    }

    /// Encodes the full current grid into `ansi_scratch` using zero-allocation cursor and SGR delta sequences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    fn encode_full_frame_into_scratch(&mut self) {
        let sync_mode: bool = self.get_sync_output_mode();
        let Self {
            current,
            ansi_scratch,
            ..
        } = self;
        let cols: u16 = current.get_cols();
        let rows: u16 = current.get_rows();
        let needed: usize = current.total_cells().saturating_mul(2);
        if ansi_scratch.capacity() < needed {
            ansi_scratch.reserve(needed - ansi_scratch.capacity());
        }
        if sync_mode {
            ansi_scratch.push_str(ANSI_SYNC_UPDATE_BEGIN);
        }
        ansi_scratch.push_str(ANSI_CLEAR_AND_HOME);
        let mut active_style: Option<TerminalCell> = None;
        let mut cursor_pos: Option<(u16, u16)> = Some((0, 0));
        let cur_cells: &[TerminalCell] = current.get_cells().as_slice();
        let cols_usize: usize = cols as usize;
        for row in 0..rows {
            let row_start: usize = (row as usize) * cols_usize;
            let row_end: usize = row_start + cols_usize;
            if row_end > cur_cells.len() {
                break;
            }
            let cur_row: &[TerminalCell] = &cur_cells[row_start..row_end];
            append_cursor_move_smart(ansi_scratch, cursor_pos, 0, row);
            cursor_pos = Some((0, row));
            let mut col: u16 = 0;
            while col < cols {
                let cell: &TerminalCell = &cur_row[col as usize];
                if cell.is_continuation() {
                    col += 1;
                    continue;
                }
                append_sgr_delta(ansi_scratch, active_style, cell);
                active_style = Some(*cell);
                cell.push_grapheme_to(ansi_scratch);
                let step: u16 = cell.get_width().max(1) as u16;
                cursor_pos = Some((col.saturating_add(step), row));
                col = col.saturating_add(step);
            }
        }
        ansi_scratch.push_str(ANSI_RESET_STYLE);
        if sync_mode {
            ansi_scratch.push_str(ANSI_SYNC_UPDATE_END);
        }
    }

    /// Encodes only cells changed relative to `previous` into `ansi_scratch`, skipping unchanged rows via row hashes and coalescing short runs and SGR deltas.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal renderer.
    ///
    /// # Returns
    ///
    /// - `TerminalDiffStats` - Incremental diff telemetry (`is_idle == true` and `0` bytes when identical).
    fn encode_diff_frame_into_scratch(&mut self) -> TerminalDiffStats {
        let sync_mode: bool = self.get_sync_output_mode();
        let Self {
            previous,
            current,
            ansi_scratch,
            ..
        } = self;
        let total_cells: usize = current.total_cells();
        let cols: u16 = current.get_cols();
        let rows: u16 = current.get_rows();
        let mut changed_cells: usize = 0;
        let mut active_style: Option<TerminalCell> = None;
        let mut cursor_pos: Option<(u16, u16)> = None;
        let mut emitted_any: bool = false;
        let cur_cells: &[TerminalCell] = current.get_cells().as_slice();
        let prev_cells: &[TerminalCell] = previous.get_cells().as_slice();
        let cur_hashes: &[u64] = current.get_row_hashes().as_slice();
        let prev_hashes: &[u64] = previous.get_row_hashes().as_slice();
        let cur_written_cols: &[u16] = current.get_row_written_cols().as_slice();
        let prev_written_cols: &[u16] = previous.get_row_written_cols().as_slice();
        let cols_usize: usize = cols as usize;
        for row in 0..rows {
            let row_idx: usize = row as usize;
            let cur_hash: Option<u64> = cur_hashes.get(row_idx).copied();
            let prev_hash: Option<u64> = prev_hashes.get(row_idx).copied();
            if cur_hash.is_some() && cur_hash == prev_hash {
                continue;
            }
            let row_start: usize = row_idx * cols_usize;
            let row_end: usize = row_start + cols_usize;
            if row_end > cur_cells.len() || row_end > prev_cells.len() {
                continue;
            }
            let cur_row: &[TerminalCell] = &cur_cells[row_start..row_end];
            let prev_row: &[TerminalCell] = &prev_cells[row_start..row_end];
            let cur_written: u16 = cur_written_cols.get(row_idx).copied().unwrap_or(cols);
            let prev_written: u16 = prev_written_cols.get(row_idx).copied().unwrap_or(cols);
            let scan_cols: u16 = cur_written.max(prev_written).min(cols);
            let mut col: u16 = 0;
            while col < scan_cols {
                let col_idx: usize = col as usize;
                let cur_cell: &TerminalCell = &cur_row[col_idx];
                let prev_cell: &TerminalCell = &prev_row[col_idx];
                if cur_cell.is_continuation() {
                    col += 1;
                    continue;
                }
                let mut cell_dirty: bool =
                    Self::is_row_cell_dirty(cur_row, prev_row, col_idx, cur_cell, prev_cell);
                if !cell_dirty
                    && let Some((cur_cx, cur_cy)) = cursor_pos
                    && cur_cy == row
                    && cur_cx == col
                    && let Some(active) = active_style
                    && active.same_style(cur_cell)
                    && Self::has_dirty_within_row_gap(
                        cur_row,
                        prev_row,
                        col_idx,
                        scan_cols as usize,
                    )
                {
                    cell_dirty = true;
                }
                if !cell_dirty {
                    col = col.saturating_add(cur_cell.get_width().max(1) as u16);
                    continue;
                }
                if !emitted_any && sync_mode {
                    ansi_scratch.push_str(ANSI_SYNC_UPDATE_BEGIN);
                }
                emitted_any = true;
                let step: u16 = cur_cell.get_width().max(1) as u16;
                if cur_cell != prev_cell {
                    changed_cells = changed_cells.saturating_add(step as usize);
                }
                append_cursor_move_smart(ansi_scratch, cursor_pos, col, row);
                append_sgr_delta(ansi_scratch, active_style, cur_cell);
                active_style = Some(*cur_cell);
                cur_cell.push_grapheme_to(ansi_scratch);
                cursor_pos = Some((col.saturating_add(step), row));
                col = col.saturating_add(step);
            }
        }
        if !emitted_any {
            return TerminalDiffStats::new(total_cells, 0, 0, true, false);
        }
        ansi_scratch.push_str(ANSI_RESET_STYLE);
        if sync_mode {
            ansi_scratch.push_str(ANSI_SYNC_UPDATE_END);
        }
        let output_bytes: usize = ansi_scratch.len();
        TerminalDiffStats::new(
            total_cells,
            changed_cells.max(1),
            output_bytes,
            false,
            false,
        )
    }

    /// Determines whether cell `col_idx` in a row slice must be emitted, including wide-character partner invalidation on both lead and continuation columns.
    ///
    /// # Arguments
    ///
    /// - `&[TerminalCell]` - Active row cell slice.
    /// - `&[TerminalCell]` - Committed previous row cell slice.
    /// - `usize` - Zero-based column index.
    /// - `&TerminalCell` - Current cell reference.
    /// - `&TerminalCell` - Previous cell reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `col_idx` requires re-emission.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn is_row_cell_dirty(
        cur_row: &[TerminalCell],
        prev_row: &[TerminalCell],
        col_idx: usize,
        cur_cell: &TerminalCell,
        prev_cell: &TerminalCell,
    ) -> bool {
        if cur_cell != prev_cell {
            return true;
        }
        if cur_cell.is_wide_lead()
            && col_idx + 1 < cur_row.len()
            && cur_row[col_idx + 1] != prev_row[col_idx + 1]
        {
            return true;
        }
        if prev_cell.is_continuation() && !cur_cell.is_continuation() {
            return true;
        }
        if col_idx > 0
            && prev_row[col_idx - 1].is_wide_lead()
            && cur_row[col_idx - 1] != prev_row[col_idx - 1]
        {
            return true;
        }
        false
    }

    /// Checks whether another dirty cell appears within `TERMINAL_COALESCE_GAP_MAX` columns in a row slice so short same-style gaps avoid expensive cursor-move escapes.
    ///
    /// # Arguments
    ///
    /// - `&[TerminalCell]` - Active row cell slice.
    /// - `&[TerminalCell]` - Committed previous row cell slice.
    /// - `usize` - Starting column index.
    /// - `usize` - Exclusive upper bound of active columns to scan.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if coalescing across the current cell saves cursor movement.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn has_dirty_within_row_gap(
        cur_row: &[TerminalCell],
        prev_row: &[TerminalCell],
        start_col: usize,
        scan_cols: usize,
    ) -> bool {
        let mut probe: usize = start_col + 1;
        let max_probe: usize = start_col
            .saturating_add(TERMINAL_COALESCE_GAP_MAX as usize)
            .min(scan_cols.saturating_sub(1));
        while probe <= max_probe {
            let cur_cell: &TerminalCell = &cur_row[probe];
            let prev_cell: &TerminalCell = &prev_row[probe];
            if !cur_cell.is_continuation()
                && Self::is_row_cell_dirty(cur_row, prev_row, probe, cur_cell, prev_cell)
            {
                return true;
            }
            probe += 1;
        }
        false
    }

    /// Explicitly signals that TUI/CLI rendering opts out of graphical GPU routing.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `true`.
    #[must_use]
    pub fn opts_out_of_gpu_routing(&self) -> bool {
        true
    }

    /// Records the arrival timestamp of a terminal input event for subsequent `input_to_output_ms` measurement.
    pub fn record_input_received(&mut self) {
        let Self { last_input_at, .. } = self;
        *last_input_at = Some(MonotonicInstant::now());
    }

    /// Consumes the pending input timestamp and returns elapsed `input_to_output_ms` (`None` when unobservable).
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Elapsed milliseconds since the recorded input event.
    fn take_input_to_output_ms(&mut self) -> Option<f64> {
        let Self { last_input_at, .. } = self;
        last_input_at
            .take()
            .map(|timestamp_val: MonotonicInstant| timestamp_val.elapsed_ms())
    }

    /// Returns the most recent non-GPU, non-Hz TUI/CLI telemetry snapshot.
    ///
    /// # Returns
    ///
    /// - `TerminalNonGpuTelemetry` - Latest telemetry (`input_to_output_ms`, `flush_latency_ms`, `bytes_written`, backpressure).
    #[must_use]
    pub fn last_telemetry_report(&self) -> TerminalNonGpuTelemetry {
        self.get_last_telemetry()
    }
}

/// Accessors for `TerminalNonGpuTelemetry`.
impl TerminalNonGpuTelemetry {
    /// Returns the measured input-to-output latency in milliseconds (`None` when no input preceded the flush).
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Input-to-output latency in milliseconds.
    #[must_use]
    pub fn input_to_output_ms(&self) -> Option<f64> {
        let Self {
            input_to_output_ms, ..
        } = self;
        *input_to_output_ms
    }
}

/// Static associated API wrappers on `TerminalCellGrid`.
impl TerminalCellGrid {
    /// Stateless pure-text CLI renderer projecting `tree` directly into zero-ANSI UTF-8 text with zero previous-frame allocation and no event loop.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree to render.
    /// - `u16` - Target text width in columns.
    /// - `u16` - Maximum text height in rows.
    ///
    /// # Returns
    ///
    /// - `String` - Clean UTF-8 plain text containing zero ANSI escape sequences.
    #[must_use]
    pub fn render_static_plain_text(tree: &SceneTree, cols: u16, rows: u16) -> String {
        render_static_plain_text(tree, cols, rows)
    }
}

/// Extended static associated API wrappers on `TerminalCellGrid`.
impl TerminalCellGrid {
    /// Computes total terminal column width of a UTF-8 string across all Extended Grapheme Clusters.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text slice to measure.
    ///
    /// # Returns
    ///
    /// - `usize` - Sum of terminal display column widths.
    #[must_use]
    pub fn str_width(text: &str) -> usize {
        terminal_str_width(text)
    }

    /// Detects whether standard output is attached to an interactive TTY (`false` when piped or redirected, or on wasm32).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when stdout is an interactive terminal.
    #[must_use]
    pub fn detect_stdout_is_tty() -> bool {
        detect_stdout_is_tty()
    }

    /// Resolves whether CLI/TUI output should emit interactive ANSI diffs or zero-ANSI static plain text.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether stdout is an interactive TTY (`detect_stdout_is_tty()`).
    /// - `Option<bool>` - Explicit user override (`Some(true)` forces ANSI TUI, `Some(false)` forces plain text, `None` auto-detects).
    /// - `bool` - Whether `NO_COLOR` is active in the environment.
    /// - `bool` - Whether `TERM` is `"dumb"` or empty.
    ///
    /// # Returns
    ///
    /// - `TerminalRenderMode` - Resolved terminal output mode.
    #[must_use]
    pub const fn resolve_cli_render_mode(
        is_tty: bool,
        force_ansi: Option<bool>,
        no_color: bool,
        term_is_dumb: bool,
    ) -> TerminalRenderMode {
        resolve_cli_render_mode(is_tty, force_ansi, no_color, term_is_dumb)
    }

    /// Writes structured zero-ANSI static CLI output to `stdout` and optional diagnostics exclusively to `stderr`, handling `BrokenPipe` cleanly without panicking.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained UI scene tree to render.
    /// - `u16` - Target text width in columns.
    /// - `u16` - Maximum text height in rows.
    /// - `Option<&str>` - Optional diagnostic status message routed strictly to `stderr`.
    /// - `&mut WOut` - Destination standard output writer.
    /// - `&mut WErr` - Destination standard error writer.
    ///
    /// # Returns
    ///
    /// - `CliWriteStatus` - `Written`, `BrokenPipe`, or `IoError`.
    pub fn write_cli_streams<WOut, WErr>(
        tree: &SceneTree,
        cols: u16,
        rows: u16,
        diagnostic: Option<&str>,
        stdout: &mut WOut,
        stderr: &mut WErr,
    ) -> CliWriteStatus
    where
        WOut: Write,
        WErr: Write,
    {
        write_cli_streams(tree, cols, rows, diagnostic, stdout, stderr)
    }

    /// Coalesces CLI output `chunks` into bounded batches up to `max_batch_bytes` with explicit backpressure handling and non-Hz telemetry.
    ///
    /// # Arguments
    ///
    /// - `&mut WriterType` - Destination CLI writer (stdout, pipe, or deterministic buffer).
    /// - `&[&str]` - Ordered UTF-8 output chunks to batch.
    /// - `usize` - Maximum byte size per flushed batch (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `TerminalWriteResult` - Write status and explicit non-GPU, non-Hz telemetry (`flush_latency_ms`, `bytes_written`, `backpressure_events`, `batched_flush_count`).
    pub fn write_cli_batched_output<WriterType>(
        writer: &mut WriterType,
        chunks: &[&str],
        max_batch_bytes: usize,
    ) -> TerminalWriteResult
    where
        WriterType: Write,
    {
        write_cli_batched_output(writer, chunks, max_batch_bytes)
    }
}
