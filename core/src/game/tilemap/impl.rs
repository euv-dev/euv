use super::*;

/// Tile lookup, mutation, static chunk-cache batching, and world-space queries for `TileMap`.
impl TileMap {
    /// Creates an empty `columns x rows` tilemap with cell size `tile_size`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of columns.
    /// - `usize` - Number of rows.
    /// - `f32` - Tile width/height in world units.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized tilemap with default air entry at index `0`.
    #[must_use]
    pub fn empty(columns: usize, rows: usize, tile_size: f32) -> Self {
        let char_item: usize = columns.max(1);
        let red_val: usize = rows.max(1);
        let chunk_count: usize = char_item.div_ceil(16).saturating_mul(red_val.div_ceil(16));
        let dirty_words: usize = chunk_count.div_ceil(64).max(1);
        Self {
            columns: char_item,
            rows: red_val,
            tile_size: tile_size.max(4.0),
            cells: vec![0; char_item.saturating_mul(red_val)],
            palette: vec![TilePaletteEntry::new(
                COLOR_TRANSPARENT,
                COLOR_TRANSPARENT,
                false,
            )],
            cached_chunks: Vec::new(),
            chunk_slot_index: vec![u32::MAX; chunk_count],
            cache_revision: 1,
            built_revision: 0,
            dirty_chunks: vec![0; dirty_words],
            all_chunks_dirty: true,
            last_rebuilt_chunk_count: 0,
        }
    }

    /// Registers a new palette entry and returns its assigned tile ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tilemap.
    /// - `TilePaletteEntry` - Visual and solidity properties.
    ///
    /// # Returns
    ///
    /// - `u16` - Assigned tile identifier.
    pub fn add_palette_entry(&mut self, entry: TilePaletteEntry) -> u16 {
        let id: u16 = self.get_palette().len() as u16;
        self.get_mut_palette().push(entry);
        let next_rev: u64 = self.get_cache_revision().wrapping_add(1).max(1);
        self.set_cache_revision(next_rev);
        self.set_all_chunks_dirty(true);
        id
    }

    /// Marks the 16x16 chunk containing `(col, row)` dirty for incremental cache updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tilemap.
    /// - `usize` - Modified tile column index.
    /// - `usize` - Modified tile row index.
    fn mark_chunk_dirty(&mut self, col: usize, row: usize) {
        let chunk_cols: usize = self.get_columns().div_ceil(16);
        let chunk_idx: usize = (row / 16) * chunk_cols + (col / 16);
        let word_idx: usize = chunk_idx / 64;
        let bit_mask: u64 = 1u64 << (chunk_idx % 64);
        let Self { dirty_chunks, .. } = self;
        if let Some(word) = dirty_chunks.get_mut(word_idx) {
            *word |= bit_mask;
        }
    }

    /// Returns the number of 16x16 chunks currently pending rebuild.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tilemap reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Dirty chunk count (`total_chunks` when a full rebuild is pending).
    #[must_use]
    pub fn dirty_chunk_count(&self) -> usize {
        if self.get_all_chunks_dirty() {
            return self
                .get_columns()
                .div_ceil(16)
                .saturating_mul(self.get_rows().div_ceil(16));
        }
        let Self { dirty_chunks, .. } = self;
        dirty_chunks
            .iter()
            .map(|word: &u64| word.count_ones() as usize)
            .sum()
    }

    /// Builds merged horizontal `TileRunBatch` spans for a single 16x16 chunk rectangle.
    ///
    /// # Arguments
    ///
    /// - `&[u16]` - Flat row-major tile cell buffer.
    /// - `&[TilePaletteEntry]` - Active tile palette.
    /// - `usize` - Total tilemap columns.
    /// - `(usize, usize, usize, usize)` - Chunk bounds `(min_col, max_col, min_row, max_row)`.
    ///
    /// # Returns
    ///
    /// - `Vec<TileRunBatch>` - Merged horizontal runs inside this chunk.
    #[must_use]
    fn build_single_chunk_runs(
        cells: &[u16],
        palette: &[TilePaletteEntry],
        cols: usize,
        bounds: (usize, usize, usize, usize),
    ) -> Vec<TileRunBatch> {
        let (min_c, max_c, min_r, max_r): (usize, usize, usize, usize) = bounds;
        let mut runs: Vec<TileRunBatch> = Vec::new();
        for red_val in min_r..max_r {
            let row_off: usize = red_val * cols;
            let mut char_item: usize = min_c;
            while char_item < max_c {
                let tid: u16 = cells[row_off + char_item];
                if tid == 0 {
                    char_item += 1;
                    continue;
                }
                let Some(entry) = palette.get(tid as usize) else {
                    char_item += 1;
                    continue;
                };
                let color: Color = entry.get_color();
                let start_c: usize = char_item;
                char_item += 1;
                while char_item < max_c {
                    let next_tid: u16 = cells[row_off + char_item];
                    if next_tid == 0 {
                        break;
                    }
                    let same_color: bool = palette
                        .get(next_tid as usize)
                        .is_some_and(|event_ref: &TilePaletteEntry| event_ref.get_color() == color);
                    if !same_color {
                        break;
                    }
                    char_item += 1;
                }
                runs.push(TileRunBatch::new(
                    start_c,
                    red_val,
                    char_item - start_c,
                    color,
                ));
            }
        }
        runs
    }

    /// Sets the tile identifier at grid coordinate `(col, row)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tilemap.
    /// - `usize` - Column index.
    /// - `usize` - Row index.
    /// - `u16` - Tile identifier.
    pub fn set_tile(&mut self, col: usize, row: usize, tile_id: u16) {
        if col < self.get_columns() && row < self.get_rows() {
            let idx: usize = row * self.get_columns() + col;
            if self.get_cells()[idx] != tile_id {
                self.get_mut_cells()[idx] = tile_id;
                let next_rev: u64 = self.get_cache_revision().wrapping_add(1).max(1);
                self.set_cache_revision(next_rev);
                self.mark_chunk_dirty(col, row);
            }
        }
    }

    /// Returns `true` when the retained 16x16 static chunk cache matches the current tilemap revision.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tilemap reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether cached chunk batches are up to date.
    #[must_use]
    pub fn has_fresh_chunk_cache(&self) -> bool {
        self.get_built_revision() == self.get_cache_revision() && self.get_built_revision() != 0
    }

    /// Returns the retained cached static chunk batches slice if built.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tilemap reference.
    ///
    /// # Returns
    ///
    /// - `&[TileMapChunkBatch]` - Cached chunk run batches.
    #[must_use]
    pub fn cached_chunks(&self) -> &[TileMapChunkBatch] {
        let Self { cached_chunks, .. } = self;
        cached_chunks.as_slice()
    }

    /// Rebuilds dirty 16x16 static chunk run batches incrementally (or all chunks on initial build / palette updates), merging contiguous same-color horizontal tiles to minimize draw calls.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tilemap.
    pub fn rebuild_chunk_cache(&mut self) {
        let cols: usize = self.get_columns();
        let rows: usize = self.get_rows();
        let chunk_dim: usize = 16;
        let chunk_cols: usize = cols.div_ceil(chunk_dim);
        let chunk_rows: usize = rows.div_ceil(chunk_dim);
        let rev: u64 = self.get_cache_revision();
        let Self {
            cells,
            palette,
            cached_chunks,
            chunk_slot_index,
            built_revision,
            dirty_chunks,
            all_chunks_dirty,
            last_rebuilt_chunk_count,
            ..
        } = self;
        let total_chunks: usize = chunk_cols.saturating_mul(chunk_rows);
        if chunk_slot_index.len() != total_chunks {
            chunk_slot_index.resize(total_chunks, u32::MAX);
        }
        if *built_revision != 0 && !*all_chunks_dirty {
            let mut rebuilt: usize = 0;
            for (word_idx, word_ref) in dirty_chunks.iter_mut().enumerate() {
                let mut bits: u64 = *word_ref;
                if bits == 0 {
                    continue;
                }
                *word_ref = 0;
                while bits != 0 {
                    let tz: u32 = bits.trailing_zeros();
                    bits &= bits - 1;
                    let chunk_idx: usize = word_idx * 64 + (tz as usize);
                    if chunk_idx >= total_chunks {
                        continue;
                    }
                    let cr: usize = chunk_idx / chunk_cols;
                    let cc: usize = chunk_idx % chunk_cols;
                    let min_r: usize = cr * chunk_dim;
                    let max_r: usize = (min_r + chunk_dim).min(rows);
                    let min_c: usize = cc * chunk_dim;
                    let max_c: usize = (min_c + chunk_dim).min(cols);
                    let runs: Vec<TileRunBatch> = Self::build_single_chunk_runs(
                        cells,
                        palette,
                        cols,
                        (min_c, max_c, min_r, max_r),
                    );
                    let slot_raw: u32 = chunk_slot_index[chunk_idx];
                    if runs.is_empty() {
                        if slot_raw != u32::MAX {
                            let pos: usize = slot_raw as usize;
                            let _: TileMapChunkBatch = cached_chunks.swap_remove(pos);
                            chunk_slot_index[chunk_idx] = u32::MAX;
                            if pos < cached_chunks.len() {
                                let moved: &TileMapChunkBatch = &cached_chunks[pos];
                                let moved_idx: usize =
                                    moved.chunk_row * chunk_cols + moved.chunk_col;
                                chunk_slot_index[moved_idx] = pos as u32;
                            }
                        }
                    } else {
                        let batch: TileMapChunkBatch = TileMapChunkBatch {
                            chunk_col: cc,
                            chunk_row: cr,
                            min_col: min_c,
                            max_col: max_c,
                            min_row: min_r,
                            max_row: max_r,
                            runs,
                        };
                        if slot_raw != u32::MAX {
                            cached_chunks[slot_raw as usize] = batch;
                        } else {
                            let new_pos: usize = cached_chunks.len();
                            cached_chunks.push(batch);
                            chunk_slot_index[chunk_idx] = new_pos as u32;
                        }
                    }
                    rebuilt += 1;
                }
            }
            *last_rebuilt_chunk_count = rebuilt;
            *built_revision = rev;
            return;
        }
        cached_chunks.clear();
        chunk_slot_index.fill(u32::MAX);
        if cached_chunks.capacity() < total_chunks {
            cached_chunks.reserve(total_chunks - cached_chunks.capacity());
        }
        for cr in 0..chunk_rows {
            let min_r: usize = cr * chunk_dim;
            let max_r: usize = (min_r + chunk_dim).min(rows);
            for cc in 0..chunk_cols {
                let min_c: usize = cc * chunk_dim;
                let max_c: usize = (min_c + chunk_dim).min(cols);
                let runs: Vec<TileRunBatch> = Self::build_single_chunk_runs(
                    cells,
                    palette,
                    cols,
                    (min_c, max_c, min_r, max_r),
                );
                if !runs.is_empty() {
                    let pos: usize = cached_chunks.len();
                    chunk_slot_index[cr * chunk_cols + cc] = pos as u32;
                    cached_chunks.push(TileMapChunkBatch {
                        chunk_col: cc,
                        chunk_row: cr,
                        min_col: min_c,
                        max_col: max_c,
                        min_row: min_r,
                        max_row: max_r,
                        runs,
                    });
                }
            }
        }
        dirty_chunks.fill(0);
        *all_chunks_dirty = false;
        *last_rebuilt_chunk_count = total_chunks;
        *built_revision = rev;
    }

    /// Reads the tile identifier at `(col, row)`, returning `0` when out of bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tilemap reference.
    /// - `usize` - Column index.
    /// - `usize` - Row index.
    ///
    /// # Returns
    ///
    /// - `u16` - Tile ID at `(col, row)`.
    #[must_use]
    pub fn tile_at(&self, col: usize, row: usize) -> u16 {
        if col < self.get_columns() && row < self.get_rows() {
            self.get_cells()[row * self.get_columns() + col]
        } else {
            0
        }
    }

    /// Returns `true` if the world-space point `world_pt` falls inside a solid tile.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tilemap reference.
    /// - `Point` - World-space query coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the tile at `world_pt` is solid.
    #[must_use]
    pub fn is_solid_at_world(&self, world_pt: Point) -> bool {
        let wx: f32 = world_pt.get_x();
        let wy: f32 = world_pt.get_y();
        let ts: f32 = self.get_tile_size();
        let non_finite: bool = !wx.is_finite() || !wy.is_finite() || !ts.is_finite();
        let neg_pos: bool = wx < 0.0 || wy < 0.0;
        let out_of_range: bool = neg_pos || ts <= 0.0;
        if non_finite || out_of_range {
            return false;
        }
        let col: usize = (wx / ts).floor() as usize;
        let row: usize = (wy / ts).floor() as usize;
        let tid: u16 = self.tile_at(col, row);
        self.get_palette()
            .get(tid as usize)
            .map(TilePaletteEntry::get_solid)
            .unwrap_or(false)
    }

    /// Returns total world-space dimensions `(width, height)` of the tilemap.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tilemap reference.
    ///
    /// # Returns
    ///
    /// - `Rect` - World bounds rectangle starting at `(0, 0)`.
    #[must_use]
    pub fn world_bounds(&self) -> Rect {
        Rect::new(
            0.0,
            0.0,
            (self.get_columns() as f32) * self.get_tile_size(),
            (self.get_rows() as f32) * self.get_tile_size(),
        )
    }
}

/// Frame slicing and zero-copy `Arc<[u8]>` pixel access helpers for `SpriteSheet`.
impl SpriteSheet {
    /// Creates a `SpriteSheet` over `texture` with fixed `(frame_width, frame_height)` cells.
    ///
    /// # Arguments
    ///
    /// - `ImageBuffer` - Backing zero-copy `Arc<[u8]>` RGBA8 sprite atlas image.
    /// - `u32` - Width of each frame in pixels.
    /// - `u32` - Height of each frame in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed sprite sheet.
    #[must_use]
    pub fn from_grid(texture: ImageBuffer, frame_width: u32, frame_height: u32) -> Self {
        let fw: u32 = frame_width.max(1);
        let fh: u32 = frame_height.max(1);
        let cols: u32 = (texture.get_width() / fw).max(1);
        Self {
            texture,
            frame_width: fw,
            frame_height: fh,
            columns: cols,
        }
    }

    /// Returns a zero-copy reference to the backing `Arc<[u8]>` sprite sheet pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sprite sheet reference.
    ///
    /// # Returns
    ///
    /// - `&Arc<[u8]>` - Shared immutable RGBA8 sprite sheet pixel slice.
    #[must_use]
    pub fn shared_pixels(&self) -> &Arc<[u8]> {
        self.get_texture().pixels_arc()
    }

    /// Computes the source pixel sub-rectangle for frame index `frame_index`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sprite sheet reference.
    /// - `u32` - Zero-based frame index.
    ///
    /// # Returns
    ///
    /// - `Rect` - Pixel sub-rectangle `(x, y, frame_width, frame_height)`.
    #[must_use]
    pub fn frame_rect(&self, frame_index: u32) -> Rect {
        let col: u32 = frame_index % self.get_columns().max(1);
        let row: u32 = frame_index / self.get_columns().max(1);
        Rect::new(
            (col * self.get_frame_width()) as f32,
            (row * self.get_frame_height()) as f32,
            self.get_frame_width() as f32,
            self.get_frame_height() as f32,
        )
    }
}

/// Playback stepping and current-frame queries for `SpriteAnimator`.
impl SpriteAnimator {
    /// Advances animation playback clock by `dt_secs` and returns the active frame index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable sprite animator.
    /// - `f32` - Elapsed time delta in seconds.
    ///
    /// # Returns
    ///
    /// - `u32` - Active sprite sheet frame index.
    pub fn tick(&mut self, dt_secs: f32) -> u32 {
        let next: f32 = self.get_elapsed_secs() + dt_secs.max(0.0);
        self.set_elapsed_secs(next);
        self.current_frame()
    }

    /// Computes the active frame index from `elapsed_secs`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sprite animator reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Current sprite sheet frame index.
    #[must_use]
    pub fn current_frame(&self) -> u32 {
        let count: u32 = self.get_frame_count().max(1);
        let raw: u32 = (self.get_elapsed_secs() * self.get_fps().max(0.1)).floor() as u32;
        let offset: u32 = if self.get_looping() {
            raw % count
        } else {
            raw.min(count - 1)
        };
        self.get_start_frame().saturating_add(offset)
    }
}
