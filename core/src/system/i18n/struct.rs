use super::*;

/// Core zero-dependency internationalization bundle supporting BCP-47 fallback chains, CLDR plurals, RTL detection, and locale-aware formatting.
#[derive(Clone, Data, Debug)]
pub struct I18nBundle {
    /// Default fallback BCP-47 locale tag queried when target locale subtags miss.
    pub(crate) fallback_locale: String,
    /// Flat message catalog indexed by normalized BCP-47 tag then message key.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) messages: BTreeMap<String, BTreeMap<String, String>>,
    /// Pluralized message catalog indexed by normalized BCP-47 tag, message key, and CLDR `PluralCategory`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) plurals: BTreeMap<String, BTreeMap<String, BTreeMap<PluralCategory, String>>>,
}
