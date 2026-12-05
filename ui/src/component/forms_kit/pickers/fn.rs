use super::*;

/// Returns `true` when `year` is a proleptic Gregorian leap year.
///
/// # Arguments
///
/// - `i32` - Calendar year.
///
/// # Returns
///
/// - `bool` - Whether `year` contains February 29.
pub(crate) fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Returns the number of calendar days in `(year, month)`.
///
/// # Arguments
///
/// - `i32` - Calendar year.
/// - `u8` - Month number clamped to `1..=12`.
///
/// # Returns
///
/// - `u8` - Day count in `28..=31`.
pub(crate) fn days_in_calendar_month(year: i32, month: u8) -> u8 {
    match month.clamp(1, 12) {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Converts a calendar date into signed days since `1970-01-01` using Howard Hinnant's civil algorithm.
///
/// # Arguments
///
/// - `EuvCalendarDate` - Input calendar date.
///
/// # Returns
///
/// - `i64` - Signed day index relative to `1970-01-01`.
pub(crate) fn date_to_civil_days(date: EuvCalendarDate) -> i64 {
    let m_clamped: u8 = date.get_month().clamp(1, 12);
    let d_max: u8 = days_in_calendar_month(date.get_year(), m_clamped);
    let d_clamped: i64 = i64::from(date.get_day().clamp(1, d_max));
    let mut y: i64 = i64::from(date.get_year());
    let m: i64 = i64::from(m_clamped);
    if m <= 2 {
        y -= 1;
    }
    let era: i64 = if y >= 0 { y } else { y - 399 } / 400;
    let yoe: i64 = y - era * 400;
    let mp: i64 = if m > 2 { m - 3 } else { m + 9 };
    let doy: i64 = (153 * mp + 2) / 5 + d_clamped - 1;
    let doe: i64 = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Converts signed days since `1970-01-01` back into a proleptic Gregorian `EuvCalendarDate`.
///
/// # Arguments
///
/// - `i64` - Signed day index relative to `1970-01-01`.
///
/// # Returns
///
/// - `EuvCalendarDate` - Corresponding normalized calendar date.
pub(crate) fn civil_days_to_date(days: i64) -> EuvCalendarDate {
    let z: i64 = days + 719_468;
    let era: i64 = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe: i64 = z - era * 146_097;
    let yoe: i64 = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let mut y: i64 = yoe + era * 400;
    let doy: i64 = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp: i64 = (5 * doy + 2) / 153;
    let d: i64 = doy - (153 * mp + 2) / 5 + 1;
    let m: i64 = if mp < 10 { mp + 3 } else { mp - 9 };
    if m <= 2 {
        y += 1;
    }
    EuvCalendarDate::new(y as i32, m as u8, d as u8)
}

/// Computes the Sunday-based weekday index (`0 = Sun .. 6 = Sat`) for the first day of `(year, month)`.
///
/// # Arguments
///
/// - `i32` - Calendar year.
/// - `u8` - Month in `1..=12`.
///
/// # Returns
///
/// - `usize` - Leading blank column offset in `0..7`.
pub(crate) fn weekday_of_first_of_month(year: i32, month: u8) -> usize {
    let days: i64 = date_to_civil_days(EuvCalendarDate::new(year, month.clamp(1, 12), 1));
    let shifted: i64 = (days + 4).rem_euclid(7);
    shifted as usize
}

/// Clamps and optionally snaps a single range slider value onto the `[lo_bound, hi_bound]` grid.
///
/// # Arguments
///
/// - `f32` - Candidate slider value.
/// - `f32` - Lower bound.
/// - `f32` - Upper bound.
/// - `f32` - Step increment (`<= 0.0` disables snapping).
///
/// # Returns
///
/// - `f32` - Finite clamped and snapped slider value.
pub(crate) fn snap_range_value(val: f32, lo_bound: f32, hi_bound: f32, step: f32) -> f32 {
    let safe: f32 = if val.is_finite() { val } else { lo_bound };
    let snapped: f32 = if step.is_finite() && step > 0.0 {
        let steps: f32 = ((safe - lo_bound) / step).round();
        lo_bound + steps * step
    } else {
        safe
    };
    snapped.clamp(lo_bound, hi_bound)
}

/// Formats a byte count into a compact human-readable file size string.
///
/// # Arguments
///
/// - `u64` - Raw size in bytes.
///
/// # Returns
///
/// - `String` - Formatted size (`B`, `KB`, `MB`, or `GB`).
pub(crate) fn format_file_size_bytes(bytes: u64) -> String {
    if bytes >= FILE_SIZE_GB {
        let gb: f64 = (bytes as f64) / (FILE_SIZE_GB as f64);
        format!("{gb:.1} GB")
    } else if bytes >= FILE_SIZE_MB {
        let mb: f64 = (bytes as f64) / (FILE_SIZE_MB as f64);
        format!("{mb:.1} MB")
    } else if bytes >= FILE_SIZE_KB {
        let kb: f64 = (bytes as f64) / (FILE_SIZE_KB as f64);
        format!("{kb:.1} KB")
    } else {
        format!("{bytes} B")
    }
}

/// Returns `true` when `file_name` matches at least one entry in `accept` (or when `accept` is empty).
///
/// # Arguments
///
/// - `&str` - Candidate file name.
/// - `&[String]` - Allowed extension or token patterns (e.g. `".png"`, `"pdf"`, `"*"`).
///
/// # Returns
///
/// - `bool` - Whether the file name satisfies the accept filter.
pub(crate) fn matches_accept_list(file_name: &str, accept: &[String]) -> bool {
    if accept.is_empty() {
        return true;
    }
    let lowered_name: String = file_name.trim().to_ascii_lowercase();
    for raw_pat in accept.iter() {
        let pat: String = raw_pat.trim().to_ascii_lowercase();
        if pat.is_empty() || pat == "*" || pat == "*/*" {
            return true;
        }
        if let Some(ext) = pat.strip_prefix('.') {
            if lowered_name.ends_with(&format!(".{ext}")) {
                return true;
            }
        } else if lowered_name.ends_with(&format!(".{pat}")) || lowered_name.ends_with(&pat) {
            return true;
        }
    }
    false
}
