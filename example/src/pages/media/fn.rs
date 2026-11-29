use super::*;

/// Mounts the complete cross-platform Media Studio page demonstrating Image, SVG, GIF, LIVE Photo, Video, Audio, PDF, and native HTML5.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Media Studio page node.
pub fn mount_media_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    state.ensure_media_loaded();
    let p: ThemePalette = tokens.get_palette();
    let link_log: Signal<String> = state.get_media_html_link_log();
    let media_loading: Signal<bool> = state.get_media_loading();
    let link_log_cb: Signal<String> = link_log;
    let media_status_text = move || -> String {
        if media_loading.get() {
            MEDIA_LOADING_STATUS.to_string()
        } else {
            MEDIA_READY_STATUS.to_string()
        }
    };
    let photo_card: NodeId = view! {
        EuvImage {
            asset: ImageAsset::sample_photo("Hero Raster Photo (PNG/BMP/WebP)")
            tokens: tokens
            height: 148.0
        }
    };
    let svg_card: NodeId = view! {
        EuvSvgView {
            document: SvgDocument::sample_svg()
            label: "Vector SVG Badge".to_string()
            tokens: tokens
        }
    };
    let gif_card: NodeId = view! {
        EuvGifPlayer {
            state: state.get_media_gif()
            tokens: tokens
        }
    };
    let live_card: NodeId = view! {
        EuvLivePhoto {
            state: state.get_media_live()
            tokens: tokens
        }
    };
    let video_card: NodeId = view! {
        EuvVideoPlayer {
            state: state.get_media_video()
            tokens: tokens
        }
    };
    let audio_card: NodeId = view! {
        EuvAudioPlayer {
            state: state.get_media_audio()
            tokens: tokens
        }
    };
    let pdf_card: NodeId = view! {
        EuvPdfViewer {
            state: state.get_media_pdf()
            tokens: tokens
        }
    };
    let html_card: NodeId = view! {
        EuvHtmlView {
            document: HtmlDocument::sample_html()
            tokens: tokens
            on_link: move |href: String| {
                let _: bool = link_log_cb.set_if_changed(format!("Opened native link: {href}"));
            }
        }
    };
    view! {
        EuvPage {
            title: "Full Cross-Platform Media Studio".to_string()
            subtitle: "Pure-Rust aspect-preserving Image, SVG, animated GIF, LIVE Photo, Video, WAV Audio waveform, multi-page PDF, and sanitized zero-JS HTML5.".to_string()
            tokens: tokens
            text {
                style: {
                    width: Length::Percent(100.0)
                    font_size: 12.0
                    color: p.get_primary()
                }
                { media_status_text }
            }
            { mount_bento_pair(photo_card, svg_card) }
            { mount_bento_pair(gif_card, live_card) }
            { mount_bento_pair(video_card, audio_card) }
            { mount_bento_pair(pdf_card, html_card) }
            text {
                style: {
                    font_size: 12.5
                    color: p.get_muted_foreground()
                }
                { move || link_log.get() }
            }
        }
    }
}
