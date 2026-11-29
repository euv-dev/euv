/// Page heading for `/media`.
pub(crate) const MEDIA_PAGE_TITLE: &str = "Media Studio";
/// One-line page subtitle for `/media`.
pub(crate) const MEDIA_PAGE_SUBTITLE: &str =
    "Pure-Rust Image, SVG, GIF89a, LIVE Photo, MP4 Video, WAV Audio, PDF & zero-JS HTML5.";
/// Telemetry summary card heading on `/media`.
pub(crate) const MEDIA_STATUS_CARD_TITLE: &str = "Background Codec Pipeline & Link Telemetry";
/// Telemetry summary card subtitle on `/media`.
pub(crate) const MEDIA_STATUS_CARD_SUB: &str =
    "Heavy media streams decode off the UI thread via BackgroundTask and hydrate atomically.";
/// Status banner text displayed on `/media` while background codecs decode sample streams.
pub(crate) const MEDIA_LOADING_STATUS: &str =
    "Decoding GIF89a, MP4 HDR, WAV & PDF sample codecs on background worker...";
/// Status banner text displayed on `/media` once all sample streams are ready.
pub(crate) const MEDIA_READY_STATUS: &str = "All pure-Rust Media Studio codecs ready";
/// Label for the raster sample photo card.
pub(crate) const MEDIA_PHOTO_LABEL: &str = "Hero Raster Photo (PNG/BMP/WebP)";
/// Label for the vector SVG sample card.
pub(crate) const MEDIA_SVG_LABEL: &str = "Vector SVG Badge";
/// Sample photo card height in logical pixels.
pub(crate) const MEDIA_PHOTO_HEIGHT: f32 = 148.0;
/// Maximum responsive grid column count for `/media` cards.
pub(crate) const MEDIA_GRID_MAX_COLS: u16 = 4;
