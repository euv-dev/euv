use super::*;

/// Fast internal typography measurement helpers for `DeterministicTextMeasurer`.
impl DeterministicTextMeasurer {
    /// Precomputes invariant typography metrics for a single `measure` or `measure_size` call.
    ///
    /// # Arguments
    ///
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Tuple `(is_mono, font_size, bold_factor, letter_spacing, mono_w, wide_w, non_ascii_w, space_w)`.
    #[inline(always)]
    #[must_use]
    fn style_metrics(style: TextStyle) -> (bool, f32, f32, f32, f32, f32, f32, f32) {
        let is_mono: bool = style.get_family() == FontFamily::Monospace;
        let raw_font_size: f32 = style.get_font_size();
        let font_size: f32 = if raw_font_size.is_finite() && raw_font_size > 0.0 {
            raw_font_size
        } else {
            0.0
        };
        let bold_factor: f32 = text_bold_advance_factor(style);
        let raw_letter_spacing: f32 = style.get_letter_spacing();
        let letter_spacing: f32 = if raw_letter_spacing.is_finite() {
            raw_letter_spacing
        } else {
            0.0
        };
        let mono_w: f32 = font_size * MONOSPACE_ADVANCE_RATIO + letter_spacing;
        let wide_w: f32 = font_size * WIDE_CJK_ADVANCE_RATIO + letter_spacing;
        let non_ascii_w: f32 = if is_mono {
            mono_w
        } else {
            font_size * NON_ASCII_ADVANCE_RATIO * bold_factor + letter_spacing
        };
        let space_w: f32 = if is_mono {
            mono_w
        } else {
            font_size * ASCII_ADVANCE_LUT[b' ' as usize] * bold_factor + letter_spacing
        };
        (
            is_mono,
            font_size,
            bold_factor,
            letter_spacing,
            mono_w,
            wide_w,
            non_ascii_w,
            space_w,
        )
    }

    /// Returns `true` when `ch` is a CJK kinsoku forbidden line-start punctuation mark that must never begin a wrapped line.
    ///
    /// # Arguments
    ///
    /// - `char` - Leading Unicode scalar of a grapheme cluster.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `ch` must stay attached to the preceding character/word across line breaks.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub(crate) fn is_kinsoku_line_start_forbidden(ch: char) -> bool {
        matches!(
            ch,
            '、' | '，'
                | '。'
                | '）'
                | '！'
                | '？'
                | '：'
                | '；'
                | '》'
                | '”'
                | '’'
                | '】'
                | '」'
                | '』'
                | '〉'
                | '〕'
                | '］'
                | '｝'
                | '％'
                | '…'
                | '・'
                | 'ー'
                | '々'
                | '〻'
                | 'ゝ'
                | 'ゞ'
                | 'ヽ'
                | 'ヾ'
                | 'ぁ'
                | 'ぃ'
                | 'ぅ'
                | 'ぇ'
                | 'ぉ'
                | 'っ'
                | 'ゃ'
                | 'ゅ'
                | 'ょ'
                | 'ゎ'
                | 'ァ'
                | 'ィ'
                | 'ゥ'
                | 'ェ'
                | 'ォ'
                | 'ッ'
                | 'ャ'
                | 'ュ'
                | 'ョ'
                | 'ヮ'
                | 'ヵ'
                | 'ヶ'
                | '‼'
                | '⁇'
                | '⁈'
                | '⁉'
                | '｡'
                | '､'
                | '･'
                | 'ｰ'
        )
    }

    /// Returns `true` when `cluster` begins with a CJK kinsoku forbidden line-start punctuation scalar.
    ///
    /// # Arguments
    ///
    /// - `&str` - Extended grapheme cluster UTF-8 slice.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when line breaks before `cluster` are prohibited.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn cluster_is_kinsoku_line_start(cluster: &str) -> bool {
        let Some(&b0) = cluster.as_bytes().first() else {
            return false;
        };
        if b0 != 0xE2 && b0 != 0xE3 && b0 != 0xEF {
            return false;
        }
        cluster
            .chars()
            .next()
            .is_some_and(Self::is_kinsoku_line_start_forbidden)
    }

    /// Returns `true` when `ch` is a CJK kinsoku forbidden line-end opening delimiter that must stay attached to the following character across line breaks.
    ///
    /// # Arguments
    ///
    /// - `char` - Leading Unicode scalar of a grapheme cluster.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `ch` must never be stranded alone at the end of a wrapped line.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    pub(crate) fn is_kinsoku_line_end_forbidden(ch: char) -> bool {
        matches!(
            ch,
            '（' | '「'
                | '『'
                | '【'
                | '《'
                | '〈'
                | '“'
                | '‘'
                | '〔'
                | '［'
                | '｛'
                | '〝'
                | '〖'
                | '〘'
                | '〚'
                | '｟'
                | '￥'
                | '＄'
                | '₩'
                | '€'
                | '£'
        )
    }

    /// Returns `true` when `cluster` begins with a CJK kinsoku forbidden line-end opening delimiter scalar.
    ///
    /// # Arguments
    ///
    /// - `&str` - Extended grapheme cluster UTF-8 slice.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when line breaks after `cluster` are prohibited.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn cluster_is_kinsoku_line_end(cluster: &str) -> bool {
        let Some(&b0) = cluster.as_bytes().first() else {
            return false;
        };
        if b0 != 0xC2 && b0 != 0xE2 && b0 != 0xE3 && b0 != 0xEF {
            return false;
        }
        cluster
            .chars()
            .next()
            .is_some_and(Self::is_kinsoku_line_end_forbidden)
    }

    /// Computes the combined lookahead advance width required to keep kinsoku line-end opening delimiters attached to their following character and trailing line-start punctuation attached to the current cluster.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free line slice.
    /// - `&[u8]` - UTF-8 bytes of `raw_line`.
    /// - `usize` - Starting byte offset immediately after the current cluster.
    /// - `bool` - `true` when the current cluster is a kinsoku forbidden line-end opening delimiter.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    ///
    /// # Returns
    ///
    /// - `f32` - Combined lookahead advance width that must stay on the same line as the current cluster (`0.0` when none).
    #[must_use]
    fn peek_kinsoku_tail_width(
        raw_line: &str,
        bytes: &[u8],
        start_byte: usize,
        cur_is_line_end_forbidden: bool,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
    ) -> f32 {
        if start_byte >= bytes.len() {
            return 0.0;
        }
        let b_start: u8 = bytes[start_byte];
        if !cur_is_line_end_forbidden && b_start != 0xE2 && b_start != 0xE3 && b_start != 0xEF {
            return 0.0;
        }
        let mut cur: usize = start_byte;
        let mut total_w: f32 = 0.0;
        if cur_is_line_end_forbidden {
            let mut open_chain: usize = 0;
            while cur < bytes.len() && open_chain < 2 {
                let (next_end, next_w, next_space, _): (usize, f32, bool, bool) =
                    Self::next_cluster_metrics(raw_line, bytes, cur, metrics, style, native_ascii);
                if next_space {
                    break;
                }
                total_w += next_w;
                let chained_open: bool =
                    Self::cluster_is_kinsoku_line_end(&raw_line[cur..next_end]);
                cur = next_end;
                if !chained_open {
                    break;
                }
                open_chain += 1;
            }
        }
        let mut count: usize = 0;
        while cur < bytes.len() && count < 2 {
            let b_cur: u8 = bytes[cur];
            if b_cur != 0xE2 && b_cur != 0xE3 && b_cur != 0xEF {
                break;
            }
            let (next_end, next_w, _, _): (usize, f32, bool, bool) =
                Self::next_cluster_metrics(raw_line, bytes, cur, metrics, style, native_ascii);
            if !Self::cluster_is_kinsoku_line_start(&raw_line[cur..next_end]) {
                break;
            }
            total_w += next_w;
            cur = next_end;
            count += 1;
        }
        total_w
    }

    /// Computes the combined lookahead advance width in pre-shaped `clusters` required for kinsoku line-end opening delimiters and trailing line-start punctuation starting at `start_idx`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free line slice.
    /// - `&[(usize, usize, f32, bool, bool)]` - Pre-shaped BiDi/complex cluster slice.
    /// - `usize` - Index of the cluster immediately following the current cluster.
    /// - `bool` - `true` when the current cluster is a kinsoku forbidden line-end opening delimiter.
    ///
    /// # Returns
    ///
    /// - `f32` - Combined lookahead advance width that must stay on the same line as the current cluster (`0.0` when none).
    #[must_use]
    fn shaped_kinsoku_tail_width(
        raw_line: &str,
        clusters: &[(usize, usize, f32, bool, bool)],
        start_idx: usize,
        cur_is_line_end_forbidden: bool,
    ) -> f32 {
        let mut idx: usize = start_idx;
        let mut total_w: f32 = 0.0;
        if cur_is_line_end_forbidden {
            let mut open_chain: usize = 0;
            while idx < clusters.len() && open_chain < 2 {
                let (bs, be, adv, next_space, _): (usize, usize, f32, bool, bool) = clusters[idx];
                if next_space {
                    break;
                }
                total_w += adv;
                let chained_open: bool = Self::cluster_is_kinsoku_line_end(&raw_line[bs..be]);
                idx += 1;
                if !chained_open {
                    break;
                }
                open_chain += 1;
            }
        }
        let mut count: usize = 0;
        while idx < clusters.len() && count < 2 {
            let (bs, be, adv, _, _): (usize, usize, f32, bool, bool) = clusters[idx];
            if !Self::cluster_is_kinsoku_line_start(&raw_line[bs..be]) {
                break;
            }
            total_w += adv;
            idx += 1;
            count += 1;
        }
        total_w
    }

    /// Resolves the deterministic advance width for a wide Unicode scalar (`CJK` vs `emoji`).
    ///
    /// # Arguments
    ///
    /// - `char` - Wide Unicode scalar (`is_wide_unicode(ch) == true`).
    /// - `f32` - Font size in logical pixels.
    /// - `f32` - Letter spacing in logical pixels.
    /// - `f32` - Precomputed CJK wide advance width.
    ///
    /// # Returns
    ///
    /// - `f32` - Advance width matching `measure_char_advance`.
    #[inline(always)]
    #[must_use]
    fn wide_advance(ch: char, font_size: f32, letter_spacing: f32, wide_w: f32) -> f32 {
        if is_default_color_emoji_scalar(ch) {
            font_size * WIDE_EMOJI_ADVANCE_RATIO + letter_spacing
        } else {
            wide_w
        }
    }

    /// Invokes `callback` with either `native_ascii` or a thread-local cached deterministic `[f32; 128]` ASCII advance LUT.
    ///
    /// # Arguments
    ///
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `CallbackFn` - Closure consuming the active `&[f32; 128]` advance LUT.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    fn with_ascii_advance_table<CallbackFn>(
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        native_ascii: Option<&[f32; 128]>,
        callback: CallbackFn,
    ) where
        CallbackFn: FnOnce(&[f32; 128]),
    {
        if let Some(table) = native_ascii {
            callback(table);
            return;
        }
        let key: AsciiLutCacheKey = (
            metrics.0,
            metrics.1.to_bits(),
            metrics.2.to_bits(),
            metrics.3.to_bits(),
        );
        DET_ASCII_LUT_CACHE.with(|cell: &RefCell<AsciiLutCacheEntry>| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if guard.0 != key {
                    guard.0 = key;
                    guard.1 = Self::build_ascii_advance_table(metrics);
                }
                callback(&guard.1);
            } else {
                let table: [f32; 128] = Self::build_ascii_advance_table(metrics);
                callback(&table);
            }
        });
    }

    /// Builds a stack-resident `[f32; 128]` logical advance LUT for deterministic ASCII wrapping loops, eliminating per-byte style branching and float multiplies.
    ///
    /// # Arguments
    ///
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    ///
    /// # Returns
    ///
    /// - `[f32; 128]` - Logical advance width (including `letter_spacing`) for every ASCII byte `0..128`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn build_ascii_advance_table(metrics: (bool, f32, f32, f32, f32, f32, f32, f32)) -> [f32; 128] {
        let (is_mono, font_size, bold_factor, letter_spacing, mono_w, _, _, _): (
            bool,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = metrics;
        if is_mono {
            return [mono_w; 128];
        }
        let scale: f32 = font_size * bold_factor;
        let mut table: [f32; 128] = [0.0; 128];
        for (dst, &ratio) in table.iter_mut().zip(ASCII_ADVANCE_LUT.iter()) {
            *dst = ratio * scale + letter_spacing;
        }
        table
    }

    /// Collects logical-order clusters `(byte_start, byte_end, shaped_advance, is_space, is_wide)` for a BiDi/complex line using whole-run `with_shaped_native_line` so wrapping matches `measure_raw_line_width` and renderer shaping 1:1.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free BiDi or complex-script line slice.
    /// - `TextStyle` - Active typography style.
    ///
    /// # Returns
    ///
    /// - `Vec<(usize, usize, f32, bool, bool)>` - Logical-order shaped cluster descriptors ready for line breaking.
    #[must_use]
    fn collect_shaped_complex_clusters(
        raw_line: &str,
        style: TextStyle,
    ) -> Vec<(usize, usize, f32, bool, bool)> {
        let (_, _, mut runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
            compute_bidi_levels(raw_line, None);
        runs.sort_unstable_by_key(|run: &BidiVisualRun| run.get_byte_start());
        let mut out: Vec<(usize, usize, f32, bool, bool)> = Vec::new();
        for run in runs.iter() {
            let run_bs: usize = run.get_byte_start();
            let run_be: usize = run.get_byte_end();
            let run_slice: &str = &raw_line[run_bs..run_be];
            with_shaped_native_line(
                run_slice,
                style,
                run.get_is_rtl(),
                |shaped: &ShapedGlyphRun| {
                    let advs: &[f32] = shaped.get_cluster_advances().as_slice();
                    let mut rel_b: usize = 0;
                    let mut idx: usize = 0;
                    while rel_b < run_slice.len() {
                        let next_b: usize = next_grapheme_boundary(run_slice, rel_b);
                        let cluster: &str = &run_slice[rel_b..next_b];
                        let adv: f32 = advs.get(idx).copied().unwrap_or(0.0);
                        let is_space: bool = cluster == " ";
                        let is_wide: bool = !is_space
                            && (is_emoji_presentation_cluster(cluster)
                                || cluster
                                    .chars()
                                    .find(|ch: &char| !is_zero_width_or_combining(*ch))
                                    .is_some_and(is_wide_unicode));
                        out.push((run_bs + rel_b, run_bs + next_b, adv, is_space, is_wide));
                        rel_b = next_b;
                        idx = idx.saturating_add(1);
                    }
                },
            );
        }
        out
    }

    /// Computes the exact advance width of an ASCII byte using hoisted style metrics.
    ///
    /// # Arguments
    ///
    /// - `u8` - ASCII byte (`0..128`).
    /// - `bool` - Whether monospace family is active.
    /// - `f32` - Font size in logical pixels.
    /// - `f32` - Bold width multiplier.
    /// - `f32` - Letter spacing in logical pixels.
    /// - `f32` - Precomputed monospace advance width.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    ///
    /// # Returns
    ///
    /// - `f32` - Exact advance width matching `measure_char_advance`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn ascii_advance(
        byte: u8,
        is_mono: bool,
        font_size: f32,
        bold_factor: f32,
        letter_spacing: f32,
        mono_w: f32,
        native_ascii: Option<&[f32; 128]>,
    ) -> f32 {
        if let Some(table) = native_ascii {
            table[byte as usize]
        } else if is_mono {
            mono_w
        } else {
            font_size * ASCII_ADVANCE_LUT[byte as usize] * bold_factor + letter_spacing
        }
    }

    /// Decodes the next extended grapheme cluster starting at `byte_idx` with inline zero-call fast paths for plain ASCII and CJK Unified Ideographs.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free line slice.
    /// - `&[u8]` - Raw UTF-8 byte slice of `raw_line`.
    /// - `usize` - Starting UTF-8 byte offset (`< bytes.len()`).
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style for native non-ASCII queries.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    ///
    /// # Returns
    ///
    /// - `(usize, f32, bool, bool)` - Tuple `(next_byte_idx, advance_width, is_space, is_wide)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn next_cluster_metrics(
        raw_line: &str,
        bytes: &[u8],
        byte_idx: usize,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
    ) -> (usize, f32, bool, bool) {
        let line_len: usize = bytes.len();
        let first_b: u8 = bytes[byte_idx];
        let (is_mono, font_size, bold_factor, letter_spacing, mono_w, wide_w, non_ascii_w, _): (
            bool,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = metrics;
        if first_b < 0x80 {
            let next_idx: usize = byte_idx + 1;
            if first_b != b'\r' && (next_idx >= line_len || bytes[next_idx] < 0x80) {
                let adv: f32 = Self::ascii_advance(
                    first_b,
                    is_mono,
                    font_size,
                    bold_factor,
                    letter_spacing,
                    mono_w,
                    native_ascii,
                );
                return (next_idx, adv, first_b == b' ', false);
            }
        } else if native_ascii.is_none()
            && ((0xE5..=0xE9).contains(&first_b)
                || (first_b == 0xE4 && byte_idx + 1 < line_len && bytes[byte_idx + 1] >= 0xB8))
        {
            let next_idx: usize = byte_idx + 3;
            if next_idx <= line_len {
                let clean_follow: bool = if next_idx >= line_len {
                    true
                } else {
                    let nb: u8 = bytes[next_idx];
                    nb < 0x80
                        || (0xE5..=0xE9).contains(&nb)
                        || (nb == 0xE4 && next_idx + 1 < line_len && bytes[next_idx + 1] >= 0xB8)
                };
                if clean_follow {
                    return (next_idx, wide_w, false, true);
                }
            }
        }
        let ch_end: usize = next_grapheme_boundary(raw_line, byte_idx);
        let cluster: &str = &raw_line[byte_idx..ch_end];
        let is_space: bool = cluster == " ";
        if cluster.len() == 1 {
            let adv: f32 = Self::ascii_advance(
                cluster.as_bytes()[0],
                is_mono,
                font_size,
                bold_factor,
                letter_spacing,
                mono_w,
                native_ascii,
            );
            return (ch_end, adv, is_space, false);
        }
        let is_emoji_cluster: bool = is_emoji_presentation_cluster(cluster);
        if native_ascii.is_some() {
            let adv: f32 = measure_effective_grapheme_advance(cluster, style);
            let is_wide: bool = is_emoji_cluster
                || cluster
                    .chars()
                    .find(|ch: &char| !is_zero_width_or_combining(*ch))
                    .is_some_and(is_wide_unicode);
            return (ch_end, adv, false, is_wide);
        }
        if is_emoji_cluster {
            let adv: f32 = font_size * WIDE_EMOJI_ADVANCE_RATIO + letter_spacing;
            return (ch_end, adv, false, true);
        }
        let base_ch_opt: Option<char> = cluster
            .chars()
            .find(|ch: &char| !is_zero_width_or_combining(*ch));
        if let Some(ch) = base_ch_opt {
            let code: u32 = ch as u32;
            if code < 128 {
                let adv: f32 = Self::ascii_advance(
                    code as u8,
                    is_mono,
                    font_size,
                    bold_factor,
                    letter_spacing,
                    mono_w,
                    native_ascii,
                );
                return (ch_end, adv, false, false);
            }
            if is_wide_unicode(ch) {
                let adv: f32 = Self::wide_advance(ch, font_size, letter_spacing, wide_w);
                return (ch_end, adv, false, true);
            }
            return (ch_end, non_ascii_w, false, false);
        }
        (ch_end, 0.0, false, false)
    }

    /// Measures the unwrapped total width of one newline-free line using hoisted style metrics.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single line slice without `\n`.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    ///
    /// # Returns
    ///
    /// - `(f32, usize)` - Total line advance width and character count.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn measure_raw_line_width(
        raw_line: &str,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
    ) -> (f32, usize) {
        let (is_mono, font_size, bold_factor, letter_spacing, mono_w, _, _, _): (
            bool,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = metrics;
        let mut width: f32 = 0.0;
        if raw_line.is_ascii() {
            let bytes: &[u8] = raw_line.as_bytes();
            let byte_len: usize = bytes.len();
            if let Some(table) = native_ascii {
                let (chunks, tail): (&[[u8; 4]], &[u8]) = bytes.as_chunks::<4>();
                let mut sum0: f32 = 0.0;
                let mut sum1: f32 = 0.0;
                let mut sum2: f32 = 0.0;
                let mut sum3: f32 = 0.0;
                for blk in chunks.iter() {
                    sum0 += table[blk[0] as usize];
                    sum1 += table[blk[1] as usize];
                    sum2 += table[blk[2] as usize];
                    sum3 += table[blk[3] as usize];
                }
                let mut total: f32 = (sum0 + sum1) + (sum2 + sum3);
                for &byte_val in tail.iter() {
                    total += table[byte_val as usize];
                }
                return (total, byte_len);
            }
            if is_mono {
                return ((byte_len as f32) * mono_w, byte_len);
            }
            let scale: f32 = font_size * bold_factor;
            let (chunks, tail): (&[[u8; 4]], &[u8]) = bytes.as_chunks::<4>();
            let mut sum0: f32 = 0.0;
            let mut sum1: f32 = 0.0;
            let mut sum2: f32 = 0.0;
            let mut sum3: f32 = 0.0;
            for blk in chunks.iter() {
                sum0 += ASCII_ADVANCE_LUT[blk[0] as usize];
                sum1 += ASCII_ADVANCE_LUT[blk[1] as usize];
                sum2 += ASCII_ADVANCE_LUT[blk[2] as usize];
                sum3 += ASCII_ADVANCE_LUT[blk[3] as usize];
            }
            let mut ratio_sum: f32 = (sum0 + sum1) + (sum2 + sum3);
            for &byte_val in tail.iter() {
                ratio_sum += ASCII_ADVANCE_LUT[byte_val as usize];
            }
            width = ratio_sum * scale + (byte_len as f32) * letter_spacing;
            return (width, byte_len);
        }
        if text_has_bidi_or_complex(raw_line) {
            let (_, _, runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
                compute_bidi_levels(raw_line, None);
            let mut total_w: f32 = 0.0;
            let mut total_clusters: usize = 0;
            for run in runs.iter() {
                let run_slice: &str = &raw_line[run.get_byte_start()..run.get_byte_end()];
                with_shaped_native_line(
                    run_slice,
                    style,
                    run.get_is_rtl(),
                    |shaped: &ShapedGlyphRun| {
                        total_w += shaped.get_total_width();
                        total_clusters = total_clusters.saturating_add(shaped.get_cluster_count());
                    },
                );
            }
            return (total_w, total_clusters);
        }
        let mut char_count: usize = 0;
        let mut byte_idx: usize = 0;
        let bytes: &[u8] = raw_line.as_bytes();
        let line_len: usize = bytes.len();
        while byte_idx < line_len {
            let (next_idx, cluster_w, _, _): (usize, f32, bool, bool) =
                Self::next_cluster_metrics(raw_line, bytes, byte_idx, metrics, style, native_ascii);
            width += cluster_w;
            char_count += 1;
            byte_idx = next_idx;
        }
        (width, char_count)
    }

    /// Computes the ellipsis-truncated display width of one unwrapped line without allocating.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single unwrapped line slice.
    /// - `f32` - Full unwrapped width of `raw_line`.
    /// - `usize` - Unicode scalar count of `raw_line`.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum width constraint.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    ///
    /// # Returns
    ///
    /// - `f32` - Final line width after optional ellipsis truncation.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn ellipsis_line_width(
        raw_line: &str,
        width: f32,
        char_count: usize,
        style: TextStyle,
        max_width: Option<f32>,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        native_ascii: Option<&[f32; 128]>,
    ) -> f32 {
        let (is_mono, font_size, bold_factor, letter_spacing, mono_w, _, _, _): (
            bool,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = metrics;
        if style.get_overflow() == TextOverflow::Ellipsis
            && let Some(limit) = max_width
            && width > limit + 0.5
            && limit > 0.0
            && char_count > 2
        {
            let dot_w: f32 = Self::ascii_advance(
                ASCII_DOT_BYTE,
                is_mono,
                font_size,
                bold_factor,
                letter_spacing,
                mono_w,
                native_ascii,
            );
            let ellipsis_w: f32 = dot_w * 3.0;
            if width <= ellipsis_w + 1.0 {
                return width;
            }
            let target_w: f32 = (limit - ellipsis_w).max(0.0);
            let mut acc: f32 = 0.0;
            let mut byte_idx: usize = 0;
            let bytes: &[u8] = raw_line.as_bytes();
            while byte_idx < bytes.len() {
                let (next_idx, char_width, _, _): (usize, f32, bool, bool) =
                    Self::next_cluster_metrics(
                        raw_line,
                        bytes,
                        byte_idx,
                        metrics,
                        style,
                        native_ascii,
                    );
                if acc + char_width > target_w {
                    break;
                }
                acc += char_width;
                byte_idx = next_idx;
            }
            return acc + ellipsis_w;
        }
        width
    }

    /// Flushes the active wrapped slice state into `lines` and resets it for the next line.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free line slice.
    /// - `f32` - Space character advance width.
    /// - `&mut (bool, usize, usize, Option<String>, f32, usize, bool)` - Active wrapped line state tuple.
    /// - `&mut Vec<TextLine>` - Output wrapped lines buffer.
    /// - `bool` - Whether trailing spaces should be stripped before pushing.
    #[inline(always)]
    fn flush_wrapped_line(
        raw_line: &str,
        space_w: f32,
        state: &mut (bool, usize, usize, Option<String>, f32, usize, bool),
        lines: &mut Vec<TextLine>,
        trim_spaces: bool,
    ) {
        let (cur_has_chars, cur_start, cur_end, cur_overflow, cur_w, trailing_spaces, skipped): (
            &mut bool,
            &mut usize,
            &mut usize,
            &mut Option<String>,
            &mut f32,
            &mut usize,
            &mut bool,
        ) = (
            &mut state.0,
            &mut state.1,
            &mut state.2,
            &mut state.3,
            &mut state.4,
            &mut state.5,
            &mut state.6,
        );
        if trim_spaces {
            let trim_count: usize = *trailing_spaces;
            for _ in 0..trim_count {
                *cur_w = (*cur_w - space_w).max(0.0);
            }
            if let Some(mut buf) = cur_overflow.take() {
                for _ in 0..trim_count {
                    let _: Option<char> = buf.pop();
                }
                lines.push(TextLine::new(buf, *cur_w));
            } else if *cur_has_chars {
                let trimmed_end: usize = *cur_end - trim_count;
                lines.push(TextLine::new(
                    raw_line[*cur_start..trimmed_end].to_string(),
                    *cur_w,
                ));
            } else {
                lines.push(TextLine::new(String::new(), *cur_w));
            }
        } else if let Some(buf) = cur_overflow.take() {
            lines.push(TextLine::new(buf, *cur_w));
        } else if *cur_has_chars {
            lines.push(TextLine::new(
                raw_line[*cur_start..*cur_end].to_string(),
                *cur_w,
            ));
        } else {
            lines.push(TextLine::new(String::new(), *cur_w));
        }
        *cur_has_chars = false;
        *cur_start = 0;
        *cur_end = 0;
        *cur_w = 0.0;
        *trailing_spaces = 0;
        *skipped = false;
    }

    /// Appends a byte segment of `raw_line` onto the active wrapped line state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free line slice.
    /// - `&mut (bool, usize, usize, Option<String>, f32, usize, bool)` - Active wrapped line state tuple.
    /// - `(usize, usize, f32)` - Segment byte range `(seg_start, seg_end, seg_w)`.
    /// - `bool` - Whether the appended segment is a single ASCII space.
    #[inline(always)]
    fn append_wrapped_segment(
        raw_line: &str,
        state: &mut (bool, usize, usize, Option<String>, f32, usize, bool),
        segment: (usize, usize, f32),
        is_space: bool,
    ) {
        let (seg_start, seg_end, seg_w): (usize, usize, f32) = segment;
        let (cur_has_chars, cur_start, cur_end, cur_overflow, cur_w, trailing_spaces, skipped): (
            &mut bool,
            &mut usize,
            &mut usize,
            &mut Option<String>,
            &mut f32,
            &mut usize,
            &mut bool,
        ) = (
            &mut state.0,
            &mut state.1,
            &mut state.2,
            &mut state.3,
            &mut state.4,
            &mut state.5,
            &mut state.6,
        );
        if !*cur_has_chars {
            *cur_has_chars = true;
            *cur_start = seg_start;
            *cur_end = seg_end;
            *cur_w = seg_w;
            *trailing_spaces = usize::from(is_space);
            *skipped = false;
        } else if *skipped || cur_overflow.is_some() {
            if cur_overflow.is_none() {
                *cur_overflow = Some(raw_line[*cur_start..*cur_end].to_string());
            }
            if let Some(buf) = cur_overflow.as_mut() {
                buf.push_str(&raw_line[seg_start..seg_end]);
            }
            *cur_w += seg_w;
            *trailing_spaces = if is_space { *trailing_spaces + 1 } else { 0 };
        } else {
            *cur_end = seg_end;
            *cur_w += seg_w;
            *trailing_spaces = if is_space { *trailing_spaces + 1 } else { 0 };
        }
    }

    /// Flushes scalar wrap metrics for one line during zero-allocation `measure_size`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Space character advance width.
    /// - `&mut (bool, f32, usize)` - Active `(cur_has_chars, cur_w, trailing_spaces)` state.
    /// - `&mut usize` - Running wrapped line counter.
    /// - `&mut f32` - Running maximum line width accumulator.
    /// - `bool` - Whether trailing spaces should be stripped from `cur_w`.
    #[inline(always)]
    fn flush_wrapped_size(
        space_w: f32,
        state: &mut (bool, f32, usize),
        line_count: &mut usize,
        max_line_w: &mut f32,
        trim_spaces: bool,
    ) {
        if trim_spaces {
            for _ in 0..state.2 {
                state.1 = (state.1 - space_w).max(0.0);
            }
        }
        if state.1 > *max_line_w {
            *max_line_w = state.1;
        }
        *line_count += 1;
        state.0 = false;
        state.1 = 0.0;
        state.2 = 0;
    }

    /// Wraps one newline-free line into `lines` using zero-copy byte-slice tracking.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single newline-free line slice.
    /// - `f32` - Effective wrap width limit including `WRAP_WIDTH_EPSILON`.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `&mut Vec<TextLine>` - Output wrapped lines buffer.
    fn wrap_raw_line_into(
        raw_line: &str,
        limit: f32,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
        lines: &mut Vec<TextLine>,
    ) {
        let (_, _, _, _, _, _, _, det_space_w): (bool, f32, f32, f32, f32, f32, f32, f32) = metrics;
        let space_w: f32 =
            native_ascii.map_or(det_space_w, |table: &[f32; 128]| table[b' ' as usize]);
        let mut cur_state: (bool, usize, usize, Option<String>, f32, usize, bool) =
            (false, 0, 0, None, 0.0, 0, false);
        let mut word_has_chars: bool = false;
        let mut word_start: usize = 0;
        let mut word_end: usize = 0;
        let mut word_w: f32 = 0.0;
        if raw_line.is_ascii() {
            Self::with_ascii_advance_table(metrics, native_ascii, |ascii_lut: &[f32; 128]| {
                for (byte_idx, &blue_val) in raw_line.as_bytes().iter().enumerate() {
                    let ch_w: f32 = ascii_lut[blue_val as usize];
                    let ch_end: usize = byte_idx + 1;
                    if blue_val == b' ' {
                        if cur_state.0 && cur_state.4 + word_w > limit {
                            Self::flush_wrapped_line(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                lines,
                                true,
                            );
                        }
                        if word_has_chars {
                            Self::append_wrapped_segment(
                                raw_line,
                                &mut cur_state,
                                (word_start, word_end, word_w),
                                false,
                            );
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if cur_state.0 {
                            if cur_state.4 + ch_w <= limit {
                                Self::append_wrapped_segment(
                                    raw_line,
                                    &mut cur_state,
                                    (byte_idx, ch_end, ch_w),
                                    true,
                                );
                            } else {
                                cur_state.6 = true;
                            }
                        }
                    } else {
                        if cur_state.0
                            && cur_state.4 + word_w + ch_w > limit
                            && word_w + ch_w > limit
                        {
                            Self::flush_wrapped_line(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                lines,
                                true,
                            );
                        }
                        if word_has_chars && !cur_state.0 && word_w + ch_w > limit {
                            lines.push(TextLine::new(
                                raw_line[word_start..word_end].to_string(),
                                word_w,
                            ));
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if !word_has_chars {
                            word_start = byte_idx;
                            word_has_chars = true;
                        }
                        word_end = ch_end;
                        word_w += ch_w;
                    }
                }
            });
        } else if text_has_bidi_or_complex(raw_line) {
            let shaped_clusters: Vec<(usize, usize, f32, bool, bool)> =
                Self::collect_shaped_complex_clusters(raw_line, style);
            for (idx, &(byte_idx, ch_end, char_width, is_space, wide)) in
                shaped_clusters.iter().enumerate()
            {
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.4 + word_w > limit {
                        Self::flush_wrapped_line(raw_line, space_w, &mut cur_state, lines, true);
                    }
                    if word_has_chars {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        if cur_state.4 + char_width <= limit {
                            Self::append_wrapped_segment(
                                raw_line,
                                &mut cur_state,
                                (byte_idx, ch_end, char_width),
                                true,
                            );
                        } else {
                            cur_state.6 = true;
                        }
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_end = ch_end;
                        word_w += char_width;
                    } else {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            false,
                        );
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.4 + word_w > limit {
                            Self::flush_wrapped_line(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                lines,
                                true,
                            );
                        }
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.4 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::shaped_kinsoku_tail_width(
                                    raw_line,
                                    &shaped_clusters,
                                    idx + 1,
                                    cur_no_end,
                                );
                                cur_state.4 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_line(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                lines,
                                false,
                            );
                        }
                    }
                    Self::append_wrapped_segment(
                        raw_line,
                        &mut cur_state,
                        (byte_idx, ch_end, char_width),
                        false,
                    );
                } else {
                    if cur_state.0
                        && cur_state.4 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_line(raw_line, space_w, &mut cur_state, lines, true);
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        lines.push(TextLine::new(
                            raw_line[word_start..word_end].to_string(),
                            word_w,
                        ));
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if !word_has_chars {
                        word_start = byte_idx;
                        word_has_chars = true;
                    }
                    word_end = ch_end;
                    word_w += char_width;
                }
            }
        } else {
            let mut byte_idx: usize = 0;
            let bytes: &[u8] = raw_line.as_bytes();
            while byte_idx < bytes.len() {
                let (ch_end, char_width, is_space, wide): (usize, f32, bool, bool) =
                    Self::next_cluster_metrics(
                        raw_line,
                        bytes,
                        byte_idx,
                        metrics,
                        style,
                        native_ascii,
                    );
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.4 + word_w > limit {
                        Self::flush_wrapped_line(raw_line, space_w, &mut cur_state, lines, true);
                    }
                    if word_has_chars {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        if cur_state.4 + char_width <= limit {
                            Self::append_wrapped_segment(
                                raw_line,
                                &mut cur_state,
                                (byte_idx, ch_end, char_width),
                                true,
                            );
                        } else {
                            cur_state.6 = true;
                        }
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_end = ch_end;
                        word_w += char_width;
                    } else {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            false,
                        );
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.4 + word_w > limit {
                            Self::flush_wrapped_line(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                lines,
                                true,
                            );
                        }
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.4 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::peek_kinsoku_tail_width(
                                    raw_line,
                                    bytes,
                                    ch_end,
                                    cur_no_end,
                                    metrics,
                                    style,
                                    native_ascii,
                                );
                                cur_state.4 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_line(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                lines,
                                false,
                            );
                        }
                    }
                    Self::append_wrapped_segment(
                        raw_line,
                        &mut cur_state,
                        (byte_idx, ch_end, char_width),
                        false,
                    );
                } else {
                    if cur_state.0
                        && cur_state.4 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_line(raw_line, space_w, &mut cur_state, lines, true);
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        lines.push(TextLine::new(
                            raw_line[word_start..word_end].to_string(),
                            word_w,
                        ));
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if !word_has_chars {
                        word_start = byte_idx;
                        word_has_chars = true;
                    }
                    word_end = ch_end;
                    word_w += char_width;
                }
                byte_idx = ch_end;
            }
        }
        if word_has_chars {
            if cur_state.0 && cur_state.4 + word_w > limit {
                Self::flush_wrapped_line(raw_line, space_w, &mut cur_state, lines, true);
            }
            Self::append_wrapped_segment(
                raw_line,
                &mut cur_state,
                (word_start, word_end, word_w),
                false,
            );
        }
        Self::flush_wrapped_line(raw_line, space_w, &mut cur_state, lines, true);
    }

    /// Accumulates wrapped line count and maximum line width for one newline-free line with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single newline-free line slice.
    /// - `f32` - Effective wrap width limit including `WRAP_WIDTH_EPSILON`.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `&mut usize` - Running wrapped line counter.
    /// - `&mut f32` - Running maximum line width accumulator.
    fn measure_wrapped_line_size(
        raw_line: &str,
        limit: f32,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
        line_count: &mut usize,
        max_line_w: &mut f32,
    ) {
        let (_, _, _, _, _, _, _, det_space_w): (bool, f32, f32, f32, f32, f32, f32, f32) = metrics;
        let space_w: f32 =
            native_ascii.map_or(det_space_w, |table: &[f32; 128]| table[b' ' as usize]);
        let mut cur_state: (bool, f32, usize) = (false, 0.0, 0);
        let mut word_has_chars: bool = false;
        let mut word_w: f32 = 0.0;
        if raw_line.is_ascii() {
            Self::with_ascii_advance_table(metrics, native_ascii, |ascii_lut: &[f32; 128]| {
                for &blue_val in raw_line.as_bytes().iter() {
                    let ch_w: f32 = ascii_lut[blue_val as usize];
                    if blue_val == b' ' {
                        if cur_state.0 && cur_state.1 + word_w > limit {
                            Self::flush_wrapped_size(
                                space_w,
                                &mut cur_state,
                                line_count,
                                max_line_w,
                                true,
                            );
                        }
                        if word_has_chars {
                            cur_state.0 = true;
                            cur_state.1 += word_w;
                            cur_state.2 = 0;
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if cur_state.0 && cur_state.1 + ch_w <= limit {
                            cur_state.1 += ch_w;
                            cur_state.2 += 1;
                        }
                    } else {
                        if cur_state.0
                            && cur_state.1 + word_w + ch_w > limit
                            && word_w + ch_w > limit
                        {
                            Self::flush_wrapped_size(
                                space_w,
                                &mut cur_state,
                                line_count,
                                max_line_w,
                                true,
                            );
                        }
                        if word_has_chars && !cur_state.0 && word_w + ch_w > limit {
                            if word_w > *max_line_w {
                                *max_line_w = word_w;
                            }
                            *line_count += 1;
                            word_w = 0.0;
                        }
                        word_has_chars = true;
                        word_w += ch_w;
                    }
                }
            });
        } else if text_has_bidi_or_complex(raw_line) {
            let shaped_clusters: Vec<(usize, usize, f32, bool, bool)> =
                Self::collect_shaped_complex_clusters(raw_line, style);
            for (idx, &(byte_idx, ch_end, char_width, is_space, wide)) in
                shaped_clusters.iter().enumerate()
            {
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.1 + word_w > limit {
                        Self::flush_wrapped_size(
                            space_w,
                            &mut cur_state,
                            line_count,
                            max_line_w,
                            true,
                        );
                    }
                    if word_has_chars {
                        cur_state.0 = true;
                        cur_state.1 += word_w;
                        cur_state.2 = 0;
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 && cur_state.1 + char_width <= limit {
                        cur_state.1 += char_width;
                        cur_state.2 += 1;
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_w += char_width;
                    } else {
                        cur_state.0 = true;
                        cur_state.1 += char_width;
                        cur_state.2 = 0;
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.1 + word_w > limit {
                            Self::flush_wrapped_size(
                                space_w,
                                &mut cur_state,
                                line_count,
                                max_line_w,
                                true,
                            );
                        }
                        cur_state.0 = true;
                        cur_state.1 += word_w;
                        cur_state.2 = 0;
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.1 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::shaped_kinsoku_tail_width(
                                    raw_line,
                                    &shaped_clusters,
                                    idx + 1,
                                    cur_no_end,
                                );
                                cur_state.1 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_size(
                                space_w,
                                &mut cur_state,
                                line_count,
                                max_line_w,
                                false,
                            );
                        }
                    }
                    cur_state.0 = true;
                    cur_state.1 += char_width;
                    cur_state.2 = 0;
                } else {
                    if cur_state.0
                        && cur_state.1 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_size(
                            space_w,
                            &mut cur_state,
                            line_count,
                            max_line_w,
                            true,
                        );
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        if word_w > *max_line_w {
                            *max_line_w = word_w;
                        }
                        *line_count += 1;
                        word_w = 0.0;
                    }
                    word_has_chars = true;
                    word_w += char_width;
                }
            }
        } else {
            let mut byte_idx: usize = 0;
            let bytes: &[u8] = raw_line.as_bytes();
            while byte_idx < bytes.len() {
                let (ch_end, char_width, is_space, wide): (usize, f32, bool, bool) =
                    Self::next_cluster_metrics(
                        raw_line,
                        bytes,
                        byte_idx,
                        metrics,
                        style,
                        native_ascii,
                    );
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.1 + word_w > limit {
                        Self::flush_wrapped_size(
                            space_w,
                            &mut cur_state,
                            line_count,
                            max_line_w,
                            true,
                        );
                    }
                    if word_has_chars {
                        cur_state.0 = true;
                        cur_state.1 += word_w;
                        cur_state.2 = 0;
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 && cur_state.1 + char_width <= limit {
                        cur_state.1 += char_width;
                        cur_state.2 += 1;
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_w += char_width;
                    } else {
                        cur_state.0 = true;
                        cur_state.1 += char_width;
                        cur_state.2 = 0;
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.1 + word_w > limit {
                            Self::flush_wrapped_size(
                                space_w,
                                &mut cur_state,
                                line_count,
                                max_line_w,
                                true,
                            );
                        }
                        cur_state.0 = true;
                        cur_state.1 += word_w;
                        cur_state.2 = 0;
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.1 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::peek_kinsoku_tail_width(
                                    raw_line,
                                    bytes,
                                    ch_end,
                                    cur_no_end,
                                    metrics,
                                    style,
                                    native_ascii,
                                );
                                cur_state.1 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_size(
                                space_w,
                                &mut cur_state,
                                line_count,
                                max_line_w,
                                false,
                            );
                        }
                    }
                    cur_state.0 = true;
                    cur_state.1 += char_width;
                    cur_state.2 = 0;
                } else {
                    if cur_state.0
                        && cur_state.1 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_size(
                            space_w,
                            &mut cur_state,
                            line_count,
                            max_line_w,
                            true,
                        );
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        if word_w > *max_line_w {
                            *max_line_w = word_w;
                        }
                        *line_count += 1;
                        word_w = 0.0;
                    }
                    word_has_chars = true;
                    word_w += char_width;
                }
                byte_idx = ch_end;
            }
        }
        if word_has_chars {
            if cur_state.0 && cur_state.1 + word_w > limit {
                Self::flush_wrapped_size(space_w, &mut cur_state, line_count, max_line_w, true);
            }
            cur_state.0 = true;
            cur_state.1 += word_w;
            cur_state.2 = 0;
        }
        Self::flush_wrapped_size(space_w, &mut cur_state, line_count, max_line_w, true);
    }

    /// Formats one unwrapped line with optional ellipsis truncation and appends it to `lines`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single newline-free line slice.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum width constraint.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `&mut Vec<TextLine>` - Output lines buffer.
    fn push_unwrapped_line(
        raw_line: &str,
        style: TextStyle,
        max_width: Option<f32>,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        native_ascii: Option<&[f32; 128]>,
        lines: &mut Vec<TextLine>,
    ) {
        let (width, char_count): (f32, usize) =
            Self::measure_raw_line_width(raw_line, metrics, style, native_ascii);
        if style.get_overflow() == TextOverflow::Ellipsis
            && let Some(limit) = max_width
            && width > limit + 0.5
            && limit > 0.0
            && char_count > 2
        {
            let (is_mono, font_size, bold_factor, letter_spacing, mono_w, _, _, _): (
                bool,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            ) = metrics;
            let dot_w: f32 = Self::ascii_advance(
                ASCII_DOT_BYTE,
                is_mono,
                font_size,
                bold_factor,
                letter_spacing,
                mono_w,
                native_ascii,
            );
            let ellipsis_w: f32 = dot_w * 3.0;
            if width <= ellipsis_w + 1.0 {
                lines.push(TextLine::new(raw_line.to_string(), width));
            } else {
                let target_w: f32 = (limit - ellipsis_w).max(0.0);
                let mut acc: f32 = 0.0;
                let mut cut_bytes: usize = 0;
                let mut byte_idx: usize = 0;
                let bytes: &[u8] = raw_line.as_bytes();
                while byte_idx < bytes.len() {
                    let (next_idx, char_width, _, _): (usize, f32, bool, bool) =
                        Self::next_cluster_metrics(
                            raw_line,
                            bytes,
                            byte_idx,
                            metrics,
                            style,
                            native_ascii,
                        );
                    if acc + char_width > target_w {
                        break;
                    }
                    acc += char_width;
                    cut_bytes = next_idx;
                    byte_idx = next_idx;
                }
                let mut truncated: String = String::with_capacity(cut_bytes + 3);
                truncated.push_str(&raw_line[..cut_bytes]);
                truncated.push_str("...");
                lines.push(TextLine::new(truncated, acc + ellipsis_w));
            }
        } else {
            lines.push(TextLine::new(raw_line.to_string(), width));
        }
    }

    /// Checks with zero heap allocations whether `text` lays out as one unmodified line identical to `measure(text, style, max_width)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Measurer reference.
    /// - `&'a str` - Input UTF-8 string.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum available width constraint.
    ///
    /// # Returns
    ///
    /// - `Option<(&'a str, f32)>` - Exact single line slice and `line_height_px`, or `None` when multi-line wrap or ellipsis truncation is required.
    #[must_use]
    pub(crate) fn try_single_line<'a>(
        &self,
        text: &'a str,
        style: TextStyle,
        max_width: Option<f32>,
    ) -> Option<(&'a str, f32)> {
        if text.is_empty() || text.as_bytes().contains(&b'\n') {
            return None;
        }
        let line_height_px: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
        match style.get_overflow() {
            TextOverflow::Clip => Some((text, line_height_px)),
            TextOverflow::Ellipsis => {
                if let Some(limit) = max_width
                    && limit > 0.0
                {
                    let metrics: (bool, f32, f32, f32, f32, f32, f32, f32) =
                        Self::style_metrics(style);
                    let (width, char_count): (f32, usize) = with_effective_ascii_advances(
                        style,
                        text.is_ascii(),
                        |native_ref: Option<&[f32; 128]>| {
                            Self::measure_raw_line_width(text, metrics, style, native_ref)
                        },
                    );
                    if width > limit + 0.5 && char_count > 2 {
                        return None;
                    }
                }
                Some((text, line_height_px))
            }
            TextOverflow::Wrap => {
                if let Some(raw_limit) = max_width.filter(|width_val: &f32| *width_val > 0.0) {
                    if text.starts_with(' ') || text.ends_with(' ') {
                        return None;
                    }
                    let metrics: (bool, f32, f32, f32, f32, f32, f32, f32) =
                        Self::style_metrics(style);
                    let (width, _): (f32, usize) = with_effective_ascii_advances(
                        style,
                        text.is_ascii(),
                        |native_ref: Option<&[f32; 128]>| {
                            Self::measure_raw_line_width(text, metrics, style, native_ref)
                        },
                    );
                    let limit: f32 = raw_limit.max(1.0) + WRAP_WIDTH_EPSILON;
                    if width + 1e-3 > limit {
                        return None;
                    }
                }
                Some((text, line_height_px))
            }
        }
    }

    /// Flushes the active wrapped line slice directly into `visit` without allocating a `String` unless spaces were skipped.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source newline-free line slice.
    /// - `f32` - Space character advance width.
    /// - `&mut (bool, usize, usize, Option<String>, f32, usize, bool)` - Active wrapped line state tuple.
    /// - `bool` - Whether trailing spaces should be stripped before visiting.
    /// - `&mut CallbackFn` - Line visitor receiving the exact wrapped slice.
    #[inline(always)]
    fn flush_wrapped_line_visit<CallbackFn>(
        raw_line: &str,
        space_w: f32,
        state: &mut (bool, usize, usize, Option<String>, f32, usize, bool),
        trim_spaces: bool,
        visit: &mut CallbackFn,
    ) where
        CallbackFn: FnMut(&str),
    {
        let (cur_has_chars, cur_start, cur_end, cur_overflow, cur_w, trailing_spaces, skipped): (
            &mut bool,
            &mut usize,
            &mut usize,
            &mut Option<String>,
            &mut f32,
            &mut usize,
            &mut bool,
        ) = (
            &mut state.0,
            &mut state.1,
            &mut state.2,
            &mut state.3,
            &mut state.4,
            &mut state.5,
            &mut state.6,
        );
        if trim_spaces {
            let trim_count: usize = *trailing_spaces;
            for _ in 0..trim_count {
                *cur_w = (*cur_w - space_w).max(0.0);
            }
            if let Some(mut buf) = cur_overflow.take() {
                for _ in 0..trim_count {
                    let _: Option<char> = buf.pop();
                }
                visit(&buf);
            } else if *cur_has_chars {
                let trimmed_end: usize = *cur_end - trim_count;
                visit(&raw_line[*cur_start..trimmed_end]);
            } else {
                visit("");
            }
        } else if let Some(buf) = cur_overflow.take() {
            visit(&buf);
        } else if *cur_has_chars {
            visit(&raw_line[*cur_start..*cur_end]);
        } else {
            visit("");
        }
        *cur_has_chars = false;
        *cur_start = 0;
        *cur_end = 0;
        *cur_w = 0.0;
        *trailing_spaces = 0;
        *skipped = false;
    }

    /// Streams wrapped slices of one newline-free line directly into `visit` with zero heap allocations in the common path.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single newline-free line slice.
    /// - `f32` - Effective wrap width limit including `WRAP_WIDTH_EPSILON`.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `&mut CallbackFn` - Line visitor receiving each wrapped line slice.
    fn wrap_raw_line_visit<CallbackFn>(
        raw_line: &str,
        limit: f32,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
        visit: &mut CallbackFn,
    ) where
        CallbackFn: FnMut(&str),
    {
        let (_, _, _, _, _, _, _, det_space_w): (bool, f32, f32, f32, f32, f32, f32, f32) = metrics;
        let space_w: f32 =
            native_ascii.map_or(det_space_w, |table: &[f32; 128]| table[b' ' as usize]);
        let mut cur_state: (bool, usize, usize, Option<String>, f32, usize, bool) =
            (false, 0, 0, None, 0.0, 0, false);
        let mut word_has_chars: bool = false;
        let mut word_start: usize = 0;
        let mut word_end: usize = 0;
        let mut word_w: f32 = 0.0;
        if raw_line.is_ascii() {
            Self::with_ascii_advance_table(metrics, native_ascii, |ascii_lut: &[f32; 128]| {
                for (byte_idx, &blue_val) in raw_line.as_bytes().iter().enumerate() {
                    let ch_w: f32 = ascii_lut[blue_val as usize];
                    let ch_end: usize = byte_idx + 1;
                    if blue_val == b' ' {
                        if cur_state.0 && cur_state.4 + word_w > limit {
                            Self::flush_wrapped_line_visit(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                true,
                                visit,
                            );
                        }
                        if word_has_chars {
                            Self::append_wrapped_segment(
                                raw_line,
                                &mut cur_state,
                                (word_start, word_end, word_w),
                                false,
                            );
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if cur_state.0 {
                            if cur_state.4 + ch_w <= limit {
                                Self::append_wrapped_segment(
                                    raw_line,
                                    &mut cur_state,
                                    (byte_idx, ch_end, ch_w),
                                    true,
                                );
                            } else {
                                cur_state.6 = true;
                            }
                        }
                    } else {
                        if cur_state.0
                            && cur_state.4 + word_w + ch_w > limit
                            && word_w + ch_w > limit
                        {
                            Self::flush_wrapped_line_visit(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                true,
                                visit,
                            );
                        }
                        if word_has_chars && !cur_state.0 && word_w + ch_w > limit {
                            visit(&raw_line[word_start..word_end]);
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if !word_has_chars {
                            word_start = byte_idx;
                            word_has_chars = true;
                        }
                        word_end = ch_end;
                        word_w += ch_w;
                    }
                }
            });
        } else if text_has_bidi_or_complex(raw_line) {
            let shaped_clusters: Vec<(usize, usize, f32, bool, bool)> =
                Self::collect_shaped_complex_clusters(raw_line, style);
            for (idx, &(byte_idx, ch_end, char_width, is_space, wide)) in
                shaped_clusters.iter().enumerate()
            {
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.4 + word_w > limit {
                        Self::flush_wrapped_line_visit(
                            raw_line,
                            space_w,
                            &mut cur_state,
                            true,
                            visit,
                        );
                    }
                    if word_has_chars {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        if cur_state.4 + char_width <= limit {
                            Self::append_wrapped_segment(
                                raw_line,
                                &mut cur_state,
                                (byte_idx, ch_end, char_width),
                                true,
                            );
                        } else {
                            cur_state.6 = true;
                        }
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_end = ch_end;
                        word_w += char_width;
                    } else {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            false,
                        );
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.4 + word_w > limit {
                            Self::flush_wrapped_line_visit(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                true,
                                visit,
                            );
                        }
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.4 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::shaped_kinsoku_tail_width(
                                    raw_line,
                                    &shaped_clusters,
                                    idx + 1,
                                    cur_no_end,
                                );
                                cur_state.4 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_line_visit(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                false,
                                visit,
                            );
                        }
                    }
                    Self::append_wrapped_segment(
                        raw_line,
                        &mut cur_state,
                        (byte_idx, ch_end, char_width),
                        false,
                    );
                } else {
                    if cur_state.0
                        && cur_state.4 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_line_visit(
                            raw_line,
                            space_w,
                            &mut cur_state,
                            true,
                            visit,
                        );
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        visit(&raw_line[word_start..word_end]);
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if !word_has_chars {
                        word_start = byte_idx;
                        word_has_chars = true;
                    }
                    word_end = ch_end;
                    word_w += char_width;
                }
            }
        } else {
            let mut byte_idx: usize = 0;
            let bytes: &[u8] = raw_line.as_bytes();
            while byte_idx < bytes.len() {
                let (ch_end, char_width, is_space, wide): (usize, f32, bool, bool) =
                    Self::next_cluster_metrics(
                        raw_line,
                        bytes,
                        byte_idx,
                        metrics,
                        style,
                        native_ascii,
                    );
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.4 + word_w > limit {
                        Self::flush_wrapped_line_visit(
                            raw_line,
                            space_w,
                            &mut cur_state,
                            true,
                            visit,
                        );
                    }
                    if word_has_chars {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        if cur_state.4 + char_width <= limit {
                            Self::append_wrapped_segment(
                                raw_line,
                                &mut cur_state,
                                (byte_idx, ch_end, char_width),
                                true,
                            );
                        } else {
                            cur_state.6 = true;
                        }
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_end = ch_end;
                        word_w += char_width;
                    } else {
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            false,
                        );
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.4 + word_w > limit {
                            Self::flush_wrapped_line_visit(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                true,
                                visit,
                            );
                        }
                        Self::append_wrapped_segment(
                            raw_line,
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.4 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::peek_kinsoku_tail_width(
                                    raw_line,
                                    bytes,
                                    ch_end,
                                    cur_no_end,
                                    metrics,
                                    style,
                                    native_ascii,
                                );
                                cur_state.4 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_line_visit(
                                raw_line,
                                space_w,
                                &mut cur_state,
                                false,
                                visit,
                            );
                        }
                    }
                    Self::append_wrapped_segment(
                        raw_line,
                        &mut cur_state,
                        (byte_idx, ch_end, char_width),
                        false,
                    );
                } else {
                    if cur_state.0
                        && cur_state.4 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_line_visit(
                            raw_line,
                            space_w,
                            &mut cur_state,
                            true,
                            visit,
                        );
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        visit(&raw_line[word_start..word_end]);
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if !word_has_chars {
                        word_start = byte_idx;
                        word_has_chars = true;
                    }
                    word_end = ch_end;
                    word_w += char_width;
                }
                byte_idx = ch_end;
            }
        }
        if word_has_chars {
            if cur_state.0 && cur_state.4 + word_w > limit {
                Self::flush_wrapped_line_visit(raw_line, space_w, &mut cur_state, true, visit);
            }
            Self::append_wrapped_segment(
                raw_line,
                &mut cur_state,
                (word_start, word_end, word_w),
                false,
            );
        }
        Self::flush_wrapped_line_visit(raw_line, space_w, &mut cur_state, true, visit);
    }

    /// Formats one unwrapped line with optional ellipsis truncation and passes it directly to `visit`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single newline-free line slice.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum width constraint.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `&mut CallbackFn` - Line visitor receiving the formatted line slice.
    fn visit_unwrapped_line<CallbackFn>(
        raw_line: &str,
        style: TextStyle,
        max_width: Option<f32>,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        native_ascii: Option<&[f32; 128]>,
        visit: &mut CallbackFn,
    ) where
        CallbackFn: FnMut(&str),
    {
        let (width, char_count): (f32, usize) =
            Self::measure_raw_line_width(raw_line, metrics, style, native_ascii);
        if style.get_overflow() == TextOverflow::Ellipsis
            && let Some(limit) = max_width
            && width > limit + 0.5
            && limit > 0.0
            && char_count > 2
        {
            let (is_mono, font_size, bold_factor, letter_spacing, mono_w, _, _, _): (
                bool,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            ) = metrics;
            let dot_w: f32 = Self::ascii_advance(
                ASCII_DOT_BYTE,
                is_mono,
                font_size,
                bold_factor,
                letter_spacing,
                mono_w,
                native_ascii,
            );
            let ellipsis_w: f32 = dot_w * 3.0;
            if width <= ellipsis_w + 1.0 {
                visit(raw_line);
            } else {
                let target_w: f32 = (limit - ellipsis_w).max(0.0);
                let mut acc: f32 = 0.0;
                let mut cut_bytes: usize = 0;
                let mut byte_idx: usize = 0;
                let bytes: &[u8] = raw_line.as_bytes();
                while byte_idx < bytes.len() {
                    let (next_idx, char_width, _, _): (usize, f32, bool, bool) =
                        Self::next_cluster_metrics(
                            raw_line,
                            bytes,
                            byte_idx,
                            metrics,
                            style,
                            native_ascii,
                        );
                    if acc + char_width > target_w {
                        break;
                    }
                    acc += char_width;
                    cut_bytes = next_idx;
                    byte_idx = next_idx;
                }
                let mut truncated: String = String::with_capacity(cut_bytes + 3);
                truncated.push_str(&raw_line[..cut_bytes]);
                truncated.push_str("...");
                visit(&truncated);
            }
        } else {
            visit(raw_line);
        }
    }

    /// Streams every wrapped line of `text` to `visit` with zero heap allocations in the common path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Measurer reference.
    /// - `&str` - Input UTF-8 string.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum available width constraint.
    /// - `CallbackFn` - Line visitor receiving each wrapped line slice identical to `measure()`.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective `line_height_px` for `style`.
    pub(crate) fn for_each_wrapped_line<CallbackFn>(
        &self,
        text: &str,
        style: TextStyle,
        max_width: Option<f32>,
        mut visit: CallbackFn,
    ) -> f32
    where
        CallbackFn: FnMut(&str),
    {
        let line_height_px: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
        if text.is_empty() {
            return line_height_px;
        }
        let metrics: (bool, f32, f32, f32, f32, f32, f32, f32) = Self::style_metrics(style);
        let wrap_limit: Option<f32> = match style.get_overflow() {
            TextOverflow::Wrap => max_width.filter(|width_val: &f32| *width_val > 0.0),
            TextOverflow::Clip | TextOverflow::Ellipsis => None,
        };
        let single_raw_line: bool = !text.as_bytes().contains(&b'\n');
        with_effective_ascii_advances(style, text.is_ascii(), |native_ref: Option<&[f32; 128]>| {
            if single_raw_line && wrap_limit.is_none() {
                Self::visit_unwrapped_line(text, style, max_width, metrics, native_ref, &mut visit);
                return;
            }
            if let Some(raw_limit) = wrap_limit {
                let limit: f32 = raw_limit.max(1.0) + WRAP_WIDTH_EPSILON;
                if single_raw_line {
                    Self::wrap_raw_line_visit(text, limit, metrics, style, native_ref, &mut visit);
                } else {
                    for raw_line in text.split('\n') {
                        Self::wrap_raw_line_visit(
                            raw_line, limit, metrics, style, native_ref, &mut visit,
                        );
                    }
                }
            } else {
                for raw_line in text.split('\n') {
                    Self::visit_unwrapped_line(
                        raw_line, style, max_width, metrics, native_ref, &mut visit,
                    );
                }
            }
        });
        line_height_px
    }

    /// Flushes the active byte span state into `out_spans` with zero `String` heap allocations.
    ///
    /// # Arguments
    ///
    /// - `usize` - Starting UTF-8 byte offset of `raw_line` within the full source text.
    /// - `f32` - Space character advance width.
    /// - `&mut (bool, usize, usize, f32, usize)` - Active `(cur_has_chars, cur_start, cur_end, cur_w, trailing_spaces)` span state.
    /// - `&mut Vec<TextLineSpan>` - Reusable output span vector.
    /// - `bool` - Whether trailing spaces should be stripped from the emitted span and width.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    fn flush_wrapped_span(
        base_offset: usize,
        space_w: f32,
        state: &mut (bool, usize, usize, f32, usize),
        out_spans: &mut Vec<TextLineSpan>,
        trim_spaces: bool,
    ) {
        let trim_count: usize = if trim_spaces { state.4 } else { 0 };
        for _ in 0..trim_count {
            state.3 = (state.3 - space_w).max(0.0);
        }
        if state.0 {
            let trimmed_end: usize = state.2.saturating_sub(trim_count);
            out_spans.push(TextLineSpan::new(
                (base_offset + state.1) as u32,
                (base_offset + trimmed_end) as u32,
                state.3,
            ));
        } else {
            out_spans.push(TextLineSpan::new(
                base_offset as u32,
                base_offset as u32,
                state.3,
            ));
        }
        state.0 = false;
        state.1 = 0;
        state.2 = 0;
        state.3 = 0.0;
        state.4 = 0;
    }

    /// Appends a contiguous byte segment onto the active span state without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&mut (bool, usize, usize, f32, usize)` - Active `(cur_has_chars, cur_start, cur_end, cur_w, trailing_spaces)` span state.
    /// - `(usize, usize, f32)` - Segment `(seg_start, seg_end, seg_w)` relative to `raw_line`.
    /// - `bool` - Whether this segment is a single ASCII space.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    fn append_wrapped_span(
        state: &mut (bool, usize, usize, f32, usize),
        segment: (usize, usize, f32),
        is_space: bool,
    ) {
        let (seg_start, seg_end, seg_w): (usize, usize, f32) = segment;
        if !state.0 {
            state.0 = true;
            state.1 = seg_start;
            state.2 = seg_end;
            state.3 = seg_w;
            state.4 = usize::from(is_space);
        } else {
            state.2 = seg_end;
            state.3 += seg_w;
            state.4 = if is_space { state.4 + 1 } else { 0 };
        }
    }

    /// Wraps one newline-free line into `out_spans` with zero `String` allocations using a hoisted ASCII LUT and whole-run BiDi/complex shaping.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single newline-free line slice.
    /// - `usize` - Starting UTF-8 byte offset of `raw_line` within the full source text.
    /// - `f32` - Effective wrap width limit including `WRAP_WIDTH_EPSILON`.
    /// - `(bool, f32, f32, f32, f32, f32, f32, f32)` - Precomputed style metrics tuple.
    /// - `TextStyle` - Active typography style.
    /// - `Option<&[f32; 128]>` - Optional cached native ASCII logical advance table.
    /// - `&mut Vec<TextLineSpan>` - Reusable output span vector.
    fn wrap_raw_line_spans_into(
        raw_line: &str,
        base_offset: usize,
        limit: f32,
        metrics: (bool, f32, f32, f32, f32, f32, f32, f32),
        style: TextStyle,
        native_ascii: Option<&[f32; 128]>,
        out_spans: &mut Vec<TextLineSpan>,
    ) {
        let (_, _, _, _, _, _, _, det_space_w): (bool, f32, f32, f32, f32, f32, f32, f32) = metrics;
        let space_w: f32 =
            native_ascii.map_or(det_space_w, |table: &[f32; 128]| table[b' ' as usize]);
        let mut cur_state: (bool, usize, usize, f32, usize) = (false, 0, 0, 0.0, 0);
        let mut word_has_chars: bool = false;
        let mut word_start: usize = 0;
        let mut word_end: usize = 0;
        let mut word_w: f32 = 0.0;
        if raw_line.is_ascii() {
            Self::with_ascii_advance_table(metrics, native_ascii, |ascii_lut: &[f32; 128]| {
                for (byte_idx, &blue_val) in raw_line.as_bytes().iter().enumerate() {
                    let ch_w: f32 = ascii_lut[blue_val as usize];
                    let ch_end: usize = byte_idx + 1;
                    if blue_val == b' ' {
                        if cur_state.0 && cur_state.3 + word_w > limit {
                            Self::flush_wrapped_span(
                                base_offset,
                                space_w,
                                &mut cur_state,
                                out_spans,
                                true,
                            );
                        }
                        if word_has_chars {
                            Self::append_wrapped_span(
                                &mut cur_state,
                                (word_start, word_end, word_w),
                                false,
                            );
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if cur_state.0 && cur_state.3 + ch_w <= limit {
                            Self::append_wrapped_span(
                                &mut cur_state,
                                (byte_idx, ch_end, ch_w),
                                true,
                            );
                        }
                    } else {
                        if cur_state.0
                            && cur_state.3 + word_w + ch_w > limit
                            && word_w + ch_w > limit
                        {
                            Self::flush_wrapped_span(
                                base_offset,
                                space_w,
                                &mut cur_state,
                                out_spans,
                                true,
                            );
                        }
                        if word_has_chars && !cur_state.0 && word_w + ch_w > limit {
                            out_spans.push(TextLineSpan::new(
                                (base_offset + word_start) as u32,
                                (base_offset + word_end) as u32,
                                word_w,
                            ));
                            word_has_chars = false;
                            word_w = 0.0;
                        }
                        if !word_has_chars {
                            word_start = byte_idx;
                            word_has_chars = true;
                        }
                        word_end = ch_end;
                        word_w += ch_w;
                    }
                }
            });
        } else if text_has_bidi_or_complex(raw_line) {
            let shaped_clusters: Vec<(usize, usize, f32, bool, bool)> =
                Self::collect_shaped_complex_clusters(raw_line, style);
            for (idx, &(byte_idx, ch_end, char_width, is_space, wide)) in
                shaped_clusters.iter().enumerate()
            {
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.3 + word_w > limit {
                        Self::flush_wrapped_span(
                            base_offset,
                            space_w,
                            &mut cur_state,
                            out_spans,
                            true,
                        );
                    }
                    if word_has_chars {
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 && cur_state.3 + char_width <= limit {
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            true,
                        );
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_end = ch_end;
                        word_w += char_width;
                    } else {
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            false,
                        );
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.3 + word_w > limit {
                            Self::flush_wrapped_span(
                                base_offset,
                                space_w,
                                &mut cur_state,
                                out_spans,
                                true,
                            );
                        }
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.3 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::shaped_kinsoku_tail_width(
                                    raw_line,
                                    &shaped_clusters,
                                    idx + 1,
                                    cur_no_end,
                                );
                                cur_state.3 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_span(
                                base_offset,
                                space_w,
                                &mut cur_state,
                                out_spans,
                                false,
                            );
                        }
                    }
                    Self::append_wrapped_span(
                        &mut cur_state,
                        (byte_idx, ch_end, char_width),
                        false,
                    );
                } else {
                    if cur_state.0
                        && cur_state.3 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_span(
                            base_offset,
                            space_w,
                            &mut cur_state,
                            out_spans,
                            true,
                        );
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        out_spans.push(TextLineSpan::new(
                            (base_offset + word_start) as u32,
                            (base_offset + word_end) as u32,
                            word_w,
                        ));
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if !word_has_chars {
                        word_start = byte_idx;
                        word_has_chars = true;
                    }
                    word_end = ch_end;
                    word_w += char_width;
                }
            }
        } else {
            let mut byte_idx: usize = 0;
            let bytes: &[u8] = raw_line.as_bytes();
            while byte_idx < bytes.len() {
                let (ch_end, char_width, is_space, wide): (usize, f32, bool, bool) =
                    Self::next_cluster_metrics(
                        raw_line,
                        bytes,
                        byte_idx,
                        metrics,
                        style,
                        native_ascii,
                    );
                let kinsoku_no_start: bool =
                    Self::cluster_is_kinsoku_line_start(&raw_line[byte_idx..ch_end]);
                if is_space {
                    if cur_state.0 && cur_state.3 + word_w > limit {
                        Self::flush_wrapped_span(
                            base_offset,
                            space_w,
                            &mut cur_state,
                            out_spans,
                            true,
                        );
                    }
                    if word_has_chars {
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 && cur_state.3 + char_width <= limit {
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            true,
                        );
                    }
                } else if kinsoku_no_start {
                    if word_has_chars {
                        word_end = ch_end;
                        word_w += char_width;
                    } else {
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (byte_idx, ch_end, char_width),
                            false,
                        );
                    }
                } else if wide {
                    if word_has_chars {
                        if cur_state.0 && cur_state.3 + word_w > limit {
                            Self::flush_wrapped_span(
                                base_offset,
                                space_w,
                                &mut cur_state,
                                out_spans,
                                true,
                            );
                        }
                        Self::append_wrapped_span(
                            &mut cur_state,
                            (word_start, word_end, word_w),
                            false,
                        );
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if cur_state.0 {
                        let needs_flush: bool =
                            if metrics.3 >= 0.0 && cur_state.3 + char_width > limit {
                                true
                            } else {
                                let cur_no_end: bool =
                                    Self::cluster_is_kinsoku_line_end(&raw_line[byte_idx..ch_end]);
                                let tail_w: f32 = Self::peek_kinsoku_tail_width(
                                    raw_line,
                                    bytes,
                                    ch_end,
                                    cur_no_end,
                                    metrics,
                                    style,
                                    native_ascii,
                                );
                                cur_state.3 + char_width + tail_w > limit
                            };
                        if needs_flush {
                            Self::flush_wrapped_span(
                                base_offset,
                                space_w,
                                &mut cur_state,
                                out_spans,
                                false,
                            );
                        }
                    }
                    Self::append_wrapped_span(
                        &mut cur_state,
                        (byte_idx, ch_end, char_width),
                        false,
                    );
                } else {
                    if cur_state.0
                        && cur_state.3 + word_w + char_width > limit
                        && word_w + char_width > limit
                    {
                        Self::flush_wrapped_span(
                            base_offset,
                            space_w,
                            &mut cur_state,
                            out_spans,
                            true,
                        );
                    }
                    if word_has_chars && !cur_state.0 && word_w + char_width > limit {
                        out_spans.push(TextLineSpan::new(
                            (base_offset + word_start) as u32,
                            (base_offset + word_end) as u32,
                            word_w,
                        ));
                        word_has_chars = false;
                        word_w = 0.0;
                    }
                    if !word_has_chars {
                        word_start = byte_idx;
                        word_has_chars = true;
                    }
                    word_end = ch_end;
                    word_w += char_width;
                }
                byte_idx = ch_end;
            }
        }
        if word_has_chars {
            if cur_state.0 && cur_state.3 + word_w > limit {
                Self::flush_wrapped_span(base_offset, space_w, &mut cur_state, out_spans, true);
            }
            Self::append_wrapped_span(&mut cur_state, (word_start, word_end, word_w), false);
        }
        Self::flush_wrapped_span(base_offset, space_w, &mut cur_state, out_spans, true);
    }

    /// Wraps `text` into caller-owned `out_spans` as `(byte_start, byte_end, width)` slices referencing `text` directly with zero per-line `String` allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Measurer instance.
    /// - `&str` - Input UTF-8 string.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum available width constraint.
    /// - `&mut Vec<TextLineSpan>` - Reusable output buffer cleared and populated with wrapped line spans.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective `line_height_px` matching `measure()`.
    pub fn wrap_text_spans_into(
        &self,
        text: &str,
        style: TextStyle,
        max_width: Option<f32>,
        out_spans: &mut Vec<TextLineSpan>,
    ) -> f32 {
        out_spans.clear();
        let line_height_px: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
        if text.is_empty() {
            return line_height_px;
        }
        let metrics: (bool, f32, f32, f32, f32, f32, f32, f32) = Self::style_metrics(style);
        let wrap_limit: Option<f32> = match style.get_overflow() {
            TextOverflow::Wrap => max_width.filter(|width_val: &f32| *width_val > 0.0),
            TextOverflow::Clip | TextOverflow::Ellipsis => None,
        };
        let text_base_ptr: usize = text.as_ptr() as usize;
        with_effective_ascii_advances(style, text.is_ascii(), |native_ref: Option<&[f32; 128]>| {
            if let Some(raw_limit) = wrap_limit {
                let limit: f32 = raw_limit.max(1.0) + WRAP_WIDTH_EPSILON;
                for raw_line in text.split('\n') {
                    let line_off: usize =
                        (raw_line.as_ptr() as usize).saturating_sub(text_base_ptr);
                    Self::wrap_raw_line_spans_into(
                        raw_line, line_off, limit, metrics, style, native_ref, out_spans,
                    );
                }
            } else {
                for raw_line in text.split('\n') {
                    let line_off: usize =
                        (raw_line.as_ptr() as usize).saturating_sub(text_base_ptr);
                    let (width, char_count): (f32, usize) =
                        Self::measure_raw_line_width(raw_line, metrics, style, native_ref);
                    let final_w: f32 = Self::ellipsis_line_width(
                        raw_line, width, char_count, style, max_width, metrics, native_ref,
                    );
                    out_spans.push(TextLineSpan::new(
                        line_off as u32,
                        (line_off + raw_line.len()) as u32,
                        final_w,
                    ));
                }
            }
        });
        line_height_px
    }
}

/// Deterministic cross-platform `TextMeasurer` implementation.
impl TextMeasurer for DeterministicTextMeasurer {
    /// Measures and lays out `text` identically on every operating system and rendering backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Measurer instance.
    /// - `&str` - Input UTF-8 string.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum available width.
    ///
    /// # Returns
    ///
    /// - `TextLayoutResult` - Measured lines and bounding box.
    fn measure(&self, text: &str, style: TextStyle, max_width: Option<f32>) -> TextLayoutResult {
        let line_height_px: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
        if text.is_empty() {
            return TextLayoutResult::new(
                Vec::new(),
                Size::new(0.0, line_height_px),
                line_height_px,
            );
        }
        let metrics: (bool, f32, f32, f32, f32, f32, f32, f32) = Self::style_metrics(style);
        let wrap_limit: Option<f32> = match style.get_overflow() {
            TextOverflow::Wrap => max_width.filter(|width_val: &f32| *width_val > 0.0),
            TextOverflow::Clip | TextOverflow::Ellipsis => None,
        };
        let single_raw_line: bool = !text.as_bytes().contains(&b'\n');
        with_effective_ascii_advances(style, text.is_ascii(), |native_ref: Option<&[f32; 128]>| {
            if single_raw_line && wrap_limit.is_none() {
                let mut lines: Vec<TextLine> = Vec::with_capacity(1);
                Self::push_unwrapped_line(text, style, max_width, metrics, native_ref, &mut lines);
                let line_w: f32 = lines[0].get_width();
                return TextLayoutResult::new(
                    lines,
                    Size::new(line_w, line_height_px),
                    line_height_px,
                );
            }
            let mut lines: Vec<TextLine> = Vec::with_capacity(if single_raw_line { 1 } else { 4 });
            if let Some(raw_limit) = wrap_limit {
                let limit: f32 = raw_limit.max(1.0) + WRAP_WIDTH_EPSILON;
                if single_raw_line {
                    Self::wrap_raw_line_into(text, limit, metrics, style, native_ref, &mut lines);
                } else {
                    for raw_line in text.split('\n') {
                        Self::wrap_raw_line_into(
                            raw_line, limit, metrics, style, native_ref, &mut lines,
                        );
                    }
                }
            } else {
                for raw_line in text.split('\n') {
                    Self::push_unwrapped_line(
                        raw_line, style, max_width, metrics, native_ref, &mut lines,
                    );
                }
            }
            let max_line_w: f32 = lines.iter().fold(0.0_f32, |acc: f32, line: &TextLine| {
                acc.max(line.get_width())
            });
            let total_h: f32 = (lines.len().max(1) as f32) * line_height_px;
            TextLayoutResult::new(lines, Size::new(max_line_w, total_h), line_height_px)
        })
    }

    /// Measures only the aggregate bounding box of `text` under `style` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Measurer instance.
    /// - `&str` - Input UTF-8 string.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum available width.
    ///
    /// # Returns
    ///
    /// - `Size` - Exact aggregate bounding box matching `measure(text, style, max_width).get_size()`.
    fn measure_size(&self, text: &str, style: TextStyle, max_width: Option<f32>) -> Size {
        let line_height_px: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
        if text.is_empty() {
            return Size::new(0.0, line_height_px);
        }
        let metrics: (bool, f32, f32, f32, f32, f32, f32, f32) = Self::style_metrics(style);
        let wrap_limit: Option<f32> = match style.get_overflow() {
            TextOverflow::Wrap => max_width.filter(|width_val: &f32| *width_val > 0.0),
            TextOverflow::Clip | TextOverflow::Ellipsis => None,
        };
        let single_raw_line: bool = !text.as_bytes().contains(&b'\n');
        with_effective_ascii_advances(style, text.is_ascii(), |native_ref: Option<&[f32; 128]>| {
            if single_raw_line && wrap_limit.is_none() {
                let (width, char_count): (f32, usize) =
                    Self::measure_raw_line_width(text, metrics, style, native_ref);
                let final_w: f32 = Self::ellipsis_line_width(
                    text, width, char_count, style, max_width, metrics, native_ref,
                );
                return Size::new(final_w, line_height_px);
            }
            let mut line_count: usize = 0;
            let mut max_line_w: f32 = 0.0;
            if let Some(raw_limit) = wrap_limit {
                let limit: f32 = raw_limit.max(1.0) + WRAP_WIDTH_EPSILON;
                if single_raw_line {
                    Self::measure_wrapped_line_size(
                        text,
                        limit,
                        metrics,
                        style,
                        native_ref,
                        &mut line_count,
                        &mut max_line_w,
                    );
                } else {
                    for raw_line in text.split('\n') {
                        Self::measure_wrapped_line_size(
                            raw_line,
                            limit,
                            metrics,
                            style,
                            native_ref,
                            &mut line_count,
                            &mut max_line_w,
                        );
                    }
                }
            } else {
                for raw_line in text.split('\n') {
                    let (width, char_count): (f32, usize) =
                        Self::measure_raw_line_width(raw_line, metrics, style, native_ref);
                    let final_w: f32 = Self::ellipsis_line_width(
                        raw_line, width, char_count, style, max_width, metrics, native_ref,
                    );
                    if final_w > max_line_w {
                        max_line_w = final_w;
                    }
                    line_count += 1;
                }
            }
            let total_h: f32 = (line_count.max(1) as f32) * line_height_px;
            Size::new(max_line_w, total_h)
        })
    }
}
