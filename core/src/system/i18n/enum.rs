/// CLDR cardinal plural category selected for locale-aware message formatting.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PluralCategory {
    /// Explicit zero quantity (used by Arabic and similar locales).
    Zero,
    /// Singular quantity (e.g. `1` in English, `0` or `1` in French).
    One,
    /// Dual quantity (`2` in Arabic).
    Two,
    /// Few quantity (e.g. `2..=4` in Slavic/Polish, `3..=10` in Arabic).
    Few,
    /// Many quantity (e.g. `5..=20` in Slavic, `11..=99` in Arabic).
    Many,
    /// Default/fallback plural category used by all locales (sole category in CJK).
    #[default]
    Other,
}
