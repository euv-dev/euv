use super::*;

/// Validates whether `input` matches a basic RFC-style `local@domain.tld` email structure.
///
/// # Arguments
///
/// - `&str` - Candidate email address string.
///
/// # Returns
///
/// - `bool` - `true` when the string contains a valid local part and dotted domain.
pub(crate) fn is_valid_email_str(input: &str) -> bool {
    let trimmed: &str = input.trim();
    if trimmed.is_empty() || trimmed.chars().any(|ch: char| ch.is_whitespace()) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return false;
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return false;
    }
    if domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return false;
    }
    let mut parts_count: usize = 0;
    let mut last_part_len: usize = 0;
    for part in domain.split('.') {
        if part.is_empty()
            || part.starts_with('-')
            || part.ends_with('-')
            || !part
                .chars()
                .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '-')
        {
            return false;
        }
        parts_count += 1;
        last_part_len = part.len();
    }
    parts_count >= 2 && last_part_len >= 2
}

/// Validates whether `input` is a syntactically valid `http://` or `https://` URL.
///
/// # Arguments
///
/// - `&str` - Candidate URL string.
///
/// # Returns
///
/// - `bool` - `true` when the string has an HTTP(S) scheme and a valid host segment.
pub(crate) fn is_valid_url_str(input: &str) -> bool {
    let trimmed: &str = input.trim();
    if trimmed.is_empty() || trimmed.chars().any(|ch: char| ch.is_whitespace()) {
        return false;
    }
    let remainder: &str = if let Some(rest) = trimmed.strip_prefix(URL_SCHEME_HTTPS) {
        rest
    } else if let Some(rest) = trimmed.strip_prefix(URL_SCHEME_HTTP) {
        rest
    } else {
        return false;
    };
    if remainder.is_empty() {
        return false;
    }
    let host_end: usize = remainder.find(['/', '?', '#']).unwrap_or(remainder.len());
    let host_port: &str = &remainder[..host_end];
    if host_port.is_empty() {
        return false;
    }
    let host: &str = host_port
        .split_once(':')
        .map(|(h, _): (&str, &str)| h)
        .unwrap_or(host_port);
    if host.is_empty() || host.starts_with('.') || host.ends_with('.') || host.contains("..") {
        return false;
    }
    host.chars()
        .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-')
}

/// Counts extended grapheme clusters in `text` using `GlyphKey::next_grapheme_boundary`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text slice.
///
/// # Returns
///
/// - `usize` - Number of extended grapheme clusters in `text`.
#[must_use]
pub(crate) fn count_graphemes(text: &str) -> usize {
    let mut count: usize = 0;
    let mut pos: usize = 0;
    let len: usize = text.len();
    while pos < len {
        pos = GlyphKey::next_grapheme_boundary(text, pos)
            .max(pos + 1)
            .min(len);
        count += 1;
    }
    count
}

/// Evaluates an ordered rule list against `value`, stopping at the first validation error.
///
/// # Arguments
///
/// - `&[EuvValidationRule]` - Ordered rules to evaluate.
/// - `&str` - Current string value.
///
/// # Returns
///
/// - `EuvValidationState` - `EuvValidationState::Valid` when all rules pass, or `EuvValidationState::Error` with the first failure caption.
pub(crate) fn evaluate_rules(rules: &[EuvValidationRule], value: &str) -> EuvValidationState {
    for rule in rules.iter() {
        if let Err(err_msg) = rule.validate(value) {
            return EuvValidationState::Error(err_msg);
        }
    }
    EuvValidationState::Valid
}
