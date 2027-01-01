use super::*;

/// Incremental O(Δ) streaming state-machine operations on `StreamingMarkdownParser`.
impl StreamingMarkdownParser {
    /// Parses a complete Markdown document in one shot and finalizes it, guaranteed identical to chunk-by-chunk streaming plus `finish()`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Complete Markdown document source.
    ///
    /// # Returns
    ///
    /// - `Self` - Finalized parser containing all committed blocks and footnotes.
    #[must_use]
    pub fn parse_full(source: &str) -> Self {
        let mut parser: Self = Self::new();
        let _: StreamingParseDelta = parser.push_chunk(source);
        let _: StreamingParseDelta = parser.finish();
        parser
    }

    /// Replaces the citation source registry used for `[1]` chip metadata lookup.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target parser.
    /// - `Vec<CitationSource>` - Ordered citation source definitions.
    pub fn register_citations(&mut self, sources: Vec<CitationSource>) {
        let _: &mut Self = self.set_citations(sources);
    }

    /// Advances the active `<think>` elapsed duration timer in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target parser.
    /// - `u64` - Elapsed milliseconds to add while reasoning is open.
    pub fn advance_thinking_ms(&mut self, delta_ms: u64) {
        if self.get_is_thinking_open() {
            let next_ms: u64 = self.get_thinking_elapsed_ms().saturating_add(delta_ms);
            let _: &mut Self = self.set_thinking_elapsed_ms(next_ms);
        }
    }

    /// Returns the unconsumed tail slice starting at `tail_offset`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Incremental parser state.
    ///
    /// # Returns
    ///
    /// - `&str` - Active unfinalized tail text slice.
    #[must_use]
    fn active_tail_slice(&self) -> &str {
        let offset: usize = self.get_tail_offset();
        let buf: &str = self.get_active_tail().as_str();
        if offset >= buf.len() {
            ""
        } else {
            &buf[offset..]
        }
    }

    /// Advances the monotonic read cursor by `consumed` bytes and compacts `active_tail` in amortized `O(1)` time.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable incremental parser state.
    /// - `usize` - Number of newly committed UTF-8 bytes consumed from the active tail.
    fn advance_tail_offset(&mut self, consumed: usize) {
        let next_off: usize = self.get_tail_offset().saturating_add(consumed);
        let buf_len: usize = self.get_active_tail().len();
        if next_off >= buf_len {
            self.get_mut_active_tail().clear();
            let _: &mut Self = self.set_tail_offset(0);
        } else if next_off >= 4096 && next_off.saturating_mul(2) >= buf_len {
            self.get_mut_active_tail().replace_range(..next_off, "");
            let _: &mut Self = self.set_tail_offset(0);
        } else {
            let _: &mut Self = self.set_tail_offset(next_off);
        }
    }

    /// Appends one streaming UTF-8 text chunk in O(Δ) time, committing finalized prefix blocks without re-parsing prior blocks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable incremental parser state.
    /// - `&str` - Newly arrived Markdown chunk.
    ///
    /// # Returns
    ///
    /// - `StreamingParseDelta` - Exact count of newly committed blocks and whether the active tail changed.
    pub fn push_chunk(&mut self, chunk: &str) -> StreamingParseDelta {
        if chunk.is_empty() {
            return StreamingParseDelta::new(
                0,
                self.get_committed_blocks().len(),
                false,
                self.get_is_thinking_open(),
                self.get_is_finished(),
            );
        }
        let _: &mut Self = self.set_is_finished(false);
        let next_len: usize = self.get_raw_byte_len().saturating_add(chunk.len());
        let _: &mut Self = self.set_raw_byte_len(next_len);
        self.get_mut_active_tail().push_str(chunk);
        let mut newly_committed: usize = 0;
        loop {
            let elapsed_ms: u64 = self.get_thinking_elapsed_ms();
            let parsed_opt: Option<(StreamingMdBlockKind, usize, Option<StreamingFootnote>)> =
                try_parse_one_block(self.active_tail_slice(), false, false, elapsed_ms);
            let Some((kind, consumed, foot_opt)) = parsed_opt else {
                break;
            };
            if consumed == 0 {
                break;
            }
            if matches!(kind, StreamingMdBlockKind::Thinking { is_open: false, .. }) {
                let _: &mut Self = self.set_is_thinking_open(false);
            }
            let block_id: u64 = self
                .get_allocated_block_count()
                .saturating_add(SMD_FIRST_BLOCK_ID);
            let _: &mut Self = self.set_allocated_block_count(block_id);
            self.get_mut_committed_blocks()
                .push(StreamingMdBlock::new(block_id, kind));
            if let Some(foot) = foot_opt {
                self.get_mut_footnotes().push(foot);
            }
            self.advance_tail_offset(consumed);
            newly_committed += 1;
        }
        let tail_changed: bool = self.rebuild_healed_tail();
        StreamingParseDelta::new(
            newly_committed,
            self.get_committed_blocks().len(),
            tail_changed,
            self.get_is_thinking_open(),
            false,
        )
    }

    /// Finalizes the stream, flushing all remaining bytes in `active_tail` into `committed_blocks` and clearing the live tail.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable incremental parser state.
    ///
    /// # Returns
    ///
    /// - `StreamingParseDelta` - Finalization delta reporting blocks committed on close.
    pub fn finish(&mut self) -> StreamingParseDelta {
        let mut newly_committed: usize = 0;
        loop {
            let elapsed_ms: u64 = self.get_thinking_elapsed_ms();
            let parsed_opt: Option<(StreamingMdBlockKind, usize, Option<StreamingFootnote>)> =
                try_parse_one_block(self.active_tail_slice(), true, false, elapsed_ms);
            let Some((kind, consumed, foot_opt)) = parsed_opt else {
                break;
            };
            if consumed == 0 {
                break;
            }
            let block_id: u64 = self
                .get_allocated_block_count()
                .saturating_add(SMD_FIRST_BLOCK_ID);
            let _: &mut Self = self.set_allocated_block_count(block_id);
            self.get_mut_committed_blocks()
                .push(StreamingMdBlock::new(block_id, kind));
            if let Some(foot) = foot_opt {
                self.get_mut_footnotes().push(foot);
            }
            self.advance_tail_offset(consumed);
            newly_committed += 1;
        }
        self.get_mut_active_tail().clear();
        let _: &mut Self = self.set_tail_offset(0);
        let had_tail: bool = !self.get_healed_tail_blocks().is_empty();
        self.get_mut_healed_tail_blocks().clear();
        if had_tail {
            let next_rev: u64 = self.get_tail_revision().wrapping_add(1);
            let _: &mut Self = self.set_tail_revision(next_rev);
        }
        let _: &mut Self = self.set_is_thinking_open(false);
        let _: &mut Self = self.set_is_finished(true);
        StreamingParseDelta::new(
            newly_committed,
            self.get_committed_blocks().len(),
            had_tail,
            false,
            true,
        )
    }

    /// Resets the parser back to an empty initial state while preserving registered citations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable parser to reset.
    pub fn reset(&mut self) {
        self.get_mut_committed_blocks().clear();
        self.get_mut_active_tail().clear();
        let _: &mut Self = self.set_tail_offset(0);
        self.get_mut_healed_tail_blocks().clear();
        let next_rev: u64 = self.get_tail_revision().wrapping_add(1);
        let _: &mut Self = self.set_tail_revision(next_rev);
        self.get_mut_footnotes().clear();
        let _: &mut Self = self.set_allocated_block_count(0);
        let _: &mut Self = self.set_is_finished(false);
        let _: &mut Self = self.set_is_thinking_open(false);
        let _: &mut Self = self.set_thinking_elapsed_ms(0);
        let _: &mut Self = self.set_raw_byte_len(0);
    }

    /// Rebuilds `healed_tail_blocks` strictly from `active_tail` using `heal_streaming_markdown`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable incremental parser state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the rebuilt healed tail blocks differ from the previous snapshot.
    fn rebuild_healed_tail(&mut self) -> bool {
        let trimmed_empty: bool = self.active_tail_slice().trim().is_empty();
        if trimmed_empty {
            let changed: bool = !self.get_healed_tail_blocks().is_empty();
            if changed {
                self.get_mut_healed_tail_blocks().clear();
                let next_rev: u64 = self.get_tail_revision().wrapping_add(1);
                let _: &mut Self = self.set_tail_revision(next_rev);
            }
            let _: &mut Self = self.set_is_thinking_open(false);
            return changed;
        }
        let mut next_tail_blocks: Vec<StreamingMdBlock> = {
            let Self {
                tail_blocks_scratch,
                ..
            } = self;
            take(tail_blocks_scratch)
        };
        next_tail_blocks.clear();
        let elapsed_ms: u64 = self.get_thinking_elapsed_ms();
        let mut provisional_id: u64 = self
            .get_allocated_block_count()
            .saturating_add(SMD_FIRST_BLOCK_ID);
        let thinking_open: bool = {
            let (healed_cow, open_fence, think_open): (Cow<'_, str>, bool, bool) =
                heal_streaming_markdown_fast(self.active_tail_slice());
            let healed_str: &str = healed_cow.as_ref();
            let mut cursor: usize = 0;
            while cursor < healed_str.len() {
                let slice: &str = &healed_str[cursor..];
                let Some((mut kind, consumed, _)) =
                    try_parse_one_block(slice, true, open_fence, elapsed_ms)
                else {
                    break;
                };
                if consumed == 0 {
                    break;
                }
                if think_open
                    && cursor + consumed >= healed_str.len()
                    && let StreamingMdBlockKind::Thinking { is_open, .. } = &mut kind
                {
                    *is_open = true;
                }
                next_tail_blocks.push(StreamingMdBlock::new(provisional_id, kind));
                provisional_id = provisional_id.saturating_add(1);
                cursor += consumed;
            }
            think_open
        };
        let _: &mut Self = self.set_is_thinking_open(thinking_open);
        let changed: bool = self.get_healed_tail_blocks() != &next_tail_blocks;
        if changed {
            swap(self.get_mut_healed_tail_blocks(), &mut next_tail_blocks);
            let next_rev: u64 = self.get_tail_revision().wrapping_add(1);
            let _: &mut Self = self.set_tail_revision(next_rev);
        }
        next_tail_blocks.clear();
        let Self {
            tail_blocks_scratch,
            ..
        } = self;
        *tail_blocks_scratch = next_tail_blocks;
        changed
    }

    /// Returns all currently visible blocks (`committed_blocks` followed by `healed_tail_blocks`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Incremental parser state.
    ///
    /// # Returns
    ///
    /// - `Vec<StreamingMdBlock>` - Snapshot of committed prefix plus active healed tail blocks.
    #[must_use]
    pub fn all_visible_blocks(&self) -> Vec<StreamingMdBlock> {
        let mut out: Vec<StreamingMdBlock> = Vec::with_capacity(
            self.get_committed_blocks().len() + self.get_healed_tail_blocks().len(),
        );
        out.extend(self.get_committed_blocks().iter().cloned());
        out.extend(self.get_healed_tail_blocks().iter().cloned());
        out
    }
}

/// Semantic equality ignoring internal scratch buffers and monotonic tail revision counters.
impl PartialEq for StreamingMarkdownParser {
    /// Compares two streaming parser states on their visible parsed content and stream cursor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left parser state.
    /// - `&Self` - Right parser state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both parsers hold identical semantic parse state.
    fn eq(&self, other: &Self) -> bool {
        self.get_committed_blocks() == other.get_committed_blocks()
            && self.get_active_tail() == other.get_active_tail()
            && self.get_tail_offset() == other.get_tail_offset()
            && self.get_healed_tail_blocks() == other.get_healed_tail_blocks()
            && self.get_citations() == other.get_citations()
            && self.get_footnotes() == other.get_footnotes()
            && self.get_allocated_block_count() == other.get_allocated_block_count()
            && self.get_is_finished() == other.get_is_finished()
            && self.get_is_thinking_open() == other.get_is_thinking_open()
            && self.get_thinking_elapsed_ms() == other.get_thinking_elapsed_ms()
            && self.get_raw_byte_len() == other.get_raw_byte_len()
    }
}
