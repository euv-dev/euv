use super::*;

/// Resolves the UAX #9 `Bidi_Class` tag for `ch` using the O(1) ASCII LUT and sorted non-ASCII range table.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to classify.
///
/// # Returns
///
/// - `u8` - UAX #9 `BIDI_*` class constant (`BIDI_L` by default).
#[must_use]
pub(crate) fn bidi_class(ch: char) -> u8 {
    let cp: u32 = ch as u32;
    if cp < 128 {
        return BIDI_ASCII_CLASS[cp as usize];
    }
    let mut lo: usize = 0;
    let mut hi: usize = BIDI_CLASS_RANGES.len();
    while lo < hi {
        let mid: usize = lo + ((hi - lo) >> 1);
        let (start, end, cls): (u32, u32, u8) = BIDI_CLASS_RANGES[mid];
        if cp < start {
            hi = mid;
        } else if cp > end {
            lo = mid + 1;
        } else {
            return cls;
        }
    }
    BIDI_L
}

/// Returns the UAX #9 L4 `Bidi_Mirrored` counterpart of `ch` when rendering an RTL run, or `ch` unchanged.
///
/// # Arguments
///
/// - `char` - Source Unicode scalar value.
///
/// # Returns
///
/// - `char` - Mirrored glyph scalar value for RTL display, or `ch` when non-mirrored.
#[must_use]
pub(crate) fn bidi_mirror_char(ch: char) -> char {
    let cp: u32 = ch as u32;
    let mut lo: usize = 0;
    let mut hi: usize = BIDI_MIRRORED_PAIRS.len();
    while lo < hi {
        let mid: usize = lo + ((hi - lo) >> 1);
        let (key, val): (u32, u32) = BIDI_MIRRORED_PAIRS[mid];
        if cp < key {
            hi = mid;
        } else if cp > key {
            lo = mid + 1;
        } else {
            return char::from_u32(val).unwrap_or(ch);
        }
    }
    ch
}

/// Looks up the canonicalized UAX #9 `Bidi_Paired_Bracket` partner and open/close direction for `ch`.
///
/// # Arguments
///
/// - `char` - Candidate bracket scalar value.
///
/// # Returns
///
/// - `Option<(u32, bool)>` - `(canonical_partner_cp, is_open)` when `ch` is a paired bracket.
#[must_use]
fn bidi_paired_bracket(ch: char) -> Option<(u32, bool)> {
    let raw: u32 = ch as u32;
    let cp: u32 = match raw {
        0x2329 => 0x3008,
        0x232A => 0x3009,
        _ => raw,
    };
    let mut lo: usize = 0;
    let mut hi: usize = BIDI_PAIRED_BRACKETS.len();
    while lo < hi {
        let mid: usize = lo + ((hi - lo) >> 1);
        let (key, partner, is_open): (u32, u32, bool) = BIDI_PAIRED_BRACKETS[mid];
        if cp < key {
            hi = mid;
        } else if cp > key {
            lo = mid + 1;
        } else {
            return Some((partner, is_open));
        }
    }
    None
}

/// Returns `true` when `text` contains any RTL, BiDi format control, or complex shaping script (Arabic, Hebrew, Syriac, Thaana, NKo, Indic, Thai, Lao, Tibetan, Myanmar, Khmer) requiring BiDi reordering or whole-run shaping.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text slice.
///
/// # Returns
///
/// - `bool` - `false` in O(N) for pure ASCII, Latin, CJK, and LTR emoji runs (zero heap allocations).
#[must_use]
pub(crate) fn text_has_bidi_or_complex(text: &str) -> bool {
    if text.is_ascii() {
        return false;
    }
    for ch in text.chars() {
        let cp: u32 = ch as u32;
        if matches!(
            cp,
            0x0590..=0x109F
                | 0x1780..=0x17FF
                | 0x200E..=0x200F
                | 0x202A..=0x202E
                | 0x2066..=0x2069
                | 0xFB1D..=0xFDFF
                | 0xFE70..=0xFEFC
                | 0x10800..=0x10FFF
                | 0x1E800..=0x1EEFF
        ) {
            return true;
        }
    }
    false
}

/// Resolves UAX #9 P2/P3 (or X5c `FSI`) first-strong direction across `orig[start..]`, skipping nested isolate pairs.
///
/// # Arguments
///
/// - `&[u8]` - Original per-character `Bidi_Class` slice.
/// - `usize` - Starting character index.
/// - `bool` - When `true`, terminates at an unmatched `BIDI_PDI` (used by `FSI`).
///
/// # Returns
///
/// - `bool` - `true` when the first strong character is `R` or `AL`, otherwise `false`.
#[must_use]
fn bidi_first_strong_rtl(orig: &[u8], start: usize, stop_at_pdi: bool) -> bool {
    let mut iso_depth: usize = 0;
    for &cls in orig.iter().skip(start) {
        match cls {
            BIDI_LRI | BIDI_RLI | BIDI_FSI => iso_depth += 1,
            BIDI_PDI => {
                if iso_depth == 0 {
                    if stop_at_pdi {
                        return false;
                    }
                } else {
                    iso_depth -= 1;
                }
            }
            BIDI_L if iso_depth == 0 => return false,
            BIDI_R | BIDI_AL if iso_depth == 0 => return true,
            _ => {}
        }
    }
    false
}

/// Evaluates UAX #9 rules X1 through X9 over `orig` starting from `para_level`.
///
/// # Arguments
///
/// - `&[u8]` - Original per-character `Bidi_Class` tags.
/// - `u8` - Paragraph embedding level (`0` for LTR, `1` for RTL).
///
/// # Returns
///
/// - `(Vec<u8>, Vec<u8>, Vec<bool>)` - Tuple `(levels, working_types, x9_removed)`.
#[must_use]
fn bidi_resolve_x1_x8(orig: &[u8], para_level: u8) -> (Vec<u8>, Vec<u8>, Vec<bool>) {
    let n: usize = orig.len();
    let mut levels: Vec<u8> = vec![para_level; n];
    let mut types: Vec<u8> = orig.to_vec();
    let mut removed: Vec<bool> = vec![false; n];
    let mut stack: Vec<(u8, u8, bool)> = Vec::with_capacity(16);
    stack.push((para_level, BIDI_ON, false));
    let mut overflow_iso: usize = 0;
    let mut overflow_emb: usize = 0;
    let mut valid_iso: usize = 0;
    for (i, &cls) in orig.iter().enumerate() {
        let top: (u8, u8, bool) = stack
            .last()
            .copied()
            .unwrap_or((para_level, BIDI_ON, false));
        match cls {
            BIDI_RLE | BIDI_LRE | BIDI_RLO | BIDI_LRO => {
                removed[i] = true;
                levels[i] = top.0;
                let next_lvl: u8 = if cls == BIDI_RLE || cls == BIDI_RLO {
                    (top.0 + 1) | 1
                } else {
                    (top.0 + 2) & !1
                };
                if next_lvl <= BIDI_MAX_DEPTH && overflow_iso == 0 && overflow_emb == 0 {
                    let ov: u8 = match cls {
                        BIDI_LRO => BIDI_L,
                        BIDI_RLO => BIDI_R,
                        _ => BIDI_ON,
                    };
                    stack.push((next_lvl, ov, false));
                } else if overflow_iso == 0 {
                    overflow_emb += 1;
                }
            }
            BIDI_RLI | BIDI_LRI | BIDI_FSI => {
                levels[i] = top.0;
                if top.1 != BIDI_ON {
                    types[i] = top.1;
                }
                let is_rli: bool = cls == BIDI_RLI
                    || (cls == BIDI_FSI && bidi_first_strong_rtl(orig, i + 1, true));
                let next_lvl: u8 = if is_rli {
                    (top.0 + 1) | 1
                } else {
                    (top.0 + 2) & !1
                };
                if next_lvl <= BIDI_MAX_DEPTH && overflow_iso == 0 && overflow_emb == 0 {
                    valid_iso += 1;
                    stack.push((next_lvl, BIDI_ON, true));
                } else {
                    overflow_iso += 1;
                }
            }
            BIDI_PDI => {
                if overflow_iso > 0 {
                    overflow_iso -= 1;
                } else if valid_iso > 0 {
                    overflow_emb = 0;
                    while stack.len() > 1
                        && !stack
                            .last()
                            .copied()
                            .unwrap_or((para_level, BIDI_ON, false))
                            .2
                    {
                        let _: Option<(u8, u8, bool)> = stack.pop();
                    }
                    if stack.len() > 1 {
                        let _: Option<(u8, u8, bool)> = stack.pop();
                    }
                    valid_iso -= 1;
                }
                let cur: (u8, u8, bool) = stack
                    .last()
                    .copied()
                    .unwrap_or((para_level, BIDI_ON, false));
                levels[i] = cur.0;
                if cur.1 != BIDI_ON {
                    types[i] = cur.1;
                }
            }
            BIDI_PDF => {
                removed[i] = true;
                levels[i] = top.0;
                if overflow_iso == 0 {
                    if overflow_emb > 0 {
                        overflow_emb -= 1;
                    } else if !top.2 && stack.len() > 1 {
                        let _: Option<(u8, u8, bool)> = stack.pop();
                    }
                }
            }
            BIDI_B => levels[i] = para_level,
            BIDI_BN => {
                removed[i] = true;
                levels[i] = top.0;
            }
            _ => {
                levels[i] = top.0;
                if top.1 != BIDI_ON {
                    types[i] = top.1;
                }
            }
        }
    }
    (levels, types, removed)
}

/// Returns `true` when `cls` is one of the UAX #9 isolate initiators (`LRI`, `RLI`, `FSI`).
///
/// # Arguments
///
/// - `u8` - UAX #9 `BIDI_*` class constant.
///
/// # Returns
///
/// - `bool` - `true` for `BIDI_LRI`, `BIDI_RLI`, or `BIDI_FSI`.
#[inline]
#[must_use]
fn bidi_is_isolate_init(cls: u8) -> bool {
    cls == BIDI_LRI || cls == BIDI_RLI || cls == BIDI_FSI
}

/// Returns `true` when `cls` is a UAX #9 neutral or isolate class (`B`, `S`, `WS`, `ON`, `LRI`, `RLI`, `FSI`, `PDI`).
///
/// # Arguments
///
/// - `u8` - UAX #9 `BIDI_*` class constant.
///
/// # Returns
///
/// - `bool` - `true` when `cls` belongs to the `NI` class set.
#[inline]
#[must_use]
fn bidi_is_ni(cls: u8) -> bool {
    cls == BIDI_B
        || cls == BIDI_S
        || cls == BIDI_WS
        || cls == BIDI_ON
        || cls == BIDI_PDI
        || bidi_is_isolate_init(cls)
}

/// Constructs UAX #9 BD13/X10 isolating run sequences with resolved `(sos, eos)` boundary directions.
///
/// # Arguments
///
/// - `&[u8]` - Original per-character `Bidi_Class` tags.
/// - `&[u8]` - Embedding levels produced by X1–X8.
/// - `&[bool]` - X9 removal flags.
/// - `u8` - Paragraph embedding level.
///
/// # Returns
///
/// - `Vec<(Vec<usize>, u8, u8, u8)>` - List of `(char_indices, level, sos, eos)` sequences.
#[must_use]
fn bidi_build_isolating_run_sequences(
    orig: &[u8],
    levels: &[u8],
    removed: &[bool],
    para_level: u8,
) -> Vec<(Vec<usize>, u8, u8, u8)> {
    let mut level_runs: Vec<(Vec<usize>, u8)> = Vec::new();
    for (i, &is_rem) in removed.iter().enumerate() {
        if is_rem {
            continue;
        }
        let lvl: u8 = levels[i];
        if let Some(last) = level_runs.last_mut()
            && last.1 == lvl
        {
            last.0.push(i);
        } else {
            level_runs.push((vec![i], lvl));
        }
    }
    let run_count: usize = level_runs.len();
    let mut next_run: Vec<Option<usize>> = vec![None; run_count];
    let mut has_prev: Vec<bool> = vec![false; run_count];
    for r in 0..run_count {
        let end_idx: usize = level_runs[r].0.last().copied().unwrap_or(0);
        if bidi_is_isolate_init(orig[end_idx]) {
            let target_lvl: u8 = level_runs[r].1;
            let mut depth: usize = 1;
            for q in (r + 1)..run_count {
                let first_idx: usize = level_runs[q].0[0];
                let last_idx: usize = level_runs[q].0.last().copied().unwrap_or(first_idx);
                if orig[first_idx] == BIDI_PDI && level_runs[q].1 == target_lvl {
                    depth -= 1;
                    if depth == 0 {
                        next_run[r] = Some(q);
                        has_prev[q] = true;
                        break;
                    }
                }
                if bidi_is_isolate_init(orig[last_idx]) && level_runs[q].1 == target_lvl {
                    depth += 1;
                }
            }
        }
    }
    let mut sequences: Vec<(Vec<usize>, u8, u8, u8)> = Vec::new();
    for r in 0..run_count {
        if has_prev[r] {
            continue;
        }
        let seq_lvl: u8 = level_runs[r].1;
        let first_run: usize = r;
        let mut last_run: usize = r;
        let mut indices: Vec<usize> = Vec::new();
        let mut cur_opt: Option<usize> = Some(r);
        while let Some(cur) = cur_opt {
            indices.extend_from_slice(level_runs[cur].0.as_slice());
            last_run = cur;
            cur_opt = next_run[cur];
        }
        let prev_lvl: u8 = if first_run > 0 {
            level_runs[first_run - 1].1
        } else {
            para_level
        };
        let end_char: usize = indices.last().copied().unwrap_or(0);
        let next_lvl: u8 = if bidi_is_isolate_init(orig[end_char]) || last_run + 1 >= run_count {
            para_level
        } else {
            level_runs[last_run + 1].1
        };
        let sos: u8 = if (seq_lvl.max(prev_lvl) & 1) == 1 {
            BIDI_R
        } else {
            BIDI_L
        };
        let eos: u8 = if (seq_lvl.max(next_lvl) & 1) == 1 {
            BIDI_R
        } else {
            BIDI_L
        };
        sequences.push((indices, seq_lvl, sos, eos));
    }
    sequences
}

/// Evaluates UAX #9 weak (W1–W7) and neutral (N0–N2) type resolution in-place for one isolating run sequence.
///
/// # Arguments
///
/// - `&[char]` - Source paragraph Unicode scalar values.
/// - `&[u8]` - Original `Bidi_Class` tags before X1–X8 overrides.
/// - `&mut [u8]` - Working `Bidi_Class` tags updated in-place.
/// - `&[usize]` - Ordered character indices belonging to this isolating run sequence.
/// - `(u8, u8, u8)` - Tuple `(level, sos, eos)`.
fn bidi_resolve_weak_and_neutral(
    chars: &[char],
    orig: &[u8],
    types: &mut [u8],
    seq: &[usize],
    meta: (u8, u8, u8),
) {
    let (level, sos, eos): (u8, u8, u8) = meta;
    let emb_dir: u8 = if (level & 1) == 1 { BIDI_R } else { BIDI_L };
    let seq_len: usize = seq.len();
    let mut prev_t: u8 = sos;
    for &idx in seq.iter() {
        if types[idx] == BIDI_NSM {
            types[idx] = if prev_t == BIDI_PDI || bidi_is_isolate_init(prev_t) {
                BIDI_ON
            } else {
                prev_t
            };
        }
        prev_t = types[idx];
    }
    let mut last_strong: u8 = sos;
    for &idx in seq.iter() {
        match types[idx] {
            BIDI_L | BIDI_R => last_strong = types[idx],
            BIDI_AL => {
                last_strong = BIDI_AL;
                types[idx] = BIDI_R;
            }
            BIDI_EN if last_strong == BIDI_AL => types[idx] = BIDI_AN,
            _ => {}
        }
    }
    for k in 1..seq_len.saturating_sub(1) {
        let cur: u8 = types[seq[k]];
        let prev_c: u8 = types[seq[k - 1]];
        let next_c: u8 = types[seq[k + 1]];
        if cur == BIDI_ES && prev_c == BIDI_EN && next_c == BIDI_EN {
            types[seq[k]] = BIDI_EN;
        } else if cur == BIDI_CS && prev_c == next_c && (prev_c == BIDI_EN || prev_c == BIDI_AN) {
            types[seq[k]] = prev_c;
        }
    }
    let mut k: usize = 0;
    while k < seq_len {
        if types[seq[k]] == BIDI_ET {
            let start: usize = k;
            while k < seq_len && types[seq[k]] == BIDI_ET {
                k += 1;
            }
            let left_en: bool = start > 0 && types[seq[start - 1]] == BIDI_EN;
            let right_en: bool = k < seq_len && types[seq[k]] == BIDI_EN;
            if left_en || right_en {
                for &idx in seq[start..k].iter() {
                    types[idx] = BIDI_EN;
                }
            }
        } else {
            k += 1;
        }
    }
    for &idx in seq.iter() {
        if types[idx] == BIDI_ES || types[idx] == BIDI_ET || types[idx] == BIDI_CS {
            types[idx] = BIDI_ON;
        }
    }
    let mut w7_strong: u8 = sos;
    for &idx in seq.iter() {
        match types[idx] {
            BIDI_L | BIDI_R => w7_strong = types[idx],
            BIDI_EN if w7_strong == BIDI_L => types[idx] = BIDI_L,
            _ => {}
        }
    }
    let mut open_stack: Vec<(usize, u32)> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (pos, &idx) in seq.iter().enumerate() {
        if types[idx] != BIDI_ON {
            continue;
        }
        let Some((partner, is_open)) = bidi_paired_bracket(chars[idx]) else {
            continue;
        };
        if is_open {
            if open_stack.len() >= BIDI_MAX_BRACKET_STACK {
                break;
            }
            open_stack.push((pos, partner));
        } else {
            let raw_cp: u32 = chars[idx] as u32;
            let norm_cp: u32 = if raw_cp == 0x232A { 0x3009 } else { raw_cp };
            let mut found: Option<usize> = None;
            for s_idx in (0..open_stack.len()).rev() {
                if open_stack[s_idx].1 == norm_cp {
                    found = Some(s_idx);
                    break;
                }
            }
            if let Some(s_idx) = found {
                pairs.push((open_stack[s_idx].0, pos));
                open_stack.truncate(s_idx);
            }
        }
    }
    pairs.sort_unstable_by_key(|&(open_pos, _): &(usize, usize)| open_pos);
    for (open_pos, close_pos) in pairs.into_iter() {
        let mut has_emb: bool = false;
        let mut has_opp: bool = false;
        for &inner_idx in seq[(open_pos + 1)..close_pos].iter() {
            let s_dir: Option<u8> = match types[inner_idx] {
                BIDI_L => Some(BIDI_L),
                BIDI_R | BIDI_EN | BIDI_AN => Some(BIDI_R),
                _ => None,
            };
            if let Some(d) = s_dir {
                if d == emb_dir {
                    has_emb = true;
                } else {
                    has_opp = true;
                }
            }
        }
        let resolved: Option<u8> = if has_emb {
            Some(emb_dir)
        } else if has_opp {
            let mut ctx_dir: u8 = sos;
            for &prev_idx in seq[..open_pos].iter().rev() {
                match types[prev_idx] {
                    BIDI_L => {
                        ctx_dir = BIDI_L;
                        break;
                    }
                    BIDI_R | BIDI_EN | BIDI_AN => {
                        ctx_dir = BIDI_R;
                        break;
                    }
                    _ => {}
                }
            }
            Some(ctx_dir)
        } else {
            None
        };
        if let Some(dir) = resolved {
            for anchor in [open_pos, close_pos] {
                types[seq[anchor]] = dir;
                let mut m: usize = anchor + 1;
                while m < seq_len && orig[seq[m]] == BIDI_NSM {
                    types[seq[m]] = dir;
                    m += 1;
                }
            }
        }
    }
    let mut ni_pos: usize = 0;
    while ni_pos < seq_len {
        if !bidi_is_ni(types[seq[ni_pos]]) {
            ni_pos += 1;
            continue;
        }
        let start: usize = ni_pos;
        while ni_pos < seq_len && bidi_is_ni(types[seq[ni_pos]]) {
            ni_pos += 1;
        }
        let left_dir: u8 = if start == 0 {
            sos
        } else if types[seq[start - 1]] == BIDI_L {
            BIDI_L
        } else {
            BIDI_R
        };
        let right_dir: u8 = if ni_pos == seq_len {
            eos
        } else if types[seq[ni_pos]] == BIDI_L {
            BIDI_L
        } else {
            BIDI_R
        };
        let assign: u8 = if left_dir == right_dir {
            left_dir
        } else {
            emb_dir
        };
        for &idx in seq[start..ni_pos].iter() {
            types[idx] = assign;
        }
    }
}

/// Computes a 64-bit FNV-1a lookup hash for `(text, base_rtl)` in the thread-local BiDi level cache.
///
/// # Arguments
///
/// - `&str` - Non-ASCII UTF-8 source slice.
/// - `Option<bool>` - Explicit base direction tag.
///
/// # Returns
///
/// - `u64` - 64-bit hash key for direct-mapped slot lookup.
#[must_use]
fn hash_bidi_level_key(text: &str, base_rtl: Option<bool>) -> u64 {
    let mut hash: u64 = SHAPING_FNV_OFFSET_A;
    let dir_tag: u8 = match base_rtl {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    };
    hash ^= u64::from(dir_tag);
    hash = hash.wrapping_mul(SHAPING_FNV_PRIME);
    for &byte in text.as_bytes().iter() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(SHAPING_FNV_PRIME);
    }
    hash
}

/// Returns cumulative `(hits, misses)` counters for the current thread's BiDi level cache.
///
/// # Returns
///
/// - `(u64, u64)` - Cumulative `(hits, misses)` counts on this thread.
#[cfg(test)]
#[must_use]
pub(crate) fn bidi_level_cache_stats() -> (u64, u64) {
    BIDI_LEVEL_CACHE.with(|cell: &RefCell<BidiLevelCache>| -> (u64, u64) {
        let cache: Ref<'_, BidiLevelCache> = cell.borrow();
        (cache.hits, cache.misses)
    })
}

/// Clears the current thread's BiDi level cache and resets its hit/miss counters.
#[cfg(test)]
pub(crate) fn clear_bidi_level_cache() {
    BIDI_LEVEL_CACHE.with(|cell: &RefCell<BidiLevelCache>| {
        let mut cache: RefMut<'_, BidiLevelCache> = cell.borrow_mut();
        cache.slots.clear();
        cache.hits = 0;
        cache.misses = 0;
    });
}

/// Computes UAX #9 BiDi paragraph direction, per-character embedding levels, and L2 visual left-to-right runs for `text`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 line or paragraph slice.
/// - `Option<bool>` - Optional explicit base direction (`Some(true)` = RTL, `Some(false)` = LTR, `None` = auto P2/P3).
///
/// # Returns
///
/// - `(bool, Vec<u8>, Vec<BidiVisualRun>)` - Tuple `(resolved_base_rtl, per_char_levels, visual_runs_l2)`.
#[must_use]
pub(crate) fn compute_bidi_levels(
    text: &str,
    base_rtl: Option<bool>,
) -> (bool, Vec<u8>, Vec<BidiVisualRun>) {
    if text.is_empty() {
        return (base_rtl.unwrap_or(false), Vec::new(), Vec::new());
    }
    if text.is_ascii() && base_rtl != Some(true) {
        let len: usize = text.len();
        return (
            false,
            vec![0; len],
            vec![BidiVisualRun::new(0, len, 0, len, 0, false)],
        );
    }
    if base_rtl != Some(true) && !text_has_bidi_or_complex(text) {
        let char_len: usize = text.chars().count();
        return (
            false,
            vec![0; char_len],
            vec![BidiVisualRun::new(0, text.len(), 0, char_len, 0, false)],
        );
    }
    let cacheable: bool = text.len() <= BIDI_LEVEL_CACHE_MAX_BYTES;
    let cache_hash: u64 = if cacheable {
        hash_bidi_level_key(text, base_rtl)
    } else {
        0
    };
    if cacheable {
        let cached: Option<(bool, Vec<u8>, Vec<BidiVisualRun>)> = BIDI_LEVEL_CACHE.with(
            |cell: &RefCell<BidiLevelCache>| -> Option<(bool, Vec<u8>, Vec<BidiVisualRun>)> {
                let mut cache: RefMut<'_, BidiLevelCache> = cell.borrow_mut();
                let slot_idx: usize = (cache_hash as usize) & (BIDI_LEVEL_CACHE_CAPACITY - 1);
                if let Some(Some(entry)) = cache.slots.get(slot_idx)
                    && entry.hash == cache_hash
                    && entry.base_rtl == base_rtl
                    && entry.text.as_str() == text
                {
                    let result: (bool, Vec<u8>, Vec<BidiVisualRun>) =
                        (entry.resolved_rtl, entry.levels.clone(), entry.runs.clone());
                    cache.hits = cache.hits.saturating_add(1);
                    return Some(result);
                }
                cache.misses = cache.misses.saturating_add(1);
                None
            },
        );
        if let Some(hit) = cached {
            return hit;
        }
    }
    let mut chars: Vec<char> = Vec::with_capacity(text.len());
    let mut byte_offsets: Vec<usize> = Vec::with_capacity(text.len() + 1);
    let mut orig: Vec<u8> = Vec::with_capacity(text.len());
    for (byte_idx, ch) in text.char_indices() {
        byte_offsets.push(byte_idx);
        chars.push(ch);
        orig.push(bidi_class(ch));
    }
    byte_offsets.push(text.len());
    let n: usize = chars.len();
    let para_rtl: bool = base_rtl.unwrap_or_else(|| bidi_first_strong_rtl(&orig, 0, false));
    let para_level: u8 = u8::from(para_rtl);
    let (mut levels, mut types, removed): (Vec<u8>, Vec<u8>, Vec<bool>) =
        bidi_resolve_x1_x8(&orig, para_level);
    let sequences: Vec<(Vec<usize>, u8, u8, u8)> =
        bidi_build_isolating_run_sequences(&orig, &levels, &removed, para_level);
    for (seq, lvl, sos, eos) in sequences.iter() {
        bidi_resolve_weak_and_neutral(
            &chars,
            &orig,
            &mut types,
            seq.as_slice(),
            (*lvl, *sos, *eos),
        );
        for &idx in seq.iter() {
            let t: u8 = types[idx];
            if (*lvl & 1) == 0 {
                if t == BIDI_R {
                    levels[idx] = lvl.saturating_add(1);
                } else if t == BIDI_AN || t == BIDI_EN {
                    levels[idx] = lvl.saturating_add(2);
                }
            } else if t == BIDI_L || t == BIDI_EN || t == BIDI_AN {
                levels[idx] = lvl.saturating_add(1);
            }
        }
    }
    let mut reset_run_start: Option<usize> = None;
    for i in 0..n {
        let cls: u8 = orig[i];
        if cls == BIDI_B || cls == BIDI_S {
            levels[i] = para_level;
            if let Some(start) = reset_run_start.take() {
                for lvl in levels[start..i].iter_mut() {
                    *lvl = para_level;
                }
            }
        } else if removed[i] || cls == BIDI_WS || cls == BIDI_PDI || bidi_is_isolate_init(cls) {
            if reset_run_start.is_none() {
                reset_run_start = Some(i);
            }
        } else {
            reset_run_start = None;
        }
    }
    if let Some(start) = reset_run_start {
        for lvl in levels[start..n].iter_mut() {
            *lvl = para_level;
        }
    }
    for i in 0..n {
        if removed[i] {
            levels[i] = if i > 0 { levels[i - 1] } else { para_level };
        }
    }
    let mut runs: Vec<BidiVisualRun> = Vec::new();
    let mut run_start: usize = 0;
    while run_start < n {
        let lvl: u8 = levels[run_start];
        let mut run_end: usize = run_start + 1;
        while run_end < n && levels[run_end] == lvl {
            run_end += 1;
        }
        runs.push(BidiVisualRun::new(
            byte_offsets[run_start],
            byte_offsets[run_end],
            run_start,
            run_end,
            lvl,
            (lvl & 1) == 1,
        ));
        run_start = run_end;
    }
    let mut max_lvl: u8 = 0;
    let mut min_odd: u8 = u8::MAX;
    for run in runs.iter() {
        let lvl: u8 = run.get_level();
        if lvl > max_lvl {
            max_lvl = lvl;
        }
        if (lvl & 1) == 1 && lvl < min_odd {
            min_odd = lvl;
        }
    }
    if min_odd != u8::MAX {
        for target_lvl in (min_odd..=max_lvl).rev() {
            let mut idx: usize = 0;
            while idx < runs.len() {
                if runs[idx].get_level() < target_lvl {
                    idx += 1;
                    continue;
                }
                let start: usize = idx;
                while idx < runs.len() && runs[idx].get_level() >= target_lvl {
                    idx += 1;
                }
                runs[start..idx].reverse();
            }
        }
    }
    if cacheable {
        BIDI_LEVEL_CACHE.with(|cell: &RefCell<BidiLevelCache>| {
            let mut cache: RefMut<'_, BidiLevelCache> = cell.borrow_mut();
            if cache.slots.is_empty() {
                cache.slots.resize_with(BIDI_LEVEL_CACHE_CAPACITY, || None);
            }
            let slot_idx: usize = (cache_hash as usize) & (BIDI_LEVEL_CACHE_CAPACITY - 1);
            cache.slots[slot_idx] = Some(BidiLevelCacheEntry {
                hash: cache_hash,
                base_rtl,
                text: text.to_string(),
                resolved_rtl: para_rtl,
                levels: levels.clone(),
                runs: runs.clone(),
            });
        });
    }
    (para_rtl, levels, runs)
}

/// Computes logical per-grapheme advances for `text` using OS native whole-run shaping when enabled, falling back to per-cluster metrics.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run has right-to-left direction.
///
/// # Returns
///
/// - `(Vec<f32>, f32)` - Tuple `(cluster_advances, total_width)` aligned 1:1 with `next_grapheme_boundary`.
#[must_use]
fn compute_shaped_line_advances(text: &str, style: TextStyle, rtl: bool) -> (Vec<f32>, f32) {
    if native_text_metrics_enabled()
        && (rtl || text_has_bidi_or_complex(text))
        && let Some(native_advs) = shape_native_run_advances(text, style, rtl)
    {
        let total: f32 = native_advs.iter().copied().sum();
        return (native_advs, total);
    }
    let mut advs: Vec<f32> = Vec::new();
    let mut total: f32 = 0.0;
    let mut byte_idx: usize = 0;
    while byte_idx < text.len() {
        let next_idx: usize = next_grapheme_boundary(text, byte_idx);
        let cluster: &str = &text[byte_idx..next_idx];
        byte_idx = next_idx;
        let adv: f32 = measure_effective_grapheme_advance(cluster, style).max(0.0);
        advs.push(adv);
        total += adv;
    }
    (advs, total)
}

/// Shapes a directional text run through the thread-local `TextShapingCache` and invokes `callback` with a zero-clone borrow of the cached `ShapedGlyphRun`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style (advances include `letter_spacing`).
/// - `bool` - Whether this run is right-to-left.
/// - `CallbackFn` - Visitor closure receiving `&ShapedGlyphRun` directly from the cache without cloning `cluster_advances`.
///
/// # Returns
///
/// - `Ret` - Result returned by `callback`.
pub(crate) fn with_shaped_native_line<Ret, CallbackFn>(
    text: &str,
    style: TextStyle,
    rtl: bool,
    mut callback: CallbackFn,
) -> Ret
where
    CallbackFn: FnMut(&ShapedGlyphRun) -> Ret,
{
    if text.is_empty() {
        let empty: ShapedGlyphRun = ShapedGlyphRun::default();
        return callback(&empty);
    }
    let env_rev: u64 = if native_text_metrics_enabled() {
        0x8000_0000_0000_0000_u64 | (native_text_metrics_scale().to_bits() as u64)
    } else {
        0
    };
    let key: TextShapingKey = TextShapingKey::from_text(text, style, "", rtl, env_rev);
    let cached: Option<Ret> = TEXT_SHAPING_CACHE
        .try_with(|cell: &RefCell<TextShapingCache>| {
            let mut cache: RefMut<'_, TextShapingCache> = cell.try_borrow_mut().ok()?;
            let run: &ShapedGlyphRun =
                cache.get_or_shape(key, || compute_shaped_line_advances(text, style, rtl));
            Some(callback(run))
        })
        .ok()
        .flatten();
    match cached {
        Some(result) => result,
        None => {
            let (advs, total): (Vec<f32>, f32) = compute_shaped_line_advances(text, style, rtl);
            let cluster_count: usize = advs.len();
            let run: ShapedGlyphRun = ShapedGlyphRun {
                cluster_advances: advs,
                total_width: total,
                cluster_count,
                byte_size: TEXT_SHAPING_ENTRY_OVERHEAD_BYTES
                    .saturating_add(cluster_count.saturating_mul(4)),
                last_used_tick: 0,
            };
            callback(&run)
        }
    }
}

/// Shapes a directional text run through the thread-local `TextShapingCache`, returning logical per-grapheme advances aligned 1:1 with `next_grapheme_boundary`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style (advances include `letter_spacing`).
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `ShapedGlyphRun` - Cached shaped run holding logical `cluster_advances` and `total_width`.
#[must_use]
pub(crate) fn shape_native_line(text: &str, style: TextStyle, rtl: bool) -> ShapedGlyphRun {
    with_shaped_native_line(text, style, rtl, |run: &ShapedGlyphRun| run.clone())
}

/// Collects grapheme clusters of `line_str` in UAX #9 L2 visual left-to-right order with their logical `(byte_start, byte_end, char_start, char_len, is_rtl, logical_adv)`.
///
/// # Arguments
///
/// - `&str` - Single wrapped line UTF-8 slice.
/// - `TextStyle` - Logical typography style.
/// - `&mut Vec<(usize, usize, usize, usize, bool, f32)>` - Reusable output buffer cleared and populated in visual order.
pub(crate) fn fill_visual_line_clusters(
    line_str: &str,
    style: TextStyle,
    out: &mut Vec<(usize, usize, usize, usize, bool, f32)>,
) {
    out.clear();
    if line_str.is_empty() {
        return;
    }
    if !text_has_bidi_or_complex(line_str) {
        with_shaped_native_line(line_str, style, false, |shaped: &ShapedGlyphRun| {
            let advs: &[f32] = shaped.get_cluster_advances().as_slice();
            let mut byte_idx: usize = 0;
            let mut char_idx: usize = 0;
            let mut cluster_idx: usize = 0;
            while byte_idx < line_str.len() {
                let next_b: usize = next_grapheme_boundary(line_str, byte_idx);
                let cl_len: usize = line_str[byte_idx..next_b].chars().count();
                let adv: f32 = advs.get(cluster_idx).copied().unwrap_or(0.0);
                out.push((byte_idx, next_b, char_idx, cl_len, false, adv));
                byte_idx = next_b;
                char_idx = char_idx.saturating_add(cl_len);
                cluster_idx = cluster_idx.saturating_add(1);
            }
        });
        return;
    }
    let (_, _, runs): (bool, Vec<u8>, Vec<BidiVisualRun>) = compute_bidi_levels(line_str, None);
    let used_tls: bool = BIDI_LINE_SCRATCH
        .try_with(|cell: &RefCell<BidiLineScratch>| {
            let Ok(mut scratch) = cell.try_borrow_mut() else {
                return false;
            };
            for run in runs.iter() {
                let run_bs: usize = run.get_byte_start();
                let run_be: usize = run.get_byte_end();
                let run_cs: usize = run.get_char_start();
                let is_rtl: bool = run.get_is_rtl();
                let run_slice: &str = &line_str[run_bs..run_be];
                scratch.run_clusters.clear();
                let mut rel_b: usize = 0;
                let mut rel_c: usize = 0;
                while rel_b < run_slice.len() {
                    let next_b: usize = next_grapheme_boundary(run_slice, rel_b);
                    let cl_len: usize = run_slice[rel_b..next_b].chars().count();
                    scratch.run_clusters.push((
                        run_bs + rel_b,
                        run_bs + next_b,
                        run_cs + rel_c,
                        cl_len,
                    ));
                    rel_b = next_b;
                    rel_c = rel_c.saturating_add(cl_len);
                }
                with_shaped_native_line(run_slice, style, is_rtl, |shaped: &ShapedGlyphRun| {
                    let advs: &[f32] = shaped.get_cluster_advances().as_slice();
                    if is_rtl {
                        for (idx, &(bs, be, cs, cl)) in
                            scratch.run_clusters.iter().enumerate().rev()
                        {
                            let adv: f32 = advs.get(idx).copied().unwrap_or(0.0);
                            out.push((bs, be, cs, cl, true, adv));
                        }
                    } else {
                        for (idx, &(bs, be, cs, cl)) in scratch.run_clusters.iter().enumerate() {
                            let adv: f32 = advs.get(idx).copied().unwrap_or(0.0);
                            out.push((bs, be, cs, cl, false, adv));
                        }
                    }
                });
            }
            true
        })
        .unwrap_or(false);
    if !used_tls {
        let mut run_clusters: Vec<(usize, usize, usize, usize)> = Vec::new();
        for run in runs.iter() {
            let run_bs: usize = run.get_byte_start();
            let run_be: usize = run.get_byte_end();
            let run_cs: usize = run.get_char_start();
            let is_rtl: bool = run.get_is_rtl();
            let run_slice: &str = &line_str[run_bs..run_be];
            run_clusters.clear();
            let mut rel_b: usize = 0;
            let mut rel_c: usize = 0;
            while rel_b < run_slice.len() {
                let next_b: usize = next_grapheme_boundary(run_slice, rel_b);
                let cl_len: usize = run_slice[rel_b..next_b].chars().count();
                run_clusters.push((run_bs + rel_b, run_bs + next_b, run_cs + rel_c, cl_len));
                rel_b = next_b;
                rel_c = rel_c.saturating_add(cl_len);
            }
            with_shaped_native_line(run_slice, style, is_rtl, |shaped: &ShapedGlyphRun| {
                let advs: &[f32] = shaped.get_cluster_advances().as_slice();
                if is_rtl {
                    for (idx, &(bs, be, cs, cl)) in run_clusters.iter().enumerate().rev() {
                        let adv: f32 = advs.get(idx).copied().unwrap_or(0.0);
                        out.push((bs, be, cs, cl, true, adv));
                    }
                } else {
                    for (idx, &(bs, be, cs, cl)) in run_clusters.iter().enumerate() {
                        let adv: f32 = advs.get(idx).copied().unwrap_or(0.0);
                        out.push((bs, be, cs, cl, false, adv));
                    }
                }
            });
        }
    }
}
