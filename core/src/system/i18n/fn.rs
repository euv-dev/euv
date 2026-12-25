use super::*;

/// Normalizes a raw locale tag (`"zh_hans_cn"`, `"EN-us"`) into canonical BCP-47 casing (`"zh-Hans-CN"`, `"en-US"`).
///
/// # Arguments
///
/// - `&str` - Raw locale identifier.
///
/// # Returns
///
/// - `String` - Canonical BCP-47 tag (empty when input has no valid subtags).
#[must_use]
pub(crate) fn normalize_bcp47_tag(raw: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (idx, token) in raw
        .trim()
        .split(['-', '_'])
        .filter(|seg: &&str| !seg.is_empty())
        .enumerate()
    {
        let normalized: String = if idx == 0 {
            token.to_ascii_lowercase()
        } else if token.len() == 4 && token.chars().all(|c: char| c.is_ascii_alphabetic()) {
            let mut chars: Chars<'_> = token.chars();
            let mut title: String = String::with_capacity(4);
            if let Some(first) = chars.next() {
                title.push(first.to_ascii_uppercase());
            }
            for rest in chars {
                title.push(rest.to_ascii_lowercase());
            }
            title
        } else if token.len() == 2 && token.chars().all(|c: char| c.is_ascii_alphabetic()) {
            token.to_ascii_uppercase()
        } else {
            token.to_ascii_lowercase()
        };
        parts.push(normalized);
    }
    parts.join("-")
}

/// Extracts the lowercase ISO 639 primary language subtag from `locale`.
///
/// # Arguments
///
/// - `&str` - Raw or normalized BCP-47 locale tag.
///
/// # Returns
///
/// - `String` - Lowercase primary language subtag.
#[must_use]
pub(crate) fn extract_primary_lang(locale: &str) -> String {
    locale
        .trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Evaluates whether a BCP-47 locale tag writes right-to-left based on its language or ISO 15924 script subtag.
///
/// # Arguments
///
/// - `&str` - Raw or normalized BCP-47 locale tag.
///
/// # Returns
///
/// - `bool` - `true` for RTL locales such as Arabic, Hebrew, Persian, Urdu, or explicit `-Arab`/`-Hebr` scripts.
#[must_use]
pub(crate) fn locale_is_rtl(locale: &str) -> bool {
    let mut parts: Vec<String> = locale
        .trim()
        .split(['-', '_'])
        .filter(|seg: &&str| !seg.is_empty())
        .map(|seg: &str| seg.to_ascii_lowercase())
        .collect();
    if parts.is_empty() {
        return false;
    }
    for subtag in parts.iter().skip(1) {
        if subtag.len() == 4 && I18N_RTL_SCRIPTS.contains(&subtag.as_str()) {
            return true;
        }
    }
    let primary: String = parts.remove(0);
    I18N_RTL_LANGS.contains(&primary.as_str())
}

/// Resolves the CLDR cardinal `PluralCategory` for primary language `lang` and integer `count`.
///
/// # Arguments
///
/// - `&str` - Lowercase primary ISO 639 language code.
/// - `i64` - Quantity to classify.
///
/// # Returns
///
/// - `PluralCategory` - Matching CLDR plural category.
#[must_use]
pub(crate) fn cldr_plural_for_lang(lang: &str, count: i64) -> PluralCategory {
    let n: u64 = count.unsigned_abs();
    if I18N_NO_PLURAL_LANGS.contains(&lang) {
        return PluralCategory::Other;
    }
    if lang == I18N_LANG_ARABIC {
        let mod100: u64 = n % 100;
        return match n {
            0 => PluralCategory::Zero,
            1 => PluralCategory::One,
            2 => PluralCategory::Two,
            _ if (3..=10).contains(&mod100) => PluralCategory::Few,
            _ if (11..=99).contains(&mod100) => PluralCategory::Many,
            _ => PluralCategory::Other,
        };
    }
    if lang == I18N_LANG_POLISH {
        let mod10: u64 = n % 10;
        let mod100: u64 = n % 100;
        return if n == 1 {
            PluralCategory::One
        } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
            PluralCategory::Few
        } else {
            PluralCategory::Many
        };
    }
    if I18N_SLAVIC_LANGS.contains(&lang) {
        let mod10: u64 = n % 10;
        let mod100: u64 = n % 100;
        return if mod10 == 1 && mod100 != 11 {
            PluralCategory::One
        } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
            PluralCategory::Few
        } else {
            PluralCategory::Many
        };
    }
    if I18N_ZERO_ONE_LANGS.contains(&lang) {
        return if n <= 1 {
            PluralCategory::One
        } else {
            PluralCategory::Other
        };
    }
    if n == 1 {
        PluralCategory::One
    } else {
        PluralCategory::Other
    }
}

/// Inserts ASCII thousand-grouping separators `group_sep` into an unsigned decimal integer digit string.
///
/// # Arguments
///
/// - `&str` - Pure ASCII decimal digit string.
/// - `char` - Grouping separator character (e.g. `,`, `.`, or ` `).
///
/// # Returns
///
/// - `String` - Grouped integer string.
#[must_use]
pub(crate) fn format_grouped_digits(digits: &str, group_sep: char) -> String {
    let len: usize = digits.len();
    if len <= 3 {
        return digits.to_string();
    }
    let mut out: String = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        let remaining: usize = len - idx;
        if idx > 0 && remaining.is_multiple_of(3) {
            out.push(group_sep);
        }
        out.push(ch);
    }
    out
}

/// Resolves the canonical currency glyph or uppercase ISO code for `code`.
///
/// # Arguments
///
/// - `&str` - ISO 4217 currency code (e.g. `"USD"`, `"EUR"`, `"CNY"`).
///
/// # Returns
///
/// - `String` - Display symbol or normalized ISO code.
#[must_use]
pub(crate) fn resolve_currency_symbol(code: &str) -> String {
    let upper: String = code.trim().to_ascii_uppercase();
    match upper.as_str() {
        CURRENCY_USD => SYMBOL_USD.to_string(),
        CURRENCY_EUR => SYMBOL_EUR.to_string(),
        CURRENCY_GBP => SYMBOL_GBP.to_string(),
        CURRENCY_JPY | CURRENCY_CNY => SYMBOL_YEN.to_string(),
        CURRENCY_KRW => SYMBOL_KRW.to_string(),
        _ => upper,
    }
}

/// Substitutes `{name}` placeholders in `template` using `args` in a single linear pass.
///
/// # Arguments
///
/// - `&str` - Message template string.
/// - `&[(&str, &str)]` - Named placeholder substitutions.
///
/// # Returns
///
/// - `String` - Interpolated message text.
#[must_use]
pub(crate) fn interpolate_i18n_template(template: &str, args: &[(&str, &str)]) -> String {
    if args.is_empty() || !template.contains('{') {
        return template.to_string();
    }
    let mut out: String = String::with_capacity(template.len() + 16);
    let bytes: &[u8] = template.as_bytes();
    let mut cursor: usize = 0;
    while cursor < bytes.len() {
        if bytes[cursor] == b'{'
            && let Some(rel_end) = template[cursor + 1..].find('}')
        {
            let key: &str = &template[cursor + 1..cursor + 1 + rel_end];
            if let Some((_, val)) = args.iter().find(|&&(k, _): &&(&str, &str)| k == key) {
                out.push_str(val);
            } else {
                out.push('{');
                out.push_str(key);
                out.push('}');
            }
            cursor += rel_end + 2;
            continue;
        }
        if let Some(ch) = template[cursor..].chars().next() {
            out.push(ch);
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}
