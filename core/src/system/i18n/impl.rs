use super::*;

/// Default English-fallback `I18nBundle` construction.
impl Default for I18nBundle {
    /// Creates an empty `I18nBundle` with `"en"` fallback locale.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty internationalization bundle.
    fn default() -> Self {
        Self::with_fallback(I18N_DEFAULT_FALLBACK_LOCALE.to_string())
    }
}

/// BCP-47 fallback resolution, CLDR pluralization, RTL detection, and locale-aware formatting for `I18nBundle`.
impl I18nBundle {
    /// Creates an empty `I18nBundle` with an explicit normalized fallback locale.
    ///
    /// # Arguments
    ///
    /// - `String` - Fallback BCP-47 locale tag.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized internationalization bundle.
    #[must_use]
    pub fn with_fallback(fallback_locale: String) -> Self {
        let norm: String = normalize_bcp47_tag(&fallback_locale);
        let effective: String = if norm.is_empty() {
            I18N_DEFAULT_FALLBACK_LOCALE.to_string()
        } else {
            norm
        };
        Self {
            fallback_locale: effective,
            messages: BTreeMap::new(),
            plurals: BTreeMap::new(),
        }
    }

    /// Normalizes a raw locale string into canonical BCP-47 casing (`"zh_hans_cn"` -> `"zh-Hans-CN"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw locale identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Canonical BCP-47 locale tag.
    #[must_use]
    pub fn normalize_tag(raw: &str) -> String {
        normalize_bcp47_tag(raw)
    }

    /// Expands `locale` into its ordered BCP-47 fallback chain (for example `"zh-Hans-CN"` -> `["zh-Hans-CN", "zh-Hans", "zh"]`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bundle reference supplying the terminal fallback locale.
    /// - `&str` - Requested BCP-47 locale tag.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered, deduplicated fallback candidate tags.
    #[must_use]
    pub fn fallback_chain(&self, locale: &str) -> Vec<String> {
        let mut chain: Vec<String> = Vec::with_capacity(4);
        let norm: String = normalize_bcp47_tag(locale);
        if !norm.is_empty() {
            let mut cur: &str = norm.as_str();
            loop {
                if !chain.iter().any(|item: &String| item == cur) {
                    chain.push(cur.to_string());
                }
                match cur.rfind('-') {
                    Some(pos) => cur = &cur[..pos],
                    None => break,
                }
            }
        }
        let fb: &str = self.get_fallback_locale().as_str();
        if !fb.is_empty() && !chain.iter().any(|item: &String| item == fb) {
            chain.push(fb.to_string());
        }
        chain
    }

    /// Returns `true` when `locale` uses a right-to-left writing system (Arabic, Hebrew, Persian, Urdu, etc.).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw or normalized BCP-47 locale tag.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for RTL locales.
    #[must_use]
    pub fn is_rtl_locale(locale: &str) -> bool {
        locale_is_rtl(locale)
    }

    /// Resolves the canonical `LayoutDirection` (`Ltr` or `Rtl`) for `locale`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw or normalized BCP-47 locale tag.
    ///
    /// # Returns
    ///
    /// - `LayoutDirection` - `LayoutDirection::Rtl` for RTL scripts/languages, otherwise `LayoutDirection::Ltr`.
    #[must_use]
    pub fn layout_direction(locale: &str) -> LayoutDirection {
        if locale_is_rtl(locale) {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        }
    }

    /// Classifies integer `count` into its CLDR cardinal `PluralCategory` for `locale`.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 locale tag.
    /// - `i64` - Quantity to classify.
    ///
    /// # Returns
    ///
    /// - `PluralCategory` - Selected CLDR plural category.
    #[must_use]
    pub fn plural_category(locale: &str, count: i64) -> PluralCategory {
        let lang: String = extract_primary_lang(locale);
        cldr_plural_for_lang(&lang, count)
    }

    /// Registers a localized message template under `(locale, key)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bundle.
    /// - `&str` - Target BCP-47 locale tag.
    /// - `&str` - Stable message key.
    /// - `&str` - Localized template text.
    pub fn register_message(&mut self, locale: &str, key: &str, template: &str) {
        let norm: String = normalize_bcp47_tag(locale);
        if norm.is_empty() || key.trim().is_empty() {
            return;
        }
        let Self { messages, .. } = self;
        let table: &mut BTreeMap<String, String> = messages.entry(norm).or_default();
        let _: Option<String> = table.insert(key.to_string(), template.to_string());
    }

    /// Registers a CLDR pluralized message template under `(locale, key, category)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bundle.
    /// - `&str` - Target BCP-47 locale tag.
    /// - `&str` - Stable plural message key.
    /// - `PluralCategory` - CLDR plural category.
    /// - `&str` - Localized template text (may reference `{count}`).
    pub fn register_plural(
        &mut self,
        locale: &str,
        key: &str,
        category: PluralCategory,
        template: &str,
    ) {
        let norm: String = normalize_bcp47_tag(locale);
        if norm.is_empty() || key.trim().is_empty() {
            return;
        }
        let Self { plurals, .. } = self;
        let by_key: &mut BTreeMap<String, BTreeMap<PluralCategory, String>> =
            plurals.entry(norm).or_default();
        let forms: &mut BTreeMap<PluralCategory, String> =
            by_key.entry(key.to_string()).or_default();
        let _: Option<String> = forms.insert(category, template.to_string());
    }

    /// Resolves the raw template for `key` walking the BCP-47 fallback chain for `locale`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bundle reference.
    /// - `&str` - Requested BCP-47 locale tag.
    /// - `&str` - Message key.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved localized message, or `key` when absent from all fallback locales.
    #[must_use]
    pub fn translate(&self, locale: &str, key: &str) -> String {
        let chain: Vec<String> = self.fallback_chain(locale);
        let Self { messages, .. } = self;
        for cand in chain.iter() {
            if let Some(table) = messages.get(cand)
                && let Some(val) = table.get(key)
            {
                return val.clone();
            }
        }
        key.to_string()
    }

    /// Resolves `key` for `locale` and interpolates named `{placeholder}` arguments.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bundle reference.
    /// - `&str` - Requested BCP-47 locale tag.
    /// - `&str` - Message key.
    /// - `&[(&str, &str)]` - Named placeholder substitutions.
    ///
    /// # Returns
    ///
    /// - `String` - Interpolated localized message string.
    #[must_use]
    pub fn translate_args(&self, locale: &str, key: &str, args: &[(&str, &str)]) -> String {
        let template: String = self.translate(locale, key);
        interpolate_i18n_template(&template, args)
    }

    /// Resolves a CLDR pluralized message for `(locale, key, count)` and automatically substitutes `{count}`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bundle reference.
    /// - `&str` - Requested BCP-47 locale tag.
    /// - `&str` - Plural message key.
    /// - `i64` - Quantity selecting the CLDR category and `{count}` value.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted localized plural string.
    #[must_use]
    pub fn translate_plural(&self, locale: &str, key: &str, count: i64) -> String {
        let cat: PluralCategory = Self::plural_category(locale, count);
        let chain: Vec<String> = self.fallback_chain(locale);
        let Self { plurals, .. } = self;
        let count_str: String = Self::format_number(locale, count as f64, 0);
        let args: [(&str, &str); 1] = [(I18N_PLURAL_COUNT_PLACEHOLDER, count_str.as_str())];
        for cand in chain.iter() {
            if let Some(by_key) = plurals.get(cand)
                && let Some(forms) = by_key.get(key)
                && let Some(tpl) = forms
                    .get(&cat)
                    .or_else(|| forms.get(&PluralCategory::Other))
            {
                return interpolate_i18n_template(tpl, &args);
            }
        }
        self.translate_args(locale, key, &args)
    }

    /// Formats `value` with locale-appropriate thousands grouping and decimal mark.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 locale tag.
    /// - `f64` - Numeric value to format.
    /// - `usize` - Number of fractional decimal digits (`0..=6`).
    ///
    /// # Returns
    ///
    /// - `String` - Locale-formatted decimal string.
    #[must_use]
    pub fn format_number(locale: &str, value: f64, decimals: usize) -> String {
        let clamped_dec: usize = decimals.min(6);
        let safe_val: f64 = if value.is_finite() { value } else { 0.0 };
        let neg: bool = safe_val < 0.0;
        let abs_val: f64 = safe_val.abs();
        let raw: String = format!("{abs_val:.clamped_dec$}");
        let lang: String = extract_primary_lang(locale);
        let (group_sep, dec_sep): (char, char) = if I18N_EURO_DOT_LANGS.contains(&lang.as_str()) {
            ('.', ',')
        } else if I18N_SPACE_COMMA_LANGS.contains(&lang.as_str()) {
            (' ', ',')
        } else {
            (',', '.')
        };
        let (int_part, frac_part): (&str, Option<&str>) = match raw.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (raw.as_str(), None),
        };
        let grouped: String = format_grouped_digits(int_part, group_sep);
        let mut out: String = String::with_capacity(grouped.len() + clamped_dec + 4);
        if neg {
            out.push('-');
        }
        out.push_str(&grouped);
        if let Some(frac) = frac_part {
            out.push(dec_sep);
            out.push_str(frac);
        }
        out
    }

    /// Formats `amount` with locale-adapted number grouping and ISO 4217 currency placement.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 locale tag.
    /// - `f64` - Monetary amount.
    /// - `&str` - ISO 4217 currency code (for example `"USD"`, `"EUR"`, `"JPY"`, `"CNY"`).
    ///
    /// # Returns
    ///
    /// - `String` - Locale-formatted currency string.
    #[must_use]
    pub fn format_currency(locale: &str, amount: f64, currency_code: &str) -> String {
        let upper: String = currency_code.trim().to_ascii_uppercase();
        let decimals: usize = if upper == CURRENCY_JPY || upper == CURRENCY_KRW {
            0
        } else {
            2
        };
        let num: String = Self::format_number(locale, amount, decimals);
        let sym: String = resolve_currency_symbol(&upper);
        let lang: String = extract_primary_lang(locale);
        if I18N_EURO_DOT_LANGS.contains(&lang.as_str())
            || I18N_SPACE_COMMA_LANGS.contains(&lang.as_str())
        {
            format!("{num} {sym}")
        } else {
            format!("{sym}{num}")
        }
    }

    /// Formats a calendar `(year, month, day)` date according to locale ordering conventions (`YMD`, `MDY`, or `DMY`).
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 locale tag.
    /// - `i32` - Calendar year.
    /// - `u8` - Month (`1..=12`).
    /// - `u8` - Day of month (`1..=31`).
    ///
    /// # Returns
    ///
    /// - `String` - Locale-formatted calendar date string.
    #[must_use]
    pub fn format_date(locale: &str, year: i32, month: u8, day: u8) -> String {
        let m: u8 = month.clamp(1, 12);
        let d: u8 = day.clamp(1, 31);
        let norm: String = normalize_bcp47_tag(locale);
        let lang: String = extract_primary_lang(&norm);
        if I18N_YMD_DATE_LANGS.contains(&lang.as_str()) {
            return format!("{year:04}-{m:02}-{d:02}");
        }
        let is_us: bool = lang == I18N_LANG_ENGLISH
            && norm
                .split('-')
                .skip(1)
                .any(|sub: &str| sub == I18N_REGION_US);
        if is_us {
            format!("{m:02}/{d:02}/{year:04}")
        } else if I18N_EURO_DOT_LANGS.contains(&lang.as_str())
            || I18N_SLAVIC_LANGS.contains(&lang.as_str())
            || lang == I18N_LANG_POLISH
        {
            format!("{d:02}.{m:02}.{year:04}")
        } else {
            format!("{d:02}/{m:02}/{year:04}")
        }
    }

    /// Returns total registered flat and plural message entries across all locales.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bundle reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Total registered message entries.
    #[must_use]
    pub fn message_count(&self) -> usize {
        let Self {
            messages, plurals, ..
        } = self;
        let flat_cnt: usize = messages.values().map(BTreeMap::len).sum();
        let plural_cnt: usize = plurals
            .values()
            .flat_map(|by_key: &BTreeMap<String, BTreeMap<PluralCategory, String>>| by_key.values())
            .map(BTreeMap::len)
            .sum();
        flat_cnt + plural_cnt
    }
}
