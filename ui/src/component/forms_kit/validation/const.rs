/// Default error message returned when a required field is blank.
pub(crate) const ERR_VALIDATION_REQUIRED: &str = "This field is required.";

/// Default error message returned when a numeric value cannot be parsed.
pub(crate) const ERR_VALIDATION_NUMERIC: &str = "Must be a valid number.";

/// Default error message returned when an email address is invalid.
pub(crate) const ERR_VALIDATION_EMAIL: &str = "Enter a valid email address.";

/// Default error message returned when a URL is invalid.
pub(crate) const ERR_VALIDATION_URL: &str = "Enter a valid http:// or https:// URL.";

/// Default error message returned when a structured pattern check fails.
pub(crate) const ERR_VALIDATION_PATTERN: &str = "Value does not match the required pattern.";

/// HTTP URL scheme prefix accepted by `EuvValidationRule::Url`.
pub(crate) const URL_SCHEME_HTTP: &str = "http://";

/// HTTPS URL scheme prefix accepted by `EuvValidationRule::Url`.
pub(crate) const URL_SCHEME_HTTPS: &str = "https://";

/// Required asterisk glyph rendered beside required field labels.
pub(crate) const FORM_FIELD_REQUIRED_MARK: &str = "*";

/// Fallback accessibility label when `EuvFormField` has an empty label string.
pub(crate) const FORM_FIELD_A11Y_FALLBACK: &str = "Form field";

/// Label text font size in logical pixels for `EuvFormField`.
pub(crate) const FORM_FIELD_LABEL_FONT_SIZE: f32 = 13.0;

/// Caption text font size in logical pixels for `EuvFormField` hint and error lines.
pub(crate) const FORM_FIELD_CAPTION_FONT_SIZE: f32 = 12.0;

/// Opacity applied to disabled `EuvFormField` containers.
pub(crate) const FORM_FIELD_DISABLED_OPACITY: f32 = 0.6;
