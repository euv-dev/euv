use super::*;

/// Maps a `LogLevel` to its canonical `0..5` bit-mask array index.
///
/// # Arguments
///
/// - `LogLevel` - Severity level.
///
/// # Returns
///
/// - `usize` - Index in `0..5`.
#[must_use]
pub(crate) fn log_level_index(level: LogLevel) -> usize {
    match level {
        LogLevel::Trace => 0,
        LogLevel::Debug => 1,
        LogLevel::Info | LogLevel::Custom(_) => 2,
        LogLevel::Warn => 3,
        LogLevel::Error => 4,
    }
}

/// Returns `(label, semantic_tone)` for a `LogLevel`.
///
/// # Arguments
///
/// - `LogLevel` - Severity level.
///
/// # Returns
///
/// - `(&'static str, EuvTone)` - Short uppercase tag and contrast-safe tone.
#[must_use]
pub(crate) fn log_level_meta(level: LogLevel) -> (&'static str, EuvTone) {
    match level {
        LogLevel::Trace => (LOG_LVL_TRACE, EuvTone::Neutral),
        LogLevel::Debug => (LOG_LVL_DEBUG, EuvTone::Neutral),
        LogLevel::Info => (LOG_LVL_INFO, EuvTone::Primary),
        LogLevel::Warn => (LOG_LVL_WARN, EuvTone::Warning),
        LogLevel::Error => (LOG_LVL_ERROR, EuvTone::Destructive),
        LogLevel::Custom(tag) => (
            if tag.is_empty() { LOG_LVL_CUSTOM } else { tag },
            EuvTone::Primary,
        ),
    }
}

/// Filters `entries` by active severity flags and case-insensitive substring query, returning matched row indices with zero entry cloning.
///
/// # Arguments
///
/// - `&[LogEntry]` - Complete log buffer slice.
/// - `[bool; 5]` - Active toggles indexed by `log_level_index`.
/// - `&str` - Substring search query matched against message, source, and timestamp.
///
/// # Returns
///
/// - `Vec<usize>` - Indices of matching entries in chronological order.
#[must_use]
pub(crate) fn filter_log_entries(
    entries: &[LogEntry],
    enabled_levels: [bool; 5],
    query: &str,
) -> Vec<usize> {
    let trimmed: &str = query.trim();
    let has_query: bool = !trimmed.is_empty();
    let mut matched: Vec<usize> = Vec::with_capacity(entries.len().min(256));
    for (idx, entry) in entries.iter().enumerate() {
        if !enabled_levels[EuvLogViewer::log_level_index(entry.get_level())] {
            continue;
        }
        if has_query
            && !contains_ascii_ignore_case(entry.get_message().as_str(), trimmed)
            && !contains_ascii_ignore_case(entry.get_source().as_str(), trimmed)
            && !contains_ascii_ignore_case(entry.get_timestamp().as_str(), trimmed)
        {
            continue;
        }
        matched.push(idx);
    }
    matched
}

/// Computes the half-open `(start, end)` sliding window of virtualized log rows to materialize for a given scroll offset.
///
/// # Arguments
///
/// - `usize` - Total number of filtered log entries.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `f32` - Viewport height in logical pixels.
/// - `f32` - Fixed single-row height in logical pixels.
/// - `usize` - Extra overscan rows above and below the viewport.
///
/// # Returns
///
/// - `(usize, usize)` - Half-open range `start..end` clamped to `0..=total`.
#[must_use]
pub(crate) fn compute_log_window(
    total: usize,
    scroll_y: f32,
    viewport_h: f32,
    row_h: f32,
    overscan: usize,
) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }
    let safe_row: f32 = row_h.max(1.0);
    let safe_vp: f32 = viewport_h.max(safe_row);
    let max_y: f32 = ((total as f32) * safe_row - safe_vp).max(0.0);
    let clamped_y: f32 = scroll_y.clamp(0.0, max_y);
    let first_vis: usize = (clamped_y / safe_row).floor() as usize;
    let vis_count: usize = (safe_vp / safe_row).ceil() as usize;
    let start: usize = first_vis.saturating_sub(overscan);
    let end: usize = (first_vis + vis_count + overscan).min(total);
    (start, end)
}

/// Formats selected log entries as plain text lines for clipboard copy actions.
///
/// # Arguments
///
/// - `&[LogEntry]` - Source entry buffer.
/// - `&[usize]` - Filtered entry indices to include.
///
/// # Returns
///
/// - `String` - Newline-delimited plain text log transcript.
#[must_use]
pub(crate) fn format_filtered_logs_text(entries: &[LogEntry], indices: &[usize]) -> String {
    let mut out: String = String::with_capacity(indices.len().saturating_mul(64));
    for (pos, entry_idx) in indices.iter().enumerate() {
        if let Some(entry) = entries.get(*entry_idx) {
            if pos > 0 {
                out.push('\n');
            }
            let (lvl_lbl, _): (&'static str, EuvTone) =
                EuvLogViewer::log_level_meta(entry.get_level());
            out.push_str(entry.get_timestamp().as_str());
            out.push_str(" [");
            out.push_str(lvl_lbl);
            out.push_str("] ");
            if !entry.get_source().is_empty() {
                out.push_str(entry.get_source().as_str());
                out.push_str(": ");
            }
            out.push_str(entry.get_message().as_str());
        }
    }
    out
}
