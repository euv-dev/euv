/// Button label muting active media playback.
pub(crate) const LABEL_MUTE: &str = "Mute";

/// Button label unmuting active media playback.
pub(crate) const LABEL_UNMUTE: &str = "Unmute";

/// Button label pausing animated GIF playback.
pub(crate) const LABEL_PAUSE_GIF: &str = "Pause GIF";

/// Button label starting animated GIF playback.
pub(crate) const LABEL_PLAY_GIF: &str = "Play GIF";

/// Button label stepping animated GIF playback by one frame.
pub(crate) const LABEL_NEXT_FRAME: &str = "Next Frame";

/// Badge label shown while LIVE Photo motion is playing.
pub(crate) const LABEL_LIVE_PLAYING: &str = "● LIVE PLAYING";

/// Badge label shown while LIVE Photo is idle.
pub(crate) const LABEL_LIVE_PHOTO: &str = "◎ LIVE PHOTO";

/// Button label stopping LIVE Photo motion playback.
pub(crate) const LABEL_STOP_LIVE: &str = "Stop LIVE";

/// Button label triggering LIVE Photo motion playback.
pub(crate) const LABEL_TRIGGER_LIVE: &str = "Trigger LIVE";

/// Button label pausing video playback.
pub(crate) const LABEL_PAUSE_VIDEO: &str = "Pause Video";

/// Button label starting video playback.
pub(crate) const LABEL_PLAY_VIDEO: &str = "Play Video";

/// Button label seeking video backward by 3 seconds.
pub(crate) const LABEL_SEEK_BACK_3S: &str = "-3s";

/// Button label seeking video forward by 3 seconds.
pub(crate) const LABEL_SEEK_FWD_3S: &str = "+3s";

/// Button label pausing audio playback.
pub(crate) const LABEL_PAUSE_AUDIO: &str = "Pause Audio";

/// Button label starting audio playback.
pub(crate) const LABEL_PLAY_AUDIO: &str = "Play Audio";

/// Button label seeking audio backward by 2 seconds.
pub(crate) const LABEL_SEEK_BACK_2S: &str = "Seek -2s";

/// Button label seeking audio forward by 2 seconds.
pub(crate) const LABEL_SEEK_FWD_2S: &str = "Seek +2s";

/// Button label unmuting studio audio output.
pub(crate) const LABEL_UNMUTE_AUDIO: &str = "Unmute Audio";

/// Button label muting studio audio output.
pub(crate) const LABEL_MUTE_AUDIO: &str = "Mute Audio";

/// Button label navigating to the previous PDF page.
pub(crate) const LABEL_PREV_PAGE: &str = "Prev Page";

/// Button label navigating to the next PDF page.
pub(crate) const LABEL_NEXT_PAGE: &str = "Next Page";

/// Button label decreasing PDF viewer zoom.
pub(crate) const LABEL_ZOOM_OUT: &str = "Zoom -";

/// Button label increasing PDF viewer zoom.
pub(crate) const LABEL_ZOOM_IN: &str = "Zoom +";

/// Maximum logical height in pixels bounding the scrollable `EuvPdfViewer` page viewport.
pub(crate) const PDF_PAGE_MAX_HEIGHT: f32 = 420.0;

/// SVG element prefix for rectangle vector primitives.
pub(crate) const SVG_TAG_RECT: &str = "rect";

/// SVG element prefix for circle vector primitives.
pub(crate) const SVG_TAG_CIRCLE: &str = "circle";

/// SVG element prefix for line vector primitives.
pub(crate) const SVG_TAG_LINE: &str = "line";

/// SVG attribute name for explicit viewBox coordinates.
pub(crate) const SVG_ATTR_VIEW_BOX: &str = "viewBox";

/// SVG attribute name for rectangle width.
pub(crate) const SVG_ATTR_WIDTH: &str = "width";

/// SVG attribute name for rectangle height.
pub(crate) const SVG_ATTR_HEIGHT: &str = "height";

/// SVG attribute name for fill paint color.
pub(crate) const SVG_ATTR_FILL: &str = "fill";

/// SVG attribute name for stroke paint color.
pub(crate) const SVG_ATTR_STROKE: &str = "stroke";

/// SVG attribute name for stroke thickness.
pub(crate) const SVG_ATTR_STROKE_WIDTH: &str = "stroke-width";

/// SVG attribute value marking a transparent non-filled primitive.
pub(crate) const SVG_PAINT_NONE: &str = "none";

/// Default SVG rectangle fill color when `fill` is omitted.
pub(crate) const SVG_DEFAULT_RECT_FILL: &str = "#0F172A";

/// Default SVG circle fill color when `fill` is omitted.
pub(crate) const SVG_DEFAULT_CIRCLE_FILL: &str = "#38BDF8";

/// Default SVG line stroke color when `stroke` is omitted.
pub(crate) const SVG_DEFAULT_LINE_STROKE: &str = "#FFFFFF";
