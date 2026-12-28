use super::*;

/// Responsive cross-platform static image component with format badge and optional caption.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvImage {
    /// Decoded static image asset.
    pub(crate) asset: ImageAsset,
    /// Visual box-fitting strategy (`Contain`, `Cover`, `Fill`, `ScaleDown`).
    #[get(type(copy))]
    pub(crate) fit: MediaFit,
    /// Optional caption displayed below the image.
    pub(crate) caption: String,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides controlling viewport height (`height: Length::Number(...)`) and container appearance.
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Native vector SVG viewer displaying a parsed and rasterized `SvgDocument`.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvSvgView {
    /// Parsed and rasterized SVG document.
    pub(crate) document: SvgDocument,
    /// Display label.
    pub(crate) label: String,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides controlling viewport height (`height: Length::Number(...)`) and container appearance.
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Interactive multi-frame animated GIF player with Play/Pause and single-frame stepping.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvGifPlayer {
    /// Reactive GIF animation state signal.
    #[get(type(copy))]
    pub(crate) state: Signal<GifAnimation>,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides controlling viewport height (`height: Length::Number(...)`) and container appearance.
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Interactive Apple/Android-style LIVE Photo viewer supporting press-and-hold and button-triggered motion bursts.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvLivePhoto {
    /// Reactive LIVE Photo asset signal.
    #[get(type(copy))]
    pub(crate) state: Signal<LivePhotoAsset>,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides controlling viewport height (`height: Length::Number(...)`) and container appearance.
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Cross-platform interactive video player with timeline scrubbing, speed, mute, captions, and transport controls.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvVideoPlayer {
    /// Reactive video track signal.
    #[get(type(copy))]
    pub(crate) state: Signal<VideoTrack>,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides controlling viewport height (`height: Length::Number(...)`) and container appearance.
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Studio audio player with a 48-bar reactive waveform visualizer, scrub slider, mute, and timecode readout.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvAudioPlayer {
    /// Reactive audio track signal.
    #[get(type(copy))]
    pub(crate) state: Signal<AudioTrack>,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Multi-page native PDF document viewer with page navigation and zoom controls.
#[component]
#[derive(Clone, Data, Debug, Props)]
pub struct EuvPdfViewer {
    /// Reactive PDF document signal.
    #[get(type(copy))]
    pub(crate) state: Signal<PdfDocument>,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Sanitized native HTML5 renderer compiling parsed `HtmlDocument` blocks directly into `euv` scene nodes.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct EuvHtmlView {
    /// Parsed sanitized HTML document.
    pub(crate) document: HtmlDocument,
    /// Optional callback invoked with the clicked `href` URL when a hyperlink is activated.
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link: Option<HtmlLinkCallback>,
    /// Resolved theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Cached live-DPR SVG vector display-list entry keyed by logical bounds, DPI scale bits, and physical pixel dimensions.
pub(crate) struct SvgPaintCacheEntry {
    /// Logical canvas bounds when cached.
    pub(crate) bounds: Rect,
    /// Display DPI scale factor raw `f32` bits when cached.
    pub(crate) scale_bits: u32,
    /// Resolved physical pixel width when cached.
    pub(crate) physical_width: u32,
    /// Resolved physical pixel height when cached.
    pub(crate) physical_height: u32,
    /// Cached vector draw commands.
    pub(crate) commands: Vec<DrawCommand>,
}
