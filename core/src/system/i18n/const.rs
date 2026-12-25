/// Default fallback BCP-47 locale tag used by `I18nBundle::default`.
pub const I18N_DEFAULT_FALLBACK_LOCALE: &str = "en";

/// Placeholder key substituted automatically with the formatted count in `I18nBundle::translate_plural`.
pub const I18N_PLURAL_COUNT_PLACEHOLDER: &str = "count";

/// Right-to-left ISO 639 primary language subtags recognized by `I18nBundle::is_rtl_locale`.
pub(crate) const I18N_RTL_LANGS: [&str; 12] = [
    "ar", "he", "iw", "fa", "ur", "ps", "yi", "dv", "ug", "sd", "syr", "ckb",
];

/// Right-to-left ISO 15924 script subtags recognized by `I18nBundle::is_rtl_locale`.
pub(crate) const I18N_RTL_SCRIPTS: [&str; 6] = ["arab", "hebr", "syrc", "thaa", "nkoo", "adlm"];

/// Primary language tags whose cardinal plural rules collapse all quantities to `PluralCategory::Other`.
pub(crate) const I18N_NO_PLURAL_LANGS: [&str; 7] = ["zh", "ja", "ko", "vi", "th", "id", "ms"];

/// Primary language tags where both `0` and `1` select `PluralCategory::One` (CLDR French/Portuguese rule).
pub(crate) const I18N_ZERO_ONE_LANGS: [&str; 3] = ["fr", "pt", "hi"];

/// Primary language tags following East/South Slavic cardinal plural rules (`ru`, `uk`, `sr`, `hr`, `bs`).
pub(crate) const I18N_SLAVIC_LANGS: [&str; 5] = ["ru", "uk", "sr", "hr", "bs"];

/// Language tag prefix for Arabic CLDR six-category plural rules.
pub(crate) const I18N_LANG_ARABIC: &str = "ar";

/// Language tag prefix for Polish CLDR four-category plural rules.
pub(crate) const I18N_LANG_POLISH: &str = "pl";

/// Language tag prefix for English.
pub(crate) const I18N_LANG_ENGLISH: &str = "en";

/// Region tag for United States (`MDY` date order).
pub(crate) const I18N_REGION_US: &str = "US";

/// Primary language tags formatting decimal numbers with `.` thousands and `,` decimal separators.
pub(crate) const I18N_EURO_DOT_LANGS: [&str; 5] = ["de", "es", "it", "nl", "pt"];

/// Primary language tags formatting decimal numbers with space thousands and `,` decimal separators.
pub(crate) const I18N_SPACE_COMMA_LANGS: [&str; 4] = ["fr", "ru", "pl", "uk"];

/// Primary language tags preferring ISO `YYYY-MM-DD` / YMD calendar ordering.
pub(crate) const I18N_YMD_DATE_LANGS: [&str; 4] = ["zh", "ja", "ko", "hu"];

/// ISO 4217 currency code for US Dollar.
pub(crate) const CURRENCY_USD: &str = "USD";

/// ISO 4217 currency code for Euro.
pub(crate) const CURRENCY_EUR: &str = "EUR";

/// ISO 4217 currency code for British Pound.
pub(crate) const CURRENCY_GBP: &str = "GBP";

/// ISO 4217 currency code for Japanese Yen.
pub(crate) const CURRENCY_JPY: &str = "JPY";

/// ISO 4217 currency code for Chinese Yuan.
pub(crate) const CURRENCY_CNY: &str = "CNY";

/// ISO 4217 currency code for Korean Won.
pub(crate) const CURRENCY_KRW: &str = "KRW";

/// Currency symbol for USD.
pub(crate) const SYMBOL_USD: &str = "$";

/// Currency symbol for EUR.
pub(crate) const SYMBOL_EUR: &str = "€";

/// Currency symbol for GBP.
pub(crate) const SYMBOL_GBP: &str = "£";

/// Currency symbol for JPY/CNY.
pub(crate) const SYMBOL_YEN: &str = "¥";

/// Currency symbol for KRW.
pub(crate) const SYMBOL_KRW: &str = "₩";
