use super::*;

/// Empty-reset `Clone` implementation for `CachedPackedRgbaAtlas` avoiding lock acquisition during atlas clones.
impl Clone for CachedPackedRgbaAtlas {
    /// Returns an empty `CachedPackedRgbaAtlas` so cloned atlases lazily rebuild on demand.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty cache wrapper.
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// Caching lookup, bounded LRU eviction, and telemetry operations for `GlyphAtlas`.
impl GlyphAtlas {
    /// Losslessly packs all fields of `GlyphKey` into the low 40 bits of a `u64`.
    ///
    /// # Arguments
    ///
    /// - `GlyphKey` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `u64` - Bijective 40-bit key representation (`0..2^40`).
    #[inline(always)]
    #[must_use]
    pub(crate) fn pack_glyph_key(key: GlyphKey) -> u64 {
        key.pack_u64()
    }

    /// Computes a fast single-multiply avalanche hash for a packed 40-bit `GlyphKey`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Lossless 40-bit packed glyph key.
    ///
    /// # Returns
    ///
    /// - `usize` - Mixed hash value suitable for power-of-two bitmasking.
    #[inline(always)]
    #[must_use]
    fn hash_packed_key(packed: u64) -> usize {
        let mixed: u64 = packed.wrapping_mul(GLYPH_INDEX_HASH_MULT);
        (mixed ^ (mixed >> 32)) as usize
    }

    /// Estimates the resident memory footprint in bytes of one rasterized glyph entry.
    ///
    /// # Arguments
    ///
    /// - `&RasterizedGlyph` - Cached coverage bitmap entry.
    ///
    /// # Returns
    ///
    /// - `usize` - Tracked byte size including coverage bytes and metadata overhead.
    #[inline(always)]
    #[must_use]
    fn entry_bytes(glyph: &RasterizedGlyph) -> usize {
        glyph
            .get_coverage()
            .len()
            .saturating_add(GLYPH_ENTRY_OVERHEAD_BYTES)
    }

    /// Resolves the active resident memory budget in bytes (`GLYPH_ATLAS_DEFAULT_BUDGET_BYTES` when unset).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Effective byte budget threshold.
    #[inline(always)]
    #[must_use]
    pub fn effective_budget_bytes(&self) -> usize {
        let raw: usize = self.get_budget_bytes();
        if raw == 0 {
            GLYPH_ATLAS_DEFAULT_BUDGET_BYTES
        } else {
            raw
        }
    }

    /// Resolves the active resident memory budget for multi-codepoint grapheme clusters (`16 MiB` when `budget_bytes` is unset, otherwise `budget_bytes / 2`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Effective cluster byte budget threshold.
    #[inline(always)]
    #[must_use]
    pub fn effective_cluster_budget_bytes(&self) -> usize {
        let raw: usize = self.get_budget_bytes();
        if raw == 0 {
            GLYPH_ATLAS_CLUSTER_DEFAULT_BUDGET_BYTES
        } else {
            (raw / 2).max(GLYPH_ENTRY_OVERHEAD_BYTES)
        }
    }

    /// Computes tracked resident memory usage for a single cached grapheme cluster entry.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 cluster string.
    /// - `&RasterizedGlyph` - Cached cluster bitmap.
    ///
    /// # Returns
    ///
    /// - `usize` - Tracked byte size including glyph bitmap, metadata overhead, and string bytes.
    #[inline(always)]
    #[must_use]
    fn cluster_entry_bytes(cluster: &str, glyph: &RasterizedGlyph) -> usize {
        Self::entry_bytes(glyph).saturating_add(cluster.len())
    }

    /// Computes a mixed 64-bit avalanche hash for a `(cluster_hash, style_sig)` pair inside `cluster_index`.
    ///
    /// # Arguments
    ///
    /// - `u64` - 64-bit FNV-1a hash of the cluster UTF-8 bytes.
    /// - `u32` - Quantized packed style signature.
    ///
    /// # Returns
    ///
    /// - `u64` - Mixed 64-bit hash value suitable for power-of-two probing and 31-bit tagging.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn hash_cluster_bucket(cluster_hash: u64, style_sig: u32) -> u64 {
        let mixed: u64 = (cluster_hash
            ^ (u64::from(style_sig).wrapping_mul(GLYPH_INDEX_HASH_MULT)))
        .wrapping_mul(GLYPH_INDEX_HASH_MULT);
        mixed ^ (mixed >> 32)
    }

    /// Packs a 31-bit fingerprint tag (bit 63 always `0`) with a 32-bit `cluster_entries` slot index.
    ///
    /// # Arguments
    ///
    /// - `u64` - Mixed 64-bit bucket hash.
    /// - `u32` - Target `cluster_entries` arena slot index.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed index entry guaranteed distinct from `CLUSTER_INDEX_EMPTY` and `CLUSTER_INDEX_TOMBSTONE`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn pack_cluster_index_slot(key_hash: u64, slot_idx: u32) -> u64 {
        (((key_hash >> 33) & 0x7FFF_FFFF) << 32) | (slot_idx as u64)
    }

    /// Probes the flat open-addressed `cluster_index` table for `(cluster, style_sig)` with zero hashing allocations.
    ///
    /// # Arguments
    ///
    /// - `&[u64]` - Power-of-two open-addressed cluster index table.
    /// - `&[(String, u32, RasterizedGlyph)]` - Contiguous cluster arena.
    /// - `&str` - Source UTF-8 grapheme cluster slice.
    /// - `u32` - Quantized packed style signature.
    /// - `u64` - Precomputed mixed bucket hash.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Matching `cluster_entries` slot index on hit.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn lookup_cluster_index(
        cluster_index: &[u64],
        cluster_entries: &[(String, u32, RasterizedGlyph)],
        cluster: &str,
        style_sig: u32,
        key_hash: u64,
    ) -> Option<u32> {
        let cap: usize = cluster_index.len();
        if cap == 0 {
            return None;
        }
        let mask: usize = cap - 1;
        let tag_shifted: u64 = ((key_hash >> 33) & 0x7FFF_FFFF) << 32;
        let mut idx: usize = (key_hash as usize) & mask;
        for _ in 0..cap {
            let slot_val: u64 = cluster_index[idx];
            if slot_val == CLUSTER_INDEX_EMPTY {
                return None;
            }
            if slot_val != CLUSTER_INDEX_TOMBSTONE
                && (slot_val & CLUSTER_INDEX_TAG_MASK) == tag_shifted
            {
                let slot_idx: u32 = slot_val as u32;
                let (cached_text, cached_sig, _): &(String, u32, RasterizedGlyph) =
                    &cluster_entries[slot_idx as usize];
                if *cached_sig == style_sig && cached_text.as_str() == cluster {
                    return Some(slot_idx);
                }
            }
            idx = (idx + 1) & mask;
        }
        None
    }

    /// Rebuilds the flat open-addressed `cluster_index` table with zero tombstones for all live cluster entries.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u64>` - Target cluster index table storage.
    /// - `&mut usize` - Occupied slot counter reset to the live entry count.
    /// - `&[(String, u32, RasterizedGlyph)]` - Contiguous cluster arena.
    /// - `usize` - Minimum live entry count to size the rebuilt table for `<= 50%` load.
    fn rebuild_cluster_index(
        cluster_index: &mut Vec<u64>,
        cluster_index_occupied: &mut usize,
        cluster_entries: &[(String, u32, RasterizedGlyph)],
        min_live: usize,
    ) {
        let next_cap: usize = min_live
            .saturating_mul(2)
            .max(CLUSTER_INDEX_INIT_CAP)
            .next_power_of_two();
        cluster_index.clear();
        cluster_index.resize(next_cap, CLUSTER_INDEX_EMPTY);
        let mask: usize = next_cap - 1;
        let mut live_inserted: usize = 0;
        for (idx, (text, sig, _)) in cluster_entries.iter().enumerate() {
            if *sig == CLUSTER_SLOT_FREE_SIG {
                continue;
            }
            let chash: u64 = Self::hash_cluster_str(text.as_str());
            let key_hash: u64 = Self::hash_cluster_bucket(chash, *sig);
            let packed: u64 = Self::pack_cluster_index_slot(key_hash, idx as u32);
            let mut bucket: usize = (key_hash as usize) & mask;
            while cluster_index[bucket] != CLUSTER_INDEX_EMPTY {
                bucket = (bucket + 1) & mask;
            }
            cluster_index[bucket] = packed;
            live_inserted = live_inserted.saturating_add(1);
        }
        *cluster_index_occupied = live_inserted;
    }

    /// Inserts `slot_idx` into the flat open-addressed `cluster_index`, rebuilding cleanly when load or tombstones exceed 75%.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u64>` - Open-addressed cluster index table.
    /// - `&mut usize` - Occupied slot counter (live entries plus tombstones).
    /// - `&[(String, u32, RasterizedGlyph)]` - Contiguous cluster arena already holding `slot_idx`.
    /// - `usize` - Live cluster count including `slot_idx`.
    /// - `u64` - Precomputed mixed bucket hash for `slot_idx`.
    /// - `u32` - Newly inserted arena slot index.
    fn insert_cluster_index(
        cluster_index: &mut Vec<u64>,
        cluster_index_occupied: &mut usize,
        cluster_entries: &[(String, u32, RasterizedGlyph)],
        live_count: usize,
        key_hash: u64,
        slot_idx: u32,
    ) {
        let cap: usize = cluster_index.len();
        if cap == 0
            || cluster_index_occupied.saturating_add(1).saturating_mul(4) >= cap.saturating_mul(3)
        {
            Self::rebuild_cluster_index(
                cluster_index,
                cluster_index_occupied,
                cluster_entries,
                live_count,
            );
            return;
        }
        let mask: usize = cap - 1;
        let packed: u64 = Self::pack_cluster_index_slot(key_hash, slot_idx);
        let mut bucket: usize = (key_hash as usize) & mask;
        for _ in 0..cap {
            let cur: u64 = cluster_index[bucket];
            if cur == CLUSTER_INDEX_EMPTY {
                cluster_index[bucket] = packed;
                *cluster_index_occupied = cluster_index_occupied.saturating_add(1);
                return;
            }
            if cur == CLUSTER_INDEX_TOMBSTONE {
                cluster_index[bucket] = packed;
                return;
            }
            bucket = (bucket + 1) & mask;
        }
        Self::rebuild_cluster_index(
            cluster_index,
            cluster_index_occupied,
            cluster_entries,
            live_count,
        );
    }

    /// Marks `slot_idx` as a tombstone inside the flat open-addressed `cluster_index`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u64]` - Open-addressed cluster index table slice.
    /// - `u64` - Mixed bucket hash for the evicted entry.
    /// - `u32` - Evicted arena slot index.
    fn remove_cluster_index(cluster_index: &mut [u64], key_hash: u64, slot_idx: u32) {
        let cap: usize = cluster_index.len();
        if cap == 0 {
            return;
        }
        let mask: usize = cap - 1;
        let target: u64 = Self::pack_cluster_index_slot(key_hash, slot_idx);
        let mut bucket: usize = (key_hash as usize) & mask;
        for _ in 0..cap {
            let cur: u64 = cluster_index[bucket];
            if cur == CLUSTER_INDEX_EMPTY {
                return;
            }
            if cur == target {
                cluster_index[bucket] = CLUSTER_INDEX_TOMBSTONE;
                return;
            }
            bucket = (bucket + 1) & mask;
        }
    }

    /// Evicts oldest retired (`fence <= completed_fence_id`) cluster slots under explicit byte and count caps when `!slots_pinned`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `usize` - Maximum resident cluster byte ceiling.
    /// - `usize` - Maximum resident cluster slot count ceiling.
    /// - `Option<u32>` - Optional newly inserted slot index excluded from eviction.
    pub(crate) fn evict_clusters_with_limits(
        &mut self,
        max_bytes: usize,
        max_clusters: usize,
        protected_slot: Option<u32>,
    ) {
        let Self {
            slots_pinned,
            completed_fence_id,
            cluster_entries,
            cluster_index,
            cluster_last_used,
            cluster_fence_ids,
            cluster_free_slots,
            cluster_resident_bytes,
            cluster_live_count,
            evictions,
            reclaimed_entries,
            slot_epoch,
            revision,
            ..
        } = self;
        if *slots_pinned
            || (*cluster_resident_bytes <= max_bytes && *cluster_live_count <= max_clusters)
        {
            return;
        }
        let target_bytes: usize = if *cluster_resident_bytes > max_bytes {
            (max_bytes.saturating_mul(3) / 4).max(GLYPH_ENTRY_OVERHEAD_BYTES)
        } else {
            max_bytes
        };
        let completed: u64 = *completed_fence_id;
        let mut candidates: Vec<(u64, u32)> = Vec::new();
        for (idx, (_, sig, _)) in cluster_entries.iter().enumerate() {
            let slot_u32: u32 = idx as u32;
            if *sig == CLUSTER_SLOT_FREE_SIG || protected_slot == Some(slot_u32) {
                continue;
            }
            if cluster_fence_ids[idx] <= completed {
                candidates.push((cluster_last_used[idx], slot_u32));
            }
        }
        if candidates.is_empty() {
            return;
        }
        candidates.sort_unstable();
        let mut evicted_count: u64 = 0;
        for (_, slot_u32) in candidates.into_iter() {
            if *cluster_resident_bytes <= target_bytes && *cluster_live_count <= max_clusters {
                break;
            }
            let idx: usize = slot_u32 as usize;
            let (old_text, old_sig, old_glyph): (String, u32, RasterizedGlyph) = replace(
                &mut cluster_entries[idx],
                (
                    String::new(),
                    CLUSTER_SLOT_FREE_SIG,
                    RasterizedGlyph::new(0, 0, 0, Vec::new()),
                ),
            );
            let old_hash: u64 = Self::hash_cluster_str(old_text.as_str());
            let old_bucket: u64 = Self::hash_cluster_bucket(old_hash, old_sig);
            Self::remove_cluster_index(cluster_index.as_mut_slice(), old_bucket, slot_u32);
            let freed_bytes: usize = Self::cluster_entry_bytes(old_text.as_str(), &old_glyph);
            cluster_last_used[idx] = 0;
            cluster_fence_ids[idx] = 0;
            cluster_free_slots.push(slot_u32);
            *cluster_resident_bytes = cluster_resident_bytes.saturating_sub(freed_bytes);
            *cluster_live_count = cluster_live_count.saturating_sub(1);
            *reclaimed_entries = reclaimed_entries.saturating_add(1);
            evicted_count = evicted_count.saturating_add(1);
        }
        if evicted_count > 0 {
            *evictions = evictions.saturating_add(evicted_count);
            *slot_epoch = slot_epoch.wrapping_add(1);
            *revision = revision.wrapping_add(1);
        }
    }

    /// Configures a bounded resident memory budget in bytes and immediately evicts cold glyphs if currently over budget.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `usize` - Maximum resident byte budget (clamped to `>= 1024`).
    pub fn set_memory_budget(&mut self, max_bytes: usize) {
        let clamped: usize = max_bytes.max(GLYPH_ATLAS_MIN_BUDGET_BYTES);
        self.set_budget_bytes(clamped);
        self.evict_if_over_budget();
    }

    /// Returns the cumulative cache hit ratio in `[0.0, 1.0]` (`1.0` before any lookup).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Cache hit rate fraction.
    #[must_use]
    pub fn hit_rate(&self) -> f32 {
        let hits: u64 = self.get_cache_hits();
        let total: u64 = hits.saturating_add(self.get_cache_misses());
        if total == 0 {
            1.0
        } else {
            (hits as f32) / (total as f32)
        }
    }

    /// Evicts least-recently-used glyphs when `resident_bytes` exceeds the active budget and slots are unpinned.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    pub fn evict_if_over_budget(&mut self) {
        let cluster_budget: usize = self.effective_cluster_budget_bytes();
        self.evict_clusters_with_limits(cluster_budget, GLYPH_ATLAS_MAX_CLUSTERS, None);
        let budget: usize = self.effective_budget_bytes();
        let Self {
            resident_bytes,
            slots_pinned,
            entries,
            ..
        } = self;
        if *slots_pinned || *resident_bytes <= budget || entries.len() <= 1 {
            return;
        }
        let target: usize = (budget.saturating_mul(3) / 4).max(GLYPH_ENTRY_OVERHEAD_BYTES);
        self.evict_lru_to_target(target);
    }

    /// Tags subsequent glyph accesses and insertions with GPU submission `fence_id` for fence-deferred reclamation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `u64` - Active frame GPU fence identifier.
    pub fn begin_frame_fence(&mut self, fence_id: u64) {
        let Self {
            active_fence_id, ..
        } = self;
        *active_fence_id = (*active_fence_id).max(fence_id);
    }

    /// Marks GPU submission `fence_id` complete and reclaims all evicted glyph allocations whose fence completed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `u64` - Completed monotonic GPU fence identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of deferred glyph allocations reclaimed.
    pub fn complete_fence(&mut self, fence_id: u64) -> usize {
        let Self {
            completed_fence_id,
            pending_reclaim,
            pending_reclaim_bytes,
            reclaimed_entries,
            ..
        } = self;
        if fence_id > *completed_fence_id {
            *completed_fence_id = fence_id;
        }
        let completed: u64 = *completed_fence_id;
        let before: usize = pending_reclaim.len();
        let mut released_bytes: usize = 0;
        pending_reclaim.retain(|&(retire_fence, bytes): &(u64, usize)| {
            if retire_fence <= completed {
                released_bytes = released_bytes.saturating_add(bytes);
                false
            } else {
                true
            }
        });
        let reclaimed: usize = before.saturating_sub(pending_reclaim.len());
        *pending_reclaim_bytes = pending_reclaim_bytes.saturating_sub(released_bytes);
        *reclaimed_entries = reclaimed_entries.saturating_add(reclaimed as u64);
        reclaimed
    }

    /// Returns the number of recent DPI snapshots currently cached for hysteresis restore (`0..=2`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of retained recent-DPI hysteresis snapshots.
    #[must_use]
    pub fn recent_dpi_slot_count(&self) -> usize {
        let Self {
            recent_dpi_slots, ..
        } = self;
        recent_dpi_slots.len()
    }

    /// Invalidates bitmap atlas entries independently of text shaping whenever DPI scale, AA mode, or font chain changes, retaining up to two recent DPI snapshots for zero-thrash multi-monitor transitions while never reusing wrong-DPI glyphs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `f32` - Active display scale factor.
    /// - `AntialiasingMode` - Active anti-aliasing policy.
    /// - `u64` - Active font fallback chain revision.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when active atlas bitmaps changed and outgoing GPU allocations were queued for fence-deferred release.
    pub fn invalidate_for_render_params(
        &mut self,
        dpi_scale: f32,
        aa: AntialiasingMode,
        font_chain_revision: u64,
    ) -> bool {
        let next_dpi_bits: u32 = clamp_viewport_scale(dpi_scale).to_bits();
        let prev_dpi_bits: u32 = self.get_active_dpi_scale_bits();
        let prev_aa: AntialiasingMode = self.get_active_aa_mode();
        let prev_font_rev: u64 = self.get_font_chain_revision();
        if prev_dpi_bits == 0 {
            let Self {
                active_dpi_scale_bits,
                active_aa_mode,
                font_chain_revision: cur_font_rev,
                ..
            } = self;
            *active_dpi_scale_bits = next_dpi_bits;
            *active_aa_mode = aa;
            *cur_font_rev = font_chain_revision;
            return false;
        }
        let unchanged: bool =
            prev_dpi_bits == next_dpi_bits && prev_aa == aa && prev_font_rev == font_chain_revision;
        if unchanged {
            return false;
        }
        let same_render_family: bool = prev_aa == aa && prev_font_rev == font_chain_revision;
        let stashed_tick: u64 = {
            let Self {
                active_dpi_scale_bits,
                active_aa_mode,
                font_chain_revision: cur_font_rev,
                recent_dpi_slots,
                lru_clock,
                ..
            } = self;
            *active_dpi_scale_bits = next_dpi_bits;
            *active_aa_mode = aa;
            *cur_font_rev = font_chain_revision;
            if !same_render_family {
                recent_dpi_slots.clear();
            }
            *lru_clock
        };
        let (moved_entries, moved_last_used, moved_bytes): (
            Vec<(GlyphKey, RasterizedGlyph)>,
            Vec<u64>,
            usize,
        ) = self.clear_with_fence_deferral_taking_entries(same_render_family);
        let outgoing_snapshot: Option<DpiAtlasSnapshot> =
            if same_render_family && !moved_entries.is_empty() {
                Some(DpiAtlasSnapshot {
                    dpi_scale_bits: prev_dpi_bits,
                    aa_mode: prev_aa,
                    font_chain_revision: prev_font_rev,
                    entries: moved_entries,
                    entry_last_used: moved_last_used,
                    resident_bytes: moved_bytes,
                    stashed_tick,
                })
            } else {
                None
            };
        let restored: Option<DpiAtlasSnapshot> = if same_render_family {
            let Self {
                recent_dpi_slots, ..
            } = self;
            let matched_pos: Option<usize> =
                recent_dpi_slots.iter().position(|slot: &DpiAtlasSnapshot| {
                    slot.dpi_scale_bits == next_dpi_bits
                        && slot.aa_mode == aa
                        && slot.font_chain_revision == font_chain_revision
                });
            let taken: Option<DpiAtlasSnapshot> =
                matched_pos.map(|pos: usize| recent_dpi_slots.remove(pos));
            if let Some(stash) = outgoing_snapshot {
                recent_dpi_slots
                    .retain(|slot: &DpiAtlasSnapshot| slot.dpi_scale_bits != stash.dpi_scale_bits);
                if recent_dpi_slots.len() >= GLYPH_ATLAS_DPI_HYSTERESIS_SLOTS
                    && let Some((oldest_idx, _)) = recent_dpi_slots
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, slot): &(usize, &DpiAtlasSnapshot)| slot.stashed_tick)
                {
                    let _: DpiAtlasSnapshot = recent_dpi_slots.remove(oldest_idx);
                }
                recent_dpi_slots.push(stash);
            }
            taken
        } else {
            None
        };
        if let Some(snapshot) = restored {
            let active_fence: u64 = self.get_active_fence_id();
            let Self {
                glyph_index,
                entries,
                entry_last_used,
                entry_fence_ids,
                resident_bytes,
                slot_epoch,
                dpi_hysteresis_restores,
                packed_rgba_cache,
                ..
            } = self;
            if let Ok(mut guard) = packed_rgba_cache.inner.try_write() {
                *guard = None;
            }
            let count: usize = snapshot.entries.len();
            *entries = snapshot.entries;
            *entry_last_used = snapshot.entry_last_used;
            *entry_fence_ids = vec![active_fence; count];
            *resident_bytes = snapshot.resident_bytes;
            glyph_index.fill(GLYPH_INDEX_EMPTY);
            for (slot_idx, (key, _)) in entries.iter().enumerate() {
                let packed_key: u64 = Self::pack_glyph_key(*key);
                Self::insert_index(glyph_index, slot_idx + 1, packed_key, slot_idx as u32);
            }
            *dpi_hysteresis_restores = dpi_hysteresis_restores.saturating_add(1);
            *slot_epoch = slot_epoch.wrapping_add(1);
        }
        true
    }

    /// Clears all resident bitmap entries, moving in-flight GPU-referenced entries to `pending_reclaim`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    fn clear_with_fence_deferral(&mut self) {
        let _: (Vec<(GlyphKey, RasterizedGlyph)>, Vec<u64>, usize) =
            self.clear_with_fence_deferral_taking_entries(false);
    }

    /// Clears all resident bitmap entries with GPU fence deferral, optionally moving the resident vectors out in O(1) via `take` for DPI hysteresis stashing instead of deep-cloning every glyph bitmap.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `bool` - When `true`, returns `(entries, entry_last_used, resident_bytes)` via O(1) move; when `false`, clears them in place.
    ///
    /// # Returns
    ///
    /// - `(Vec<(GlyphKey, RasterizedGlyph)>, Vec<u64>, usize)` - Moved glyph entries, LRU timestamps, and byte footprint (empty when `preserve_entries == false`).
    fn clear_with_fence_deferral_taking_entries(
        &mut self,
        preserve_entries: bool,
    ) -> (Vec<(GlyphKey, RasterizedGlyph)>, Vec<u64>, usize) {
        let Self {
            glyph_index,
            entries,
            entry_last_used,
            entry_fence_ids,
            ascii_tables,
            last_ascii_style_sig,
            last_ascii_table_idx,
            revision,
            slot_epoch,
            resident_bytes,
            completed_fence_id,
            pending_reclaim,
            pending_reclaim_bytes,
            reclaimed_entries,
            packed_rgba_cache,
            cluster_entries,
            cluster_index,
            cluster_index_occupied,
            cluster_last_used,
            cluster_fence_ids,
            cluster_free_slots,
            cluster_resident_bytes,
            cluster_live_count,
            ..
        } = self;
        if let Ok(mut guard) = packed_rgba_cache.inner.try_write() {
            *guard = None;
        }
        let completed: u64 = *completed_fence_id;
        for (idx, (_, glyph)) in entries.iter().enumerate() {
            let bytes: usize = Self::entry_bytes(glyph);
            let fence: u64 = entry_fence_ids.get(idx).copied().unwrap_or(0);
            if fence > completed {
                pending_reclaim.push((fence, bytes));
                *pending_reclaim_bytes = pending_reclaim_bytes.saturating_add(bytes);
            } else {
                *reclaimed_entries = reclaimed_entries.saturating_add(1);
            }
        }
        for (idx, (text, sig, glyph)) in cluster_entries.iter().enumerate() {
            if *sig == CLUSTER_SLOT_FREE_SIG {
                continue;
            }
            let bytes: usize = Self::cluster_entry_bytes(text.as_str(), glyph);
            let fence: u64 = cluster_fence_ids.get(idx).copied().unwrap_or(0);
            if fence > completed {
                pending_reclaim.push((fence, bytes));
                *pending_reclaim_bytes = pending_reclaim_bytes.saturating_add(bytes);
            } else {
                *reclaimed_entries = reclaimed_entries.saturating_add(1);
            }
        }
        let preserved: (Vec<(GlyphKey, RasterizedGlyph)>, Vec<u64>, usize) = if preserve_entries {
            (take(entries), take(entry_last_used), *resident_bytes)
        } else {
            entries.clear();
            entry_last_used.clear();
            (Vec::new(), Vec::new(), 0)
        };
        glyph_index.fill(GLYPH_INDEX_EMPTY);
        entry_fence_ids.clear();
        ascii_tables.clear();
        cluster_entries.clear();
        cluster_index.clear();
        *cluster_index_occupied = 0;
        cluster_last_used.clear();
        cluster_fence_ids.clear();
        cluster_free_slots.clear();
        *cluster_resident_bytes = 0;
        *cluster_live_count = 0;
        *last_ascii_style_sig = 0;
        *last_ascii_table_idx = 0;
        *resident_bytes = 0;
        *revision = revision.wrapping_add(1);
        *slot_epoch = slot_epoch.wrapping_add(1);
        preserved
    }

    /// Compacts the glyph arena by evicting the coldest LRU entries until `resident_bytes <= target_bytes`, deferring reclamation of GPU in-flight bitmaps until fence completion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `usize` - Target post-eviction resident byte ceiling.
    fn evict_lru_to_target(&mut self, target_bytes: usize) {
        let Self {
            glyph_index,
            entries,
            entry_last_used,
            entry_fence_ids,
            ascii_tables,
            revision,
            resident_bytes,
            evictions,
            slot_epoch,
            completed_fence_id,
            pending_reclaim,
            pending_reclaim_bytes,
            reclaimed_entries,
            packed_rgba_cache,
            ..
        } = self;
        let count: usize = entries.len();
        if count == 0 || *resident_bytes <= target_bytes {
            return;
        }
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_unstable_by_key(|idx: &usize| entry_last_used.get(*idx).copied().unwrap_or(0));
        let mut keep: Vec<bool> = vec![true; count];
        let mut remaining_bytes: usize = *resident_bytes;
        let mut evicted_count: usize = 0;
        let completed: u64 = *completed_fence_id;
        for idx in order.into_iter() {
            if remaining_bytes <= target_bytes {
                break;
            }
            let bytes: usize = Self::entry_bytes(&entries[idx].1);
            let fence: u64 = entry_fence_ids.get(idx).copied().unwrap_or(0);
            if fence > completed {
                pending_reclaim.push((fence, bytes));
                *pending_reclaim_bytes = pending_reclaim_bytes.saturating_add(bytes);
            } else {
                *reclaimed_entries = reclaimed_entries.saturating_add(1);
            }
            remaining_bytes = remaining_bytes.saturating_sub(bytes);
            keep[idx] = false;
            evicted_count += 1;
        }
        if evicted_count == 0 {
            return;
        }
        let mut write_idx: usize = 0;
        let mut next_resident: usize = 0;
        for (read_idx, &kept) in keep.iter().enumerate() {
            if kept {
                if write_idx != read_idx {
                    entries.swap(write_idx, read_idx);
                    if read_idx < entry_last_used.len() && write_idx < entry_last_used.len() {
                        entry_last_used.swap(write_idx, read_idx);
                    }
                    if read_idx < entry_fence_ids.len() && write_idx < entry_fence_ids.len() {
                        entry_fence_ids.swap(write_idx, read_idx);
                    }
                }
                next_resident =
                    next_resident.saturating_add(Self::entry_bytes(&entries[write_idx].1));
                write_idx += 1;
            }
        }
        entries.truncate(write_idx);
        entry_last_used.truncate(write_idx);
        entry_fence_ids.truncate(write_idx);
        *resident_bytes = next_resident;
        *evictions = evictions.saturating_add(evicted_count as u64);
        *slot_epoch = slot_epoch.wrapping_add(1);
        glyph_index.fill(GLYPH_INDEX_EMPTY);
        for (slot_idx, (key, _)) in entries.iter().enumerate() {
            let packed_key: u64 = Self::pack_glyph_key(*key);
            Self::insert_index(glyph_index, slot_idx + 1, packed_key, slot_idx as u32);
        }
        for table in ascii_tables.iter_mut() {
            table.slots.fill(u32::MAX);
        }
        if let Ok(mut guard) = packed_rgba_cache.inner.try_write() {
            *guard = None;
        }
        *revision = revision.wrapping_add(1);
    }

    /// Probes the open-addressed `glyph_index` slice for `packed_key`.
    ///
    /// # Arguments
    ///
    /// - `&[u64]` - Power-of-two open-addressed index table.
    /// - `u64` - Lossless 40-bit packed glyph key.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Cached arena slot index when present.
    #[inline(always)]
    #[must_use]
    fn lookup_index(glyph_index: &[u64], packed_key: u64) -> Option<u32> {
        let cap: usize = glyph_index.len();
        if cap == 0 {
            return None;
        }
        let mask: usize = cap - 1;
        let mut idx: usize = Self::hash_packed_key(packed_key) & mask;
        loop {
            let entry: u64 = glyph_index[idx];
            if entry == GLYPH_INDEX_EMPTY {
                return None;
            }
            if (entry & GLYPH_INDEX_KEY_MASK) == packed_key {
                return Some((entry >> GLYPH_INDEX_SLOT_SHIFT) as u32);
            }
            idx = (idx + 1) & mask;
        }
    }

    /// Inserts `(packed_key, slot)` into the open-addressed `glyph_index` table, doubling capacity at 75% load.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u64>` - Open-addressed index table storage.
    /// - `usize` - Current total entry count including the newly inserted glyph.
    /// - `u64` - Lossless 40-bit packed glyph key.
    /// - `u32` - Arena slot index into `entries`.
    fn insert_index(glyph_index: &mut Vec<u64>, entry_count: usize, packed_key: u64, slot: u32) {
        let cap: usize = glyph_index.len();
        if cap == 0 {
            glyph_index.resize(GLYPH_INDEX_INIT_CAP, GLYPH_INDEX_EMPTY);
        } else if entry_count * 4 > cap * 3 {
            let new_cap: usize = cap * 2;
            let new_mask: usize = new_cap - 1;
            let mut grown: Vec<u64> = vec![GLYPH_INDEX_EMPTY; new_cap];
            for old_entry in glyph_index.iter().copied() {
                if old_entry == GLYPH_INDEX_EMPTY {
                    continue;
                }
                let old_key: u64 = old_entry & GLYPH_INDEX_KEY_MASK;
                let mut idx: usize = Self::hash_packed_key(old_key) & new_mask;
                while grown[idx] != GLYPH_INDEX_EMPTY {
                    idx = (idx + 1) & new_mask;
                }
                grown[idx] = old_entry;
            }
            *glyph_index = grown;
        }
        let mask: usize = glyph_index.len() - 1;
        let packed_entry: u64 = packed_key | ((slot as u64) << GLYPH_INDEX_SLOT_SHIFT);
        let mut idx: usize = Self::hash_packed_key(packed_key) & mask;
        loop {
            let existing: u64 = glyph_index[idx];
            if existing == GLYPH_INDEX_EMPTY || (existing & GLYPH_INDEX_KEY_MASK) == packed_key {
                glyph_index[idx] = packed_entry;
                return;
            }
            idx = (idx + 1) & mask;
        }
    }

    /// Packs quantized glyph style attributes into a compact 32-bit signature for ASCII table matching.
    ///
    /// # Arguments
    ///
    /// - `u16` - Quantized physical font size in tenths of a pixel.
    /// - `bool` - Bold flag.
    /// - `FontFamily` - Font family (`Sans`, `Serif`, or `Monospace`).
    /// - `bool` - Italic flag.
    ///
    /// # Returns
    ///
    /// - `u32` - Packed style signature.
    #[inline(always)]
    #[must_use]
    pub(crate) fn pack_style_sig(
        size_tenths: u16,
        bold: bool,
        family: FontFamily,
        italic: bool,
    ) -> u32 {
        let family_bits: u32 = match family {
            FontFamily::Sans => 0,
            FontFamily::Serif => 1,
            FontFamily::Monospace => 2,
        };
        (size_tenths as u32)
            | (u32::from(bold) << 16)
            | (family_bits << 17)
            | (u32::from(italic) << 19)
    }

    /// Returns the index of the `[u32; 128]` ASCII slot table matching `(size_tenths, bold, family, italic)`, creating it if absent.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `u16` - Quantized physical font size in tenths of a pixel.
    /// - `bool` - Bold flag.
    /// - `FontFamily` - Font family (`Sans`, `Serif`, or `Monospace`).
    /// - `bool` - Italic flag.
    ///
    /// # Returns
    ///
    /// - `usize` - Index inside `ascii_tables` for zero-hash ASCII glyph resolution.
    pub(crate) fn ascii_table_index(
        &mut self,
        size_tenths: u16,
        bold: bool,
        family: FontFamily,
        italic: bool,
    ) -> usize {
        let style_sig: u32 = Self::pack_style_sig(size_tenths, bold, family, italic);
        let Self {
            ascii_tables,
            last_ascii_style_sig,
            last_ascii_table_idx,
            ..
        } = self;
        if *last_ascii_style_sig == style_sig && *last_ascii_table_idx < ascii_tables.len() {
            return *last_ascii_table_idx;
        }
        for (idx, table) in ascii_tables.iter().enumerate() {
            if table.style_sig == style_sig {
                *last_ascii_style_sig = style_sig;
                *last_ascii_table_idx = idx;
                return idx;
            }
        }
        let idx: usize = ascii_tables.len();
        ascii_tables.push(AsciiGlyphStyleTable {
            style_sig,
            slots: [u32::MAX; 128],
        });
        *last_ascii_style_sig = style_sig;
        *last_ascii_table_idx = idx;
        idx
    }

    /// Performs a zero-allocation read-only lookup of the flat arena slot for `key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `GlyphKey` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Cached arena slot index when resident.
    #[inline]
    #[must_use]
    pub fn lookup_slot(&self, key: GlyphKey) -> Option<u32> {
        let Self {
            glyph_index,
            ascii_tables,
            last_ascii_style_sig,
            last_ascii_table_idx,
            ..
        } = self;
        let code: u32 = key.get_codepoint() as u32;
        if code < 128 && !ascii_tables.is_empty() {
            let style_sig: u32 = Self::pack_style_sig(
                key.get_size_tenths(),
                key.get_bold(),
                key.get_family(),
                key.get_italic(),
            );
            if *last_ascii_style_sig == style_sig && *last_ascii_table_idx < ascii_tables.len() {
                let cached: u32 = ascii_tables[*last_ascii_table_idx].slots[code as usize];
                if cached != u32::MAX {
                    return Some(cached);
                }
            } else {
                for table in ascii_tables.iter() {
                    if table.style_sig == style_sig {
                        let cached: u32 = table.slots[code as usize];
                        if cached != u32::MAX {
                            return Some(cached);
                        }
                        break;
                    }
                }
            }
        }
        let packed_key: u64 = Self::pack_glyph_key(key);
        Self::lookup_index(glyph_index, packed_key)
    }

    /// Performs a zero-allocation read-only lookup of a cached `RasterizedGlyph`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `GlyphKey` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `Option<&RasterizedGlyph>` - Cached glyph bitmap when resident.
    #[inline]
    #[must_use]
    pub fn lookup(&self, key: GlyphKey) -> Option<&RasterizedGlyph> {
        let slot: u32 = self.lookup_slot(key)?;
        self.get_glyph_by_slot(slot)
    }

    /// Performs a zero-hash, zero-allocation read-only lookup of an ASCII glyph slot in `ascii_tables[table_idx]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `usize` - Style table index previously obtained from `ascii_table_index`.
    /// - `u8` - ASCII byte in `0..128`.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Cached arena slot index when resident.
    #[inline(always)]
    #[must_use]
    pub fn lookup_ascii_slot(&self, table_idx: usize, byte: u8) -> Option<u32> {
        let Self { ascii_tables, .. } = self;
        if byte >= 128 {
            return None;
        }
        let table: &AsciiGlyphStyleTable = ascii_tables.get(table_idx)?;
        let slot: u32 = table.slots[byte as usize];
        if slot == u32::MAX { None } else { Some(slot) }
    }

    /// Returns a bounds-checked zero-allocation reference to the cached glyph at arena `slot`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `u32` - Arena slot index returned by `lookup_slot` or `lookup_ascii_slot`.
    ///
    /// # Returns
    ///
    /// - `Option<&RasterizedGlyph>` - Cached glyph bitmap when `slot` is in bounds.
    #[inline(always)]
    #[must_use]
    pub fn get_glyph_by_slot(&self, slot: u32) -> Option<&RasterizedGlyph> {
        let Self {
            entries,
            cluster_entries,
            ..
        } = self;
        if (slot & CLUSTER_GLYPH_SLOT_BIT) != 0 {
            let idx: usize = (slot & !CLUSTER_GLYPH_SLOT_BIT) as usize;
            return cluster_entries
                .get(idx)
                .filter(|entry: &&(String, u32, RasterizedGlyph)| entry.1 != CLUSTER_SLOT_FREE_SIG)
                .map(|entry: &(String, u32, RasterizedGlyph)| &entry.2);
        }
        entries
            .get(slot as usize)
            .map(|entry: &(GlyphKey, RasterizedGlyph)| &entry.1)
    }

    /// Appends unique uncached `GlyphKey` entries from `keys` into caller-provided `out_missing` with zero temporary allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `&[GlyphKey]` - Candidate glyph keys to probe.
    /// - `&mut Vec<GlyphKey>` - Reusable output buffer receiving deduplicated missing keys.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly appended missing glyph keys.
    pub fn collect_missing_keys(
        &self,
        keys: &[GlyphKey],
        out_missing: &mut Vec<GlyphKey>,
    ) -> usize {
        let start: usize = out_missing.len();
        for &key in keys.iter() {
            if self.lookup_slot(key).is_none() {
                out_missing.push(key);
            }
        }
        let added_raw: usize = out_missing.len() - start;
        if added_raw <= 1 {
            return added_raw;
        }
        out_missing[start..].sort_unstable();
        let mut write: usize = start + 1;
        for read in (start + 1)..out_missing.len() {
            if out_missing[read] != out_missing[write - 1] {
                out_missing[write] = out_missing[read];
                write += 1;
            }
        }
        out_missing.truncate(write);
        write - start
    }

    /// Batch-rasterizes all missing unique glyphs in `keys` through `provider` in a single pass and inserts them into the atlas.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `&[GlyphKey]` - Glyph keys needed for the current frame or text run.
    /// - `&dyn SystemFontProvider` - Native or deterministic font provider supporting batched rasterization.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly rasterized and inserted glyphs (`0` when all keys were already cached).
    pub fn prewarm_batch_with(
        &mut self,
        keys: &[GlyphKey],
        provider: &dyn SystemFontProvider,
    ) -> usize {
        let mut missing: Vec<GlyphKey> = Vec::new();
        let missing_count: usize = self.collect_missing_keys(keys, &mut missing);
        if missing_count == 0 {
            return 0;
        }
        let mut rasterized: Vec<Option<RasterizedGlyph>> = provider.rasterize_batch(&missing);
        let mut inserted: usize = 0;
        for (idx, key) in missing.into_iter().enumerate() {
            let glyph: RasterizedGlyph = rasterized
                .get_mut(idx)
                .and_then(Option::take)
                .unwrap_or_else(|| rasterize_glyph(key));
            let packed_key: u64 = Self::pack_glyph_key(key);
            let style_sig: u32 = Self::pack_style_sig(
                key.get_size_tenths(),
                key.get_bold(),
                key.get_family(),
                key.get_italic(),
            );
            let _: u32 = self.insert_rasterized_glyph(key, packed_key, style_sig, glyph, true);
            inserted += 1;
        }
        inserted
    }

    /// Prewarms all missing unique glyphs for `text` under `(physical_size, style)` in a single provider batch (`0` allocations when warm).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `&str` - UTF-8 text string whose missing glyphs should be rasterized together.
    /// - `f32` - Physical font size in pixels.
    /// - `TextStyle` - Typography style parameters.
    /// - `&dyn SystemFontProvider` - Native or deterministic font provider.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly rasterized and inserted glyphs.
    pub fn prewarm_text_with(
        &mut self,
        text: &str,
        physical_size: f32,
        style: TextStyle,
        provider: &dyn SystemFontProvider,
    ) -> usize {
        let mut missing: Vec<GlyphKey> = Vec::new();
        for ch in text.chars() {
            let key: GlyphKey = GlyphKey::from_text_style(ch, physical_size, style);
            if self.lookup_slot(key).is_none() {
                missing.push(key);
            }
        }
        if missing.is_empty() {
            return 0;
        }
        missing.sort_unstable();
        missing.dedup();
        let mut rasterized: Vec<Option<RasterizedGlyph>> = provider.rasterize_batch(&missing);
        let mut inserted: usize = 0;
        for (idx, key) in missing.into_iter().enumerate() {
            let glyph: RasterizedGlyph = rasterized
                .get_mut(idx)
                .and_then(Option::take)
                .unwrap_or_else(|| rasterize_glyph(key));
            let packed_key: u64 = Self::pack_glyph_key(key);
            let style_sig: u32 = Self::pack_style_sig(
                key.get_size_tenths(),
                key.get_bold(),
                key.get_family(),
                key.get_italic(),
            );
            let _: u32 = self.insert_rasterized_glyph(key, packed_key, style_sig, glyph, true);
            inserted += 1;
        }
        inserted
    }

    /// Resolves an ASCII byte directly through `ascii_tables[table_idx]` with zero hash probing on hits.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `usize` - Style table index returned by `ascii_table_index`.
    /// - `u8` - ASCII codepoint byte in `0..128`.
    /// - `(u16, bool, FontFamily, bool)` - Quantized style metadata `(size_tenths, bold, family, italic)`.
    /// - `&dyn SystemFontProvider` - Native or deterministic font rasterization provider.
    ///
    /// # Returns
    ///
    /// - `u32` - Direct slot index into `entries`.
    #[inline(always)]
    pub(crate) fn get_or_rasterize_ascii_slot_with(
        &mut self,
        table_idx: usize,
        byte: u8,
        key_meta: (u16, bool, FontFamily, bool),
        provider: &dyn SystemFontProvider,
    ) -> u32 {
        let Self {
            entries,
            ascii_tables,
            entry_last_used,
            entry_fence_ids,
            active_fence_id,
            lru_clock,
            cache_hits,
            ..
        } = self;
        let cached: u32 = ascii_tables
            .get(table_idx)
            .map_or(u32::MAX, |table: &AsciiGlyphStyleTable| {
                table.slots[byte as usize]
            });
        if cached != u32::MAX && (cached as usize) < entries.len() {
            *cache_hits = cache_hits.wrapping_add(1);
            *lru_clock = lru_clock.wrapping_add(1);
            if let Some(tick) = entry_last_used.get_mut(cached as usize) {
                *tick = *lru_clock;
            }
            let active_fence: u64 = *active_fence_id;
            if active_fence != 0
                && let Some(fence) = entry_fence_ids.get_mut(cached as usize)
                && *fence < active_fence
            {
                *fence = active_fence;
            }
            return cached;
        }
        let (size_tenths, bold, family, italic): (u16, bool, FontFamily, bool) = key_meta;
        if byte.is_ascii_digit() {
            let evictions_before: u64 = self.get_evictions();
            for digit in ASCII_DIGIT_ZERO..=ASCII_DIGIT_NINE {
                if digit == byte {
                    continue;
                }
                let already_cached: bool = {
                    let Self {
                        entries,
                        ascii_tables,
                        ..
                    } = self;
                    ascii_tables
                        .get(table_idx)
                        .is_some_and(|table: &AsciiGlyphStyleTable| {
                            let d_cached: u32 = table.slots[digit as usize];
                            d_cached != u32::MAX && (d_cached as usize) < entries.len()
                        })
                };
                if !already_cached {
                    let d_key: GlyphKey = GlyphKey {
                        codepoint: digit as char,
                        size_tenths,
                        bold,
                        family,
                        italic,
                    };
                    let d_slot: u32 = self.get_or_rasterize_slot_with(d_key, provider);
                    let Self { ascii_tables, .. } = self;
                    if let Some(table) = ascii_tables.get_mut(table_idx) {
                        table.slots[digit as usize] = d_slot;
                    }
                    if self.get_evictions() != evictions_before {
                        break;
                    }
                }
            }
        }
        let key: GlyphKey = GlyphKey {
            codepoint: byte as char,
            size_tenths,
            bold,
            family,
            italic,
        };
        let slot: u32 = self.get_or_rasterize_slot_with(key, provider);
        let Self { ascii_tables, .. } = self;
        if let Some(table) = ascii_tables.get_mut(table_idx) {
            table.slots[byte as usize] = slot;
        }
        slot
    }

    /// Inserts a newly rasterized glyph into the arena, enforcing the bounded memory budget when unpinned.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `GlyphKey` - Quantized glyph lookup key.
    /// - `u64` - Pre-packed 40-bit glyph key.
    /// - `u32` - Pre-packed style signature for ASCII table updates.
    /// - `RasterizedGlyph` - Newly rasterized coverage bitmap.
    /// - `bool` - Whether a missing ASCII style table should be created automatically.
    ///
    /// # Returns
    ///
    /// - `u32` - Newly assigned arena slot index.
    fn insert_rasterized_glyph(
        &mut self,
        key: GlyphKey,
        packed_key: u64,
        style_sig: u32,
        glyph: RasterizedGlyph,
        create_ascii_table: bool,
    ) -> u32 {
        let entry_sz: usize = Self::entry_bytes(&glyph);
        let budget: usize = self.effective_budget_bytes();
        let needs_evict: bool = {
            let Self {
                resident_bytes,
                slots_pinned,
                entries,
                ..
            } = self;
            !*slots_pinned
                && !entries.is_empty()
                && resident_bytes.saturating_add(entry_sz) > budget
        };
        if needs_evict {
            let target: usize = budget
                .saturating_mul(3)
                .saturating_div(4)
                .saturating_sub(entry_sz);
            self.evict_lru_to_target(target);
        }
        let code: u32 = key.get_codepoint() as u32;
        let Self {
            glyph_index,
            entries,
            entry_last_used,
            entry_fence_ids,
            active_fence_id,
            ascii_tables,
            revision,
            resident_bytes,
            lru_clock,
            cache_misses,
            ..
        } = self;
        if entries.is_empty() {
            entries.reserve(GLYPH_ENTRIES_INIT_CAP);
            entry_last_used.reserve(GLYPH_ENTRIES_INIT_CAP);
            entry_fence_ids.reserve(GLYPH_ENTRIES_INIT_CAP);
        }
        *cache_misses = cache_misses.wrapping_add(1);
        *lru_clock = lru_clock.wrapping_add(1);
        let slot: u32 = entries.len() as u32;
        entries.push((key, glyph));
        entry_last_used.push(*lru_clock);
        entry_fence_ids.push(*active_fence_id);
        *resident_bytes = resident_bytes.saturating_add(entry_sz);
        Self::insert_index(glyph_index, entries.len(), packed_key, slot);
        if code < 128 {
            let mut updated: bool = false;
            for table in ascii_tables.iter_mut() {
                if table.style_sig == style_sig {
                    table.slots[code as usize] = slot;
                    updated = true;
                    break;
                }
            }
            if create_ascii_table && !updated {
                if ascii_tables.is_empty() {
                    ascii_tables.reserve(8);
                }
                let mut slots: [u32; 128] = [u32::MAX; 128];
                slots[code as usize] = slot;
                ascii_tables.push(AsciiGlyphStyleTable { style_sig, slots });
            }
        }
        *revision = revision.wrapping_add(1);
        slot
    }

    /// Returns the arena slot index for `key`, rasterizing through `rasterize_glyph` on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `GlyphKey` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `u32` - Direct slot index into `entries`.
    #[inline]
    pub(crate) fn get_or_rasterize_slot(&mut self, key: GlyphKey) -> u32 {
        let code: u32 = key.get_codepoint() as u32;
        let style_sig: u32 = Self::pack_style_sig(
            key.get_size_tenths(),
            key.get_bold(),
            key.get_family(),
            key.get_italic(),
        );
        let packed_key: u64 = Self::pack_glyph_key(key);
        {
            let Self {
                entries,
                glyph_index,
                entry_last_used,
                entry_fence_ids,
                active_fence_id,
                ascii_tables,
                lru_clock,
                cache_hits,
                ..
            } = self;
            if code < 128 {
                for table in ascii_tables.iter() {
                    if table.style_sig == style_sig {
                        let cached: u32 = table.slots[code as usize];
                        if cached != u32::MAX && (cached as usize) < entries.len() {
                            *cache_hits = cache_hits.wrapping_add(1);
                            *lru_clock = lru_clock.wrapping_add(1);
                            if let Some(tick) = entry_last_used.get_mut(cached as usize) {
                                *tick = *lru_clock;
                            }
                            let active_fence: u64 = *active_fence_id;
                            if active_fence != 0
                                && let Some(fence) = entry_fence_ids.get_mut(cached as usize)
                                && *fence < active_fence
                            {
                                *fence = active_fence;
                            }
                            return cached;
                        }
                        break;
                    }
                }
            }
            if let Some(slot) = Self::lookup_index(glyph_index, packed_key) {
                *cache_hits = cache_hits.wrapping_add(1);
                *lru_clock = lru_clock.wrapping_add(1);
                if let Some(tick) = entry_last_used.get_mut(slot as usize) {
                    *tick = *lru_clock;
                }
                let active_fence: u64 = *active_fence_id;
                if active_fence != 0
                    && let Some(fence) = entry_fence_ids.get_mut(slot as usize)
                    && *fence < active_fence
                {
                    *fence = active_fence;
                }
                if code < 128 {
                    for table in ascii_tables.iter_mut() {
                        if table.style_sig == style_sig {
                            table.slots[code as usize] = slot;
                            break;
                        }
                    }
                }
                return slot;
            }
        }
        let glyph: RasterizedGlyph = rasterize_glyph(key);
        self.insert_rasterized_glyph(key, packed_key, style_sig, glyph, true)
    }

    /// Returns the arena slot index for `key`, rasterizing through `provider` on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `GlyphKey` - Quantized glyph lookup key.
    /// - `&dyn SystemFontProvider` - Native or deterministic font rasterization provider.
    ///
    /// # Returns
    ///
    /// - `u32` - Direct slot index into `entries`.
    #[inline]
    pub(crate) fn get_or_rasterize_slot_with(
        &mut self,
        key: GlyphKey,
        provider: &dyn SystemFontProvider,
    ) -> u32 {
        let code: u32 = key.get_codepoint() as u32;
        let style_sig: u32 = Self::pack_style_sig(
            key.get_size_tenths(),
            key.get_bold(),
            key.get_family(),
            key.get_italic(),
        );
        let packed_key: u64 = Self::pack_glyph_key(key);
        {
            let Self {
                entries,
                glyph_index,
                entry_last_used,
                entry_fence_ids,
                active_fence_id,
                ascii_tables,
                last_ascii_style_sig,
                last_ascii_table_idx,
                lru_clock,
                cache_hits,
                ..
            } = self;
            if code < 128 && !ascii_tables.is_empty() {
                let table_idx: Option<usize> = if *last_ascii_style_sig == style_sig
                    && *last_ascii_table_idx < ascii_tables.len()
                {
                    Some(*last_ascii_table_idx)
                } else {
                    ascii_tables
                        .iter()
                        .position(|table: &AsciiGlyphStyleTable| table.style_sig == style_sig)
                };
                if let Some(idx) = table_idx {
                    *last_ascii_style_sig = style_sig;
                    *last_ascii_table_idx = idx;
                    let cached: u32 = ascii_tables[idx].slots[code as usize];
                    if cached != u32::MAX && (cached as usize) < entries.len() {
                        *cache_hits = cache_hits.wrapping_add(1);
                        let tick: u64 = lru_clock.wrapping_add(1);
                        *lru_clock = tick;
                        if let Some(slot_tick) = entry_last_used.get_mut(cached as usize) {
                            *slot_tick = tick;
                        }
                        let active_fence: u64 = *active_fence_id;
                        if active_fence != 0
                            && let Some(fence) = entry_fence_ids.get_mut(cached as usize)
                            && *fence < active_fence
                        {
                            *fence = active_fence;
                        }
                        return cached;
                    }
                }
            }
            if let Some(slot) = Self::lookup_index(glyph_index, packed_key) {
                *cache_hits = cache_hits.wrapping_add(1);
                let tick: u64 = lru_clock.wrapping_add(1);
                *lru_clock = tick;
                if let Some(slot_tick) = entry_last_used.get_mut(slot as usize) {
                    *slot_tick = tick;
                }
                let active_fence: u64 = *active_fence_id;
                if active_fence != 0
                    && let Some(fence) = entry_fence_ids.get_mut(slot as usize)
                    && *fence < active_fence
                {
                    *fence = active_fence;
                }
                if code < 128 {
                    for (idx, table) in ascii_tables.iter_mut().enumerate() {
                        if table.style_sig == style_sig {
                            table.slots[code as usize] = slot;
                            *last_ascii_style_sig = style_sig;
                            *last_ascii_table_idx = idx;
                            break;
                        }
                    }
                }
                return slot;
            }
        }
        let glyph: RasterizedGlyph = provider
            .rasterize(key)
            .unwrap_or_else(|| rasterize_glyph(key));
        self.insert_rasterized_glyph(key, packed_key, style_sig, glyph, true)
    }

    /// Returns a read-only reference to the `RasterizedGlyph` at flat arena index `slot`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `u32` - Valid slot index into `entries`.
    ///
    /// # Returns
    ///
    /// - `&RasterizedGlyph` - Cached coverage bitmap and pixel metrics.
    #[inline(always)]
    #[must_use]
    pub(crate) fn glyph_by_slot(&self, slot: u32) -> &RasterizedGlyph {
        let Self {
            entries,
            cluster_entries,
            ..
        } = self;
        if (slot & CLUSTER_GLYPH_SLOT_BIT) != 0 {
            let idx: usize = (slot & !CLUSTER_GLYPH_SLOT_BIT) as usize;
            return &cluster_entries[idx].2;
        }
        &entries[slot as usize].1
    }

    /// Computes a deterministic 64-bit FNV-1a hash of a grapheme cluster string for zero-allocation lookup.
    ///
    /// # Arguments
    ///
    /// - `&str` - Extended grapheme cluster UTF-8 slice.
    ///
    /// # Returns
    ///
    /// - `u64` - 64-bit cluster hash.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub(crate) fn hash_cluster_str(cluster: &str) -> u64 {
        let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
        for &byte_val in cluster.as_bytes() {
            hash ^= byte_val as u64;
            hash = hash.wrapping_mul(0x0100_0000_01B3);
        }
        hash
    }

    /// Returns a tagged arena slot for a multi-codepoint extended grapheme cluster, rasterizing through `provider` on a cache miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `&str` - Extended grapheme cluster UTF-8 slice.
    /// - `f32` - Effective physical font size in pixels.
    /// - `TextStyle` - Active typography style.
    /// - `&dyn SystemFontProvider` - Native or deterministic font provider.
    ///
    /// # Returns
    ///
    /// - `u32` - Tagged slot index readable via `glyph_by_slot`.
    pub fn get_or_rasterize_cluster_slot_with(
        &mut self,
        cluster: &str,
        physical_size: f32,
        style: TextStyle,
        provider: &dyn SystemFontProvider,
    ) -> u32 {
        let finite_px: f32 = if physical_size.is_finite() {
            physical_size
        } else {
            GLYPH_MIN_PHYSICAL_PX
        };
        let clamped: f32 = finite_px.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_ANALYTIC_MAX_PHYSICAL_PX);
        let size_tenths: u16 = (clamped * 10.0 + 0.5) as u16;
        let style_sig: u32 = Self::pack_style_sig(
            size_tenths,
            style.get_weight().is_bold(),
            style.get_family(),
            style.get_italic(),
        );
        let cluster_hash: u64 = Self::hash_cluster_str(cluster);
        let key_hash: u64 = Self::hash_cluster_bucket(cluster_hash, style_sig);
        {
            let Self {
                cluster_entries,
                cluster_index,
                cluster_last_used,
                cluster_fence_ids,
                lru_clock,
                active_fence_id,
                cache_hits,
                ..
            } = self;
            if let Some(slot_idx) = Self::lookup_cluster_index(
                cluster_index.as_slice(),
                cluster_entries.as_slice(),
                cluster,
                style_sig,
                key_hash,
            ) {
                let idx_usize: usize = slot_idx as usize;
                *lru_clock = lru_clock.wrapping_add(1);
                cluster_last_used[idx_usize] = *lru_clock;
                let active_fence: u64 = *active_fence_id;
                if active_fence != 0 && cluster_fence_ids[idx_usize] < active_fence {
                    cluster_fence_ids[idx_usize] = active_fence;
                }
                *cache_hits = cache_hits.wrapping_add(1);
                return CLUSTER_GLYPH_SLOT_BIT | slot_idx;
            }
        }
        let glyph: RasterizedGlyph = provider
            .rasterize_cluster(cluster, clamped, style)
            .unwrap_or_else(|| rasterize_cluster_deterministic(cluster, clamped, style));
        let entry_sz: usize = Self::cluster_entry_bytes(cluster, &glyph);
        let idx: u32 = {
            let Self {
                cluster_entries,
                cluster_index,
                cluster_index_occupied,
                cluster_last_used,
                cluster_fence_ids,
                cluster_free_slots,
                cluster_resident_bytes,
                cluster_live_count,
                lru_clock,
                active_fence_id,
                cache_misses,
                revision,
                ..
            } = self;
            *lru_clock = lru_clock.wrapping_add(1);
            let tick: u64 = *lru_clock;
            let fence: u64 = *active_fence_id;
            let slot_idx: u32 = if let Some(free_idx) = cluster_free_slots.pop() {
                let fi: usize = free_idx as usize;
                cluster_entries[fi] = (cluster.to_string(), style_sig, glyph);
                cluster_last_used[fi] = tick;
                cluster_fence_ids[fi] = fence;
                free_idx
            } else {
                let next_idx: u32 = cluster_entries.len() as u32;
                cluster_entries.push((cluster.to_string(), style_sig, glyph));
                cluster_last_used.push(tick);
                cluster_fence_ids.push(fence);
                next_idx
            };
            *cluster_resident_bytes = cluster_resident_bytes.saturating_add(entry_sz);
            *cluster_live_count = cluster_live_count.saturating_add(1);
            Self::insert_cluster_index(
                cluster_index,
                cluster_index_occupied,
                cluster_entries.as_slice(),
                *cluster_live_count,
                key_hash,
                slot_idx,
            );
            *cache_misses = cache_misses.wrapping_add(1);
            *revision = revision.wrapping_add(1);
            slot_idx
        };
        let cluster_budget: usize = self.effective_cluster_budget_bytes();
        self.evict_clusters_with_limits(cluster_budget, GLYPH_ATLAS_MAX_CLUSTERS, Some(idx));
        CLUSTER_GLYPH_SLOT_BIT | idx
    }

    /// Returns the cached `RasterizedGlyph` for a multi-codepoint extended grapheme cluster, rasterizing through `provider` on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable glyph atlas reference.
    /// - `&str` - Extended grapheme cluster UTF-8 slice.
    /// - `f32` - Effective physical font size in pixels.
    /// - `TextStyle` - Active typography style.
    /// - `&dyn SystemFontProvider` - Native or deterministic font provider.
    ///
    /// # Returns
    ///
    /// - `&RasterizedGlyph` - Cached alpha8 or straight RGBA8 cluster bitmap.
    pub fn get_or_rasterize_cluster_with(
        &mut self,
        cluster: &str,
        physical_size: f32,
        style: TextStyle,
        provider: &dyn SystemFontProvider,
    ) -> &RasterizedGlyph {
        let slot: u32 =
            self.get_or_rasterize_cluster_slot_with(cluster, physical_size, style, provider);
        self.glyph_by_slot(slot)
    }

    /// Returns the cached `RasterizedGlyph` for `key`, rasterizing and inserting it on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the glyph atlas.
    /// - `GlyphKey` - Quantized glyph lookup key.
    ///
    /// # Returns
    ///
    /// - `&RasterizedGlyph` - Cached coverage bitmap and pixel metrics.
    #[inline]
    pub fn get_or_rasterize(&mut self, key: GlyphKey) -> &RasterizedGlyph {
        let slot: u32 = self.get_or_rasterize_slot(key);
        self.glyph_by_slot(slot)
    }

    /// Returns the total number of cached glyph entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of cached glyphs.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_entries().len()
    }

    /// Returns true when the atlas contains no cached glyphs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `bool` - True if empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_entries().is_empty()
    }

    /// Returns the cached `RasterizedGlyph` for `key`, rasterizing through `provider` on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the glyph atlas.
    /// - `GlyphKey` - Quantized glyph lookup key.
    /// - `&dyn SystemFontProvider` - Native or deterministic font rasterization provider.
    ///
    /// # Returns
    ///
    /// - `&RasterizedGlyph` - Cached coverage bitmap and pixel metrics.
    #[inline]
    pub fn get_or_rasterize_with(
        &mut self,
        key: GlyphKey,
        provider: &dyn SystemFontProvider,
    ) -> &RasterizedGlyph {
        let slot: u32 = self.get_or_rasterize_slot_with(key, provider);
        self.glyph_by_slot(slot)
    }

    /// Blits one glyph's 8-bit coverage bitmap into a white-RGB RGBA8 atlas slice at `(rx, ry)`.
    ///
    /// # Arguments
    ///
    /// - `&RasterizedGlyph` - Source coverage bitmap.
    /// - `&mut [u8]` - Destination RGBA8 atlas pixel buffer.
    /// - `usize` - Atlas width in pixels.
    /// - `u32` - Destination X pixel offset.
    /// - `u32` - Destination Y pixel offset.
    #[inline]
    fn blit_glyph_to_rgba(
        glyph: &RasterizedGlyph,
        pixels: &mut [u8],
        atlas_w: usize,
        rx: u32,
        ry: u32,
    ) {
        let gw: usize = glyph.get_width() as usize;
        let gh: usize = glyph.get_height() as usize;
        let cov: &[u8] = glyph.get_coverage().as_slice();
        let row_stride: usize = atlas_w * 4;
        if glyph.is_color_rgba() {
            let mut src_off: usize = 0;
            let mut dst_off: usize = ((ry as usize) * atlas_w + (rx as usize)) * 4;
            let copy_bytes: usize = gw * 4;
            for _ in 0..gh {
                if src_off.saturating_add(copy_bytes) > cov.len()
                    || dst_off.saturating_add(copy_bytes) > pixels.len()
                {
                    break;
                }
                pixels[dst_off..dst_off + copy_bytes]
                    .copy_from_slice(&cov[src_off..src_off + copy_bytes]);
                src_off += copy_bytes;
                dst_off += row_stride;
            }
            return;
        }
        let mut src_off: usize = 0;
        let mut dst_off: usize = ((ry as usize) * atlas_w + (rx as usize)) * 4;
        for _ in 0..gh {
            if src_off.saturating_add(gw) > cov.len()
                || dst_off.saturating_add(gw * 4) > pixels.len()
            {
                break;
            }
            let src_row: &[u8] = &cov[src_off..src_off + gw];
            let dst_row: &mut [u8] = &mut pixels[dst_off..dst_off + gw * 4];
            let (src_quads, src_rem): (&[[u8; 4]], &[u8]) = src_row.as_chunks::<4>();
            let (dst_quads, dst_rem): (&mut [[u8; 16]], &mut [u8]) = dst_row.as_chunks_mut::<16>();
            for (a4, dst16) in src_quads.iter().zip(dst_quads.iter_mut()) {
                *dst16 = [
                    255, 255, 255, a4[0], 255, 255, 255, a4[1], 255, 255, 255, a4[2], 255, 255,
                    255, a4[3],
                ];
            }
            for (alpha, dst4) in src_rem
                .iter()
                .copied()
                .zip(dst_rem.as_chunks_mut::<4>().0.iter_mut())
            {
                *dst4 = [255, 255, 255, alpha];
            }
            src_off += gw;
            dst_off += row_stride;
        }
    }

    /// Blits up to `(max_w, max_h)` texels of one glyph's 8-bit coverage bitmap into a white-RGB RGBA8 atlas slice at `(rx, ry)`.
    ///
    /// # Arguments
    ///
    /// - `&RasterizedGlyph` - Source coverage bitmap.
    /// - `&mut [u8]` - Destination RGBA8 atlas pixel buffer.
    /// - `usize` - Atlas width in pixels.
    /// - `u32` - Destination X pixel offset.
    /// - `u32` - Destination Y pixel offset.
    /// - `u32` - Maximum width in pixels to copy.
    /// - `u32` - Maximum height in pixels to copy.
    #[inline]
    fn blit_glyph_to_rgba_bounded(
        glyph: &RasterizedGlyph,
        pixels: &mut [u8],
        atlas_w: usize,
        rx: u32,
        ry: u32,
        max_w: u32,
        max_h: u32,
    ) {
        let full_w: usize = glyph.get_width() as usize;
        let gw: usize = full_w.min(max_w as usize);
        let gh: usize = (glyph.get_height() as usize).min(max_h as usize);
        if gw == 0 || gh == 0 {
            return;
        }
        let cov: &[u8] = glyph.get_coverage().as_slice();
        let row_stride: usize = atlas_w * 4;
        if glyph.is_color_rgba() {
            let mut src_off: usize = 0;
            let mut dst_off: usize = ((ry as usize) * atlas_w + (rx as usize)) * 4;
            let copy_bytes: usize = gw * 4;
            let full_row_bytes: usize = full_w * 4;
            for _ in 0..gh {
                if src_off.saturating_add(copy_bytes) > cov.len()
                    || dst_off.saturating_add(copy_bytes) > pixels.len()
                {
                    break;
                }
                pixels[dst_off..dst_off + copy_bytes]
                    .copy_from_slice(&cov[src_off..src_off + copy_bytes]);
                src_off += full_row_bytes;
                dst_off += row_stride;
            }
            return;
        }
        let mut src_off: usize = 0;
        let mut dst_off: usize = ((ry as usize) * atlas_w + (rx as usize)) * 4;
        for _ in 0..gh {
            if src_off.saturating_add(gw) > cov.len()
                || dst_off.saturating_add(gw * 4) > pixels.len()
            {
                break;
            }
            let src_row: &[u8] = &cov[src_off..src_off + gw];
            let dst_row: &mut [u8] = &mut pixels[dst_off..dst_off + gw * 4];
            let (src_quads, src_rem): (&[[u8; 4]], &[u8]) = src_row.as_chunks::<4>();
            let (dst_quads, dst_rem): (&mut [[u8; 16]], &mut [u8]) = dst_row.as_chunks_mut::<16>();
            for (a4, dst16) in src_quads.iter().zip(dst_quads.iter_mut()) {
                *dst16 = [
                    255, 255, 255, a4[0], 255, 255, 255, a4[1], 255, 255, 255, a4[2], 255, 255,
                    255, a4[3],
                ];
            }
            for (alpha, dst4) in src_rem
                .iter()
                .copied()
                .zip(dst_rem.as_chunks_mut::<4>().0.iter_mut())
            {
                *dst4 = [255, 255, 255, alpha];
            }
            src_off += full_w;
            dst_off += row_stride;
        }
    }

    /// Shelf-packs all cached glyphs into a single GPU-uploadable RGBA8 texture atlas using up to `GLYPH_ATLAS_DEFAULT_PAGE_DIM` width.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    ///
    /// # Returns
    ///
    /// - `PackedGlyphAtlas` - Packed RGBA8 texture, per-glyph UV rects, and revision tag.
    #[must_use]
    pub fn pack_rgba_atlas(&self) -> PackedGlyphAtlas {
        let rev: u64 = self.get_revision();
        let entries: &[(GlyphKey, RasterizedGlyph)] = self.get_entries().as_slice();
        let glyph_count: usize = entries.len();
        let Self {
            packed_rgba_cache, ..
        } = self;
        let mut cached_dims_hint: Option<(usize, u32, u32)> = None;
        if let Ok(guard) = packed_rgba_cache.inner.try_read()
            && let Some(cached) = guard.as_ref()
        {
            if cached.packed.get_revision() == rev && cached.packed_entry_count == glyph_count {
                return cached.packed.clone();
            }
            if cached.packed_entry_count > 0 && glyph_count > cached.packed_entry_count {
                cached_dims_hint = Some((
                    cached.packed_entry_count,
                    cached.total_row_w,
                    cached.max_glyph_w,
                ));
            }
        }
        let (mut total_row_w, mut max_glyph_w, scan_start): (u32, u32, usize) =
            match cached_dims_hint {
                Some((prev_n, prev_row_w, prev_max_w)) => (prev_row_w, prev_max_w, prev_n),
                None => (1, 0, 0),
            };
        for (_, glyph) in entries[scan_start..].iter() {
            let gw: u32 = glyph.get_width();
            total_row_w = total_row_w.saturating_add(gw.saturating_add(1));
            if gw > max_glyph_w {
                max_glyph_w = gw;
            }
        }
        let min_needed_w: u32 = max_glyph_w.saturating_add(2).max(ATLAS_MIN_DIM);
        let preferred_w: u32 = if glyph_count > 320 || total_row_w > ATLAS_DEFAULT_WIDTH * 16 {
            GLYPH_ATLAS_DEFAULT_PAGE_DIM.max(min_needed_w.next_power_of_two())
        } else if glyph_count > 160 || total_row_w > ATLAS_DEFAULT_WIDTH * 8 {
            (ATLAS_DEFAULT_WIDTH * 2).max(min_needed_w.next_power_of_two())
        } else {
            ATLAS_DEFAULT_WIDTH.max(min_needed_w.next_power_of_two())
        };
        let atlas_w: u32 = if total_row_w <= ATLAS_DEFAULT_WIDTH {
            total_row_w
                .max(ATLAS_MIN_DIM)
                .next_power_of_two()
                .min(ATLAS_DEFAULT_WIDTH)
        } else {
            preferred_w
        };
        if let Ok(mut guard) = packed_rgba_cache.inner.try_write() {
            if let Some(cached) = guard.as_ref()
                && cached.packed.get_revision() == rev
                && cached.packed_entry_count == glyph_count
            {
                return cached.packed.clone();
            }
            if let Some(state) = guard.take()
                && state.packed_entry_count > 0
                && glyph_count > state.packed_entry_count
                && state.packed.get_width() == atlas_w
            {
                let prev_count: usize = state.packed_entry_count;
                let delta_count: usize = glyph_count - prev_count;
                let mut cursor_x: u32 = state.cursor_x;
                let mut cursor_y: u32 = state.cursor_y;
                let mut shelf_h: u32 = state.shelf_h;
                let mut regions_arc: Arc<HashMap<GlyphKey, (u32, u32, u32, u32)>> =
                    state.packed.get_regions().clone();
                let mut pixels_arc: Arc<Vec<u8>> = state.packed.get_pixels().clone();
                drop(state);
                let regions_mut: &mut HashMap<GlyphKey, (u32, u32, u32, u32)> =
                    Arc::make_mut(&mut regions_arc);
                regions_mut.reserve(delta_count);
                let use_stack_delta: bool = delta_count <= ATLAS_STACK_PLACEMENTS;
                let mut stack_delta: [(usize, u32, u32); ATLAS_STACK_PLACEMENTS] =
                    [(0, 0, 0); ATLAS_STACK_PLACEMENTS];
                let mut heap_delta: Vec<(usize, u32, u32)> = if use_stack_delta {
                    Vec::new()
                } else {
                    Vec::with_capacity(delta_count)
                };
                for (offset, (key, glyph)) in entries[prev_count..].iter().enumerate() {
                    let gw: u32 = glyph.get_width();
                    let gh: u32 = glyph.get_height();
                    if cursor_x + gw + 1 > atlas_w {
                        cursor_x = 1;
                        cursor_y += shelf_h + 1;
                        shelf_h = 0;
                    }
                    let _: Option<(u32, u32, u32, u32)> =
                        regions_mut.insert(*key, (cursor_x, cursor_y, gw, gh));
                    if use_stack_delta {
                        stack_delta[offset] = (prev_count + offset, cursor_x, cursor_y);
                    } else {
                        heap_delta.push((prev_count + offset, cursor_x, cursor_y));
                    }
                    cursor_x += gw + 1;
                    shelf_h = shelf_h.max(gh);
                }
                let atlas_h: u32 = (cursor_y + shelf_h + 1).max(ATLAS_MIN_DIM);
                let atlas_w_usize: usize = atlas_w as usize;
                let target_len: usize = atlas_w_usize * (atlas_h as usize) * 4;
                let pixels_mut: &mut Vec<u8> = Arc::make_mut(&mut pixels_arc);
                if pixels_mut.len() < target_len {
                    pixels_mut.resize(target_len, 0);
                }
                let delta_slice: &[(usize, u32, u32)] = if use_stack_delta {
                    &stack_delta[..delta_count]
                } else {
                    heap_delta.as_slice()
                };
                for &(entry_idx, rx, ry) in delta_slice.iter() {
                    Self::blit_glyph_to_rgba(
                        &entries[entry_idx].1,
                        pixels_mut,
                        atlas_w_usize,
                        rx,
                        ry,
                    );
                }
                let packed: PackedGlyphAtlas =
                    PackedGlyphAtlas::new(atlas_w, atlas_h, pixels_arc, regions_arc, rev);
                *guard = Some(CachedPackedRgbaState {
                    packed: packed.clone(),
                    packed_entry_count: glyph_count,
                    cursor_x,
                    cursor_y,
                    shelf_h,
                    total_row_w,
                    max_glyph_w,
                });
                return packed;
            }
        }
        let mut cursor_x: u32 = 1;
        let mut cursor_y: u32 = 1;
        let mut shelf_h: u32 = 0;
        let mut regions: HashMap<GlyphKey, (u32, u32, u32, u32)> =
            HashMap::with_capacity(glyph_count);
        let use_stack: bool = glyph_count <= ATLAS_STACK_PLACEMENTS;
        let mut stack_placements: [(usize, u32, u32); ATLAS_STACK_PLACEMENTS] =
            [(0, 0, 0); ATLAS_STACK_PLACEMENTS];
        let mut heap_placements: Vec<(usize, u32, u32)> = if use_stack {
            Vec::new()
        } else {
            Vec::with_capacity(glyph_count)
        };
        for (idx, (key, glyph)) in entries.iter().enumerate() {
            let gw: u32 = glyph.get_width();
            let gh: u32 = glyph.get_height();
            if cursor_x + gw + 1 > atlas_w {
                cursor_x = 1;
                cursor_y += shelf_h + 1;
                shelf_h = 0;
            }
            let _: Option<(u32, u32, u32, u32)> =
                regions.insert(*key, (cursor_x, cursor_y, gw, gh));
            if use_stack {
                stack_placements[idx] = (idx, cursor_x, cursor_y);
            } else {
                heap_placements.push((idx, cursor_x, cursor_y));
            }
            cursor_x += gw + 1;
            shelf_h = shelf_h.max(gh);
        }
        let atlas_h: u32 = (cursor_y + shelf_h + 1).max(ATLAS_MIN_DIM);
        let atlas_w_usize: usize = atlas_w as usize;
        let mut pixels: Vec<u8> = vec![0; atlas_w_usize * (atlas_h as usize) * 4];
        let placements: &[(usize, u32, u32)] = if use_stack {
            &stack_placements[..glyph_count]
        } else {
            heap_placements.as_slice()
        };
        for &(entry_idx, rx, ry) in placements.iter() {
            Self::blit_glyph_to_rgba(&entries[entry_idx].1, &mut pixels, atlas_w_usize, rx, ry);
        }
        let packed: PackedGlyphAtlas =
            PackedGlyphAtlas::new(atlas_w, atlas_h, Arc::new(pixels), Arc::new(regions), rev);
        if let Ok(mut guard) = packed_rgba_cache.inner.try_write() {
            *guard = Some(CachedPackedRgbaState {
                packed: packed.clone(),
                packed_entry_count: glyph_count,
                cursor_x,
                cursor_y,
                shelf_h,
                total_row_w,
                max_glyph_w,
            });
        }
        packed
    }

    /// Shelf-packs cached glyphs into a multi-page RGBA8 atlas where every page obeys `<= min(max_texture_dim, 2048)` per axis and LRU page eviction bounds total page count to `max_pages`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Glyph atlas reference.
    /// - `u32` - Hardware GPU maximum texture dimension in pixels.
    /// - `usize` - Maximum resident page count (`0` uses `GLYPH_ATLAS_DEFAULT_MAX_PAGES`).
    ///
    /// # Returns
    ///
    /// - `PackedMultiPageGlyphAtlas` - Bounded multi-page RGBA8 glyph atlas with per-glyph page placements and LRU eviction count.
    #[must_use]
    pub fn pack_multipage_rgba_atlas(
        &self,
        max_texture_dim: u32,
        max_pages: usize,
    ) -> PackedMultiPageGlyphAtlas {
        let page_limit: u32 =
            max_texture_dim.clamp(GLYPH_ATLAS_MIN_PAGE_DIM, GLYPH_ATLAS_DEFAULT_PAGE_DIM);
        let effective_max_pages: usize = if max_pages == 0 {
            GLYPH_ATLAS_DEFAULT_MAX_PAGES
        } else {
            max_pages
        };
        let entries: &[(GlyphKey, RasterizedGlyph)] = self.get_entries().as_slice();
        let Self {
            entry_last_used, ..
        } = self;
        if entries.is_empty() {
            return PackedMultiPageGlyphAtlas::new(
                page_limit,
                Vec::new(),
                HashMap::new(),
                self.get_revision(),
                0,
            );
        }
        let max_cell_dim: u32 = page_limit.saturating_sub(2).max(1);
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_unstable_by(|lhs: &usize, rhs: &usize| {
            let lhs_tick: u64 = entry_last_used.get(*lhs).copied().unwrap_or(0);
            let rhs_tick: u64 = entry_last_used.get(*rhs).copied().unwrap_or(0);
            rhs_tick
                .cmp(&lhs_tick)
                .then_with(|| {
                    entries[*rhs]
                        .1
                        .get_height()
                        .cmp(&entries[*lhs].1.get_height())
                })
                .then_with(|| entries[*lhs].0.cmp(&entries[*rhs].0))
        });
        let mut raw_pages: Vec<RawGlyphPageBucket> = Vec::new();
        let mut cur_x: u32 = 1;
        let mut cur_y: u32 = 1;
        let mut shelf_h: u32 = 0;
        let mut page_used_w: u32 = ATLAS_MIN_DIM;
        let mut page_max_tick: u64 = 0;
        let mut page_items: Vec<RawGlyphPageItem> = Vec::new();
        for entry_idx in order.into_iter() {
            let glyph: &RasterizedGlyph = &entries[entry_idx].1;
            let gw: u32 = glyph.get_width().min(max_cell_dim);
            let gh: u32 = glyph.get_height().min(max_cell_dim);
            let tick: u64 = entry_last_used.get(entry_idx).copied().unwrap_or(0);
            if cur_x > 1 && cur_x.saturating_add(gw).saturating_add(1) > page_limit {
                cur_x = 1;
                cur_y = cur_y.saturating_add(shelf_h).saturating_add(1);
                shelf_h = 0;
            }
            if !page_items.is_empty() && cur_y.saturating_add(gh).saturating_add(1) > page_limit {
                let final_w: u32 = page_used_w
                    .max(ATLAS_MIN_DIM)
                    .next_power_of_two()
                    .min(page_limit);
                let final_h: u32 = cur_y
                    .saturating_add(shelf_h)
                    .saturating_add(1)
                    .clamp(ATLAS_MIN_DIM, page_limit);
                raw_pages.push(RawGlyphPageBucket {
                    width: final_w,
                    height: final_h,
                    last_used_tick: page_max_tick,
                    items: take(&mut page_items),
                });
                cur_x = 1;
                cur_y = 1;
                shelf_h = 0;
                page_used_w = ATLAS_MIN_DIM;
                page_max_tick = 0;
            }
            page_items.push(RawGlyphPageItem {
                entry_idx,
                x: cur_x,
                y: cur_y,
                width: gw,
                height: gh,
            });
            cur_x = cur_x.saturating_add(gw).saturating_add(1);
            page_used_w = page_used_w.max(cur_x);
            shelf_h = shelf_h.max(gh);
            page_max_tick = page_max_tick.max(tick);
        }
        if !page_items.is_empty() {
            let final_w: u32 = page_used_w
                .max(ATLAS_MIN_DIM)
                .next_power_of_two()
                .min(page_limit);
            let final_h: u32 = cur_y
                .saturating_add(shelf_h)
                .saturating_add(1)
                .clamp(ATLAS_MIN_DIM, page_limit);
            raw_pages.push(RawGlyphPageBucket {
                width: final_w,
                height: final_h,
                last_used_tick: page_max_tick,
                items: page_items,
            });
        }
        let mut evicted_pages: u64 = 0;
        if raw_pages.len() > effective_max_pages {
            let mut page_order: Vec<usize> = (0..raw_pages.len()).collect();
            page_order.sort_unstable_by(|lhs: &usize, rhs: &usize| {
                raw_pages[*rhs]
                    .last_used_tick
                    .cmp(&raw_pages[*lhs].last_used_tick)
                    .then_with(|| lhs.cmp(rhs))
            });
            page_order.truncate(effective_max_pages);
            page_order.sort_unstable();
            let mut keep_flags: Vec<bool> = vec![false; raw_pages.len()];
            for keep_idx in page_order.into_iter() {
                keep_flags[keep_idx] = true;
            }
            evicted_pages = (raw_pages.len() - effective_max_pages) as u64;
            let mut kept_raw: Vec<RawGlyphPageBucket> = Vec::with_capacity(effective_max_pages);
            for (idx, page) in raw_pages.into_iter().enumerate() {
                if keep_flags[idx] {
                    kept_raw.push(page);
                }
            }
            raw_pages = kept_raw;
        }
        let mut pages: Vec<GlyphAtlasPage> = Vec::with_capacity(raw_pages.len());
        let mut placements: HashMap<GlyphKey, GlyphPagePlacement> =
            HashMap::with_capacity(entries.len());
        for (page_idx_usize, page_bucket) in raw_pages.into_iter().enumerate() {
            let page_idx: u32 = page_idx_usize as u32;
            let page_w: u32 = page_bucket.width;
            let page_h: u32 = page_bucket.height;
            let page_w_usize: usize = page_w as usize;
            let mut pixels: Vec<u8> = vec![0; page_w_usize * (page_h as usize) * 4];
            let glyph_count: usize = page_bucket.items.len();
            for item in page_bucket.items.into_iter() {
                let key: GlyphKey = entries[item.entry_idx].0;
                let glyph: &RasterizedGlyph = &entries[item.entry_idx].1;
                Self::blit_glyph_to_rgba_bounded(
                    glyph,
                    &mut pixels,
                    page_w_usize,
                    item.x,
                    item.y,
                    item.width,
                    item.height,
                );
                let _: Option<GlyphPagePlacement> = placements.insert(
                    key,
                    GlyphPagePlacement::new(page_idx, item.x, item.y, item.width, item.height),
                );
            }
            pages.push(GlyphAtlasPage::new(
                page_idx,
                page_w,
                page_h,
                pixels,
                glyph_count,
                page_bucket.last_used_tick,
            ));
        }
        PackedMultiPageGlyphAtlas::new(
            page_limit,
            pages,
            placements,
            self.get_revision(),
            evicted_pages,
        )
    }

    /// Clears all cached glyphs and increments the atlas revision.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable reference to the glyph atlas.
    pub fn clear(&mut self) {
        let Self {
            recent_dpi_slots,
            packed_rgba_cache,
            ..
        } = self;
        recent_dpi_slots.clear();
        if let Ok(mut guard) = packed_rgba_cache.inner.try_write() {
            *guard = None;
        }
        self.clear_with_fence_deferral();
    }
}
