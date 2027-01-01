use super::*;

/// Default empty per-frame arena initialized with FNV-1a digest seeds.
impl Default for DisplayListFrameArena {
    /// Creates an empty `DisplayListFrameArena`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready display list frame arena.
    fn default() -> Self {
        Self {
            string_pool: Vec::new(),
            portals_scratch: Vec::new(),
            next_portals_scratch: Vec::new(),
            z_sort_scratch: Vec::new(),
            visible_children_scratch: Vec::new(),
            portal_ancestors_scratch: Vec::new(),
            base_layer_version: Cell::new(0),
            prev_base_digest: Cell::new(0),
            cur_base_digest: Cell::new(FNV1A_OFFSET_BASIS),
            seed_hash: FNV1A_OFFSET_BASIS,
            running_fast_hash: Cell::new(FNV1A_OFFSET_BASIS),
            fast_hash_valid: Cell::new(true),
            base_digest_valid: Cell::new(false),
            base_layer_finalized: false,
        }
    }
}

/// Non-allocating `Clone` preserving digest/version metadata while keeping cloned scratch buffers empty.
impl Clone for DisplayListFrameArena {
    /// Clones digest and version metadata without copying transient scratch buffers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source frame arena.
    ///
    /// # Returns
    ///
    /// - `Self` - Cloned metadata with empty scratch buffers.
    fn clone(&self) -> Self {
        let Self {
            base_layer_version,
            prev_base_digest,
            cur_base_digest,
            seed_hash,
            running_fast_hash,
            fast_hash_valid,
            base_digest_valid,
            base_layer_finalized,
            ..
        } = self;
        Self {
            string_pool: Vec::new(),
            portals_scratch: Vec::new(),
            next_portals_scratch: Vec::new(),
            z_sort_scratch: Vec::new(),
            visible_children_scratch: Vec::new(),
            portal_ancestors_scratch: Vec::new(),
            base_layer_version: Cell::new(base_layer_version.get()),
            prev_base_digest: Cell::new(prev_base_digest.get()),
            cur_base_digest: Cell::new(cur_base_digest.get()),
            seed_hash: *seed_hash,
            running_fast_hash: Cell::new(running_fast_hash.get()),
            fast_hash_valid: Cell::new(fast_hash_valid.get()),
            base_digest_valid: Cell::new(base_digest_valid.get()),
            base_layer_finalized: *base_layer_finalized,
        }
    }
}

/// Scratch-oblivious equality so internal pool/version state never perturbs logical `DisplayList` equality.
impl PartialEq for DisplayListFrameArena {
    /// Treats all frame arenas as equal for logical `DisplayList` comparisons.
    ///
    /// # Arguments
    ///
    /// - `&Self` - First frame arena.
    /// - `&Self` - Second frame arena.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `true`.
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

/// Command emission helpers for `DisplayList`.
impl DisplayList {
    /// Pre-reserves persistent command and string-pool storage so steady-state frames incur zero container reallocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    pub(crate) fn reserve_steady_state(&mut self) {
        let Self {
            commands, arena, ..
        } = self;
        if commands.capacity() < 512 {
            commands.reserve(512 - commands.len());
        }
        if arena.string_pool.capacity() < DISPLAY_LIST_STRING_POOL_CAP {
            arena
                .string_pool
                .reserve(DISPLAY_LIST_STRING_POOL_CAP - arena.string_pool.len());
        }
    }

    /// Pre-populates spare pooled string buffers for scrollable scenes whose visible text count varies slightly across scroll positions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `usize` - Number of spare 128-byte pooled string slots to append up to `DISPLAY_LIST_STRING_POOL_CAP`.
    pub(crate) fn prewarm_scroll_string_pool(&mut self, spare_count: usize) {
        let Self { arena, .. } = self;
        let target: usize = arena
            .string_pool
            .len()
            .saturating_add(spare_count)
            .min(DISPLAY_LIST_STRING_POOL_CAP);
        if arena.string_pool.capacity() < DISPLAY_LIST_STRING_POOL_CAP {
            arena
                .string_pool
                .reserve(DISPLAY_LIST_STRING_POOL_CAP - arena.string_pool.len());
        }
        while arena.string_pool.len() < target {
            arena.string_pool.push(String::with_capacity(128));
        }
    }

    /// Clears all commands while recycling backing `String` buffers into the per-frame string pool.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `Size` - Target logical viewport size.
    /// - `f32` - Active DPI scale factor.
    pub fn reset(&mut self, viewport: Size, scale_factor: f32) {
        let safe_scale: f32 = scale_factor.max(0.5);
        let Self {
            commands,
            viewport: view_proj,
            scale_factor: sf,
            portal_split_index,
            gpu_scene_pass,
            arena,
            ..
        } = self;
        *gpu_scene_pass = None;
        if arena.string_pool.capacity() < DISPLAY_LIST_STRING_POOL_CAP {
            arena
                .string_pool
                .reserve(DISPLAY_LIST_STRING_POOL_CAP - arena.string_pool.len());
        }
        let pool_start: usize = arena.string_pool.len();
        for cmd in commands.drain(..) {
            match cmd {
                DrawCommand::TextRun { mut text, .. } | DrawCommand::TextCaret { mut text, .. }
                    if text.capacity() > 0
                        && arena.string_pool.len() < DISPLAY_LIST_STRING_POOL_CAP =>
                {
                    text.clear();
                    arena.string_pool.push(text);
                }
                _ => {}
            }
        }
        if arena.string_pool.len() > pool_start + 1 {
            arena.string_pool[pool_start..].reverse();
        }
        *view_proj = viewport;
        *sf = safe_scale;
        *portal_split_index = 0;
        let mut seed: u64 = FNV1A_OFFSET_BASIS;
        Self::mix_hash(&mut seed, viewport.get_width().to_bits() as u64);
        Self::mix_hash(&mut seed, viewport.get_height().to_bits() as u64);
        Self::mix_hash(&mut seed, safe_scale.to_bits() as u64);
        if arena.base_digest_valid.get() {
            arena.prev_base_digest.set(arena.cur_base_digest.get());
        }
        arena.cur_base_digest.set(seed);
        arena.seed_hash = seed;
        arena.running_fast_hash.set(seed);
        arena.fast_hash_valid.set(true);
        arena.base_digest_valid.set(false);
        arena.base_layer_finalized = false;
    }

    /// Transfers decoded wire `DrawCommand` entries into this already-reset `DisplayList` with zero element copies and exports recycled text buffers into `string_pool_sink`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable already-reset display list.
    /// - `&mut Vec<DrawCommand>` - Decoded wire command buffer swapped in-place with `self.commands`.
    /// - `&mut Vec<String>` - Reusable wire decoder string pool receiving recycled text buffers.
    pub(crate) fn accept_wire_commands(
        &mut self,
        incoming: &mut Vec<DrawCommand>,
        string_pool_sink: &mut Vec<String>,
    ) {
        let Self {
            commands, arena, ..
        } = self;
        for buf in arena.string_pool.drain(..) {
            if string_pool_sink.len() < DISPLAY_LIST_STRING_POOL_CAP {
                string_pool_sink.push(buf);
            }
        }
        swap(commands, incoming);
        if !commands.is_empty() {
            arena.fast_hash_valid.set(false);
        }
    }

    /// Attaches an optional hardware GPU offscreen scene pass (`OceanFluid` or `World3d`) to this frame's display list.
    ///
    /// # Arguments
    ///
    /// - `Option<DirectGpuScenePass>` - Offscreen GPU scene pass executed before UI compositing.
    pub fn set_gpu_scene_pass(&mut self, pass: Option<DirectGpuScenePass>) {
        let Self { gpu_scene_pass, .. } = self;
        *gpu_scene_pass = pass;
    }

    /// Returns a cloned copy of this frame's optional hardware GPU offscreen scene pass.
    ///
    /// # Returns
    ///
    /// - `Option<DirectGpuScenePass>` - Cloned GPU scene pass when present.
    #[must_use]
    pub fn gpu_scene_pass_clone(&self) -> Option<DirectGpuScenePass> {
        let Self { gpu_scene_pass, .. } = self;
        gpu_scene_pass.clone()
    }

    /// Allocates or reuses a pooled `String` filled with `src` so steady-state text emission performs zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list owning the string pool.
    /// - `&str` - Source UTF-8 text slice.
    ///
    /// # Returns
    ///
    /// - `String` - Reused or newly allocated string equal to `src`.
    #[inline]
    #[must_use]
    pub(crate) fn alloc_text(&mut self, src: &str) -> String {
        if src.is_empty() {
            return String::new();
        }
        let Self { arena, .. } = self;
        let pool: &mut Vec<String> = &mut arena.string_pool;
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

    /// Appends a single `DrawCommand` to the list and marks lazy command digests stale in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `DrawCommand` - Command to push.
    #[inline(always)]
    pub fn push(&mut self, command: DrawCommand) {
        let Self {
            commands, arena, ..
        } = self;
        commands.push(command);
        arena.fast_hash_valid.set(false);
    }

    /// Appends a slice of `DrawCommand` items while marking lazy digests stale once.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `&[DrawCommand]` - Slice of commands to clone and append.
    pub fn extend_commands(&mut self, commands_slice: &[DrawCommand]) {
        let Self {
            commands, arena, ..
        } = self;
        commands.extend_from_slice(commands_slice);
        arena.fast_hash_valid.set(false);
    }

    /// Appends a slice of `DrawCommand` items shifted by `(dx, dy)` in logical pixels while marking lazy digests stale once.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `&[DrawCommand]` - Slice of commands to clone, translate, and append.
    /// - `f32` - Horizontal translation offset in logical pixels.
    /// - `f32` - Vertical translation offset in logical pixels.
    pub fn extend_commands_translated(&mut self, commands_slice: &[DrawCommand], dx: f32, dy: f32) {
        if dx == 0.0 && dy == 0.0 {
            self.extend_commands(commands_slice);
            return;
        }
        let Self {
            commands, arena, ..
        } = self;
        commands.reserve(commands_slice.len());
        for cmd in commands_slice.iter() {
            let mut shifted: DrawCommand = cmd.clone();
            match &mut shifted {
                DrawCommand::Clear(_) | DrawCommand::PopClip => {}
                DrawCommand::FillRoundedRect { rect, .. }
                | DrawCommand::LinearGradientRect { rect, .. }
                | DrawCommand::RadialGradientRect { rect, .. }
                | DrawCommand::ConicGradientRect { rect, .. }
                | DrawCommand::BoxShadow { rect, .. }
                | DrawCommand::BackdropBlur { rect, .. }
                | DrawCommand::TextRun { rect, .. }
                | DrawCommand::Image { rect, .. }
                | DrawCommand::SharedImage { rect, .. }
                | DrawCommand::SpriteRegion { rect, .. }
                | DrawCommand::ExternalSurface { rect, .. }
                | DrawCommand::PushRoundedClip { rect, .. } => {
                    *rect = Rect::new(
                        rect.get_x() + dx,
                        rect.get_y() + dy,
                        rect.get_width(),
                        rect.get_height(),
                    );
                }
                DrawCommand::TextCaret {
                    text_rect,
                    content_rect,
                    ..
                } => {
                    *text_rect = Rect::new(
                        text_rect.get_x() + dx,
                        text_rect.get_y() + dy,
                        text_rect.get_width(),
                        text_rect.get_height(),
                    );
                    *content_rect = Rect::new(
                        content_rect.get_x() + dx,
                        content_rect.get_y() + dy,
                        content_rect.get_width(),
                        content_rect.get_height(),
                    );
                }
                DrawCommand::Line { from, to, .. } | DrawCommand::DashedLine { from, to, .. } => {
                    *from = Point::new(from.get_x() + dx, from.get_y() + dy);
                    *to = Point::new(to.get_x() + dx, to.get_y() + dy);
                }
                DrawCommand::Circle { center, .. } => {
                    *center = Point::new(center.get_x() + dx, center.get_y() + dy);
                }
                DrawCommand::Triangle { p0, p1, p2, .. } => {
                    *p0 = Point::new(p0.get_x() + dx, p0.get_y() + dy);
                    *p1 = Point::new(p1.get_x() + dx, p1.get_y() + dy);
                    *p2 = Point::new(p2.get_x() + dx, p2.get_y() + dy);
                }
                DrawCommand::PushClip(rect) => {
                    *rect = Rect::new(
                        rect.get_x() + dx,
                        rect.get_y() + dy,
                        rect.get_width(),
                        rect.get_height(),
                    );
                }
            }
            commands.push(shifted);
        }
        arena.fast_hash_valid.set(false);
    }

    /// Returns the lazily computed and cached 64-bit fast digest over all emitted draw commands.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic fast command digest.
    #[must_use]
    pub fn fast_digest(&self) -> u64 {
        let Self {
            commands, arena, ..
        } = self;
        if arena.fast_hash_valid.get() {
            return arena.running_fast_hash.get();
        }
        let mut hash: u64 = arena.seed_hash;
        for cmd in commands.iter() {
            Self::fold_command_full(&mut hash, cmd);
        }
        arena.running_fast_hash.set(hash);
        arena.fast_hash_valid.set(true);
        hash
    }

    /// Captures lightweight digest metadata prior to a speculative clip push.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - Metadata pair preserved for rollback symmetry.
    #[inline(always)]
    #[must_use]
    pub(crate) fn snapshot_digest_state(&self) -> (u64, u64) {
        let Self { arena, .. } = self;
        (arena.seed_hash, 0)
    }

    /// Pops an empty speculative clip command and invalidates lazy digests in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `(u64, u64)` - Saved digest metadata.
    #[inline(always)]
    pub(crate) fn pop_empty_clip(&mut self, _saved: (u64, u64)) {
        let Self {
            commands, arena, ..
        } = self;
        let _: Option<DrawCommand> = commands.pop();
        arena.fast_hash_valid.set(false);
        arena.base_digest_valid.set(false);
    }

    /// Truncates speculative commands back to `target_len` and invalidates lazy digests after an isolated canvas paint fault.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `usize` - Command length snapshot captured immediately before the canvas callback ran.
    /// - `(u64, u64)` - Saved digest metadata captured at `target_len`.
    #[inline(always)]
    pub(crate) fn rollback_to(&mut self, target_len: usize, _saved: (u64, u64)) {
        let Self {
            commands, arena, ..
        } = self;
        if commands.len() > target_len {
            commands.truncate(target_len);
        }
        arena.fast_hash_valid.set(false);
        arena.base_digest_valid.set(false);
    }

    /// Attenuates color and alpha channels across `commands[start..end]` by `opacity` and mixes `opacity` into streaming digests.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `usize` - Inclusive start command index.
    /// - `usize` - Exclusive end command index.
    /// - `f32` - Effective opacity factor in `(0.0, 1.0)`.
    pub(crate) fn attenuate_range_opacity(&mut self, start: usize, end: usize, opacity: f32) {
        if opacity >= 0.999 || start >= end {
            return;
        }
        let clamped: f32 = opacity.clamp(0.0, 1.0);
        let Self {
            commands, arena, ..
        } = self;
        let end_clamped: usize = end.min(commands.len());
        for cmd in commands[start..end_clamped].iter_mut() {
            match cmd {
                DrawCommand::Clear(char_item)
                | DrawCommand::Line {
                    color: char_item, ..
                }
                | DrawCommand::DashedLine {
                    color: char_item, ..
                }
                | DrawCommand::Circle {
                    color: char_item, ..
                }
                | DrawCommand::Triangle {
                    color: char_item, ..
                }
                | DrawCommand::TextCaret {
                    color: char_item, ..
                } => {
                    *char_item = char_item.multiply_alpha(clamped);
                }
                DrawCommand::FillRoundedRect { color, border, .. } => {
                    *color = color.multiply_alpha(clamped);
                    border.set_color(border.get_color().multiply_alpha(clamped));
                }
                DrawCommand::LinearGradientRect { gradient, .. } => {
                    gradient.set_start_color(gradient.get_start_color().multiply_alpha(clamped));
                    gradient.set_end_color(gradient.get_end_color().multiply_alpha(clamped));
                }
                DrawCommand::RadialGradientRect { gradient, .. } => {
                    gradient.set_inner_color(gradient.get_inner_color().multiply_alpha(clamped));
                    gradient.set_outer_color(gradient.get_outer_color().multiply_alpha(clamped));
                }
                DrawCommand::ConicGradientRect { gradient, .. } => {
                    gradient.set_start_color(gradient.get_start_color().multiply_alpha(clamped));
                    gradient.set_end_color(gradient.get_end_color().multiply_alpha(clamped));
                }
                DrawCommand::BoxShadow { shadow, .. } => {
                    shadow.set_color(shadow.get_color().multiply_alpha(clamped));
                }
                DrawCommand::TextRun { style, .. } => {
                    style.set_color(style.get_color().multiply_alpha(clamped));
                }
                DrawCommand::SpriteRegion { tint, .. } => {
                    *tint = tint.multiply_alpha(clamped);
                }
                DrawCommand::Image { opacity, .. } | DrawCommand::SharedImage { opacity, .. } => {
                    *opacity = (*opacity * clamped).clamp(0.0, 1.0);
                }
                DrawCommand::BackdropBlur { .. }
                | DrawCommand::ExternalSurface { .. }
                | DrawCommand::PushClip(_)
                | DrawCommand::PushRoundedClip { .. }
                | DrawCommand::PopClip => {}
            }
        }
        arena.fast_hash_valid.set(false);
        arena.base_digest_valid.set(false);
    }

    /// Sanitizes clip stack pushes/pops emitted inside `commands[start..]` so a custom `NodeKind::Canvas` callback can neither underflow out of its own clip barrier nor leak unclosed clips to subsequent siblings.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `usize` - Inclusive start command index immediately after the canvas clip push.
    /// - `(u64, u64)` - Saved digest metadata snapshot taken at `start`.
    pub(crate) fn sanitize_clip_balance(&mut self, start: usize, _saved_digest: (u64, u64)) {
        let len_now: usize = self.get_commands().len();
        if start >= len_now {
            return;
        }
        let mut depth: usize = 0;
        let mut has_underflow: bool = false;
        for cmd in self.get_commands()[start..].iter() {
            match cmd {
                DrawCommand::PushClip(_) | DrawCommand::PushRoundedClip { .. } => {
                    depth = depth.saturating_add(1);
                }
                DrawCommand::PopClip => {
                    if depth == 0 {
                        has_underflow = true;
                    } else {
                        depth -= 1;
                    }
                }
                _ => {}
            }
        }
        if has_underflow {
            let Self {
                commands, arena, ..
            } = self;
            let mut write_idx: usize = start;
            let mut local_depth: usize = 0;
            for read_idx in start..commands.len() {
                let keep: bool = match &commands[read_idx] {
                    DrawCommand::PushClip(_) | DrawCommand::PushRoundedClip { .. } => {
                        local_depth = local_depth.saturating_add(1);
                        true
                    }
                    DrawCommand::PopClip => {
                        if local_depth == 0 {
                            false
                        } else {
                            local_depth -= 1;
                            true
                        }
                    }
                    _ => true,
                };
                if keep {
                    if write_idx != read_idx {
                        commands.swap(write_idx, read_idx);
                    }
                    write_idx += 1;
                }
            }
            commands.truncate(write_idx);
            arena.fast_hash_valid.set(false);
            arena.base_digest_valid.set(false);
            depth = local_depth;
        }
        while depth > 0 {
            self.push(DrawCommand::PopClip);
            depth -= 1;
        }
    }

    /// Locks the base-layer split index for lazy on-demand base-layer digest evaluation when portals are present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable display list.
    /// - `usize` - Command index separating base-scene commands from top-layer portals.
    #[inline(always)]
    pub(crate) fn finalize_base_layer(&mut self, split_index: usize) {
        let Self {
            portal_split_index,
            arena,
            ..
        } = self;
        *portal_split_index = split_index;
        arena.base_layer_finalized = true;
        arena.base_digest_valid.set(false);
    }

    /// Lazily computes and caches the base-layer digest and monotonic version for `[0..portal_split_index]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic base-layer version incremented only when base commands change.
    #[inline]
    fn ensure_base_layer_version(&self) -> u64 {
        let Self {
            commands,
            portal_split_index,
            arena,
            ..
        } = self;
        if arena.base_digest_valid.get() {
            return arena.base_layer_version.get();
        }
        let split: usize = (*portal_split_index).min(commands.len());
        let mut digest: u64 = arena.seed_hash;
        for cmd in commands[..split].iter() {
            Self::fold_command_full(&mut digest, cmd);
        }
        Self::mix_hash(&mut digest, split as u64);
        arena.cur_base_digest.set(digest);
        let cur_ver: u64 = arena.base_layer_version.get();
        let next_ver: u64 = if cur_ver == 0 || digest != arena.prev_base_digest.get() {
            let bumped: u64 = cur_ver.wrapping_add(1).max(1);
            arena.base_layer_version.set(bumped);
            bumped
        } else {
            cur_ver
        };
        arena.base_digest_valid.set(true);
        next_ver
    }

    /// Returns the monotonic base-layer version counter (`0` before the first finalized paint).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic base-layer version incremented only when base commands change.
    #[inline]
    #[must_use]
    pub fn base_layer_version(&self) -> u64 {
        let Self { arena, .. } = self;
        if !arena.base_layer_finalized {
            return arena.base_layer_version.get();
        }
        self.ensure_base_layer_version()
    }

    /// Returns total emitted command count.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of commands.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_commands().len()
    }

    /// Returns true when the display list contains zero commands.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `bool` - True if empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_commands().is_empty()
    }

    /// Folds a 64-bit value into an FNV-1a accumulator.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Mutable hash accumulator.
    /// - `u64` - Value to fold into the digest.
    #[inline(always)]
    fn mix_hash(hash: &mut u64, value: u64) {
        *hash ^= value;
        *hash = hash.wrapping_mul(FNV1A_PRIME);
    }

    /// Folds a byte slice into an FNV-1a accumulator 8 bytes at a time for fast base-layer digesting.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Running hash accumulator.
    /// - `&[u8]` - UTF-8 text byte slice.
    #[inline]
    fn fold_bytes_wordwise(hash: &mut u64, bytes: &[u8]) {
        Self::mix_hash(hash, bytes.len() as u64);
        let (chunks, rem): (&[[u8; 8]], &[u8]) = bytes.as_chunks::<8>();
        for chunk in chunks.iter() {
            Self::mix_hash(hash, u64::from_ne_bytes(*chunk));
        }
        if !rem.is_empty() {
            let mut tail: u64 = 0;
            for (idx, &blue_val) in rem.iter().enumerate() {
                tail |= (blue_val as u64) << (idx * 8);
            }
            Self::mix_hash(hash, tail);
        }
    }

    /// Folds a single `DrawCommand` with full visual fidelity into a running base-layer or canvas digest.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Running FNV-1a accumulator.
    /// - `&DrawCommand` - Command to fold.
    #[inline]
    pub(crate) fn fold_command_full(hash: &mut u64, cmd: &DrawCommand) {
        match cmd {
            DrawCommand::Clear(char_item) => {
                Self::mix_hash(hash, 1);
                Self::mix_hash(hash, u32::from_le_bytes(char_item.to_rgba_bytes()) as u64);
            }
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } => {
                Self::mix_hash(hash, 2);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((u32::from_le_bytes(color.to_rgba_bytes()) as u64) << 32)
                        | (u32::from_le_bytes(border.get_color().to_rgba_bytes()) as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.get_top_left().to_bits() as u64) << 32)
                        | (radius.get_top_right().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.get_bottom_right().to_bits() as u64) << 32)
                        | (radius.get_bottom_left().to_bits() as u64),
                );
                Self::mix_hash(hash, border.get_width().to_bits() as u64);
            }
            DrawCommand::LinearGradientRect {
                rect,
                gradient,
                radius,
            } => {
                Self::mix_hash(hash, 3);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((u32::from_le_bytes(gradient.get_start_color().to_rgba_bytes()) as u64) << 32)
                        | (u32::from_le_bytes(gradient.get_end_color().to_rgba_bytes()) as u64),
                );
                Self::mix_hash(
                    hash,
                    ((gradient.get_angle_deg().to_bits() as u64) << 32)
                        | (radius.max_radius().to_bits() as u64),
                );
            }
            DrawCommand::RadialGradientRect {
                rect,
                gradient,
                radius,
            } => {
                Self::mix_hash(hash, 17);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((u32::from_le_bytes(gradient.get_inner_color().to_rgba_bytes()) as u64) << 32)
                        | (u32::from_le_bytes(gradient.get_outer_color().to_rgba_bytes()) as u64),
                );
                Self::mix_hash(
                    hash,
                    ((gradient.get_center_x().to_bits() as u64) << 32)
                        | (gradient.get_center_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((gradient.get_radius().to_bits() as u64) << 32)
                        | (radius.max_radius().to_bits() as u64),
                );
            }
            DrawCommand::ConicGradientRect {
                rect,
                gradient,
                radius,
            } => {
                Self::mix_hash(hash, 18);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((u32::from_le_bytes(gradient.get_start_color().to_rgba_bytes()) as u64) << 32)
                        | (u32::from_le_bytes(gradient.get_end_color().to_rgba_bytes()) as u64),
                );
                Self::mix_hash(
                    hash,
                    ((gradient.get_center_x().to_bits() as u64) << 32)
                        | (gradient.get_center_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((gradient.get_start_angle_deg().to_bits() as u64) << 32)
                        | (radius.max_radius().to_bits() as u64),
                );
            }
            DrawCommand::BoxShadow {
                rect,
                radius,
                shadow,
            } => {
                Self::mix_hash(hash, 4);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((shadow.get_offset_x().to_bits() as u64) << 32)
                        | (shadow.get_offset_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((shadow.get_blur_radius().to_bits() as u64) << 32)
                        | (shadow.get_spread_radius().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.max_radius().to_bits() as u64) << 32)
                        | (u32::from_le_bytes(shadow.get_color().to_rgba_bytes()) as u64),
                );
            }
            DrawCommand::BackdropBlur {
                rect,
                radius,
                blur_radius,
            } => {
                Self::mix_hash(hash, 15);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.max_radius().to_bits() as u64) << 32) | (blur_radius.to_bits() as u64),
                );
            }
            DrawCommand::TextRun { rect, text, style } => {
                Self::mix_hash(hash, 5);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                let style_flags: u64 = (style.get_family() as u64)
                    | ((style.get_weight() as u64) << 8)
                    | ((style.get_align() as u64) << 16)
                    | ((style.get_overflow() as u64) << 20)
                    | (u64::from(style.get_italic()) << 24)
                    | (u64::from(style.get_underline()) << 25)
                    | (u64::from(style.get_strikethrough()) << 26)
                    | ((u32::from_le_bytes(style.get_color().to_rgba_bytes()) as u64) << 32);
                Self::mix_hash(hash, style_flags);
                Self::mix_hash(
                    hash,
                    ((style.get_font_size().to_bits() as u64) << 32)
                        | (style.get_line_height().to_bits() as u64),
                );
                Self::mix_hash(hash, style.get_letter_spacing().to_bits() as u64);
                Self::fold_bytes_wordwise(hash, text.as_bytes());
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
                Self::mix_hash(hash, 13);
                Self::mix_hash(
                    hash,
                    ((text_rect.get_x().to_bits() as u64) << 32)
                        | (text_rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((text_rect.get_width().to_bits() as u64) << 32)
                        | (text_rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((content_rect.get_x().to_bits() as u64) << 32)
                        | (content_rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((content_rect.get_width().to_bits() as u64) << 32)
                        | (content_rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((caret_height.to_bits() as u64) << 32)
                        | (style.get_font_size().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((style.get_line_height().to_bits() as u64) << 32)
                        | (style.get_letter_spacing().to_bits() as u64),
                );
                let caret_style_flags: u64 = (style.get_family() as u64)
                    | ((style.get_weight() as u64) << 8)
                    | ((style.get_align() as u64) << 16)
                    | ((style.get_overflow() as u64) << 20)
                    | (u64::from(style.get_italic()) << 24)
                    | (u64::from(*multiline) << 25)
                    | ((u32::from_le_bytes(color.to_rgba_bytes()) as u64) << 32);
                Self::mix_hash(hash, caret_style_flags);
                Self::fold_bytes_wordwise(hash, text.as_bytes());
            }
            DrawCommand::Image {
                rect,
                buffer,
                radius,
                opacity,
            } => {
                Self::mix_hash(hash, 6);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((buffer.get_width() as u64) << 32) | (buffer.get_height() as u64),
                );
                Self::mix_hash(
                    hash,
                    RawAddr::from_ptr(buffer.get_pixels().as_ptr()).as_usize() as u64,
                );
                Self::mix_hash(
                    hash,
                    ((radius.max_radius().to_bits() as u64) << 32) | (opacity.to_bits() as u64),
                );
            }
            DrawCommand::SharedImage {
                rect,
                width,
                height,
                pixels,
                radius,
                opacity,
            } => {
                Self::mix_hash(hash, 6);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(hash, ((*width as u64) << 32) | (*height as u64));
                Self::mix_hash(hash, RawAddr::from_ptr(pixels.as_ptr()).as_usize() as u64);
                Self::mix_hash(
                    hash,
                    ((radius.max_radius().to_bits() as u64) << 32) | (opacity.to_bits() as u64),
                );
            }
            DrawCommand::Line {
                from,
                to,
                color,
                width,
            } => {
                Self::mix_hash(hash, 7);
                Self::mix_hash(
                    hash,
                    ((from.get_x().to_bits() as u64) << 32) | (from.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((to.get_x().to_bits() as u64) << 32) | (to.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((u32::from_le_bytes(color.to_rgba_bytes()) as u64) << 32)
                        | (width.to_bits() as u64),
                );
            }
            DrawCommand::DashedLine {
                from,
                to,
                color,
                width,
                dash,
            } => {
                Self::mix_hash(hash, 19);
                Self::mix_hash(
                    hash,
                    ((from.get_x().to_bits() as u64) << 32) | (from.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((to.get_x().to_bits() as u64) << 32) | (to.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((u32::from_le_bytes(color.to_rgba_bytes()) as u64) << 32)
                        | (width.to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((dash.get_dash_len().to_bits() as u64) << 32)
                        | (dash.get_gap_len().to_bits() as u64),
                );
                Self::mix_hash(hash, dash.get_phase().to_bits() as u64);
            }
            DrawCommand::Circle {
                center,
                radius,
                color,
            } => {
                Self::mix_hash(hash, 8);
                Self::mix_hash(
                    hash,
                    ((center.get_x().to_bits() as u64) << 32) | (center.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.to_bits() as u64) << 32)
                        | (u32::from_le_bytes(color.to_rgba_bytes()) as u64),
                );
            }
            DrawCommand::Triangle { p0, p1, p2, color } => {
                Self::mix_hash(hash, 9);
                Self::mix_hash(
                    hash,
                    ((p0.get_x().to_bits() as u64) << 32) | (p0.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((p1.get_x().to_bits() as u64) << 32) | (p1.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((p2.get_x().to_bits() as u64) << 32) | (p2.get_y().to_bits() as u64),
                );
                Self::mix_hash(hash, u32::from_le_bytes(color.to_rgba_bytes()) as u64);
            }
            DrawCommand::SpriteRegion {
                rect,
                buffer,
                src_rect,
                tint,
            } => {
                Self::mix_hash(hash, 10);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    RawAddr::from_ptr(buffer.get_pixels().as_ptr()).as_usize() as u64,
                );
                Self::mix_hash(
                    hash,
                    ((src_rect.get_x().to_bits() as u64) << 32)
                        | (src_rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(hash, u32::from_le_bytes(tint.to_rgba_bytes()) as u64);
            }
            DrawCommand::ExternalSurface { rect, radius } => {
                Self::mix_hash(hash, 15);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(hash, radius.max_radius().to_bits() as u64);
            }
            DrawCommand::PushClip(red_val) => {
                Self::mix_hash(hash, 11);
                Self::mix_hash(
                    hash,
                    ((red_val.get_x().to_bits() as u64) << 32) | (red_val.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((red_val.get_width().to_bits() as u64) << 32)
                        | (red_val.get_height().to_bits() as u64),
                );
            }
            DrawCommand::PushRoundedClip { rect, radius } => {
                Self::mix_hash(hash, 14);
                Self::mix_hash(
                    hash,
                    ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((rect.get_width().to_bits() as u64) << 32)
                        | (rect.get_height().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.get_top_left().to_bits() as u64) << 32)
                        | (radius.get_top_right().to_bits() as u64),
                );
                Self::mix_hash(
                    hash,
                    ((radius.get_bottom_right().to_bits() as u64) << 32)
                        | (radius.get_bottom_left().to_bits() as u64),
                );
            }
            DrawCommand::PopClip => {
                Self::mix_hash(hash, 12);
            }
        }
    }

    /// Returns the O(1) incrementally maintained 64-bit FNV-1a digest over the display list.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic command-stream digest.
    #[inline]
    #[must_use]
    pub fn fast_hash(&self) -> u64 {
        let mut hash: u64 = self.fast_digest();
        Self::mix_hash(&mut hash, self.get_commands().len() as u64);
        hash
    }

    /// Returns a lazy monotonic base-layer cache token for lossless portal backdrop reuse without hashing non-portal frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Display list reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero base-layer version or digest.
    #[inline]
    #[must_use]
    pub fn base_layer_hash(&self) -> u64 {
        let Self { arena, .. } = self;
        if arena.base_layer_finalized {
            let _: u64 = self.ensure_base_layer_version();
            let digest: u64 = arena.cur_base_digest.get();
            return if digest == 0 { 1 } else { digest };
        }
        let hash: u64 = self.fast_hash();
        if hash == 0 { 1 } else { hash }
    }
}

/// Default constructor for `PaintFragmentCache` initializing fixed-capacity canvas stability slots.
impl Default for PaintFragmentCache {
    /// Creates an empty `PaintFragmentCache` with zeroed stability slots and telemetry counters.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty fragment cache.
    fn default() -> Self {
        Self {
            has_last_scene: false,
            last_scene_sig: PaintSceneSignature::default(),
            last_has_canvas: false,
            slots: Vec::new(),
            cmd_slab: Vec::new(),
            text_slab: Vec::new(),
            canvas_stability: [CanvasStabilityEntry::default(); CANVAS_STABILITY_SLOTS],
            scroll_indices: Vec::new(),
            whole_list_hits: 0,
            fragment_hits: 0,
            fragment_misses: 0,
            fragment_evictions: 0,
            scroll_index_hits: 0,
        }
    }
}

/// Telemetry and invalidation helpers for `PaintFragmentCache`.
impl PaintFragmentCache {
    /// Clears cached whole-list signature, canvas stability records, and all retained subtree fragments.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fragment cache reference.
    pub fn clear(&mut self) {
        let Self {
            has_last_scene,
            last_has_canvas,
            slots,
            cmd_slab,
            text_slab,
            canvas_stability,
            scroll_indices,
            ..
        } = self;
        *has_last_scene = false;
        *last_has_canvas = false;
        slots.fill(RetainedPaintFragment::default());
        cmd_slab.clear();
        text_slab.clear();
        for entry in canvas_stability.iter_mut() {
            *entry = CanvasStabilityEntry::default();
        }
        for scroll_idx in scroll_indices.iter_mut() {
            scroll_idx.occupied = false;
            scroll_idx.valid_monotonic = false;
            scroll_idx.entries.clear();
        }
    }

    /// Returns cumulative retention telemetry `(whole_list_hits, fragment_hits, fragment_misses, fragment_evictions)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Fragment cache reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, u64, u64)` - Tuple of whole-list hits, fragment hits, misses, and evictions.
    #[must_use]
    pub fn stats(&self) -> (u64, u64, u64, u64) {
        (
            self.get_whole_list_hits(),
            self.get_fragment_hits(),
            self.get_fragment_misses(),
            self.get_fragment_evictions(),
        )
    }

    /// Ensures the bounded direct-mapped slot table and flat command/text slabs are pre-allocated once for zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fragment cache reference.
    #[inline]
    fn ensure_slots(&mut self) {
        let Self {
            slots,
            cmd_slab,
            text_slab,
            scroll_indices,
            ..
        } = self;
        if slots.len() != PAINT_FRAGMENT_CACHE_SLOTS {
            slots.resize(PAINT_FRAGMENT_CACHE_SLOTS, RetainedPaintFragment::default());
        }
        if scroll_indices.len() != PAINT_SCROLL_INDEX_SLOTS {
            scroll_indices.resize(PAINT_SCROLL_INDEX_SLOTS, ScrollChildIndex::default());
        }
        if cmd_slab.capacity() < 512 {
            cmd_slab.reserve(512 - cmd_slab.len());
        }
        if text_slab.capacity() < 8_192 {
            text_slab.reserve(8_192 - text_slab.len());
        }
    }

    /// Converts one `DrawCommand` into a slab-backed `CachedDrawCommand`, writing any text bytes into `text_dst` at `*text_cursor`.
    ///
    /// # Arguments
    ///
    /// - `&DrawCommand` - Source display-list draw command.
    /// - `&mut [u8]` - Destination UTF-8 byte buffer slice (either in-place slot or freshly extended tail).
    /// - `&mut usize` - Running write cursor within `text_dst`.
    /// - `usize` - Absolute base byte offset of `text_dst` inside `text_slab`.
    ///
    /// # Returns
    ///
    /// - `CachedDrawCommand` - Zero-String slab-backed draw command.
    #[inline]
    fn encode_cached_command(
        cmd: &DrawCommand,
        text_dst: &mut [u8],
        text_cursor: &mut usize,
        text_base: usize,
    ) -> CachedDrawCommand {
        match cmd {
            DrawCommand::Clear(char_item) => CachedDrawCommand::Clear(*char_item),
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } => CachedDrawCommand::FillRoundedRect {
                rect: *rect,
                color: *color,
                radius: *radius,
                border: *border,
            },
            DrawCommand::LinearGradientRect {
                rect,
                gradient,
                radius,
            } => CachedDrawCommand::LinearGradientRect {
                rect: *rect,
                gradient: *gradient,
                radius: *radius,
            },
            DrawCommand::RadialGradientRect {
                rect,
                gradient,
                radius,
            } => CachedDrawCommand::RadialGradientRect {
                rect: *rect,
                gradient: *gradient,
                radius: *radius,
            },
            DrawCommand::ConicGradientRect {
                rect,
                gradient,
                radius,
            } => CachedDrawCommand::ConicGradientRect {
                rect: *rect,
                gradient: *gradient,
                radius: *radius,
            },
            DrawCommand::BoxShadow {
                rect,
                radius,
                shadow,
            } => CachedDrawCommand::BoxShadow {
                rect: *rect,
                radius: *radius,
                shadow: *shadow,
            },
            DrawCommand::BackdropBlur {
                rect,
                radius,
                blur_radius,
            } => CachedDrawCommand::BackdropBlur {
                rect: *rect,
                radius: *radius,
                blur_radius: *blur_radius,
            },
            DrawCommand::TextRun { rect, text, style } => {
                let bytes: &[u8] = text.as_bytes();
                let start_rel: usize = *text_cursor;
                let end_rel: usize = start_rel.saturating_add(bytes.len());
                text_dst[start_rel..end_rel].copy_from_slice(bytes);
                *text_cursor = end_rel;
                CachedDrawCommand::TextRun {
                    rect: *rect,
                    text_start: (text_base.saturating_add(start_rel)) as u32,
                    text_len: bytes.len() as u32,
                    style: *style,
                }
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
                let bytes: &[u8] = text.as_bytes();
                let start_rel: usize = *text_cursor;
                let end_rel: usize = start_rel.saturating_add(bytes.len());
                text_dst[start_rel..end_rel].copy_from_slice(bytes);
                *text_cursor = end_rel;
                CachedDrawCommand::TextCaret {
                    text_rect: *text_rect,
                    content_rect: *content_rect,
                    text_start: (text_base.saturating_add(start_rel)) as u32,
                    text_len: bytes.len() as u32,
                    style: *style,
                    caret_height: *caret_height,
                    color: *color,
                    multiline: *multiline,
                }
            }
            DrawCommand::Image {
                rect,
                buffer,
                radius,
                opacity,
            } => CachedDrawCommand::Image {
                rect: *rect,
                buffer: buffer.clone(),
                radius: *radius,
                opacity: *opacity,
            },
            DrawCommand::SharedImage {
                rect,
                width,
                height,
                pixels,
                radius,
                opacity,
            } => CachedDrawCommand::SharedImage {
                rect: *rect,
                width: *width,
                height: *height,
                pixels: Arc::clone(pixels),
                radius: *radius,
                opacity: *opacity,
            },
            DrawCommand::Line {
                from,
                to,
                color,
                width,
            } => CachedDrawCommand::Line {
                from: *from,
                to: *to,
                color: *color,
                width: *width,
            },
            DrawCommand::DashedLine {
                from,
                to,
                color,
                width,
                dash,
            } => CachedDrawCommand::DashedLine {
                from: *from,
                to: *to,
                color: *color,
                width: *width,
                dash: *dash,
            },
            DrawCommand::Circle {
                center,
                radius,
                color,
            } => CachedDrawCommand::Circle {
                center: *center,
                radius: *radius,
                color: *color,
            },
            DrawCommand::Triangle { p0, p1, p2, color } => CachedDrawCommand::Triangle {
                p0: *p0,
                p1: *p1,
                p2: *p2,
                color: *color,
            },
            DrawCommand::SpriteRegion {
                rect,
                buffer,
                src_rect,
                tint,
            } => CachedDrawCommand::SpriteRegion {
                rect: *rect,
                buffer: buffer.clone(),
                src_rect: *src_rect,
                tint: *tint,
            },
            DrawCommand::ExternalSurface { rect, radius } => CachedDrawCommand::ExternalSurface {
                rect: *rect,
                radius: *radius,
            },
            DrawCommand::PushClip(rect) => CachedDrawCommand::PushClip(*rect),
            DrawCommand::PushRoundedClip { rect, radius } => CachedDrawCommand::PushRoundedClip {
                rect: *rect,
                radius: *radius,
            },
            DrawCommand::PopClip => CachedDrawCommand::PopClip,
        }
    }

    /// Captures `cmd_slice` into `slot_idx` inside the pre-allocated flat command and text slabs with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fragment cache reference.
    /// - `usize` - Direct-mapped slot index in `0..PAINT_FRAGMENT_CACHE_SLOTS`.
    /// - `(NodeId, u32, u32, Point, u64, u64)` - Metadata `(node_id, phys_scale_milli, opacity_bits, offset_phys, geom_hash, style_text_hash)`.
    /// - `(usize, u64, Rect, Point, bool)` - O(1) fast-hit key `(tree_ptr, subtree_paint_epoch, raw_bounds, node_scroll, clipped_at_capture)`.
    /// - `&[DrawCommand]` - Commands emitted for this subtree.
    fn capture_fragment(
        &mut self,
        slot_idx: usize,
        meta: (NodeId, u32, u32, Point, u64, u64),
        fast_key: (usize, u64, Rect, Point, bool),
        cmd_slice: &[DrawCommand],
    ) {
        let (node_id, phys_scale_milli, opacity_bits, offset_phys, geom_hash, style_text_hash): (
            NodeId,
            u32,
            u32,
            Point,
            u64,
            u64,
        ) = meta;
        let (tree_ptr, subtree_paint_epoch, raw_bounds, node_scroll, clipped_at_capture): (
            usize,
            u64,
            Rect,
            Point,
            bool,
        ) = fast_key;
        let Self {
            slots,
            cmd_slab,
            text_slab,
            fragment_misses,
            fragment_evictions,
            ..
        } = self;
        if slot_idx >= slots.len() {
            return;
        }
        *fragment_misses = fragment_misses.wrapping_add(1);
        let need_cmds: usize = cmd_slice.len();
        let mut need_text: usize = 0;
        for cmd in cmd_slice.iter() {
            match cmd {
                DrawCommand::TextRun { text, .. } | DrawCommand::TextCaret { text, .. } => {
                    need_text = need_text.saturating_add(text.len());
                }
                _ => {}
            }
        }
        if need_cmds > PAINT_FRAGMENT_CMD_SLAB_CAP || need_text > PAINT_FRAGMENT_TEXT_SLAB_CAP {
            return;
        }
        let existing: RetainedPaintFragment = slots[slot_idx];
        if existing.occupied && existing.node_id != node_id {
            *fragment_evictions = fragment_evictions.wrapping_add(1);
        }
        if existing.occupied
            && need_cmds <= (existing.cmd_cap as usize)
            && need_text <= (existing.text_cap as usize)
        {
            let cmd_base: usize = existing.cmd_start as usize;
            let text_base: usize = existing.text_start as usize;
            let text_end: usize = text_base.saturating_add(need_text);
            let mut text_cursor: usize = 0;
            let text_dst: &mut [u8] = &mut text_slab[text_base..text_end];
            for (item_index, cmd) in cmd_slice.iter().enumerate() {
                cmd_slab[cmd_base + item_index] =
                    Self::encode_cached_command(cmd, text_dst, &mut text_cursor, text_base);
            }
            slots[slot_idx] = RetainedPaintFragment {
                occupied: true,
                node_id,
                phys_scale_milli,
                opacity_bits,
                offset_phys,
                tree_ptr,
                subtree_paint_epoch,
                raw_bounds,
                node_scroll,
                clipped_at_capture,
                geom_hash,
                style_text_hash,
                cmd_start: existing.cmd_start,
                cmd_len: need_cmds as u32,
                cmd_cap: existing.cmd_cap,
                text_start: existing.text_start,
                text_cap: existing.text_cap,
            };
            return;
        }
        if cmd_slab.len().saturating_add(need_cmds) > PAINT_FRAGMENT_CMD_SLAB_CAP
            || text_slab.len().saturating_add(need_text) > PAINT_FRAGMENT_TEXT_SLAB_CAP
        {
            let mut evicted: u64 = 0;
            for source_val in slots.iter_mut() {
                if source_val.occupied {
                    evicted = evicted.saturating_add(1);
                    *source_val = RetainedPaintFragment::default();
                }
            }
            *fragment_evictions = fragment_evictions.wrapping_add(evicted);
            cmd_slab.clear();
            text_slab.clear();
        }
        let cmd_start: usize = cmd_slab.len();
        let text_base: usize = text_slab.len();
        let text_end: usize = text_base.saturating_add(need_text);
        text_slab.resize(text_end, 0);
        let mut text_cursor: usize = 0;
        let text_dst: &mut [u8] = &mut text_slab[text_base..text_end];
        for cmd in cmd_slice.iter() {
            cmd_slab.push(Self::encode_cached_command(
                cmd,
                text_dst,
                &mut text_cursor,
                text_base,
            ));
        }
        slots[slot_idx] = RetainedPaintFragment {
            occupied: true,
            node_id,
            phys_scale_milli,
            opacity_bits,
            offset_phys,
            tree_ptr,
            subtree_paint_epoch,
            raw_bounds,
            node_scroll,
            clipped_at_capture,
            geom_hash,
            style_text_hash,
            cmd_start: cmd_start as u32,
            cmd_len: need_cmds as u32,
            cmd_cap: need_cmds as u32,
            text_start: text_base as u32,
            text_cap: need_text as u32,
        };
    }

    /// Records the commands emitted by one `NodeKind::Canvas` and returns `true` only if the canvas is dynamic or unverified.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fragment cache reference.
    /// - `NodeId` - Canvas node handle.
    /// - `u32` - Quantized physical scale (`(scale * 1000.0).round() as u32`).
    /// - `Rect` - Canvas logical bounds.
    /// - `u64` - Active `SceneTree::revision`.
    /// - `&[DrawCommand]` - Commands emitted by the canvas callback on this frame.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the canvas must disable whole-list retention; `false` when proven static pure-vector.
    #[inline]
    fn record_canvas_output(
        &mut self,
        node_id: NodeId,
        phys_scale_milli: u32,
        bounds: Rect,
        tree_revision: u64,
        cmds: &[DrawCommand],
    ) -> bool {
        let slot_idx: usize = (node_id.get_index() as usize) & (CANVAS_STABILITY_SLOTS - 1);
        let Self {
            canvas_stability, ..
        } = self;
        let slot: &mut CanvasStabilityEntry = &mut canvas_stability[slot_idx];
        let mut has_raster: bool = false;
        let mut cmd_hash: u64 = FNV1A_OFFSET_BASIS;
        for cmd in cmds.iter() {
            if matches!(
                cmd,
                DrawCommand::Image { .. }
                    | DrawCommand::SharedImage { .. }
                    | DrawCommand::SpriteRegion { .. }
                    | DrawCommand::ExternalSurface { .. }
            ) {
                has_raster = true;
                break;
            }
            DisplayList::fold_command_full(&mut cmd_hash, cmd);
        }
        if has_raster {
            *slot = CanvasStabilityEntry {
                node_id,
                phys_scale_milli,
                bounds,
                tree_revision,
                cmd_hash: 0,
                stable_hits: 0,
                proven_dynamic: true,
                occupied: true,
            };
            return true;
        }
        if slot.occupied
            && slot.node_id == node_id
            && slot.phys_scale_milli == phys_scale_milli
            && slot.bounds == bounds
        {
            if slot.proven_dynamic {
                return true;
            }
            if slot.cmd_hash == cmd_hash {
                slot.tree_revision = tree_revision;
                slot.stable_hits = slot.stable_hits.saturating_add(1);
                return slot.stable_hits < 2;
            }
            if slot.tree_revision == tree_revision {
                slot.proven_dynamic = true;
                return true;
            }
            slot.tree_revision = tree_revision;
            slot.cmd_hash = cmd_hash;
            slot.stable_hits = 1;
            return true;
        }
        *slot = CanvasStabilityEntry {
            node_id,
            phys_scale_milli,
            bounds,
            tree_revision,
            cmd_hash,
            stable_hits: 1,
            proven_dynamic: false,
            occupied: true,
        };
        true
    }
}

/// Scene-to-display-list compilation pass.
impl PaintPass {
    /// Computes a deterministic 64-bit signature of the active text selection state.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    ///
    /// # Returns
    ///
    /// - `u64` - Selection digest (`0` when no text selection is active).
    #[inline]
    #[must_use]
    fn text_selection_sig(tree: &SceneTree) -> u64 {
        let mut height_val: u64 = 0;
        if let Some(sel) = tree.text_selection()
            && !sel.is_empty()
        {
            let anchor_id: NodeId = sel.get_anchor_node();
            let focus_id: NodeId = sel.get_focus_node();
            height_val =
                ((anchor_id.get_index() as u64) << 32) | (anchor_id.get_generation() as u64);
            height_val =
                (height_val ^ (sel.get_anchor_char() as u64)).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
            let focus_bits: u64 =
                ((focus_id.get_index() as u64) << 32) | (focus_id.get_generation() as u64);
            height_val = (height_val ^ focus_bits).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
            height_val =
                (height_val ^ (sel.get_focus_char() as u64)).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
            if height_val == 0 {
                height_val = 1;
            }
        }
        if tree.is_touch_selection_active() {
            let touch_flags: u64 = if tree.get_touch_selection_dragging() {
                0xA55A_0003
            } else {
                0xA55A_0001
            };
            height_val = (height_val ^ touch_flags).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
            if let Some(input_id) = tree.touch_selection_input_node() {
                let in_bits: u64 =
                    ((input_id.get_index() as u64) << 32) | (input_id.get_generation() as u64);
                height_val = (height_val ^ in_bits).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
                if let Some(node) = tree.get_node(input_id)
                    && let NodeKind::Input(state) = node.get_kind()
                    && let Some((s, e)) = state.selection_char_range()
                {
                    height_val = (height_val ^ (s as u64)).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
                    height_val = (height_val ^ (e as u64)).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
                }
            }
            if height_val == 0 {
                height_val = 2;
            }
        }
        height_val
    }

    /// Folds one `u64` word into a running FxHash accumulator.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Running hash accumulator.
    /// - `u64` - Word to fold.
    #[inline(always)]
    fn fx_fold(hash: &mut u64, word: u64) {
        *hash = (*hash ^ word).wrapping_mul(PAINT_FRAGMENT_FX_MULT);
    }

    /// Folds a `Rect`'s exact IEEE-754 bit pattern into `hash`.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Running hash accumulator.
    /// - `Rect` - Rectangle to hash.
    #[inline(always)]
    fn fx_fold_rect(hash: &mut u64, rect: Rect) {
        let lo: u64 = ((rect.get_x().to_bits() as u64) << 32) | (rect.get_y().to_bits() as u64);
        let hi: u64 =
            ((rect.get_width().to_bits() as u64) << 32) | (rect.get_height().to_bits() as u64);
        Self::fx_fold(hash, lo);
        Self::fx_fold(hash, hi);
    }

    /// Folds a `PaintStyle`'s visual fields into `hash`.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Running hash accumulator.
    /// - `&PaintStyle` - Paint style reference.
    #[inline]
    fn fx_fold_paint(hash: &mut u64, paint: &PaintStyle) {
        let bg_bits: u64 = paint
            .background_color()
            .map(|color_value: Color| {
                u32::from_le_bytes(color_value.to_rgba_bytes()) as u64 | (1_u64 << 32)
            })
            .unwrap_or(0);
        Self::fx_fold(hash, bg_bits);
        if let Some(grad) = paint.background_gradient() {
            let g0: u64 = u32::from_le_bytes(grad.get_start_color().to_rgba_bytes()) as u64;
            let g1: u64 = u32::from_le_bytes(grad.get_end_color().to_rgba_bytes()) as u64;
            Self::fx_fold(hash, (g0 << 32) | g1);
            Self::fx_fold(hash, grad.get_angle_deg().to_bits() as u64 | (1_u64 << 33));
        }
        let border: Border = paint.get_border();
        let b_word: u64 = ((border.get_width().to_bits() as u64) << 32)
            | (u32::from_le_bytes(border.get_color().to_rgba_bytes()) as u64);
        Self::fx_fold(hash, b_word);
        let red_val: CornerRadius = paint.get_radius();
        let r0: u64 = ((red_val.get_top_left().to_bits() as u64) << 32)
            | (red_val.get_top_right().to_bits() as u64);
        let r1: u64 = ((red_val.get_bottom_right().to_bits() as u64) << 32)
            | (red_val.get_bottom_left().to_bits() as u64);
        Self::fx_fold(hash, r0);
        Self::fx_fold(hash, r1);
        Self::fx_fold(hash, paint.get_opacity().to_bits() as u64);
        if let Some(sh) = paint.box_shadow() {
            let s0: u64 =
                ((sh.get_offset_x().to_bits() as u64) << 32) | (sh.get_offset_y().to_bits() as u64);
            let s1: u64 = ((sh.get_blur_radius().to_bits() as u64) << 32)
                | (sh.get_spread_radius().to_bits() as u64);
            Self::fx_fold(hash, s0);
            Self::fx_fold(hash, s1);
            Self::fx_fold(
                hash,
                u32::from_le_bytes(sh.get_color().to_rgba_bytes()) as u64 | (1_u64 << 34),
            );
        }
    }

    /// Folds a `TextStyle` and UTF-8 string bytes into `hash`.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Running hash accumulator.
    /// - `&TextStyle` - Typography style reference.
    /// - `&str` - Text content slice.
    #[inline]
    fn fx_fold_text(hash: &mut u64, text_style: &TextStyle, text: &str) {
        let m0: u64 = ((text_style.get_font_size().to_bits() as u64) << 32)
            | (text_style.get_line_height().to_bits() as u64);
        let m1: u64 = ((text_style.get_letter_spacing().to_bits() as u64) << 32)
            | (u32::from_le_bytes(text_style.get_color().to_rgba_bytes()) as u64);
        let flags: u64 = (text_style.get_family() as u64)
            | ((text_style.get_weight() as u64) << 8)
            | ((text_style.get_align() as u64) << 16)
            | ((text_style.get_overflow() as u64) << 24)
            | (u64::from(text_style.get_italic()) << 32)
            | (u64::from(text_style.get_underline()) << 33)
            | (u64::from(text_style.get_strikethrough()) << 34);
        Self::fx_fold(hash, m0);
        Self::fx_fold(hash, m1);
        Self::fx_fold(hash, flags);
        let bytes: &[u8] = text.as_bytes();
        Self::fx_fold(hash, bytes.len() as u64);
        let (chunks, rem): (&[[u8; 8]], &[u8]) = bytes.as_chunks::<8>();
        for chunk in chunks.iter() {
            Self::fx_fold(hash, u64::from_ne_bytes(*chunk));
        }
        if !rem.is_empty() {
            let mut tail: u64 = 0;
            for (idx, &blue_val) in rem.iter().enumerate() {
                tail |= (blue_val as u64) << (idx * 8);
            }
            Self::fx_fold(hash, tail);
        }
    }

    /// Quantizes a DPI scale factor into integer milli-units (`1.25 -> 1250`, `2.625 -> 2625`, `3.0 -> 3000`).
    ///
    /// # Arguments
    ///
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `u32` - Quantized physical scale key in milli-units.
    #[inline(always)]
    #[must_use]
    fn quantize_scale_milli(scale: f32) -> u32 {
        (scale.max(0.5) * 1000.0).round() as u32
    }

    /// Recursively fingerprints children of a cacheable container up to bounded depth and node count.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Parent container node handle whose children are fingerprinted.
    /// - `usize` - Current nesting depth (`1..=PAINT_FRAGMENT_MAX_DEPTH`).
    /// - `Option<(Point, Rect, f32, f32)>` - Optional `(offset_phys, cull_rect, scale, inv_scale)` when ancestor overflow is unclipped.
    /// - `(Option<NodeId>, bool)` - Active `(hover_target, has_text_selection)` state.
    /// - `&mut (usize, u64, u64)` - Mutable `(nodes_visited, geom_hash, style_text_hash)` accumulator.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all descendants are pure, clean, and eligible for retained fragment caching.
    #[inline]
    #[must_use]
    fn fingerprint_subtree_children(
        tree: &SceneTree,
        parent: NodeId,
        depth: usize,
        unclipped_cull: Option<(Point, Rect, f32, f32)>,
        focus_pair: (Option<NodeId>, bool),
        acc: &mut (usize, u64, u64),
    ) -> bool {
        let child_count: usize = tree.child_count(parent);
        if depth > PAINT_FRAGMENT_MAX_DEPTH || child_count > PAINT_FRAGMENT_MAX_CHILDREN {
            return false;
        }
        let (active_hover_target, has_text_sel): (Option<NodeId>, bool) = focus_pair;
        Self::fx_fold(&mut acc.1, child_count as u64);
        for cid in tree.children_iter(parent) {
            if acc.0 >= PAINT_FRAGMENT_MAX_NODES
                || active_hover_target == Some(cid)
                || (has_text_sel && tree.text_selection_range_for(cid).is_some())
                || tree.backdrop_blur_radius(cid) > 0.0
            {
                return false;
            }
            let Some(child) = tree.get_node(cid) else {
                return false;
            };
            acc.0 += 1;
            let c_inter: InteractionState = child.get_interaction();
            let c_active: bool = c_inter.get_hovered() || c_inter.get_pressed();
            if c_active || c_inter.get_focused() {
                return false;
            }
            let c_style: &Style = child.style_ref();
            let child_is_top_overlay: bool = c_style.layout.get_position() == Position::Fixed
                || (c_style.layout.get_position() == Position::Absolute
                    && c_style.layout.get_z_index() >= 50);
            if child_is_top_overlay || c_style.layout.get_overflow() == Overflow::Scroll {
                return false;
            }
            let c_tag: u64 = match child.get_kind() {
                NodeKind::View | NodeKind::Fragment => 1,
                NodeKind::Text(text) => {
                    Self::fx_fold_text(&mut acc.2, &c_style.text, text.as_str());
                    Self::fx_fold_rect(&mut acc.1, child.layout_box.get_content_bounds());
                    2
                }
                NodeKind::Image(buf) => {
                    Self::fx_fold(&mut acc.2, tree.node_paint_epoch(cid) as u64);
                    Self::fx_fold(
                        &mut acc.2,
                        ((buf.get_width() as u64) << 32) | (buf.get_height() as u64),
                    );
                    Self::fx_fold(
                        &mut acc.2,
                        RawAddr::from_ptr(buf.get_pixels().as_ptr()).as_usize() as u64,
                    );
                    3
                }
                NodeKind::Canvas(CanvasCaching::RetainedStatic) => {
                    Self::fx_fold(&mut acc.2, tree.node_paint_epoch(cid) as u64);
                    if let Some(callback_fn) = child.canvas_callback() {
                        let cb_addr: u64 =
                            RawAddr::from_ptr(Rc::as_ptr(&callback_fn)).as_usize() as u64;
                        Self::fx_fold(&mut acc.2, cb_addr);
                    }
                    4
                }
                NodeKind::Portal
                | NodeKind::Canvas(CanvasCaching::DynamicPerFrame)
                | NodeKind::Input(_)
                | NodeKind::ScrollView => {
                    return false;
                }
            };
            let c_id_bits: u64 = ((cid.get_index() as u64) << 32) | (cid.get_generation() as u64);
            Self::fx_fold(&mut acc.1, c_id_bits);
            let raw_b: Rect = child.layout_box.get_bounds();
            Self::fx_fold_rect(&mut acc.1, raw_b);
            let ct: Transform2D = c_style.paint.get_transform();
            Self::fx_fold(
                &mut acc.1,
                ((ct.get_translate_x().to_bits() as u64) << 32)
                    | (ct.get_translate_y().to_bits() as u64),
            );
            Self::fx_fold(
                &mut acc.1,
                ((ct.get_scale_x().to_bits() as u64) << 32) | (ct.get_scale_y().to_bits() as u64),
            );
            let c_lay_bits: u64 = (c_tag << 40)
                | ((c_style.layout.get_display() as u64) << 32)
                | ((c_style.layout.get_overflow() as u64) << 24)
                | ((c_style.layout.get_z_index() as u32) as u64);
            Self::fx_fold(&mut acc.2, c_lay_bits);
            Self::fx_fold_paint(&mut acc.2, &c_style.paint);
            let mut next_cull_check: Option<(Point, Rect, f32, f32)> = None;
            if let Some((off_phys, cull_rect, scale, inv_scale)) = unclipped_cull {
                let tx_phys: f32 = (ct.get_translate_x() * scale).round();
                let ty_phys: f32 = (ct.get_translate_y() * scale).round();
                let tot_x: f32 = off_phys.get_x() + tx_phys;
                let tot_y: f32 = off_phys.get_y() + ty_phys;
                let rx0: f32 = (raw_b.get_x() * scale).round();
                let ry0: f32 = (raw_b.get_y() * scale).round();
                let rx1: f32 = (raw_b.right() * scale).round();
                let ry1: f32 = (raw_b.bottom() * scale).round();
                let stroke_width: f32 = ((rx1 - rx0).max(0.0) * ct.get_scale_x()).round().max(0.0);
                let sh: f32 = ((ry1 - ry0).max(0.0) * ct.get_scale_y()).round().max(0.0);
                let sdx: f32 = (((rx1 - rx0).max(0.0) - stroke_width) * 0.5).round();
                let sdy: f32 = (((ry1 - ry0).max(0.0) - sh) * 0.5).round();
                let c_bounds: Rect = Rect::new(
                    (rx0 + tot_x + sdx) * inv_scale,
                    (ry0 + tot_y + sdy) * inv_scale,
                    stroke_width * inv_scale,
                    sh * inv_scale,
                );
                let c_vis: Rect = Self::conservative_self_vis_rect(
                    child,
                    c_bounds,
                    &c_style.paint,
                    false,
                    (tot_x, tot_y),
                    scale,
                    inv_scale,
                );
                let c_in_x: bool =
                    c_vis.get_x() >= cull_rect.get_x() && c_vis.right() <= cull_rect.right();
                let c_in_y: bool =
                    c_vis.get_y() >= cull_rect.get_y() && c_vis.bottom() <= cull_rect.bottom();
                if !c_in_x || !c_in_y {
                    return false;
                }
                if c_style.layout.get_overflow() != Overflow::Hidden {
                    let c_scroll: Point = child.layout_box.get_scroll_offset();
                    let next_off: Point = Point::new(
                        tot_x - (c_scroll.get_x() * scale).round(),
                        tot_y - (c_scroll.get_y() * scale).round(),
                    );
                    next_cull_check = Some((next_off, cull_rect, scale, inv_scale));
                }
            }
            if tree.has_children(cid)
                && !Self::fingerprint_subtree_children(
                    tree,
                    cid,
                    depth + 1,
                    next_cull_check,
                    focus_pair,
                    acc,
                )
            {
                return false;
            }
        }
        true
    }

    /// Computes `(geom_hash, style_text_hash)` for an eligible nested container subtree, or `None` if uncacheable.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate container node handle.
    /// - `&SceneNode` - Candidate container node reference.
    /// - `Option<(Point, Rect, f32, f32)>` - Optional child cull-verification context when container overflow is unclipped.
    /// - `(Option<NodeId>, bool)` - Active `(hover_target, has_text_selection)` state.
    ///
    /// # Returns
    ///
    /// - `Option<(u64, u64)>` - Tuple `(geom_hash, style_text_hash)` when the subtree is pure and cache-eligible.
    #[inline]
    #[must_use]
    fn fingerprint_subtree(
        tree: &SceneTree,
        node_id: NodeId,
        node: &SceneNode,
        unclipped_cull: Option<(Point, Rect, f32, f32)>,
        focus_pair: (Option<NodeId>, bool),
    ) -> Option<(u64, u64)> {
        let child_count: usize = tree.child_count(node_id);
        if child_count == 0
            || child_count > PAINT_FRAGMENT_MAX_CHILDREN
            || tree.backdrop_blur_radius(node_id) > 0.0
        {
            return None;
        }
        let style: &Style = node.style_ref();
        let transform: Transform2D = style.paint.get_transform();
        let scroll: Point = node.layout_box.get_scroll_offset();
        let mut geom_h: u64 = child_count as u64;
        Self::fx_fold_rect(&mut geom_h, node.layout_box.get_bounds());
        Self::fx_fold(
            &mut geom_h,
            ((transform.get_translate_x().to_bits() as u64) << 32)
                | (transform.get_translate_y().to_bits() as u64),
        );
        Self::fx_fold(
            &mut geom_h,
            ((transform.get_scale_x().to_bits() as u64) << 32)
                | (transform.get_scale_y().to_bits() as u64),
        );
        Self::fx_fold(
            &mut geom_h,
            ((scroll.get_x().to_bits() as u64) << 32) | (scroll.get_y().to_bits() as u64),
        );
        let mut style_h: u64 =
            ((node_id.get_index() as u64) << 32) | (node_id.get_generation() as u64);
        Self::fx_fold(
            &mut style_h,
            ((style.layout.get_display() as u64) << 40)
                | ((style.layout.get_overflow() as u64) << 32)
                | (style.layout.get_z_index() as u32 as u64),
        );
        Self::fx_fold_paint(&mut style_h, &style.paint);
        let mut acc: (usize, u64, u64) = (0, geom_h, style_h);
        if !Self::fingerprint_subtree_children(
            tree,
            node_id,
            1,
            unclipped_cull,
            focus_pair,
            &mut acc,
        ) {
            return None;
        }
        Some((acc.1, acc.2))
    }

    /// Translates a single physical-pixel-snapped logical coordinate by `d_phys` without cumulative drift across fractional DPRs.
    ///
    /// # Arguments
    ///
    /// - `f32` - Cached logical coordinate.
    /// - `f32` - Integer physical-pixel displacement delta.
    /// - `f32` - Active DPI scale factor.
    /// - `f32` - Reciprocal of `scale`.
    /// - `bool` - True when `scale` is an exact power-of-two (`1.0`, `2.0`, `4.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Bit-exact translated logical coordinate.
    #[inline(always)]
    #[must_use]
    fn translate_coord(
        item_val: f32,
        d_phys: f32,
        scale: f32,
        inv_scale: f32,
        dyadic: bool,
    ) -> f32 {
        if d_phys == 0.0 {
            return item_val;
        }
        if dyadic {
            return item_val + d_phys * inv_scale;
        }
        ((item_val * scale).round() + d_phys) * inv_scale
    }

    /// Translates a cached logical `Rect` origin by `(dx_phys, dy_phys)` preserving exact physical-pixel snapping across all DPRs.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Cached logical rectangle.
    /// - `f32` - Physical X displacement delta.
    /// - `f32` - Physical Y displacement delta.
    /// - `f32` - Active DPI scale factor.
    /// - `f32` - Reciprocal of `scale`.
    /// - `bool` - True when `scale` is dyadic (`1.0`, `2.0`, `4.0`).
    ///
    /// # Returns
    ///
    /// - `Rect` - Translated logical rectangle with invariant width and height.
    #[inline(always)]
    #[must_use]
    fn translate_rect(
        rect: Rect,
        dx_phys: f32,
        dy_phys: f32,
        scale: f32,
        inv_scale: f32,
        dyadic: bool,
    ) -> Rect {
        Rect::new(
            Self::translate_coord(rect.get_x(), dx_phys, scale, inv_scale, dyadic),
            Self::translate_coord(rect.get_y(), dy_phys, scale, inv_scale, dyadic),
            rect.get_width(),
            rect.get_height(),
        )
    }

    /// Translates and emits one slab-backed `CachedDrawCommand` into `display_list` using the string pool for zero-alloc fragment reuse.
    ///
    /// # Arguments
    ///
    /// - `&CachedDrawCommand` - Cached draw command inside `PaintFragmentCache::cmd_slab`.
    /// - `&[u8]` - Backing UTF-8 byte slab (`PaintFragmentCache::text_slab`).
    /// - `(f32, f32)` - Physical pixel displacement `(dx_phys, dy_phys)`.
    /// - `(f32, f32, bool)` - Active `(scale, inv_scale, is_dyadic_scale)`.
    /// - `&mut DisplayList` - Output display list receiving the translated command.
    #[inline]
    fn push_translated_command(
        cmd: &CachedDrawCommand,
        text_slab: &[u8],
        delta_phys: (f32, f32),
        scale_info: (f32, f32, bool),
        display_list: &mut DisplayList,
    ) {
        let (dx_phys, dy_phys): (f32, f32) = delta_phys;
        let (scale, inv_scale, dyadic): (f32, f32, bool) = scale_info;
        let translated: DrawCommand = match cmd {
            CachedDrawCommand::Clear(char_item) => DrawCommand::Clear(*char_item),
            CachedDrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } => DrawCommand::FillRoundedRect {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                color: *color,
                radius: *radius,
                border: *border,
            },
            CachedDrawCommand::LinearGradientRect {
                rect,
                gradient,
                radius,
            } => DrawCommand::LinearGradientRect {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                gradient: *gradient,
                radius: *radius,
            },
            CachedDrawCommand::RadialGradientRect {
                rect,
                gradient,
                radius,
            } => DrawCommand::RadialGradientRect {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                gradient: *gradient,
                radius: *radius,
            },
            CachedDrawCommand::ConicGradientRect {
                rect,
                gradient,
                radius,
            } => DrawCommand::ConicGradientRect {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                gradient: *gradient,
                radius: *radius,
            },
            CachedDrawCommand::BoxShadow {
                rect,
                radius,
                shadow,
            } => DrawCommand::BoxShadow {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                radius: *radius,
                shadow: *shadow,
            },
            CachedDrawCommand::BackdropBlur {
                rect,
                radius,
                blur_radius,
            } => DrawCommand::BackdropBlur {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                radius: *radius,
                blur_radius: *blur_radius,
            },
            CachedDrawCommand::TextRun {
                rect,
                text_start,
                text_len,
                style,
            } => {
                let source_val: usize = *text_start as usize;
                let event_ref: usize = source_val.saturating_add(*text_len as usize);
                let src: &str = text_slab
                    .get(source_val..event_ref)
                    .and_then(|blue_val: &[u8]| from_utf8(blue_val).ok())
                    .unwrap_or("");
                DrawCommand::TextRun {
                    rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                    text: display_list.alloc_text(src),
                    style: *style,
                }
            }
            CachedDrawCommand::TextCaret {
                text_rect,
                content_rect,
                text_start,
                text_len,
                style,
                caret_height,
                color,
                multiline,
            } => {
                let scale_val: usize = *text_start as usize;
                let error_val: usize = scale_val.saturating_add(*text_len as usize);
                let src: &str = text_slab
                    .get(scale_val..error_val)
                    .and_then(|byte_val: &[u8]| from_utf8(byte_val).ok())
                    .unwrap_or("");
                DrawCommand::TextCaret {
                    text_rect: Self::translate_rect(
                        *text_rect, dx_phys, dy_phys, scale, inv_scale, dyadic,
                    ),
                    content_rect: Self::translate_rect(
                        *content_rect,
                        dx_phys,
                        dy_phys,
                        scale,
                        inv_scale,
                        dyadic,
                    ),
                    text: display_list.alloc_text(src),
                    style: *style,
                    caret_height: *caret_height,
                    color: *color,
                    multiline: *multiline,
                }
            }
            CachedDrawCommand::Image {
                rect,
                buffer,
                radius,
                opacity,
            } => DrawCommand::Image {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                buffer: buffer.clone(),
                radius: *radius,
                opacity: *opacity,
            },
            CachedDrawCommand::SharedImage {
                rect,
                width,
                height,
                pixels,
                radius,
                opacity,
            } => DrawCommand::SharedImage {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                width: *width,
                height: *height,
                pixels: Arc::clone(pixels),
                radius: *radius,
                opacity: *opacity,
            },
            CachedDrawCommand::Line {
                from,
                to,
                color,
                width,
            } => DrawCommand::Line {
                from: Point::new(
                    Self::translate_coord(from.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(from.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                to: Point::new(
                    Self::translate_coord(to.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(to.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                color: *color,
                width: *width,
            },
            CachedDrawCommand::DashedLine {
                from,
                to,
                color,
                width,
                dash,
            } => DrawCommand::DashedLine {
                from: Point::new(
                    Self::translate_coord(from.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(from.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                to: Point::new(
                    Self::translate_coord(to.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(to.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                color: *color,
                width: *width,
                dash: *dash,
            },
            CachedDrawCommand::Circle {
                center,
                radius,
                color,
            } => DrawCommand::Circle {
                center: Point::new(
                    Self::translate_coord(center.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(center.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                radius: *radius,
                color: *color,
            },
            CachedDrawCommand::Triangle { p0, p1, p2, color } => DrawCommand::Triangle {
                p0: Point::new(
                    Self::translate_coord(p0.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(p0.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                p1: Point::new(
                    Self::translate_coord(p1.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(p1.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                p2: Point::new(
                    Self::translate_coord(p2.get_x(), dx_phys, scale, inv_scale, dyadic),
                    Self::translate_coord(p2.get_y(), dy_phys, scale, inv_scale, dyadic),
                ),
                color: *color,
            },
            CachedDrawCommand::SpriteRegion {
                rect,
                buffer,
                src_rect,
                tint,
            } => DrawCommand::SpriteRegion {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                buffer: buffer.clone(),
                src_rect: *src_rect,
                tint: *tint,
            },
            CachedDrawCommand::ExternalSurface { rect, radius } => DrawCommand::ExternalSurface {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                radius: *radius,
            },
            CachedDrawCommand::PushClip(rect) => DrawCommand::PushClip(Self::translate_rect(
                *rect, dx_phys, dy_phys, scale, inv_scale, dyadic,
            )),
            CachedDrawCommand::PushRoundedClip { rect, radius } => DrawCommand::PushRoundedClip {
                rect: Self::translate_rect(*rect, dx_phys, dy_phys, scale, inv_scale, dyadic),
                radius: *radius,
            },
            CachedDrawCommand::PopClip => DrawCommand::PopClip,
        };
        display_list.push(translated);
    }

    /// Returns `true` when `viewport` meets desktop dimensions (`>= 900x540`) where overlay scrollbars are permitted.
    ///
    /// # Arguments
    ///
    /// - `Size` - Logical viewport dimensions in device-independent pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only on desktop-sized viewports; `false` on mobile portrait, foldable mobile, compact, and landscape phone viewports.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub(crate) fn viewport_shows_desktop_scrollbars(viewport: Size) -> bool {
        viewport.get_width() >= DESKTOP_SCROLLBAR_MIN_WIDTH_DP
            && viewport.get_height() >= DESKTOP_SCROLLBAR_MIN_HEIGHT_DP
    }

    /// Compiles `tree` into `display_list`, culling offscreen nodes and honoring z-index stacking.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `Size` - Logical viewport size.
    /// - `f32` - DPI scale factor.
    /// - `Color` - Surface clear background color.
    /// - `&mut DisplayList` - Output reusable display list.
    pub fn build(
        tree: &SceneTree,
        viewport: Size,
        scale_factor: f32,
        clear_color: Color,
        display_list: &mut DisplayList,
    ) {
        let mut saw_canvas: bool = false;
        Self::build_inner(
            tree,
            (viewport, scale_factor, clear_color),
            display_list,
            None,
            &mut saw_canvas,
            true,
        );
    }

    /// Packs an optional `NodeId` into a single `u64` (`u64::MAX` when `None`).
    ///
    /// # Arguments
    ///
    /// - `Option<NodeId>` - Optional node handle.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed `(index << 32) | generation` or `u64::MAX`.
    #[inline(always)]
    #[must_use]
    fn pack_opt_node_id(node: Option<NodeId>) -> u64 {
        match node {
            Some(id) => ((id.get_index() as u64) << 32) | (id.get_generation() as u64),
            None => u64::MAX,
        }
    }

    /// Compiles `tree` into `display_list` with cross-frame whole-list retention and subtree `DrawCommand` fragment caching.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `Size` - Logical viewport size.
    /// - `f32` - DPI scale factor.
    /// - `Color` - Surface clear background color.
    /// - `bool` - Whether layout recomputed any node geometry on this frame.
    /// - `&mut DisplayList` - Output reusable display list.
    /// - `&mut PaintFragmentCache` - Persistent cross-frame fragment cache.
    pub fn build_retained(
        tree: &SceneTree,
        viewport: Size,
        scale_factor: f32,
        clear_color: Color,
        layout_changed: bool,
        display_list: &mut DisplayList,
        cache: &mut PaintFragmentCache,
    ) {
        let clamped_scale: f32 = scale_factor.max(0.5);
        let focus: FocusManager = tree.get_focus();
        let sig: PaintSceneSignature = PaintSceneSignature {
            tree_ptr: RawAddr::from_ref(tree).as_usize(),
            tree_revision: tree.get_revision(),
            viewport_w_bits: viewport.get_width().to_bits(),
            viewport_h_bits: viewport.get_height().to_bits(),
            scale_bits: clamped_scale.to_bits(),
            clear_rgba: u32::from_le_bytes(clear_color.to_rgba_bytes()),
            focused_packed: Self::pack_opt_node_id(focus.focused_node()),
            hovered_packed: Self::pack_opt_node_id(focus.hovered_node()),
            pressed_packed: Self::pack_opt_node_id(focus.pressed_node()),
            caret_visible: tree.get_caret_visible(),
            text_sel_sig: Self::text_selection_sig(tree),
            scrollbars_suppressed: tree.get_scrollbars_suppressed(),
        };
        if !layout_changed
            && !cache.last_has_canvas
            && !display_list.is_empty()
            && cache.has_last_scene
            && cache.last_scene_sig == sig
        {
            cache.whole_list_hits = cache.whole_list_hits.wrapping_add(1);
            return;
        }
        if cache.has_last_scene && cache.last_scene_sig.tree_ptr != sig.tree_ptr {
            cache.slots.fill(RetainedPaintFragment::default());
        }
        cache.ensure_slots();
        let mut saw_canvas: bool = false;
        Self::build_inner(
            tree,
            (viewport, clamped_scale, clear_color),
            display_list,
            Some(cache),
            &mut saw_canvas,
            layout_changed,
        );
        cache.last_has_canvas = saw_canvas;
        cache.has_last_scene = true;
        cache.last_scene_sig = sig;
    }

    /// Populates `out_ancestors` with deduplicated ancestor handles leading to every live `Portal` / `Position::Fixed` node.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&mut Vec<NodeId>` - Reusable output scratch buffer (cleared first).
    fn collect_portal_ancestors(tree: &SceneTree, out_ancestors: &mut Vec<NodeId>) {
        out_ancestors.clear();
        let portal_nodes: &[NodeId] = tree.portal_nodes();
        if portal_nodes.is_empty() {
            return;
        }
        for &pid in portal_nodes.iter() {
            let mut cur: Option<NodeId> = tree.get_node(pid).and_then(SceneNode::parent_id);
            while let Some(anc) = cur {
                if out_ancestors.contains(&anc) {
                    break;
                }
                out_ancestors.push(anc);
                cur = tree.get_node(anc).and_then(SceneNode::parent_id);
            }
        }
        if out_ancestors.len() > 16 {
            out_ancestors.sort_unstable_by_key(|id: &NodeId| {
                ((id.get_index() as u64) << 32) | (id.get_generation() as u64)
            });
        }
    }

    /// Returns `true` when `node_id` lies on an ancestor chain above at least one live `Portal` or `Position::Fixed` node.
    ///
    /// # Arguments
    ///
    /// - `&[NodeId]` - Precomputed portal ancestor slice from `collect_portal_ancestors`.
    /// - `NodeId` - Candidate container node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - True when a culled subtree rooted at `node_id` must still forward portal descendants.
    #[inline]
    #[must_use]
    fn is_portal_ancestor(ancestors: &[NodeId], node_id: NodeId) -> bool {
        if ancestors.is_empty() {
            return false;
        }
        if ancestors.len() <= 16 {
            return ancestors.contains(&node_id);
        }
        let target: u64 = ((node_id.get_index() as u64) << 32) | (node_id.get_generation() as u64);
        ancestors
            .binary_search_by_key(&target, |id: &NodeId| {
                ((id.get_index() as u64) << 32) | (id.get_generation() as u64)
            })
            .is_ok()
    }

    /// Computes exact conservative logical paint bounds for `node`, accounting for directional `BoxShadow` spread/blur, focus rings, and text overhang.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Target scene node.
    /// - `Rect` - Transformed logical border-box bounds.
    /// - `&PaintStyle` - Active resolved paint style.
    /// - `bool` - Whether the node currently holds keyboard focus.
    /// - `(f32, f32)` - Accumulated physical pixel displacement `(total_off_x, total_off_y)`.
    /// - `f32` - Clamped DPI scale factor.
    /// - `f32` - Reciprocal of `scale`.
    ///
    /// # Returns
    ///
    /// - `Rect` - Conservative logical visual bounding rectangle matching software rasterization extents.
    #[inline]
    #[must_use]
    fn conservative_self_vis_rect(
        node: &SceneNode,
        bounds: Rect,
        paint: &PaintStyle,
        focused: bool,
        total_off_phys: (f32, f32),
        scale: f32,
        inv_scale: f32,
    ) -> Rect {
        let mut min_x: f32 = bounds.get_x() - 1.0;
        let mut min_y: f32 = bounds.get_y() - 1.0;
        let mut max_x: f32 = bounds.right() + 1.0;
        let mut max_y: f32 = bounds.bottom() + 1.0;
        if let Some(shadow) = paint.box_shadow()
            && shadow.get_color().get_alpha() > 0
        {
            let spread: f32 = shadow.get_spread_radius().max(0.0);
            let blur_phys: f32 = (shadow.get_blur_radius().max(0.5) * scale).min(96.0);
            let sigma_phys: f32 = (blur_phys * 0.5).max(0.75);
            let blur_pad: f32 = (sigma_phys * 3.0).ceil() * inv_scale + 2.0 * inv_scale;
            let pad: f32 = spread + blur_pad;
            let sx0: f32 = bounds.get_x() + shadow.get_offset_x() - pad;
            let sy0: f32 = bounds.get_y() + shadow.get_offset_y() - pad;
            let sx1: f32 = bounds.right() + shadow.get_offset_x() + pad;
            let sy1: f32 = bounds.bottom() + shadow.get_offset_y() + pad;
            min_x = min_x.min(sx0);
            min_y = min_y.min(sy0);
            max_x = max_x.max(sx1);
            max_y = max_y.max(sy1);
        }
        if focused && let Some(ring) = paint.focus_ring_border() {
            let rw: f32 = ring.get_width().max(0.0) + 1.0;
            min_x = min_x.min(bounds.get_x() - rw);
            min_y = min_y.min(bounds.get_y() - rw);
            max_x = max_x.max(bounds.right() + rw);
            max_y = max_y.max(bounds.bottom() + rw);
        }
        if matches!(node.get_kind(), NodeKind::Text(_)) {
            let content_b: Rect = node.layout_box.get_content_bounds();
            let cx0: f32 = ((content_b.get_x() * scale).round() + total_off_phys.0) * inv_scale;
            let cy0: f32 = ((content_b.get_y() * scale).round() + total_off_phys.1) * inv_scale;
            let pad: f32 = node.style_ref().text.get_font_size() * 0.5 + 2.0;
            min_x = min_x.min(cx0 - pad);
            min_y = min_y.min(cy0 - pad);
            max_x = max_x.max(cx0 + content_b.get_width() + pad);
            max_y = max_y.max(cy0 + content_b.get_height() + pad);
        }
        Rect::new(
            min_x,
            min_y,
            (max_x - min_x).max(0.0),
            (max_y - min_y).max(0.0),
        )
    }

    /// Visits one child inside a clipped off-screen subtree solely to collect escaping `Portal` / `Position::Fixed` descendants in exact tree order.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Child node handle to inspect.
    /// - `f32` - Effective ancestor opacity.
    /// - `&mut PaintScratch<'_>` - Mutable portal queue and z-sort scratch buffers.
    fn visit_culled_portal_child(
        tree: &SceneTree,
        child_id: NodeId,
        parent_opacity: f32,
        scratch: &mut PaintScratch<'_>,
    ) {
        let Some(child) = tree.get_node(child_id) else {
            return;
        };
        let style: &Style = child.style_ref();
        let layout: &LayoutStyle = &style.layout;
        if layout.get_display() == Display::None {
            return;
        }
        let is_portal: bool = matches!(child.get_kind(), NodeKind::Portal)
            || layout.get_position() == Position::Fixed;
        if is_portal {
            if let Some(portal_queue) = scratch.portals.as_deref_mut() {
                portal_queue.push((layout.get_z_index(), portal_queue.len(), child_id));
            }
            return;
        }
        if !Self::is_portal_ancestor(scratch.portal_ancestors, child_id) {
            return;
        }
        let hovered: bool = child.get_interaction().get_hovered();
        let paint_opacity: f32 = if hovered {
            child
                .hover_paint()
                .map(|hp: PaintStyle| hp.get_opacity())
                .unwrap_or_else(|| style.paint.get_opacity())
        } else {
            style.paint.get_opacity()
        };
        let next_opacity: f32 = (parent_opacity * paint_opacity).clamp(0.0, 1.0);
        if next_opacity <= 0.0 {
            return;
        }
        Self::collect_portals_in_culled_subtree(tree, child_id, next_opacity, scratch);
    }

    /// Walks only portal-ancestor branches below a culled clipped container so escaping `Portal` / `Position::Fixed` nodes preserve exact paint order with zero non-portal work.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Culled clipped ancestor node handle.
    /// - `f32` - Effective ancestor opacity.
    /// - `&mut PaintScratch<'_>` - Mutable portal queue and z-sort scratch buffers.
    fn collect_portals_in_culled_subtree(
        tree: &SceneTree,
        node_id: NodeId,
        parent_opacity: f32,
        scratch: &mut PaintScratch<'_>,
    ) {
        if tree.get_node(node_id).is_none() {
            return;
        }
        let child_count: usize = tree.child_count(node_id);
        if child_count == 0 {
            return;
        }
        let needs_z_sort: bool = child_count > 1 && tree.has_nonzero_z_child(node_id);
        if !needs_z_sort {
            for child_id in tree.children_iter(node_id) {
                Self::visit_culled_portal_child(tree, child_id, parent_opacity, scratch);
            }
        } else {
            let sort_start: usize = scratch.z_sort.len();
            for (idx, cid) in tree.children_iter(node_id).enumerate() {
                if let Some(char_item) = tree.get_node(cid) {
                    scratch.z_sort.push((
                        char_item.style_ref().layout.effective_z_index(),
                        idx,
                        cid,
                    ));
                }
            }
            let sort_end: usize = scratch.z_sort.len();
            scratch.z_sort[sort_start..sort_end].sort_by(
                |target_node_id: &(i32, usize, NodeId), element_id: &(i32, usize, NodeId)| {
                    target_node_id
                        .0
                        .cmp(&element_id.0)
                        .then_with(|| target_node_id.1.cmp(&element_id.1))
                },
            );
            for slot_idx in sort_start..sort_end {
                let child_id: NodeId = scratch.z_sort[slot_idx].2;
                Self::visit_culled_portal_child(tree, child_id, parent_opacity, scratch);
            }
            scratch.z_sort.truncate(sort_start);
        }
    }

    /// Returns `true` when `node` descends from another `Portal` or `Position::Fixed` top-layer node.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&SceneNode` - Candidate portal node.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether any ancestor of `node` already promotes to the top layer.
    #[must_use]
    fn has_top_layer_ancestor(tree: &SceneTree, node: &SceneNode) -> bool {
        let mut anc: Option<NodeId> = node.parent_id();
        while let Some(aid) = anc {
            let Some(anode) = tree.get_node(aid) else {
                break;
            };
            if matches!(anode.get_kind(), NodeKind::Portal)
                || anode.style_ref().layout_ref().get_position() == Position::Fixed
            {
                return true;
            }
            anc = anode.parent_id();
        }
        false
    }

    /// Collects the topmost active fully-opaque fullscreen portal covering `viewport_rect` plus any higher-z portals above it so occluded base-scene traversal can be skipped.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Rect` - Logical viewport rectangle.
    /// - `&mut Vec<(i32, usize, NodeId)>` - Scratch buffer populated with the opaque fullscreen portal and any strictly higher-z active top-layer portals.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an opaque fullscreen portal covers the viewport and base-scene emission can be skipped.
    fn collect_opaque_fullscreen_portals(
        tree: &SceneTree,
        viewport_rect: Rect,
        out_portals: &mut Vec<(i32, usize, NodeId)>,
    ) -> bool {
        let registered: &[NodeId] = tree.portal_nodes();
        if registered.is_empty()
            || viewport_rect.get_width() <= 0.0
            || viewport_rect.get_height() <= 0.0
        {
            return false;
        }
        let mut best_occluder: Option<(i32, usize, NodeId)> = None;
        for (order_idx, &pid) in registered.iter().enumerate() {
            let Some(node) = tree.get_node(pid) else {
                continue;
            };
            let style: &Style = node.style_ref();
            let layout: &LayoutStyle = style.layout_ref();
            let is_top_layer: bool = matches!(node.get_kind(), NodeKind::Portal)
                || layout.get_position() == Position::Fixed;
            if !is_top_layer
                || layout.get_z_index() < 140
                || !tree.is_node_visible(pid)
                || tree.node_effective_opacity(pid) < 0.999
                || Self::has_top_layer_ancestor(tree, node)
                || (node.get_interaction().get_hovered() && node.hover_paint().is_some())
            {
                continue;
            }
            let paint: &PaintStyle = style.paint_ref();
            let transform: Transform2D = paint.get_transform();
            let identity_transform: bool = transform.get_translate_x().abs() <= 0.001
                && transform.get_translate_y().abs() <= 0.001
                && (transform.get_scale_x() - 1.0).abs() <= 0.001
                && (transform.get_scale_y() - 1.0).abs() <= 0.001
                && transform.get_rotation_rad().abs() <= 0.001;
            let opaque_bg: bool = paint
                .background_color()
                .is_some_and(|bg: Color| bg.get_alpha() == 255);
            let bounds: Rect = node.get_layout_box().get_bounds();
            let covers_viewport: bool = bounds.get_x() <= viewport_rect.get_x() + 0.5
                && bounds.get_y() <= viewport_rect.get_y() + 0.5
                && bounds.right() >= viewport_rect.right() - 0.5
                && bounds.bottom() >= viewport_rect.bottom() - 0.5;
            if !identity_transform
                || !opaque_bg
                || !covers_viewport
                || paint.get_radius().max_radius() > 0.25
                || tree.backdrop_blur_radius(pid) > 0.0
            {
                continue;
            }
            let candidate: (i32, usize, NodeId) = (layout.get_z_index(), order_idx, pid);
            if best_occluder.is_none_or(|(best_z, best_ord, _): (i32, usize, NodeId)| {
                candidate.0 > best_z || (candidate.0 == best_z && candidate.1 > best_ord)
            }) {
                best_occluder = Some(candidate);
            }
        }
        let Some((best_z, best_ord, best_id)) = best_occluder else {
            return false;
        };
        out_portals.push((best_z, best_ord, best_id));
        for (order_idx, &pid) in registered.iter().enumerate() {
            if pid == best_id {
                continue;
            }
            let Some(node) = tree.get_node(pid) else {
                continue;
            };
            let layout: &LayoutStyle = node.style_ref().layout_ref();
            let z: i32 = layout.get_z_index();
            let is_top_layer: bool = matches!(node.get_kind(), NodeKind::Portal)
                || layout.get_position() == Position::Fixed;
            if is_top_layer
                && (z > best_z || (z == best_z && order_idx > best_ord))
                && tree.is_node_visible(pid)
                && tree.node_effective_opacity(pid) > 0.0
                && !Self::has_top_layer_ancestor(tree, node)
            {
                out_portals.push((z, order_idx, pid));
            }
        }
        true
    }

    /// Shared internal scene-to-display-list builder supporting optional retained fragment caching.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `(Size, f32, Color)` - Tuple `(viewport, scale_factor, clear_color)`.
    /// - `&mut DisplayList` - Output reusable display list.
    /// - `Option<&mut PaintFragmentCache>` - Optional cross-frame fragment cache.
    /// - `&mut bool` - Output flag set when any `NodeKind::Canvas` is visited.
    /// - `bool` - Whether layout recomputed node geometry on the current frame.
    fn build_inner(
        tree: &SceneTree,
        frame_spec: (Size, f32, Color),
        display_list: &mut DisplayList,
        mut fragments: Option<&mut PaintFragmentCache>,
        saw_canvas: &mut bool,
        layout_changed: bool,
    ) {
        let (viewport, scale_factor, clear_color): (Size, f32, Color) = frame_spec;
        display_list.reset(viewport, scale_factor);
        display_list.push(DrawCommand::Clear(clear_color));
        let viewport_rect: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
        let active_hover_target: Option<NodeId> = Self::resolve_active_hover_target(tree);
        let mut portals: Vec<(i32, usize, NodeId)> = take(&mut display_list.arena.portals_scratch);
        let mut next_portals: Vec<(i32, usize, NodeId)> =
            take(&mut display_list.arena.next_portals_scratch);
        let mut z_sort: Vec<(i32, usize, NodeId)> = take(&mut display_list.arena.z_sort_scratch);
        let mut visible_children: Vec<NodeId> =
            take(&mut display_list.arena.visible_children_scratch);
        let mut portal_ancestors: Vec<NodeId> =
            take(&mut display_list.arena.portal_ancestors_scratch);
        portals.clear();
        next_portals.clear();
        z_sort.clear();
        visible_children.clear();
        Self::collect_portal_ancestors(tree, &mut portal_ancestors);
        if Self::collect_opaque_fullscreen_portals(tree, viewport_rect, &mut portals) {
            display_list.finalize_base_layer(0);
        } else {
            {
                let mut scratch: PaintScratch<'_> = PaintScratch {
                    portals: Some(&mut portals),
                    active_portal_root: None,
                    z_sort: &mut z_sort,
                    visible_children: &mut visible_children,
                    portal_ancestors: portal_ancestors.as_slice(),
                    fragments: fragments.as_deref_mut(),
                    saw_canvas,
                    layout_changed,
                };
                Self::emit_node(
                    tree,
                    tree.get_root(),
                    (Point::new(0.0, 0.0), 1.0),
                    viewport_rect,
                    active_hover_target,
                    &mut scratch,
                    display_list,
                );
            }
            display_list.finalize_base_layer(display_list.len());
        }
        let mut portal_pass: usize = 0;
        while !portals.is_empty() && portal_pass < 8 {
            if portals.len() > 1 {
                portals.sort_by(
                    |target_node_id: &(i32, usize, NodeId), element_id: &(i32, usize, NodeId)| {
                        target_node_id
                            .0
                            .cmp(&element_id.0)
                            .then_with(|| target_node_id.1.cmp(&element_id.1))
                    },
                );
            }
            next_portals.clear();
            {
                let mut portal_scratch: PaintScratch<'_> = PaintScratch {
                    portals: Some(&mut next_portals),
                    active_portal_root: None,
                    z_sort: &mut z_sort,
                    visible_children: &mut visible_children,
                    portal_ancestors: portal_ancestors.as_slice(),
                    fragments: fragments.as_deref_mut(),
                    saw_canvas,
                    layout_changed,
                };
                for &(_, _, portal_id) in portals.iter() {
                    portal_scratch.active_portal_root = Some(portal_id);
                    Self::emit_node(
                        tree,
                        portal_id,
                        (Point::new(0.0, 0.0), 1.0),
                        viewport_rect,
                        active_hover_target,
                        &mut portal_scratch,
                        display_list,
                    );
                }
            }
            portals.clear();
            portals.append(&mut next_portals);
            portal_pass += 1;
        }
        Self::emit_touch_selection_overlay(tree, viewport, scale_factor, display_list);
        portals.clear();
        next_portals.clear();
        z_sort.clear();
        visible_children.clear();
        portal_ancestors.clear();
        display_list.arena.portals_scratch = portals;
        display_list.arena.next_portals_scratch = next_portals;
        display_list.arena.z_sort_scratch = z_sort;
        display_list.arena.visible_children_scratch = visible_children;
        display_list.arena.portal_ancestors_scratch = portal_ancestors;
    }

    /// Emits mobile touch-selection caret stems, teardrop grab handles, and floating Copy / Select All capsule on the top unclipped overlay pass.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Size` - Active logical viewport size.
    /// - `f32` - Active display scale factor.
    /// - `&mut DisplayList` - Target display list.
    fn emit_touch_selection_overlay(
        tree: &SceneTree,
        viewport: Size,
        scale_factor: f32,
        display_list: &mut DisplayList,
    ) {
        let Some(overlay) = tree.compute_touch_selection_overlay(viewport) else {
            return;
        };
        let scale: f32 = scale_factor.max(0.5);
        let inv_scale: f32 = 1.0 / scale;
        let accent: Color = overlay.get_accent_color();
        let stem_w: f32 = (TOUCH_SELECTION_HANDLE_STEM_WIDTH_DP * scale)
            .round()
            .max(1.0)
            * inv_scale;
        let handle_r: f32 = TOUCH_SELECTION_HANDLE_RADIUS_DP;
        let start_stem_x: f32 =
            ((overlay.get_start_x() - stem_w * 0.5) * scale).round() * inv_scale;
        let start_stem_y0: f32 = (overlay.get_start_top_y() * scale).round() * inv_scale;
        let start_stem_y1: f32 = (overlay.get_start_bottom_y() * scale).round() * inv_scale;
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                start_stem_x,
                start_stem_y0,
                stem_w,
                (start_stem_y1 - start_stem_y0).max(inv_scale),
            ),
            color: accent,
            radius: CornerRadius::all(stem_w * 0.5),
            border: Border::default(),
        });
        let start_center: Point = overlay.get_start_handle_center();
        let start_apex: Point = Point::new(overlay.get_start_x(), overlay.get_start_bottom_y());
        display_list.push(DrawCommand::Triangle {
            p0: start_apex,
            p1: Point::new(
                start_center.get_x() - handle_r * 0.72,
                start_center.get_y() - 1.5,
            ),
            p2: Point::new(
                start_center.get_x() + handle_r * 0.78,
                start_center.get_y() + 1.5,
            ),
            color: accent,
        });
        display_list.push(DrawCommand::Circle {
            center: start_center,
            radius: handle_r,
            color: accent,
        });
        let theme: TouchSelectionToolbarTheme = tree.get_touch_selection_theme();
        let handle_core: Color = theme.get_handle_core();
        display_list.push(DrawCommand::Circle {
            center: start_center,
            radius: handle_r * 0.36,
            color: handle_core,
        });
        let end_stem_x: f32 = ((overlay.get_end_x() - stem_w * 0.5) * scale).round() * inv_scale;
        let end_stem_y0: f32 = (overlay.get_end_top_y() * scale).round() * inv_scale;
        let end_stem_y1: f32 = (overlay.get_end_bottom_y() * scale).round() * inv_scale;
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                end_stem_x,
                end_stem_y0,
                stem_w,
                (end_stem_y1 - end_stem_y0).max(inv_scale),
            ),
            color: accent,
            radius: CornerRadius::all(stem_w * 0.5),
            border: Border::default(),
        });
        let end_center: Point = overlay.get_end_handle_center();
        let end_apex: Point = Point::new(overlay.get_end_x(), overlay.get_end_bottom_y());
        display_list.push(DrawCommand::Triangle {
            p0: end_apex,
            p1: Point::new(
                end_center.get_x() - handle_r * 0.78,
                end_center.get_y() + 1.5,
            ),
            p2: Point::new(
                end_center.get_x() + handle_r * 0.72,
                end_center.get_y() - 1.5,
            ),
            color: accent,
        });
        display_list.push(DrawCommand::Circle {
            center: end_center,
            radius: handle_r,
            color: accent,
        });
        display_list.push(DrawCommand::Circle {
            center: end_center,
            radius: handle_r * 0.36,
            color: handle_core,
        });
        if overlay.get_toolbar_visible() {
            let tb_rect: Rect = overlay.get_toolbar_rect();
            let tb_radius: CornerRadius = CornerRadius::all(theme.get_outer_radius());
            let inner_radius: CornerRadius = CornerRadius::all(theme.get_inner_radius());
            let pressed: Option<TouchSelectionToolbarAction> = tree.touch_selection_pressed();
            display_list.push(DrawCommand::BoxShadow {
                rect: tb_rect,
                radius: tb_radius,
                shadow: theme.get_shadow(),
            });
            display_list.push(DrawCommand::FillRoundedRect {
                rect: tb_rect,
                color: theme.get_background(),
                radius: tb_radius,
                border: Border::new(theme.get_border_width(), theme.get_border()),
            });
            let copy_rect: Rect = overlay.get_copy_rect();
            let all_rect: Rect = overlay.get_select_all_rect();
            if pressed == Some(TouchSelectionToolbarAction::Copy) {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: copy_rect,
                    color: theme.get_active_bg(),
                    radius: inner_radius,
                    border: Border::default(),
                });
            }
            if pressed == Some(TouchSelectionToolbarAction::SelectAll) {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: all_rect,
                    color: theme.get_active_bg(),
                    radius: inner_radius,
                    border: Border::default(),
                });
            }
            let div_x: f32 = (overlay.get_divider_x() * scale).round() * inv_scale;
            let div_h: f32 = (copy_rect.get_height() - 10.0).max(12.0);
            let div_y: f32 = ((tb_rect.get_y() + (tb_rect.get_height() - div_h) * 0.5) * scale)
                .round()
                * inv_scale;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(div_x, div_y, theme.get_border_width().max(inv_scale), div_h),
                color: theme.get_divider(),
                radius: CornerRadius::default(),
                border: Border::default(),
            });
            let mut copy_style: TextStyle = TextStyle::default();
            let _: &mut TextStyle = copy_style
                .set_font_size(theme.get_font_size())
                .set_line_height(1.2)
                .set_weight(FontWeight::Medium)
                .set_align(TextAlign::Center)
                .set_color(if pressed == Some(TouchSelectionToolbarAction::Copy) {
                    theme.get_active_fg()
                } else {
                    theme.get_foreground()
                });
            let mut all_style: TextStyle = copy_style;
            let _: &mut TextStyle =
                all_style.set_color(if pressed == Some(TouchSelectionToolbarAction::SelectAll) {
                    theme.get_active_fg()
                } else {
                    theme.get_foreground()
                });
            let text_h: f32 = copy_style.get_font_size() * copy_style.get_line_height();
            let copy_text_y: f32 =
                copy_rect.get_y() + ((copy_rect.get_height() - text_h) * 0.5).max(0.0);
            let all_text_y: f32 =
                all_rect.get_y() + ((all_rect.get_height() - text_h) * 0.5).max(0.0);
            let copy_text: String = display_list.alloc_text(TOUCH_SELECTION_LABEL_COPY);
            display_list.push(DrawCommand::TextRun {
                rect: Rect::new(
                    copy_rect.get_x(),
                    copy_text_y,
                    copy_rect.get_width(),
                    text_h,
                ),
                text: copy_text,
                style: copy_style,
            });
            let select_all_text: String = display_list.alloc_text(TOUCH_SELECTION_LABEL_SELECT_ALL);
            display_list.push(DrawCommand::TextRun {
                rect: Rect::new(all_rect.get_x(), all_text_y, all_rect.get_width(), text_h),
                text: select_all_text,
                style: all_style,
            });
        }
    }

    /// Computes conservative local vertical extent `(min_y, max_y)` for one direct scroll-container child, returning `None` if unsafe for monotonic range culling.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Direct child handle inside the clipped container.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32)>` - Conservative local `(min_y, max_y)` span when eligible for monotonic culling.
    #[inline]
    #[must_use]
    fn scroll_child_vertical_span(tree: &SceneTree, child_id: NodeId) -> Option<(f32, f32)> {
        let child: &SceneNode = tree.get_node(child_id)?;
        let style: &Style = child.style_ref();
        let layout: &LayoutStyle = &style.layout;
        if layout.get_position() != Position::Relative
            || matches!(child.get_kind(), NodeKind::Portal)
            || layout.get_z_index() != 0
        {
            return None;
        }
        let paint: &PaintStyle = &style.paint;
        let transform: Transform2D = paint.get_transform();
        if transform != Transform2D::default() || child.hover_paint().is_some() {
            return None;
        }
        let raw: Rect = child.layout_box.get_bounds();
        let mut pad: f32 = 2.0;
        if let Some(shadow) = paint.box_shadow()
            && shadow.get_color().get_alpha() > 0
        {
            let blur_pad: f32 = shadow.get_blur_radius().max(0.5) * 2.0 + 4.0;
            pad += shadow.get_offset_y().abs() + shadow.get_spread_radius().max(0.0) + blur_pad;
        }
        if let Some(ring) = paint.focus_ring_border() {
            pad += ring.get_width();
        }
        let mut min_y: f32 = raw.get_y() - pad;
        let mut max_y: f32 = raw.bottom() + pad;
        if layout.get_overflow() == Overflow::Visible {
            let grand_count: usize = tree.child_count(child_id);
            if grand_count > 16 {
                return None;
            }
            for grand_id in tree.children_iter(child_id) {
                let grand: &SceneNode = tree.get_node(grand_id)?;
                if grand.style_ref().layout.get_position() != Position::Relative
                    || matches!(grand.get_kind(), NodeKind::Portal)
                    || grand.style_ref().paint.get_transform() != Transform2D::default()
                    || tree.child_count(grand_id) > 0
                {
                    return None;
                }
                let gb: Rect = grand.layout_box.get_bounds();
                min_y = min_y.min(gb.get_y() - 2.0);
                max_y = max_y.max(gb.bottom() + 2.0);
            }
        }
        Some((min_y, max_y))
    }

    /// Queries or builds an O(log N) monotonic vertical child index for `container_id`, appending visible child handles into `out_visible`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Clipped container node handle.
    /// - `usize` - Direct child count of `container_id`.
    /// - `(f32, f32)` - Conservative visible local vertical window `(local_min_y, local_max_y)`.
    /// - `&mut PaintFragmentCache` - Persistent cross-frame fragment and scroll-index cache.
    /// - `bool` - Whether layout recomputed geometry on the current frame.
    /// - `&mut Vec<NodeId>` - Reusable output scratch buffer receiving visible child handles.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `out_visible` holds the exact visible subset; `false` when full iteration is required.
    fn query_visible_scroll_children(
        tree: &SceneTree,
        container_id: NodeId,
        child_count: usize,
        local_y_window: (f32, f32),
        cache: &mut PaintFragmentCache,
        layout_changed: bool,
        out_visible: &mut Vec<NodeId>,
    ) -> bool {
        let mut iter: SceneChildIter<'_> = tree.children_iter(container_id);
        let Some(first_child) = iter.next() else {
            return false;
        };
        let last_child: NodeId = iter.next_back().unwrap_or(first_child);
        let Some(first_node) = tree.get_node(first_child) else {
            return false;
        };
        let Some(last_node) = tree.get_node(last_child) else {
            return false;
        };
        let first_bounds: Rect = first_node.layout_box.get_bounds();
        let last_bounds: Rect = last_node.layout_box.get_bounds();
        let tree_ptr: usize = RawAddr::from_ref(tree).as_usize();
        let topology_revision: u64 = tree.get_topology_revision();
        let slot_idx: usize = (container_id.get_index() as usize) & (PAINT_SCROLL_INDEX_SLOTS - 1);
        cache.ensure_slots();
        let index: &mut ScrollChildIndex = &mut cache.scroll_indices[slot_idx];
        let cache_valid: bool = !layout_changed
            && index.occupied
            && index.tree_ptr == tree_ptr
            && index.topology_revision == topology_revision
            && index.container_id == container_id
            && index.child_count == child_count
            && index.first_child == first_child
            && index.last_child == last_child
            && index.first_bounds == first_bounds
            && index.last_bounds == last_bounds;
        if !cache_valid {
            index.occupied = true;
            index.tree_ptr = tree_ptr;
            index.topology_revision = topology_revision;
            index.container_id = container_id;
            index.child_count = child_count;
            index.first_child = first_child;
            index.last_child = last_child;
            index.first_bounds = first_bounds;
            index.last_bounds = last_bounds;
            index.entries.clear();
            index.valid_monotonic = true;
            if index.entries.capacity() < child_count {
                index
                    .entries
                    .reserve(child_count - index.entries.capacity());
            }
            let mut prev_min_y: f32 = f32::NEG_INFINITY;
            let mut running_max_bottom: f32 = f32::NEG_INFINITY;
            for cid in tree.children_iter(container_id) {
                let Some((min_y, max_y)) = Self::scroll_child_vertical_span(tree, cid) else {
                    index.valid_monotonic = false;
                    index.entries.clear();
                    break;
                };
                if min_y + 0.01 < prev_min_y {
                    index.valid_monotonic = false;
                    index.entries.clear();
                    break;
                }
                prev_min_y = min_y;
                running_max_bottom = running_max_bottom.max(max_y);
                index.entries.push(ScrollChildSpanEntry {
                    node_id: cid,
                    min_y,
                    prefix_max_bottom: running_max_bottom,
                });
            }
        }
        if !index.valid_monotonic {
            return false;
        }
        let (local_min_y, local_max_y): (f32, f32) = local_y_window;
        let entries: &[ScrollChildSpanEntry] = index.entries.as_slice();
        let start_idx: usize = entries
            .partition_point(|entry: &ScrollChildSpanEntry| entry.prefix_max_bottom < local_min_y);
        for entry in entries.iter().skip(start_idx) {
            if entry.min_y > local_max_y {
                break;
            }
            out_visible.push(entry.node_id);
        }
        if cache_valid {
            cache.scroll_index_hits = cache.scroll_index_hits.wrapping_add(1);
        }
        true
    }

    /// Returns `true` when `node` is a full-viewport borderless direct child of a portal or fixed overlay layer.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `node` acts as a modal/overlay dismiss backdrop wrapper.
    #[must_use]
    pub(crate) fn is_portal_child_backdrop(tree: &SceneTree, node: &SceneNode) -> bool {
        let style: &Style = node.style_ref();
        let layout: &LayoutStyle = style.layout_ref();
        let paint: &PaintStyle = style.paint_ref();
        node.hover_paint().is_none()
            && paint.get_border().get_width() <= 0.0
            && paint.get_radius().max_radius() <= 0.0
            && layout.get_width() == Length::Percent(100.0)
            && layout.get_height() == Length::Percent(100.0)
            && node
                .parent_id()
                .and_then(|pid: NodeId| tree.get_node(pid))
                .is_some_and(|parent: &SceneNode| {
                    matches!(parent.get_kind(), NodeKind::Portal)
                        || parent.style_ref().layout_ref().get_position() == Position::Fixed
                })
    }

    /// Returns `true` when `node` declares `A11yRole::Dialog` and therefore acts as a pointer/tint traversal barrier.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when ancestor pointer/tint resolution must stop at `node`.
    #[must_use]
    pub(crate) fn is_dialog_barrier(node: &SceneNode) -> bool {
        node.a11y_props_ref()
            .is_some_and(|a11y: &A11yProps| a11y.get_role() == A11yRole::Dialog)
    }

    /// Returns `true` when `node` is a portal, fixed layer, or absolute overlay backdrop excluded from automatic hover/press tinting.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `node` must never receive synthetic hover/press background tinting.
    #[must_use]
    pub(crate) fn is_overlay_backdrop_node(node: &SceneNode) -> bool {
        let style: &Style = node.style_ref();
        let layout: &LayoutStyle = style.layout_ref();
        let paint: &PaintStyle = style.paint_ref();
        if matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed {
            return true;
        }
        if node.hover_paint().is_some() {
            return false;
        }
        let no_border: bool = paint.get_border().get_width() <= 0.0;
        let no_radius: bool = paint.get_radius().max_radius() <= 0.0;
        let full_inset_cover: bool = layout.top_offset().is_some()
            && layout.right_offset().is_some()
            && layout.bottom_offset().is_some()
            && layout.left_offset().is_some();
        let full_percent_cover: bool = layout.get_width() == Length::Percent(100.0)
            && layout.get_height() == Length::Percent(100.0);
        let has_visible_bg: bool = paint
            .background_color()
            .is_some_and(|bg_color: Color| bg_color.get_alpha() > 0)
            || paint.background_gradient().is_some();
        if layout.get_position() != Position::Absolute {
            return !has_visible_bg
                && no_border
                && no_radius
                && full_percent_cover
                && paint.get_cursor() != CursorIcon::Pointer;
        }
        if no_border && no_radius && (full_inset_cover || full_percent_cover) {
            return true;
        }
        let spans_axis: bool = (layout.left_offset().is_some() && layout.right_offset().is_some())
            || (layout.top_offset().is_some() && layout.bottom_offset().is_some())
            || layout.get_width() == Length::Percent(100.0)
            || layout.get_height() == Length::Percent(100.0);
        !has_visible_bg && no_border && no_radius && spans_axis
    }

    /// Returns `true` when `node` represents a disabled interactive control that must display `CursorIcon::NotAllowed` without automatic hover tinting.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when disabled via accessibility state, `NotAllowed` cursor, or disabled input state.
    #[must_use]
    pub(crate) fn is_node_disabled(node: &SceneNode) -> bool {
        node.a11y_props_ref().is_some_and(A11yProps::get_disabled)
            || node.style_ref().paint_ref().get_cursor() == CursorIcon::NotAllowed
            || matches!(node.get_kind(), NodeKind::Input(inp) if inp.get_disabled())
    }

    /// Returns `true` when `node` is an interactive control eligible for automatic hover/press background tinting.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `node` may receive automatic hover/press tinting.
    #[must_use]
    pub(crate) fn is_auto_hover_tint_eligible(node: &SceneNode) -> bool {
        if Self::is_overlay_backdrop_node(node) || Self::is_node_disabled(node) {
            return false;
        }
        let paint: &PaintStyle = node.style_ref().paint_ref();
        if paint.get_disable_auto_interactive_tint() {
            return false;
        }
        let has_visible_bg: bool = paint
            .background_color()
            .is_some_and(|bg_color: Color| bg_color.get_alpha() > 0)
            || paint.background_gradient().is_some();
        let is_transparent_media: bool =
            matches!(node.get_kind(), NodeKind::Canvas(_) | NodeKind::Image(_)) && !has_visible_bg;
        if is_transparent_media {
            return false;
        }
        paint.get_cursor() == CursorIcon::Pointer
            || node
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .is_some()
    }

    /// Resolves the single innermost interactive non-backdrop node along `start`'s ancestor chain, stopping at portal, fixed, or event-propagation barriers.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Starting hovered leaf node handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Innermost interactive node eligible for automatic hover tinting.
    #[must_use]
    pub(crate) fn resolve_hover_tint_target(
        tree: &SceneTree,
        start: Option<NodeId>,
    ) -> Option<NodeId> {
        let mut cursor: Option<NodeId> = start;
        while let Some(id) = cursor {
            let Some(node) = tree.get_node(id) else {
                break;
            };
            let style: &Style = node.style_ref();
            let layout: &LayoutStyle = style.layout_ref();
            let paint: &PaintStyle = style.paint_ref();
            let is_portal_child_backdrop: bool = Self::is_portal_child_backdrop(tree, node);
            if !is_portal_child_backdrop && Self::is_node_disabled(node) {
                break;
            }
            if !is_portal_child_backdrop && Self::is_auto_hover_tint_eligible(node) {
                return Some(id);
            }
            let opted_out_interactive: bool = paint.get_disable_auto_interactive_tint()
                && (paint.get_cursor() == CursorIcon::Pointer
                    || node
                        .get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                        .is_some());
            if opted_out_interactive {
                break;
            }
            let is_top_layer_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                || layout.get_position() == Position::Fixed
                || Self::is_dialog_barrier(node);
            if is_top_layer_barrier || paint.get_stop_event_propagation() {
                break;
            }
            cursor = node.parent_id();
        }
        None
    }

    /// Resolves the single innermost interactive non-scrim node along the active hover chain so nested controls never stack duplicate hover fills.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Innermost interactive node eligible for hover tinting.
    #[must_use]
    fn resolve_active_hover_target(tree: &SceneTree) -> Option<NodeId> {
        Self::resolve_hover_tint_target(tree, tree.get_focus().hovered_node())
    }

    /// Computes subtle shadcn-aligned hover/pressed color tinting for interactive controls.
    ///
    /// # Arguments
    ///
    /// - `Option<Color>` - Base background color, if any.
    /// - `bool` - Whether the pointer hovers the control.
    /// - `bool` - Whether the pointer actively presses the control.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Tinted background color.
    fn interactive_tint(base: Option<Color>, hovered: bool, pressed: bool) -> Option<Color> {
        if !hovered && !pressed {
            return base;
        }
        let delta: i32 = if pressed { 24 } else { 14 };
        match base {
            Some(char_item) if char_item.get_alpha() > 0 => {
                let luma: u32 = (char_item.get_red() as u32) * 299
                    + (char_item.get_green() as u32) * 587
                    + (char_item.get_blue() as u32) * 114;
                if luma < 120_000 {
                    let lift: i32 = if pressed { 30 } else { 20 };
                    Some(Color::new(
                        (char_item.get_red() as i32 + lift).clamp(0, 255) as u8,
                        (char_item.get_green() as i32 + lift).clamp(0, 255) as u8,
                        (char_item.get_blue() as i32 + lift).clamp(0, 255) as u8,
                        char_item.get_alpha(),
                    ))
                } else {
                    Some(Color::new(
                        (char_item.get_red() as i32 - delta).clamp(0, 255) as u8,
                        (char_item.get_green() as i32 - delta).clamp(0, 255) as u8,
                        (char_item.get_blue() as i32 - delta).clamp(0, 255) as u8,
                        char_item.get_alpha(),
                    ))
                }
            }
            _ => Some(Color::rgba(113, 113, 122, if pressed { 42 } else { 26 })),
        }
    }

    /// Recursively emits commands for `node_id` and its z-sorted children with hierarchical transform and physical-pixel lockstep.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Scene tree reference.
    /// - `NodeId` - Node to paint.
    /// - `(Point, f32)` - Accumulated ancestor physical pixel displacement `(tx_phys - scroll_phys)` and opacity.
    /// - `Rect` - Active cull clip rectangle.
    /// - `Option<NodeId>` - Innermost hovered interactive node eligible for automatic hover tinting.
    /// - `&mut PaintScratch<'_>` - Reusable portal queue and nested z-sort scratch buffers.
    /// - `&mut DisplayList` - Output command list.
    fn emit_node(
        tree: &SceneTree,
        node_id: NodeId,
        offset_and_opacity: (Point, f32),
        cull_rect: Rect,
        active_hover_target: Option<NodeId>,
        scratch: &mut PaintScratch<'_>,
        display_list: &mut DisplayList,
    ) {
        let (offset_phys, parent_opacity): (Point, f32) = offset_and_opacity;
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let style: &Style = node.style_ref();
        let layout: &LayoutStyle = &style.layout;
        if layout.get_display() == Display::None {
            return;
        }
        let is_portal_or_fixed: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let is_root_chrome_overlay: bool = layout.get_position() == Position::Absolute
            && layout.get_z_index() >= 50
            && layout.get_z_index() < 140
            && offset_phys == Point::new(0.0, 0.0)
            && (parent_opacity - 1.0).abs() <= 0.001
            && cull_rect.get_x() <= 0.0
            && cull_rect.get_y() <= 0.0;
        let promote_to_top_layer: bool = is_portal_or_fixed || is_root_chrome_overlay;
        if let Some(portal_queue) = scratch.portals.as_deref_mut()
            && promote_to_top_layer
            && scratch.active_portal_root != Some(node_id)
        {
            portal_queue.push((layout.get_z_index(), portal_queue.len(), node_id));
            return;
        }
        let interaction: InteractionState = node.get_interaction();
        let hovered: bool = interaction.get_hovered();
        let pressed: bool = interaction.get_pressed();
        if !hovered && (parent_opacity * style.paint.get_opacity()) <= 0.0 {
            return;
        }
        let mut paint_owned: Option<PaintStyle> = if hovered {
            node.hover_paint().map(|mut hp: PaintStyle| {
                if hp.get_radius().max_radius() <= 0.0
                    && style.paint.get_radius().max_radius() > 0.0
                {
                    let _: &mut PaintStyle = hp.set_radius(style.paint.get_radius());
                }
                hp
            })
        } else {
            None
        };
        let prelim_paint: &PaintStyle = paint_owned.as_ref().unwrap_or(&style.paint);
        let opacity: f32 = (parent_opacity * prelim_paint.get_opacity()).clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return;
        }
        let scale: f32 = display_list.get_scale_factor().max(0.5);
        let inv_scale: f32 = 1.0 / scale;
        let raw_bounds: Rect = node.layout_box.get_bounds();
        let sticky_off: Point = if layout.get_position() == Position::Sticky {
            LayoutEngine::compute_sticky_offset(tree, node_id, raw_bounds, layout)
        } else {
            Point::new(0.0, 0.0)
        };
        let transform: Transform2D = prelim_paint.get_transform();
        let tx_phys: f32 = ((transform.get_translate_x() + sticky_off.get_x()) * scale).round();
        let ty_phys: f32 = ((transform.get_translate_y() + sticky_off.get_y()) * scale).round();
        let total_off_x: f32 = offset_phys.get_x() + tx_phys;
        let total_off_y: f32 = offset_phys.get_y() + ty_phys;
        let raw_x0: f32 = (raw_bounds.get_x() * scale).round();
        let raw_y0: f32 = (raw_bounds.get_y() * scale).round();
        let raw_x1: f32 = (raw_bounds.right() * scale).round();
        let raw_y1: f32 = (raw_bounds.bottom() * scale).round();
        let static_w_phys: f32 = (raw_x1 - raw_x0).max(0.0);
        let static_h_phys: f32 = (raw_y1 - raw_y0).max(0.0);
        let scaled_w_phys: f32 = (static_w_phys * transform.get_scale_x()).round().max(0.0);
        let scaled_h_phys: f32 = (static_h_phys * transform.get_scale_y()).round().max(0.0);
        let scale_dx_phys: f32 = ((static_w_phys - scaled_w_phys) * 0.5).round();
        let scale_dy_phys: f32 = ((static_h_phys - scaled_h_phys) * 0.5).round();
        let bounds: Rect = Rect::new(
            (raw_x0 + total_off_x + scale_dx_phys) * inv_scale,
            (raw_y0 + total_off_y + scale_dy_phys) * inv_scale,
            scaled_w_phys * inv_scale,
            scaled_h_phys * inv_scale,
        );
        let clipped: bool = matches!(layout.get_overflow(), Overflow::Hidden | Overflow::Scroll);
        let clipped_cull: Option<Rect> = if clipped {
            cull_rect.intersect(bounds)
        } else {
            Some(cull_rect)
        };
        let focused: bool = interaction.get_focused();
        let self_vis_rect: Rect = Self::conservative_self_vis_rect(
            node,
            bounds,
            prelim_paint,
            focused,
            (total_off_x, total_off_y),
            scale,
            inv_scale,
        );
        let self_visible: bool = bounds.get_width() > 0.0
            && bounds.get_height() > 0.0
            && self_vis_rect.intersect(cull_rect).is_some();
        if clipped && clipped_cull.is_none() {
            if self_visible && let Some(mut shadow) = prelim_paint.box_shadow() {
                shadow.set_color(shadow.get_color().multiply_alpha(opacity));
                display_list.push(DrawCommand::BoxShadow {
                    rect: bounds,
                    radius: prelim_paint.get_radius(),
                    shadow,
                });
            }
            if scratch.portals.is_some()
                && Self::is_portal_ancestor(scratch.portal_ancestors, node_id)
            {
                Self::collect_portals_in_culled_subtree(tree, node_id, opacity, scratch);
            }
            return;
        }
        let child_count: usize = tree.child_count(node_id);
        if !self_visible && child_count == 0 {
            return;
        }
        let next_cull: Rect = clipped_cull.unwrap_or(cull_rect);
        let hover_visual: bool = hovered && active_hover_target == Some(node_id);
        if self_visible
            && (hover_visual || pressed)
            && paint_owned.is_none()
            && (hovered || node.hover_paint().is_none())
            && !Self::is_portal_child_backdrop(tree, node)
            && Self::is_auto_hover_tint_eligible(node)
        {
            let mut tinted: PaintStyle = *style.paint_ref();
            tinted.set_background(Self::interactive_tint(
                tinted.background_color(),
                hover_visual,
                pressed,
            ));
            paint_owned = Some(tinted);
        }
        let paint: &PaintStyle = paint_owned.as_ref().unwrap_or(&style.paint);
        let phys_scale_milli: u32 = Self::quantize_scale_milli(scale);
        let mut frag_capture: Option<(usize, usize, u64, u64)> = None;
        let frag_overflow_ok: bool = layout.get_overflow() == Overflow::Hidden
            || (layout.get_overflow() == Overflow::Visible
                && node_id != tree.get_root()
                && child_count >= 2);
        if self_visible
            && scratch.fragments.is_some()
            && scratch.portals.is_some()
            && matches!(node.get_kind(), NodeKind::View)
            && layout.get_position() != Position::Sticky
            && frag_overflow_ok
            && !hovered
            && !pressed
            && !interaction.get_focused()
            && active_hover_target != Some(node_id)
        {
            let vis_x_in: bool = self_vis_rect.get_x() >= cull_rect.get_x()
                && self_vis_rect.right() <= cull_rect.right();
            let vis_y_in: bool = self_vis_rect.get_y() >= cull_rect.get_y()
                && self_vis_rect.bottom() <= cull_rect.bottom();
            if vis_x_in && vis_y_in {
                let has_text_sel: bool = !tree.text_selection_spans_ref().is_empty();
                let slot_idx: usize =
                    (node_id.get_index() as usize) & (PAINT_FRAGMENT_CACHE_SLOTS - 1);
                let opacity_bits: u32 = parent_opacity.to_bits();
                let dyadic_12: bool = scale == 1.0 || scale == 2.0;
                let dyadic_scale: bool = dyadic_12 || scale == 4.0;
                let tree_ptr: usize = RawAddr::from_ptr(from_ref(tree)).as_usize();
                let cur_subtree_epoch: u64 = tree.subtree_paint_epoch(node_id);
                let raw_node_scroll: Point = node.layout_box.get_scroll_offset();
                let is_clipped_container: bool = layout.get_overflow() == Overflow::Hidden;
                let unclipped_cull_safe: bool = if is_clipped_container {
                    true
                } else {
                    tree.subtree_bounds_for(node_id).is_some_and(|sub_b: Rect| {
                        let sx0: f32 = ((sub_b.get_x() * scale).round() + total_off_x) * inv_scale;
                        let sy0: f32 = ((sub_b.get_y() * scale).round() + total_off_y) * inv_scale;
                        let sx1: f32 = ((sub_b.right() * scale).round() + total_off_x) * inv_scale;
                        let sy1: f32 = ((sub_b.bottom() * scale).round() + total_off_y) * inv_scale;
                        sx0 >= cull_rect.get_x()
                            && sy0 >= cull_rect.get_y()
                            && sx1 <= cull_rect.right()
                            && sy1 <= cull_rect.bottom()
                    })
                };
                if active_hover_target.is_none()
                    && !has_text_sel
                    && unclipped_cull_safe
                    && let Some(cache) = scratch.fragments.as_deref_mut()
                    && let Some(&cached) = cache.slots.get(slot_idx)
                    && cached.occupied
                    && cached.node_id == node_id
                    && cached.tree_ptr == tree_ptr
                    && cached.phys_scale_milli == phys_scale_milli
                    && cached.opacity_bits == opacity_bits
                    && cached.subtree_paint_epoch == cur_subtree_epoch
                    && cached.raw_bounds == raw_bounds
                    && cached.node_scroll == raw_node_scroll
                    && cached.clipped_at_capture == is_clipped_container
                {
                    let dx_phys: f32 = offset_phys.get_x() - cached.offset_phys.get_x();
                    let dy_phys: f32 = offset_phys.get_y() - cached.offset_phys.get_y();
                    let c_start: usize = cached.cmd_start as usize;
                    let c_end: usize = c_start.saturating_add(cached.cmd_len as usize);
                    if let Some(cmds) = cache.cmd_slab.get(c_start..c_end) {
                        display_list.get_mut_commands().reserve(cmds.len());
                        let text_slab: &[u8] = cache.text_slab.as_slice();
                        for cmd in cmds.iter() {
                            Self::push_translated_command(
                                cmd,
                                text_slab,
                                (dx_phys, dy_phys),
                                (scale, inv_scale, dyadic_scale),
                                display_list,
                            );
                        }
                        cache.fragment_hits = cache.fragment_hits.wrapping_add(1);
                        return;
                    }
                }
                let unclipped_cull: Option<(Point, Rect, f32, f32)> = if is_clipped_container {
                    None
                } else {
                    let child_off: Point = Point::new(
                        total_off_x - (raw_node_scroll.get_x() * scale).round(),
                        total_off_y - (raw_node_scroll.get_y() * scale).round(),
                    );
                    Some((child_off, cull_rect, scale, inv_scale))
                };
                if let Some((geom_hash, style_text_hash)) = Self::fingerprint_subtree(
                    tree,
                    node_id,
                    node,
                    unclipped_cull,
                    (active_hover_target, has_text_sel),
                ) {
                    if let Some(cache) = scratch.fragments.as_deref_mut()
                        && let Some(&cached) = cache.slots.get(slot_idx)
                        && cached.occupied
                        && cached.node_id == node_id
                        && cached.phys_scale_milli == phys_scale_milli
                        && cached.opacity_bits == opacity_bits
                        && cached.geom_hash == geom_hash
                        && cached.style_text_hash == style_text_hash
                    {
                        let dx_phys: f32 = offset_phys.get_x() - cached.offset_phys.get_x();
                        let dy_phys: f32 = offset_phys.get_y() - cached.offset_phys.get_y();
                        let c_start: usize = cached.cmd_start as usize;
                        let c_end: usize = c_start.saturating_add(cached.cmd_len as usize);
                        if let Some(cmds) = cache.cmd_slab.get(c_start..c_end) {
                            display_list.get_mut_commands().reserve(cmds.len());
                            let text_slab: &[u8] = cache.text_slab.as_slice();
                            for cmd in cmds.iter() {
                                Self::push_translated_command(
                                    cmd,
                                    text_slab,
                                    (dx_phys, dy_phys),
                                    (scale, inv_scale, dyadic_scale),
                                    display_list,
                                );
                            }
                            if let Some(slot_mut) = cache.slots.get_mut(slot_idx) {
                                slot_mut.tree_ptr = tree_ptr;
                                slot_mut.subtree_paint_epoch = cur_subtree_epoch;
                                slot_mut.raw_bounds = raw_bounds;
                                slot_mut.node_scroll = raw_node_scroll;
                                slot_mut.clipped_at_capture = is_clipped_container;
                            }
                            cache.fragment_hits = cache.fragment_hits.wrapping_add(1);
                            return;
                        }
                    }
                    frag_capture = Some((display_list.len(), slot_idx, geom_hash, style_text_hash));
                }
            }
        }
        let box_size: Size = display_list.get_viewport();
        let show_scrollbar: bool =
            !tree.get_scrollbars_suppressed() && Self::viewport_shows_desktop_scrollbars(box_size);
        let wants_scrollbar: bool = show_scrollbar
            && layout.get_overflow() == Overflow::Scroll
            && (bounds.get_height() > 24.0
                || (bounds.get_height() >= 16.0 && bounds.get_width() > 24.0));
        let emit_clip: bool = clipped && (child_count > 0 || wants_scrollbar);
        let has_canvas_clip: bool =
            matches!(node.get_kind(), NodeKind::Canvas(_)) && node.canvas_callback().is_some();
        let has_rounded_border: bool =
            paint.get_border().get_width() > 0.0 && paint.get_radius().max_radius() > 0.0;
        let defer_rounded_border: bool = has_rounded_border && (emit_clip || has_canvas_clip);
        if self_visible {
            let blur_r: f32 = tree.backdrop_blur_radius(node_id);
            if blur_r > 0.0 {
                display_list.push(DrawCommand::BackdropBlur {
                    rect: bounds,
                    radius: paint.get_radius(),
                    blur_radius: blur_r,
                });
            }
            if let Some(mut shadow) = paint.box_shadow() {
                shadow.set_color(shadow.get_color().multiply_alpha(opacity));
                display_list.push(DrawCommand::BoxShadow {
                    rect: bounds,
                    radius: paint.get_radius(),
                    shadow,
                });
            }
            if let Some(mut gradient) = paint.background_gradient() {
                gradient.set_start_color(gradient.get_start_color().multiply_alpha(opacity));
                gradient.set_end_color(gradient.get_end_color().multiply_alpha(opacity));
                display_list.push(DrawCommand::LinearGradientRect {
                    rect: bounds,
                    gradient,
                    radius: paint.get_radius(),
                });
            } else if let Some(bg) = paint.background_color() {
                let border: Border = if defer_rounded_border {
                    Border::default()
                } else {
                    let mut direct_border: Border = paint.get_border();
                    direct_border.set_color(direct_border.get_color().multiply_alpha(opacity));
                    direct_border
                };
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: bg.multiply_alpha(opacity),
                    radius: paint.get_radius(),
                    border,
                });
            } else if paint.get_border().get_width() > 0.0 && !defer_rounded_border {
                let mut border: Border = paint.get_border();
                border.set_color(border.get_color().multiply_alpha(opacity));
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: COLOR_TRANSPARENT,
                    radius: paint.get_radius(),
                    border,
                });
            }
            if interaction.get_focused()
                && let Some(mut ring) = paint.focus_ring_border()
            {
                ring.set_color(ring.get_color().multiply_alpha(opacity));
                let ring_w: f32 = ring.get_width();
                let ring_rect: Rect = Rect::new(
                    bounds.get_x() - ring_w,
                    bounds.get_y() - ring_w,
                    bounds.get_width() + ring_w * 2.0,
                    bounds.get_height() + ring_w * 2.0,
                );
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: ring_rect,
                    color: COLOR_TRANSPARENT,
                    radius: CornerRadius::all(paint.get_radius().max_radius() + ring_w),
                    border: ring,
                });
            }
            match node.get_kind() {
                NodeKind::Text(text) => {
                    let mut text_style: TextStyle = style.text;
                    text_style.set_color(text_style.get_color().multiply_alpha(opacity));
                    let content_b: Rect = node.layout_box.get_content_bounds();
                    let cx0: f32 = (content_b.get_x() * scale).round();
                    let cy0: f32 = (content_b.get_y() * scale).round();
                    let shifted_content: Rect = Rect::new(
                        (cx0 + total_off_x) * inv_scale,
                        (cy0 + total_off_y) * inv_scale,
                        content_b.get_width(),
                        content_b.get_height(),
                    );
                    let has_box_chrome: bool = style
                        .paint
                        .background_color()
                        .is_some_and(|color_value: Color| color_value.get_alpha() > 0)
                        || style.paint.background_gradient().is_some()
                        || style.paint.get_border().get_width() > 0.0
                        || style.layout.get_height() != Length::Auto
                        || style.layout.get_min_height() != Length::Auto;
                    let text_run_rect: Rect =
                        if has_box_chrome && shifted_content.get_height() > 1.0 {
                            let cached_h: f32 = node.layout_box.get_content_size().get_height();
                            let measured_h: f32 = if cached_h > 0.0 {
                                cached_h
                            } else {
                                DeterministicTextMeasurer
                                    .measure_size(
                                        text.as_str(),
                                        text_style,
                                        Some(shifted_content.get_width().max(1.0)),
                                    )
                                    .get_height()
                            };
                            if measured_h > 0.0 && shifted_content.get_height() > measured_h + 0.5 {
                                let v_off_phys: f32 =
                                    (((shifted_content.get_height() - measured_h) * 0.5).max(0.0)
                                        * scale)
                                        .round();
                                Rect::new(
                                    shifted_content.get_x(),
                                    (cy0 + total_off_y + v_off_phys) * inv_scale,
                                    shifted_content.get_width(),
                                    measured_h,
                                )
                            } else {
                                shifted_content
                            }
                        } else {
                            shifted_content
                        };
                    if let Some(sel_range) = tree.text_selection_range_for(node_id) {
                        let sel_color: Color = tree
                            .effective_selection_color(node_id)
                            .multiply_alpha(opacity);
                        let sel_rects: Vec<Rect> = compute_text_selection_rects(
                            text.as_str(),
                            text_style,
                            text_run_rect,
                            sel_range,
                        );
                        let exact_content_right: f32 =
                            ((content_b.right() * scale).round() + total_off_x) * inv_scale;
                        let sel_to_end: bool =
                            sel_rects.len() == 1 && sel_range.1 >= text.chars().count();
                        for sel_rect in sel_rects.into_iter() {
                            let raw_r: f32 = if sel_to_end
                                && (sel_rect.right() > exact_content_right
                                    || (exact_content_right - sel_rect.right()).abs() <= 1.0)
                            {
                                exact_content_right
                            } else {
                                sel_rect.right().min(exact_content_right)
                            };
                            let sx0: f32 = (sel_rect.get_x() * scale).round() * inv_scale;
                            let sy0: f32 = (sel_rect.get_y() * scale).round() * inv_scale;
                            let sx1: f32 = (raw_r * scale).round() * inv_scale;
                            let sy1: f32 = (sel_rect.bottom() * scale).round() * inv_scale;
                            display_list.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(
                                    sx0,
                                    sy0,
                                    (sx1 - sx0).max(inv_scale),
                                    (sy1 - sy0).max(inv_scale),
                                ),
                                color: sel_color,
                                radius: CornerRadius::default(),
                                border: Border::default(),
                            });
                        }
                    }
                    let clip_text: bool = text_style.get_overflow() == TextOverflow::Clip;
                    if clip_text {
                        display_list.push(DrawCommand::PushClip(Rect::new(
                            shifted_content.get_x(),
                            shifted_content.get_y() - 2.0,
                            shifted_content.get_width() + 0.5,
                            shifted_content.get_height() + 4.0,
                        )));
                    }
                    let pooled_text: String = display_list.alloc_text(text.as_str());
                    display_list.push(DrawCommand::TextRun {
                        rect: text_run_rect,
                        text: pooled_text,
                        style: text_style,
                    });
                    if (text_style.get_underline() || text_style.get_strikethrough())
                        && !text.is_empty()
                    {
                        let char_count: usize = text.chars().count();
                        let deco_rects: Vec<Rect> = compute_text_selection_rects(
                            text.as_str(),
                            text_style,
                            text_run_rect,
                            (0, char_count),
                        );
                        let deco_color: Color = text_style.get_color();
                        let thickness: f32 = (text_style.get_font_size() * 0.065 * scale)
                            .round()
                            .max(1.0)
                            * inv_scale;
                        let underline_off: f32 = text_style.get_font_size() * 0.44;
                        for line_rect in deco_rects.into_iter() {
                            let lx0: f32 = (line_rect.get_x() * scale).round() * inv_scale;
                            let lx1: f32 = (line_rect.right() * scale).round() * inv_scale;
                            let lw: f32 = (lx1 - lx0).max(inv_scale);
                            let mid_y: f32 = line_rect.get_y() + line_rect.get_height() * 0.5;
                            if text_style.get_underline() {
                                let uy: f32 = ((mid_y + underline_off) * scale).round() * inv_scale;
                                display_list.push(DrawCommand::FillRoundedRect {
                                    rect: Rect::new(lx0, uy, lw, thickness),
                                    color: deco_color,
                                    radius: CornerRadius::default(),
                                    border: Border::default(),
                                });
                            }
                            if text_style.get_strikethrough() {
                                let sy: f32 = (mid_y * scale).round() * inv_scale;
                                display_list.push(DrawCommand::FillRoundedRect {
                                    rect: Rect::new(lx0, sy, lw, thickness),
                                    color: deco_color,
                                    radius: CornerRadius::default(),
                                    border: Border::default(),
                                });
                            }
                        }
                    }
                    if clip_text {
                        display_list.push(DrawCommand::PopClip);
                    }
                }
                NodeKind::Input(input_state) => {
                    let mut text_style: TextStyle = style.text;
                    let is_focused: bool = interaction.get_focused();
                    let preedit_str: &str = input_state.get_preedit().as_str();
                    let has_preedit: bool =
                        is_focused && !preedit_str.is_empty() && !input_state.get_password();
                    let is_empty_value: bool = input_state.get_value().is_empty() && !has_preedit;
                    let mut preedit_char_range: Option<(usize, usize)> = None;
                    let mut preedit_prefix_byte_len: Option<usize> = None;
                    let rendered_text: String = if is_empty_value {
                        text_style.set_color(text_style.get_color().multiply_alpha(opacity * 0.58));
                        display_list.alloc_text(input_state.get_placeholder().as_str())
                    } else if input_state.get_password() {
                        text_style.set_color(text_style.get_color().multiply_alpha(opacity));
                        let raw_val: &str = input_state.get_value().as_str();
                        let mut cluster_count: usize = 0;
                        let mut b_idx: usize = 0;
                        while b_idx < raw_val.len() {
                            let next_b: usize = next_grapheme_boundary(raw_val, b_idx);
                            if next_b <= b_idx {
                                break;
                            }
                            cluster_count += 1;
                            b_idx = next_b;
                        }
                        let mut masked: String = display_list.alloc_text("");
                        for _ in 0..cluster_count {
                            masked.push('*');
                        }
                        masked
                    } else if has_preedit {
                        text_style.set_color(text_style.get_color().multiply_alpha(opacity));
                        let raw_val: &str = input_state.get_value().as_str();
                        let mut split_at: usize =
                            snap_grapheme_boundary(raw_val, input_state.get_caret())
                                .min(raw_val.len());
                        while split_at > 0 && !raw_val.is_char_boundary(split_at) {
                            split_at -= 1;
                        }
                        let (before, after): (&str, &str) = raw_val.split_at(split_at);
                        let char_start: usize = before.chars().count();
                        let char_end: usize = char_start + preedit_str.chars().count();
                        let pe_caret_raw: usize = input_state
                            .get_preedit_cursor()
                            .map(|(_, end_b): (usize, usize)| end_b.min(preedit_str.len()))
                            .unwrap_or(preedit_str.len());
                        let mut pe_caret_b: usize = pe_caret_raw;
                        while pe_caret_b > 0 && !preedit_str.is_char_boundary(pe_caret_b) {
                            pe_caret_b -= 1;
                        }
                        preedit_char_range = Some((char_start, char_end));
                        preedit_prefix_byte_len = Some(before.len() + pe_caret_b);
                        let mut combined: String = display_list.alloc_text("");
                        combined.reserve(before.len() + preedit_str.len() + after.len());
                        combined.push_str(before);
                        combined.push_str(preedit_str);
                        combined.push_str(after);
                        combined
                    } else {
                        text_style.set_color(text_style.get_color().multiply_alpha(opacity));
                        display_list.alloc_text(input_state.get_value().as_str())
                    };
                    let content_b: Rect = node.layout_box.get_content_bounds();
                    let cx0: f32 = (content_b.get_x() * scale).round();
                    let cy0: f32 = (content_b.get_y() * scale).round();
                    let shifted_content: Rect = Rect::new(
                        (cx0 + total_off_x) * inv_scale,
                        (cy0 + total_off_y) * inv_scale,
                        content_b.get_width(),
                        content_b.get_height(),
                    );
                    let line_h: f32 =
                        (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
                    let show_caret: bool = is_focused && tree.get_caret_visible();
                    let caret_text: String = if is_focused && !is_empty_value {
                        if let Some(prefix_len) = preedit_prefix_byte_len {
                            display_list.alloc_text(&rendered_text[..prefix_len])
                        } else {
                            let caret_prefix: &str =
                                input_state.caret_prefix_for_display(rendered_text.as_str());
                            display_list.alloc_text(caret_prefix)
                        }
                    } else {
                        String::new()
                    };
                    let clearance_logical: f32 =
                        if shifted_content.get_width() > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0 {
                            (INPUT_LEADING_CARET_CLEARANCE_PX * scale).round() * inv_scale
                        } else {
                            0.0
                        };
                    let text_origin_x: f32 = shifted_content.get_x() + clearance_logical;
                    let text_avail_w: f32 =
                        (shifted_content.get_width() - clearance_logical).max(0.0);
                    let is_bidi_input: bool = !is_empty_value
                        && !input_state.get_password()
                        && text_has_bidi_or_complex(rendered_text.as_str())
                        && compute_bidi_levels(rendered_text.as_str(), None)
                            .2
                            .iter()
                            .any(BidiVisualRun::get_is_rtl);
                    let caret_byte_in_rendered: usize = caret_text.len();
                    let mut measured_caret_w: Option<f32> = None;
                    let single_line_pan_offset: f32 = if !input_state.get_multiline()
                        && is_focused
                        && !is_empty_value
                        && text_avail_w > 8.0
                    {
                        let caret_width: f32 = if is_bidi_input {
                            InputNodeState::bidi_line_caret_x(
                                rendered_text.as_str(),
                                caret_byte_in_rendered,
                                text_style,
                            )
                            .0
                        } else {
                            let width_val: f32 = DeterministicTextMeasurer
                                .measure_size(caret_text.as_str(), text_style, None)
                                .get_width();
                            measured_caret_w = Some(width_val);
                            width_val
                        };
                        let visible_limit: f32 = (text_avail_w - 6.0).max(1.0);
                        if caret_width > visible_limit {
                            ((caret_width - visible_limit) * scale).round() * inv_scale
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };
                    let input_scroll: Point = node.layout_box.get_scroll_offset();
                    let input_scroll_x: f32 = if input_scroll.get_x().is_finite() {
                        input_scroll.get_x().max(0.0)
                    } else {
                        0.0
                    };
                    let input_scroll_y: f32 = if input_scroll.get_y().is_finite() {
                        input_scroll.get_y().max(0.0)
                    } else {
                        0.0
                    };
                    let run_rect: Rect = if input_state.get_multiline() {
                        let content_h: f32 = node
                            .layout_box
                            .get_content_size()
                            .get_height()
                            .max(shifted_content.get_height());
                        Rect::new(
                            text_origin_x - input_scroll_x,
                            shifted_content.get_y() - input_scroll_y,
                            text_avail_w,
                            content_h,
                        )
                    } else {
                        text_style.set_overflow(TextOverflow::Clip);
                        let full_text_w: f32 = if is_empty_value {
                            text_avail_w
                        } else if let Some(caret_w) = measured_caret_w
                            && caret_text.len() == rendered_text.len()
                        {
                            caret_w.ceil() + 4.0
                        } else {
                            DeterministicTextMeasurer
                                .measure_size(rendered_text.as_str(), text_style, None)
                                .get_width()
                                .ceil()
                                + 4.0
                        };
                        let eff_pan_x: f32 = single_line_pan_offset.max(input_scroll_x);
                        let run_w: f32 = (text_avail_w + eff_pan_x).max(full_text_w);
                        let v_off_phys: f32 =
                            (((shifted_content.get_height() - line_h) * 0.5) * scale).round();
                        let text_y: f32 = (cy0 + total_off_y + v_off_phys) * inv_scale;
                        Rect::new(text_origin_x - eff_pan_x, text_y, run_w, line_h)
                    };
                    let caret_at_line_start: bool = caret_text.is_empty()
                        || (input_state.get_multiline() && caret_text.ends_with('\n'));
                    let caret_text_rect: Rect = if caret_at_line_start {
                        Rect::new(
                            shifted_content.get_x(),
                            run_rect.get_y(),
                            text_avail_w,
                            run_rect.get_height(),
                        )
                    } else {
                        run_rect
                    };
                    display_list.push(DrawCommand::PushClip(shifted_content));
                    if is_focused
                        && !is_empty_value
                        && !has_preedit
                        && let Some(sel_range) = input_state.selection_char_range()
                    {
                        let sel_color: Color = tree
                            .effective_selection_color(node_id)
                            .multiply_alpha(opacity);
                        let sel_rects: Vec<Rect> = compute_text_selection_rects(
                            rendered_text.as_str(),
                            text_style,
                            run_rect,
                            sel_range,
                        );
                        for sel_rect in sel_rects.into_iter() {
                            let sx0: f32 = (sel_rect.get_x() * scale).round() * inv_scale;
                            let sy0: f32 = (sel_rect.get_y() * scale).round() * inv_scale;
                            let sx1: f32 = (sel_rect.right() * scale).round() * inv_scale;
                            let sy1: f32 = (sel_rect.bottom() * scale).round() * inv_scale;
                            display_list.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(
                                    sx0,
                                    sy0,
                                    (sx1 - sx0).max(inv_scale),
                                    (sy1 - sy0).max(inv_scale),
                                ),
                                color: sel_color,
                                radius: CornerRadius::all(2.0),
                                border: Border::default(),
                            });
                        }
                    }
                    let preedit_rects: Vec<Rect> = if let Some(pe_range) = preedit_char_range {
                        compute_text_selection_rects(
                            rendered_text.as_str(),
                            text_style,
                            run_rect,
                            pe_range,
                        )
                    } else {
                        Vec::new()
                    };
                    let content_h: f32 = shifted_content.get_height();
                    let max_caret_h: f32 = if content_h > 4.0 {
                        content_h - 2.0
                    } else {
                        content_h.max(12.0)
                    };
                    let min_caret_h: f32 = text_style
                        .get_font_size()
                        .min(max_caret_h)
                        .max(8.0_f32.min(max_caret_h));
                    let caret_h: f32 = (text_style.get_font_size() * 1.18)
                        .min(max_caret_h)
                        .max(min_caret_h);
                    let bidi_caret_pos: Option<(f32, f32, f32)> = if show_caret && is_bidi_input {
                        Some(InputNodeState::bidi_caret_offset_in_box(
                            rendered_text.as_str(),
                            caret_byte_in_rendered,
                            text_style,
                            (run_rect.get_width(), caret_h, input_state.get_multiline()),
                        ))
                    } else {
                        None
                    };
                    display_list.push(DrawCommand::TextRun {
                        rect: run_rect,
                        text: rendered_text,
                        style: text_style,
                    });
                    if !preedit_rects.is_empty() {
                        let pe_color: Color = text_style.get_color().multiply_alpha(0.75);
                        let ul_h: f32 = (1.5 * scale).round().max(1.0) * inv_scale;
                        for pe_rect in preedit_rects.into_iter() {
                            let ux0: f32 = (pe_rect.get_x() * scale).round() * inv_scale;
                            let ux1: f32 = (pe_rect.right() * scale).round() * inv_scale;
                            let uy: f32 = ((pe_rect.bottom() - ul_h) * scale).round() * inv_scale;
                            display_list.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(ux0, uy, (ux1 - ux0).max(inv_scale), ul_h),
                                color: pe_color,
                                radius: CornerRadius::default(),
                                border: Border::default(),
                            });
                        }
                    }
                    if show_caret {
                        let caret_color: Color = tree
                            .get_touch_selection_theme()
                            .get_accent()
                            .multiply_alpha(opacity);
                        if let Some((caret_x, line_w, y_off)) = bidi_caret_pos {
                            let align_origin_x: f32 =
                                line_aligned_origin_x(run_rect, line_w, text_style.get_align());
                            let caret_w_logical: f32 = (1.5 * scale).round().max(1.0) * inv_scale;
                            let min_x: f32 = shifted_content.get_x();
                            let max_x: f32 =
                                (shifted_content.right() - caret_w_logical - inv_scale).max(min_x);
                            let cx: f32 = ((align_origin_x + caret_x).clamp(min_x, max_x) * scale)
                                .round()
                                * inv_scale;
                            let min_y: f32 = shifted_content.get_y();
                            let max_y: f32 = (shifted_content.bottom() - caret_h).max(min_y);
                            let raw_y: f32 = if input_state.get_multiline() {
                                (run_rect.get_y() + y_off).clamp(min_y, max_y)
                            } else {
                                min_y + ((content_h - caret_h) * 0.5).max(0.0)
                            };
                            let cy: f32 = (raw_y * scale).round() * inv_scale;
                            display_list.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(cx, cy, caret_w_logical, caret_h),
                                color: caret_color,
                                radius: CornerRadius::default(),
                                border: Border::default(),
                            });
                        } else {
                            display_list.push(DrawCommand::TextCaret {
                                text_rect: caret_text_rect,
                                content_rect: shifted_content,
                                text: caret_text,
                                style: text_style,
                                caret_height: caret_h,
                                color: caret_color,
                                multiline: input_state.get_multiline(),
                            });
                        }
                    }
                    display_list.push(DrawCommand::PopClip);
                }
                NodeKind::Image(buffer) => {
                    display_list.push(DrawCommand::Image {
                        rect: bounds,
                        buffer: (**buffer).clone(),
                        radius: paint.get_radius(),
                        opacity: 1.0,
                    });
                }
                NodeKind::Canvas(caching) => {
                    if let Some(callback) = node.canvas_callback()
                        && let Ok(mut func) = callback.try_borrow_mut()
                    {
                        let canvas_bw: f32 = paint.get_border().get_width();
                        let canvas_inset: f32 = if canvas_bw > 0.0 {
                            ((canvas_bw * scale).ceil().max(1.0)) * inv_scale
                        } else {
                            0.0
                        };
                        let canvas_clip_rect: Rect = if canvas_inset > 0.0 {
                            Rect::new(
                                bounds.get_x() + canvas_inset,
                                bounds.get_y() + canvas_inset,
                                (bounds.get_width() - canvas_inset * 2.0).max(0.0),
                                (bounds.get_height() - canvas_inset * 2.0).max(0.0),
                            )
                        } else {
                            bounds
                        };
                        let canvas_max_r: f32 = (bounds.get_width() * 0.5)
                            .min(bounds.get_height() * 0.5)
                            .max(0.0);
                        let canvas_raw_r: CornerRadius = paint.get_radius();
                        let canvas_inner_r: CornerRadius = CornerRadius::new(
                            (canvas_raw_r.get_top_left().min(canvas_max_r) - canvas_inset).max(0.0),
                            (canvas_raw_r.get_top_right().min(canvas_max_r) - canvas_inset)
                                .max(0.0),
                            (canvas_raw_r.get_bottom_right().min(canvas_max_r) - canvas_inset)
                                .max(0.0),
                            (canvas_raw_r.get_bottom_left().min(canvas_max_r) - canvas_inset)
                                .max(0.0),
                        );
                        let canvas_clip_saved_digest: (u64, u64) =
                            display_list.snapshot_digest_state();
                        if canvas_inner_r.max_radius() > 0.25 {
                            display_list.push(DrawCommand::PushRoundedClip {
                                rect: canvas_clip_rect,
                                radius: canvas_inner_r,
                            });
                        } else {
                            display_list.push(DrawCommand::PushClip(canvas_clip_rect));
                        }
                        let canvas_cmd_start: usize = display_list.len();
                        let canvas_body_saved_digest: (u64, u64) =
                            display_list.snapshot_digest_state();
                        if !tree.has_error_boundaries() {
                            func(bounds, display_list);
                        } else if let Some(tripper) = tree.find_enclosing_error_boundary(node_id) {
                            let paint_res: Result<(), String> =
                                with_active_error_boundary(tripper.clone(), || {
                                    run_isolated(|| {
                                        func(bounds, display_list);
                                    })
                                });
                            if let Err(paint_err) = paint_res {
                                display_list
                                    .rollback_to(canvas_cmd_start, canvas_body_saved_digest);
                                queue_pending_paint_fault(tripper, paint_err);
                            }
                        } else {
                            func(bounds, display_list);
                        }
                        display_list
                            .sanitize_clip_balance(canvas_cmd_start, canvas_body_saved_digest);
                        let canvas_cmd_end: usize = display_list.len();
                        if opacity < 0.999 {
                            display_list.attenuate_range_opacity(
                                canvas_cmd_start,
                                canvas_cmd_end,
                                opacity,
                            );
                        }
                        if *caching != CanvasCaching::RetainedStatic {
                            let canvas_is_dynamic: bool =
                                if let Some(cache) = scratch.fragments.as_deref_mut() {
                                    let emitted: &[DrawCommand] = &display_list.get_commands()
                                        [canvas_cmd_start..canvas_cmd_end];
                                    cache.record_canvas_output(
                                        node_id,
                                        phys_scale_milli,
                                        bounds,
                                        tree.get_revision(),
                                        emitted,
                                    )
                                } else {
                                    true
                                };
                            if canvas_is_dynamic {
                                *scratch.saw_canvas = true;
                            }
                        }
                        if canvas_cmd_end == canvas_cmd_start {
                            display_list.pop_empty_clip(canvas_clip_saved_digest);
                        } else {
                            display_list.push(DrawCommand::PopClip);
                        }
                        if canvas_bw > 0.0 && canvas_raw_r.max_radius() > 0.0 {
                            let mut canvas_border: Border = paint.get_border();
                            canvas_border
                                .set_color(canvas_border.get_color().multiply_alpha(opacity));
                            display_list.push(DrawCommand::FillRoundedRect {
                                rect: bounds,
                                color: COLOR_TRANSPARENT,
                                radius: canvas_raw_r,
                                border: canvas_border,
                            });
                        }
                    } else if *caching == CanvasCaching::DynamicPerFrame {
                        *scratch.saw_canvas = true;
                    }
                }
                NodeKind::View | NodeKind::ScrollView | NodeKind::Portal | NodeKind::Fragment => {}
            }
        }
        let clip_push_idx: usize = display_list.len();
        let clip_saved_digest: (u64, u64) = display_list.snapshot_digest_state();
        if emit_clip {
            let border_width: f32 = paint.get_border().get_width();
            let border_inset: f32 = if border_width > 0.0 {
                ((border_width * scale).ceil().max(1.0)) * inv_scale
            } else {
                0.0
            };
            let clip_rect: Rect = if border_inset > 0.0 {
                Rect::new(
                    bounds.get_x() + border_inset,
                    bounds.get_y() + border_inset,
                    (bounds.get_width() - border_inset * 2.0).max(0.0),
                    (bounds.get_height() - border_inset * 2.0).max(0.0),
                )
            } else {
                bounds
            };
            let max_r: f32 = (bounds.get_width() * 0.5)
                .min(bounds.get_height() * 0.5)
                .max(0.0);
            let raw_r: CornerRadius = paint.get_radius();
            let inner_r: CornerRadius = CornerRadius::new(
                (raw_r.get_top_left().min(max_r) - border_inset).max(0.0),
                (raw_r.get_top_right().min(max_r) - border_inset).max(0.0),
                (raw_r.get_bottom_right().min(max_r) - border_inset).max(0.0),
                (raw_r.get_bottom_left().min(max_r) - border_inset).max(0.0),
            );
            if inner_r.max_radius() > 0.25 {
                display_list.push(DrawCommand::PushRoundedClip {
                    rect: clip_rect,
                    radius: inner_r,
                });
            } else {
                display_list.push(DrawCommand::PushClip(clip_rect));
            }
        }
        if child_count > 0 {
            let raw_node_scroll: Point = node.layout_box.get_scroll_offset();
            let scroll_x_phys: f32 = (raw_node_scroll.get_x() * scale).round();
            let scroll_y_phys: f32 = (raw_node_scroll.get_y() * scale).round();
            let child_offset_phys: Point =
                Point::new(total_off_x - scroll_x_phys, total_off_y - scroll_y_phys);
            let needs_z_sort: bool = child_count > 1 && tree.has_nonzero_z_child(node_id);
            if !needs_z_sort {
                let mut used_spatial_slice: bool = false;
                if child_count >= PAINT_SCROLL_INDEX_MIN_CHILDREN
                    && !Self::is_portal_ancestor(scratch.portal_ancestors, node_id)
                    && next_cull.get_width().is_finite()
                    && next_cull.get_height().is_finite()
                {
                    let content_visible_rect: Rect = Rect::new(
                        next_cull.get_x() - child_offset_phys.get_x() * inv_scale,
                        next_cull.get_y() - child_offset_phys.get_y() * inv_scale,
                        next_cull.get_width(),
                        next_cull.get_height(),
                    );
                    if let Some(vis_slice) =
                        tree.spatial_visible_children(node_id, content_visible_rect)
                    {
                        if let Some(cache) = scratch.fragments.as_deref_mut() {
                            cache.scroll_index_hits = cache.scroll_index_hits.wrapping_add(1);
                        }
                        for &child_id in vis_slice.iter() {
                            Self::emit_node(
                                tree,
                                child_id,
                                (child_offset_phys, opacity),
                                next_cull,
                                active_hover_target,
                                scratch,
                                display_list,
                            );
                        }
                        used_spatial_slice = true;
                    }
                }
                if !used_spatial_slice {
                    let mut used_scroll_index: bool = false;
                    let vis_start: usize = scratch.visible_children.len();
                    if clipped
                        && child_count >= PAINT_SCROLL_INDEX_MIN_CHILDREN
                        && !Self::is_portal_ancestor(scratch.portal_ancestors, node_id)
                        && let Some(cache) = scratch.fragments.as_deref_mut()
                    {
                        let off_y_logical: f32 = child_offset_phys.get_y() * inv_scale;
                        let local_min_y: f32 = next_cull.get_y() - off_y_logical - 2.0;
                        let local_max_y: f32 = next_cull.bottom() - off_y_logical + 2.0;
                        used_scroll_index = Self::query_visible_scroll_children(
                            tree,
                            node_id,
                            child_count,
                            (local_min_y, local_max_y),
                            cache,
                            scratch.layout_changed,
                            scratch.visible_children,
                        );
                    }
                    if used_scroll_index {
                        let vis_end: usize = scratch.visible_children.len();
                        for vis_idx in vis_start..vis_end {
                            let child_id: NodeId = scratch.visible_children[vis_idx];
                            Self::emit_node(
                                tree,
                                child_id,
                                (child_offset_phys, opacity),
                                next_cull,
                                active_hover_target,
                                scratch,
                                display_list,
                            );
                        }
                        scratch.visible_children.truncate(vis_start);
                    } else {
                        for child_id in tree.children_iter(node_id) {
                            Self::emit_node(
                                tree,
                                child_id,
                                (child_offset_phys, opacity),
                                next_cull,
                                active_hover_target,
                                scratch,
                                display_list,
                            );
                        }
                    }
                }
            } else {
                let sort_start: usize = scratch.z_sort.len();
                for (idx, cid) in tree.children_iter(node_id).enumerate() {
                    if let Some(char_item) = tree.get_node(cid) {
                        scratch.z_sort.push((
                            char_item.style_ref().layout.effective_z_index(),
                            idx,
                            cid,
                        ));
                    }
                }
                let sort_end: usize = scratch.z_sort.len();
                scratch.z_sort[sort_start..sort_end].sort_by(
                    |target_node_id: &(i32, usize, NodeId), element_id: &(i32, usize, NodeId)| {
                        target_node_id
                            .0
                            .cmp(&element_id.0)
                            .then_with(|| target_node_id.1.cmp(&element_id.1))
                    },
                );
                for slot_idx in sort_start..sort_end {
                    let child_id: NodeId = scratch.z_sort[slot_idx].2;
                    Self::emit_node(
                        tree,
                        child_id,
                        (child_offset_phys, opacity),
                        next_cull,
                        active_hover_target,
                        scratch,
                        display_list,
                    );
                }
                scratch.z_sort.truncate(sort_start);
            }
        }
        if wants_scrollbar {
            let computed_box: &LayoutBox = &node.layout_box;
            let border_w: f32 = paint.get_border().get_width();
            let inner_x: f32 = bounds.get_x() + border_w;
            let inner_y: f32 = bounds.get_y() + border_w;
            let inner_w: f32 = (bounds.get_width() - border_w * 2.0).max(1.0);
            let inner_h: f32 = (bounds.get_height() - border_w * 2.0).max(1.0);
            let view_w: f32 = computed_box.get_content_bounds().get_width().max(1.0);
            let view_h: f32 = computed_box.get_content_bounds().get_height().max(1.0);
            let (scroll_y, total_h): (f32, f32) = match node.virtual_scroll_metrics() {
                Some((vy, vh)) => (vy, vh),
                None => (
                    computed_box.get_scroll_offset().get_y(),
                    computed_box.get_content_size().get_height(),
                ),
            };
            let scroll_x: f32 = computed_box.get_scroll_offset().get_x();
            let total_w: f32 = computed_box.get_content_size().get_width();
            let max_scroll_y: f32 = (total_h - view_h).max(0.0);
            let max_scroll_x: f32 = (total_w - view_w).max(0.0);
            let has_v_bar: bool = max_scroll_y > 1.0 && bounds.get_height() > 24.0;
            let has_h_bar: bool =
                max_scroll_x > 1.0 && bounds.get_width() > 24.0 && bounds.get_height() >= 16.0;
            let corner_inset: f32 = if has_v_bar && has_h_bar { 6.0 } else { 0.0 };
            if has_v_bar {
                let track_margin: f32 = 3.0;
                let edge_inset: f32 = 1.0;
                let thumb_w: f32 = if hovered || pressed { 4.5 } else { 3.0 };
                let track_x: f32 = (inner_x + inner_w - thumb_w - edge_inset).max(inner_x);
                let track_y: f32 = inner_y + track_margin;
                let track_h: f32 = (inner_h - track_margin * 2.0 - corner_inset).max(16.0);
                let ratio: f32 = (view_h / total_h.max(view_h)).clamp(0.0, 1.0);
                let min_thumb_h: f32 = 20.0_f32.min(track_h);
                let thumb_h: f32 = (track_h * ratio).clamp(min_thumb_h, track_h);
                let scroll_frac: f32 = (scroll_y / max_scroll_y).clamp(0.0, 1.0);
                let thumb_y: f32 = track_y + (track_h - thumb_h) * scroll_frac;
                let thumb_x_snapped: f32 = (track_x * scale).round() * inv_scale;
                let thumb_w_snapped: f32 = (thumb_w * scale).round().max(1.0) * inv_scale;
                let thumb_y_snapped: f32 = (thumb_y * scale).round() * inv_scale;
                let thumb_h_snapped: f32 = (thumb_h * scale).round().max(1.0) * inv_scale;
                let thumb_alpha: u8 = if pressed {
                    188
                } else if hovered {
                    148
                } else {
                    88
                };
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        thumb_x_snapped,
                        thumb_y_snapped,
                        thumb_w_snapped,
                        thumb_h_snapped,
                    ),
                    color: Color::rgba(113, 113, 122, thumb_alpha).multiply_alpha(opacity),
                    radius: CornerRadius::all(thumb_w * 0.5),
                    border: Border::default(),
                });
            }
            if has_h_bar {
                let mut visible_bottom: f32 = inner_y + inner_h;
                let mut clip_walk: Option<NodeId> = node.parent_id();
                while let Some(anc_id) = clip_walk {
                    if let Some(anc) = tree.get_node(anc_id) {
                        if matches!(
                            anc.style_ref().layout_ref().get_overflow(),
                            Overflow::Hidden | Overflow::Scroll
                        ) && let Some(anc_rect) = tree.node_screen_bounds(anc_id)
                        {
                            let anc_bw: f32 = anc.style_ref().paint_ref().get_border().get_width();
                            visible_bottom = visible_bottom.min(anc_rect.bottom() - anc_bw);
                        }
                        clip_walk = anc.parent_id();
                    } else {
                        break;
                    }
                }
                if visible_bottom > inner_y + 12.0 {
                    let h_only: bool = !has_v_bar;
                    let track_margin: f32 = if h_only { 4.0 } else { 3.0 };
                    let edge_inset: f32 = if h_only { 2.0 } else { 1.0 };
                    let thumb_h: f32 = if h_only {
                        if hovered || pressed { 6.5 } else { 5.0 }
                    } else if hovered || pressed {
                        4.5
                    } else {
                        3.0
                    };
                    let track_y: f32 = (visible_bottom - thumb_h - edge_inset).max(inner_y);
                    let track_x: f32 = inner_x + track_margin;
                    let track_w: f32 = (inner_w - track_margin * 2.0 - corner_inset).max(16.0);
                    let ratio: f32 = (view_w / total_w.max(view_w)).clamp(0.0, 1.0);
                    let min_thumb_w: f32 = 24.0_f32.min(track_w);
                    let thumb_w: f32 = (track_w * ratio).clamp(min_thumb_w, track_w);
                    let scroll_frac: f32 = (scroll_x / max_scroll_x).clamp(0.0, 1.0);
                    let thumb_x: f32 = track_x + (track_w - thumb_w) * scroll_frac;
                    let track_x_snapped: f32 = (track_x * scale).round() * inv_scale;
                    let track_w_snapped: f32 = (track_w * scale).round().max(1.0) * inv_scale;
                    let thumb_x_snapped: f32 = (thumb_x * scale).round() * inv_scale;
                    let thumb_y_snapped: f32 = (track_y * scale).round() * inv_scale;
                    let thumb_w_snapped: f32 = (thumb_w * scale).round().max(1.0) * inv_scale;
                    let thumb_h_snapped: f32 = (thumb_h * scale).round().max(1.0) * inv_scale;
                    if h_only {
                        display_list.push(DrawCommand::FillRoundedRect {
                            rect: Rect::new(
                                track_x_snapped,
                                thumb_y_snapped,
                                track_w_snapped,
                                thumb_h_snapped,
                            ),
                            color: Color::rgba(113, 113, 122, 34).multiply_alpha(opacity),
                            radius: CornerRadius::all(thumb_h * 0.5),
                            border: Border::default(),
                        });
                    }
                    let thumb_alpha: u8 = if h_only {
                        if pressed {
                            216
                        } else if hovered {
                            180
                        } else {
                            132
                        }
                    } else if pressed {
                        188
                    } else if hovered {
                        148
                    } else {
                        88
                    };
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(
                            thumb_x_snapped,
                            thumb_y_snapped,
                            thumb_w_snapped,
                            thumb_h_snapped,
                        ),
                        color: Color::rgba(113, 113, 122, thumb_alpha).multiply_alpha(opacity),
                        radius: CornerRadius::all(thumb_h * 0.5),
                        border: Border::default(),
                    });
                }
            }
        }
        if emit_clip {
            if display_list.len() == clip_push_idx + 1 {
                display_list.pop_empty_clip(clip_saved_digest);
                if self_visible && defer_rounded_border && !has_canvas_clip {
                    let mut outer_border: Border = paint.get_border();
                    outer_border.set_color(outer_border.get_color().multiply_alpha(opacity));
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: bounds,
                        color: COLOR_TRANSPARENT,
                        radius: paint.get_radius(),
                        border: outer_border,
                    });
                }
            } else {
                display_list.push(DrawCommand::PopClip);
                if self_visible && has_rounded_border && !has_canvas_clip {
                    let mut outer_border: Border = paint.get_border();
                    outer_border.set_color(outer_border.get_color().multiply_alpha(opacity));
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: bounds,
                        color: COLOR_TRANSPARENT,
                        radius: paint.get_radius(),
                        border: outer_border,
                    });
                }
            }
        }
        if let Some((cmd_start, slot_idx, geom_hash, style_text_hash)) = frag_capture
            && let Some(cache) = scratch.fragments.as_deref_mut()
        {
            let cmd_slice: &[DrawCommand] = &display_list.get_commands()[cmd_start..];
            let tree_ptr: usize = RawAddr::from_ptr(from_ref(tree)).as_usize();
            let cur_subtree_epoch: u64 = tree.subtree_paint_epoch(node_id);
            let raw_node_scroll: Point = node.layout_box.get_scroll_offset();
            let is_clipped_container: bool = layout.get_overflow() == Overflow::Hidden;
            cache.capture_fragment(
                slot_idx,
                (
                    node_id,
                    phys_scale_milli,
                    parent_opacity.to_bits(),
                    offset_phys,
                    geom_hash,
                    style_text_hash,
                ),
                (
                    tree_ptr,
                    cur_subtree_epoch,
                    raw_bounds,
                    raw_node_scroll,
                    is_clipped_container,
                ),
                cmd_slice,
            );
        }
    }
}
