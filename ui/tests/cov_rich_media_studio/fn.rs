use super::*;

fn reset_media_studio_env() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
}

fn create_headless_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).expect("headless app init")
}

fn find_visible_button(app: &App, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button && props.get_label().as_str() == label
                }) {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn find_visible_text_node(app: &App, exact: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.as_str() == exact
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn collect_visible_texts(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind() {
                    out.push(txt.clone());
                }
            }
            out
        },
        Vec::new(),
    )
}

fn node_center(app: &App, node_id: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.node_screen_bounds(node_id).expect("node bounds");
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

fn click_node_center(app: &mut App, node_id: NodeId) {
    let center: Point = node_center(app, node_id);
    let wid: WindowId = app.get_window_state().get_id();
    let ptr: PointerEvent = PointerEvent::mouse(center.get_x(), center.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
    let _: FrameStats = app.step_frame().expect("click frame 1");
    let _: FrameStats = app.step_frame().expect("click frame 2");
}

fn click_button_label(app: &mut App, label: &str) {
    let btn: NodeId = find_visible_button(app, label)
        .unwrap_or_else(|| panic!("expected visible button with label '{label}'"));
    click_node_center(app, btn);
}

fn dispatch_scroll_at(app: &mut App, pt: Point, delta: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    let ptr: PointerEvent = PointerEvent::mouse(pt.get_x(), pt.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
    app.dispatch_window_event(WindowEvent::Scroll(wid, delta));
    let _: FrameStats = app.step_frame().expect("scroll frame");
}

fn dispatch_key(app: &mut App, code: KeyCode, mods: Modifiers) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, false)));
    let _: FrameStats = app.step_frame().expect("key frame 1");
    let _: FrameStats = app.step_frame().expect("key frame 2");
}

fn find_first_scroll_view(app: &App) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::ScrollView) {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn find_first_input_node(app: &App) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::Input(_)) {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn find_first_canvas_with_a11y(app: &App, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if matches!(node.get_kind(), NodeKind::Canvas(_))
                    && node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_label().as_str() == label)
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

#[test]
fn media_gif_and_live_photo_real_control_clicks_and_press_hold() {
    reset_media_studio_env();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
    let tokens: ThemeTokens = theme.current_tokens();
    let gif_sig: Signal<GifAnimation> = Signal::new(GifAnimation::sample_neon_gif());
    let live_sig: Signal<LivePhotoAsset> = Signal::new(LivePhotoAsset::sample_live_photo());
    let mut app: App = create_headless_app(960, 1200);
    let theme_mount: UiThemeState = theme.clone();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                EuvGifPlayer {
                    state: gif_sig
                    tokens: tokens
                }
                EuvLivePhoto {
                    state: live_sig
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("gif live init");
    assert!(gif_sig.get_untracked().get_playing());
    assert_eq!(gif_sig.get_untracked().get_current_frame(), 0);
    click_button_label(&mut app, "Pause GIF");
    assert!(!gif_sig.get_untracked().get_playing());
    click_button_label(&mut app, "Play GIF");
    assert!(gif_sig.get_untracked().get_playing());
    click_button_label(&mut app, "Next Frame");
    assert_eq!(gif_sig.get_untracked().get_current_frame(), 1);
    click_button_label(&mut app, "Next Frame");
    assert_eq!(gif_sig.get_untracked().get_current_frame(), 2);
    assert!(!live_sig.get_untracked().get_active_motion());
    assert!(!live_sig.get_untracked().get_muted());
    click_button_label(&mut app, "Trigger LIVE");
    assert!(live_sig.get_untracked().get_active_motion());
    click_button_label(&mut app, "Stop LIVE");
    assert!(!live_sig.get_untracked().get_active_motion());
    click_button_label(&mut app, "Mute");
    assert!(live_sig.get_untracked().get_muted());
    click_button_label(&mut app, "Unmute");
    assert!(!live_sig.get_untracked().get_muted());
    let live_vp_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid)
                    && node
                        .get_handlers()
                        .handler_for(&EventKind::PointerDown(Point::default()))
                        .is_some()
                    && node
                        .get_handlers()
                        .handler_for(&EventKind::PointerUp(Point::default()))
                        .is_some()
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_height() >= 100.0
                {
                    return Point::new(
                        bounds.get_x() + bounds.get_width() * 0.5,
                        bounds.get_y() + bounds.get_height() * 0.5,
                    );
                }
            }
            Point::default()
        },
        Point::default(),
    );
    assert!(live_vp_pt.get_y() > 0.0);
    let wid: WindowId = app.get_window_state().get_id();
    let hold_ptr: PointerEvent = PointerEvent::mouse(live_vp_pt.get_x(), live_vp_pt.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, hold_ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, hold_ptr));
    let _: FrameStats = app.step_frame().expect("live hold down");
    assert!(live_sig.get_untracked().get_active_motion());
    app.dispatch_window_event(WindowEvent::PointerUp(wid, hold_ptr));
    let _: FrameStats = app.step_frame().expect("live hold up");
    assert!(!live_sig.get_untracked().get_active_motion());
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("live theme switch");
    reset_media_studio_env();
}

#[test]
fn media_video_and_audio_players_real_transport_seek_rate_and_mute_clicks() {
    reset_media_studio_env();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme.current_tokens();
    let video_sig: Signal<VideoTrack> = Signal::new(VideoTrack::sample_hdr_video());
    let audio_sig: Signal<AudioTrack> = Signal::new(AudioTrack::sample_synth_wav());
    let mut app: App = create_headless_app(960, 1200);
    let theme_mount: UiThemeState = theme.clone();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                EuvVideoPlayer {
                    state: video_sig
                    tokens: tokens
                }
                EuvAudioPlayer {
                    state: audio_sig
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("video audio init");
    assert_eq!(video_sig.get_untracked().get_state(), PlaybackState::Paused);
    click_button_label(&mut app, "Play Video");
    assert_eq!(
        video_sig.get_untracked().get_state(),
        PlaybackState::Playing
    );
    assert!(video_sig.get_untracked().get_current_time_secs() >= 0.9);
    click_button_label(&mut app, "+3s");
    let after_fwd: f32 = video_sig.get_untracked().get_current_time_secs();
    assert!(after_fwd >= 3.9);
    click_button_label(&mut app, "-3s");
    let after_back: f32 = video_sig.get_untracked().get_current_time_secs();
    assert!(after_back < after_fwd);
    click_button_label(&mut app, "1.0x");
    assert!((video_sig.get_untracked().get_playback_rate() - 1.5).abs() < 0.01);
    click_button_label(&mut app, "1.5x");
    assert!((video_sig.get_untracked().get_playback_rate() - 2.0).abs() < 0.01);
    click_button_label(&mut app, "2.0x");
    assert!((video_sig.get_untracked().get_playback_rate() - 1.0).abs() < 0.01);
    click_button_label(&mut app, "Mute");
    assert!(video_sig.get_untracked().get_muted());
    click_button_label(&mut app, "Unmute");
    assert!(!video_sig.get_untracked().get_muted());
    click_button_label(&mut app, "Pause Video");
    assert_eq!(video_sig.get_untracked().get_state(), PlaybackState::Paused);
    click_button_label(&mut app, "Play Audio");
    assert_eq!(
        audio_sig.get_untracked().get_state(),
        PlaybackState::Playing
    );
    let audio_t1: f32 = audio_sig.get_untracked().get_current_time_secs();
    assert!(audio_t1 >= 1.4);
    click_button_label(&mut app, "Seek +2s");
    let audio_t2: f32 = audio_sig.get_untracked().get_current_time_secs();
    assert!(audio_t2 >= audio_t1 + 1.9);
    click_button_label(&mut app, "Seek -2s");
    let audio_t3: f32 = audio_sig.get_untracked().get_current_time_secs();
    assert!(audio_t3 < audio_t2);
    click_button_label(&mut app, "Mute Audio");
    assert!(audio_sig.get_untracked().get_muted());
    click_button_label(&mut app, "Unmute Audio");
    assert!(!audio_sig.get_untracked().get_muted());
    click_button_label(&mut app, "Pause Audio");
    assert_eq!(audio_sig.get_untracked().get_state(), PlaybackState::Paused);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("video audio theme switch");
    reset_media_studio_env();
}

#[test]
fn media_pdf_html_image_and_svg_controls_callbacks_boundaries_and_live_theme() {
    reset_media_studio_env();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme.current_tokens();
    let pdf_sig: Signal<PdfDocument> = Signal::new(PdfDocument::sample_pdf());
    let clicked_hrefs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let hrefs_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&clicked_hrefs);
    let malformed_html: HtmlDocument = MediaCodecRegistry::parse_html(
        "<h1>Broken<p>Text<script>alert('xss')</script><a href=\"euv://safe/target\">Safe Link</a><div>",
    );
    let invalid_svg_res: Result<SvgDocument, String> =
        MediaCodecRegistry::parse_and_rasterize_svg("<not-svg><broken", 128, 128);
    assert!(invalid_svg_res.is_err());
    let fallback_svg: SvgDocument = invalid_svg_res.unwrap_or_default();
    let mut app: App = create_headless_app(960, 3200);
    let theme_mount: UiThemeState = theme.clone();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let html_valid: NodeId = EuvHtmlView::new(HtmlDocument::sample_html(), tokens)
            .on_link(move |href: String| {
                hrefs_cb.borrow_mut().push(href);
            })
            .mount();
        let html_malformed: NodeId = EuvHtmlView::new(malformed_html, tokens).mount();
        let img_contain: NodeId = EuvImage::new(ImageAsset::sample_photo("Contain Cap"), tokens)
            .fit(MediaFit::Contain)
            .caption("Custom Contain Caption".to_string())
            .mount();
        let img_cover: NodeId = EuvImage::new(ImageAsset::sample_photo("Cover"), tokens)
            .fit(MediaFit::Cover)
            .mount();
        let img_fill: NodeId = EuvImage::new(ImageAsset::sample_photo("Fill"), tokens)
            .fit(MediaFit::Fill)
            .mount();
        let img_scale: NodeId = EuvImage::new(ImageAsset::sample_photo("ScaleDown"), tokens)
            .fit(MediaFit::ScaleDown)
            .mount();
        let img_empty: NodeId = EuvImage::new(ImageAsset::default(), tokens)
            .caption("Empty 0x0 Asset".to_string())
            .mount();
        let svg_empty: NodeId =
            EuvSvgView::new(fallback_svg, "Invalid SVG Fallback".to_string(), tokens).mount();
        let svg_valid: NodeId = EuvSvgView::new(
            SvgDocument::sample_svg(),
            "Valid Vector".to_string(),
            tokens,
        )
        .mount();
        view! {
            column {
                style: col_st
                EuvPdfViewer {
                    state: pdf_sig
                    tokens: tokens
                }
                { html_valid }
                { html_malformed }
                { img_contain }
                { img_cover }
                { img_fill }
                { img_scale }
                { img_empty }
                { svg_empty }
                { svg_valid }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("pdf html image svg init");
    let total_pages: usize = pdf_sig.get_untracked().get_pages().len();
    assert!(total_pages >= 3);
    assert_eq!(pdf_sig.get_untracked().get_current_page(), 0);
    click_button_label(&mut app, "Prev Page");
    assert_eq!(pdf_sig.get_untracked().get_current_page(), 0);
    click_button_label(&mut app, "Next Page");
    assert_eq!(pdf_sig.get_untracked().get_current_page(), 1);
    click_button_label(&mut app, "Next Page");
    assert_eq!(pdf_sig.get_untracked().get_current_page(), 2);
    click_button_label(&mut app, "Next Page");
    assert_eq!(pdf_sig.get_untracked().get_current_page(), total_pages - 1);
    let init_zoom: f32 = pdf_sig.get_untracked().get_zoom();
    click_button_label(&mut app, "Zoom +");
    assert!(pdf_sig.get_untracked().get_zoom() > init_zoom);
    click_button_label(&mut app, "Zoom -");
    assert!((pdf_sig.get_untracked().get_zoom() - init_zoom).abs() < 0.01);
    click_button_label(&mut app, "Zoom -");
    assert!(pdf_sig.get_untracked().get_zoom() >= 0.75);
    click_button_label(&mut app, "Open euv Media Engine Spec");
    assert_eq!(
        clicked_hrefs.borrow().as_slice(),
        &["euv://docs/media-engine".to_string()]
    );
    let texts: Vec<String> = collect_visible_texts(&app);
    assert!(
        !texts
            .iter()
            .any(|txt: &String| txt.contains("alert('xss')")),
        "script contents must be stripped from malformed HTML"
    );
    assert!(
        texts
            .iter()
            .any(|txt: &String| txt == "Custom Contain Caption")
    );
    assert!(texts.iter().any(|txt: &String| txt == "Empty 0x0 Asset"));
    assert!(
        texts
            .iter()
            .any(|txt: &String| txt == "Invalid SVG Fallback")
    );
    theme.select_scheme(DesignScheme::Linear);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("media live theme repaint");
    reset_media_studio_env();
}

#[test]
fn standalone_markdown_primitives_and_math_canvas_interactions_overflow_and_34_themes() {
    reset_media_studio_env();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tokens: ThemeTokens = theme.current_tokens();
    let details_open: Signal<bool> = Signal::new(false);
    let toggled_tasks: Rc<RefCell<Vec<(usize, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let tasks_cb: Rc<RefCell<Vec<(usize, bool)>>> = Rc::clone(&toggled_tasks);
    let clicked_links: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let links_cb_def: Rc<RefCell<Vec<String>>> = Rc::clone(&clicked_links);
    let links_cb_fn: Rc<RefCell<Vec<String>>> = Rc::clone(&clicked_links);
    let math_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let math_root_mount: Rc<Cell<NodeId>> = Rc::clone(&math_root_cell);
    let mut app: App = create_headless_app(340, 2800);
    let theme_mount: UiThemeState = theme.clone();
    let root: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let def_list: NodeId = EuvMarkdownDefList::new(
            vec![EuvMarkdownDefItem::new(
                "Retained Scene".to_string(),
                vec!["Direct [Spec Link](https://euv.dev/spec) architecture.".to_string()],
            )],
            init_tokens,
        )
        .on_link(move |url: &str| {
            links_cb_def.borrow_mut().push(url.to_string());
        })
        .mount();
        let details_node: NodeId = EuvMarkdownDetails::new(
            "Disclosure Summary".to_string(),
            vec!["Hidden disclosure body text.".to_string()],
            details_open,
            init_tokens,
        )
        .mount();
        let divider_node: NodeId = EuvMarkdownDivider::new(init_tokens).mount();
        let footnotes_node: NodeId = EuvMarkdownFootnotes::new(
            vec![EuvMarkdownFootnote::new(
                "1".to_string(),
                "Reference note with [Docs](https://euv.dev/docs).".to_string(),
            )],
            init_tokens,
        )
        .on_link(move |url: &str| {
            links_cb_fn.borrow_mut().push(url.to_string());
        })
        .mount();
        let h1: NodeId = EuvMarkdownHeading::new(1, "Heading One".to_string(), init_tokens).mount();
        let h2: NodeId = EuvMarkdownHeading::new(2, "Heading Two".to_string(), init_tokens).mount();
        let h3: NodeId =
            EuvMarkdownHeading::new(3, "Heading Three".to_string(), init_tokens).mount();
        let h4: NodeId =
            EuvMarkdownHeading::new(4, "Heading Four".to_string(), init_tokens).mount();
        let h5: NodeId =
            EuvMarkdownHeading::new(5, "Heading Five".to_string(), init_tokens).mount();
        let h6: NodeId = EuvMarkdownHeading::new(6, "Heading Six".to_string(), init_tokens).mount();
        let unordered_list: NodeId = EuvMarkdownList::new(
            false,
            vec![
                EuvMarkdownListItem::new("Bullet Alpha".to_string(), 0, None),
                EuvMarkdownListItem::new("Nested Beta".to_string(), 1, None),
            ],
            init_tokens,
        )
        .mount();
        let ordered_list: NodeId = EuvMarkdownList::new(
            true,
            vec![
                EuvMarkdownListItem::new("Step Five".to_string(), 0, None),
                EuvMarkdownListItem::new("Step Six".to_string(), 0, None),
            ],
            init_tokens,
        )
        .start(5)
        .mount();
        let task_list: NodeId = EuvMarkdownList::new(
            false,
            vec![
                EuvMarkdownListItem::new("Task Unchecked".to_string(), 0, Some(false)),
                EuvMarkdownListItem::new("Task Checked".to_string(), 0, Some(true)),
            ],
            init_tokens,
        )
        .on_toggle_task(move |idx: usize, checked: bool| {
            tasks_cb.borrow_mut().push((idx, checked));
        })
        .mount();
        let md_math: NodeId =
            EuvMarkdownMath::new("\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}".to_string(), init_tokens)
                .mount();
        let inline_code: NodeId =
            EuvMarkdownInlineCode::new("Signal::new(42)".to_string(), init_tokens).mount();
        let wide_math: NodeId = EuvMathCanvas::new(
            "\\int_{-\\infty}^{\\infty} e^{-x^2}\\,dx + \\sum_{k=1}^{N} \\frac{a_k x^k + b_k y^k + c_k z^k}{\\sqrt{k^2 + 1}} = \\sqrt{\\pi} + \\prod_{m=1}^{M} \\left(1 + \\frac{1}{m^2}\\right)"
                .to_string(),
            init_tokens,
        )
        .mount();
        math_root_mount.set(wide_math);
        let malformed_a: NodeId =
            EuvMathCanvas::new("\\frac{1}{".to_string(), init_tokens).mount();
        let malformed_b: NodeId =
            EuvMathCanvas::new("\\sqrt{x + {{{".to_string(), init_tokens).mount();
        let malformed_empty: NodeId = EuvMathCanvas::new(String::new(), init_tokens).mount();
        view! {
            column {
                style: col_st
                { def_list }
                { details_node }
                { divider_node }
                { footnotes_node }
                { h1 }
                { h2 }
                { h3 }
                { h4 }
                { h5 }
                { h6 }
                { unordered_list }
                { ordered_list }
                { task_list }
                { md_math }
                { inline_code }
                { wide_math }
                { malformed_a }
                { malformed_b }
                { malformed_empty }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("md primitives init");
    let h1_size: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let n: NodeId = find_visible_text_node(&app, "Heading One").expect("h1 text");
            tree.get_node(n)
                .expect("h1")
                .style_ref()
                .get_text()
                .get_font_size()
        },
        0.0,
    );
    let h6_size: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let n: NodeId = find_visible_text_node(&app, "Heading Six").expect("h6 text");
            tree.get_node(n)
                .expect("h6")
                .style_ref()
                .get_text()
                .get_font_size()
        },
        0.0,
    );
    assert!(h1_size > h6_size);
    assert!(!details_open.get_untracked());
    assert!(find_visible_text_node(&app, "Hidden disclosure body text.").is_none());
    let summary_node: NodeId =
        find_visible_text_node(&app, "Disclosure Summary").expect("summary text");
    click_node_center(&mut app, summary_node);
    assert!(details_open.get_untracked());
    assert!(find_visible_text_node(&app, "Hidden disclosure body text.").is_some());
    click_node_center(&mut app, summary_node);
    assert!(!details_open.get_untracked());
    let task_node: NodeId = find_visible_text_node(&app, "Task Unchecked").expect("task item text");
    click_node_center(&mut app, task_node);
    assert_eq!(toggled_tasks.borrow().as_slice(), &[(0usize, true)]);
    let math_id: NodeId = math_root_cell.get();
    let math_center: Point = node_center(&app, math_id);
    dispatch_scroll_at(&mut app, math_center, Point::new(80.0, 0.0));
    let math_scroll_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(math_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_x())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(math_scroll_x >= 0.0 && math_scroll_x.is_finite());
    for bad_latex in ["\\frac{1}{", "\\sqrt{", "{{{", "", "\\left(\\right"] {
        let ast: MathNode = EuvMathCanvas::parse_latex(bad_latex);
        let metrics: MathBoxMetrics = EuvMathCanvas::measure_node(&ast, 16.0);
        assert!(metrics.get_width().is_finite() && metrics.get_width() >= 0.0);
        assert!(metrics.total_height().is_finite() && metrics.total_height() >= 0.0);
    }
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let mut visited: usize = 0;
    let mut prev_tokens: ThemeTokens = init_tokens;
    for scheme in DesignScheme::all() {
        for mode in modes.into_iter() {
            theme.select_scheme(scheme);
            let pref: ThemeModePreference = match mode {
                ThemeMode::Light => ThemeModePreference::Light,
                ThemeMode::Dark => ThemeModePreference::Dark,
            };
            theme.set_mode_preference(pref, false);
            let next_tokens: ThemeTokens = theme.current_tokens();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::remap_subtree_in_place(tree, root, prev_tokens, next_tokens);
                },
                (),
            );
            prev_tokens = next_tokens;
            let stats: FrameStats = app.step_frame().expect("math 34-theme repaint");
            assert_ne!(stats.get_frame_hash(), 0);
            visited += 1;
        }
    }
    assert_eq!(visited, 34);
    reset_media_studio_env();
}

#[test]
fn ai_dev_chat_composer_and_thread_interactions_multiline_model_switch_and_100_messages() {
    reset_media_studio_env();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let draft_sig: Signal<String> = Signal::new(String::new());
    let streaming_sig: Signal<bool> = Signal::new(false);
    let model_sig: Signal<usize> = Signal::new(0);
    let sent_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent_log);
    let stopped_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let stopped_cb: Rc<Cell<usize>> = Rc::clone(&stopped_count);
    let disabled_draft: Signal<String> = Signal::new("Blocked draft".to_string());
    let disabled_stream: Signal<bool> = Signal::new(false);
    let disabled_model: Signal<usize> = Signal::new(0);
    let disabled_sent: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let disabled_sent_cb: Rc<Cell<usize>> = Rc::clone(&disabled_sent);
    let mut initial_msgs: Vec<ChatMessageData> = Vec::with_capacity(100);
    for idx in 0..100usize {
        let role: ChatRole = if idx % 2 == 0 {
            ChatRole::User
        } else {
            ChatRole::Assistant
        };
        initial_msgs.push(ChatMessageData::new(
            format!("msg-{idx}"),
            role,
            format!("Author {idx}"),
            format!("12:{:02}", idx % 60),
            format!("Message payload line #{idx} for 100-message chat thread verification."),
        ));
    }
    let thread_msgs: Signal<Vec<ChatMessageData>> = Signal::new(initial_msgs);
    let mut app: App = create_headless_app(960, 1200);
    let _: NodeId = app.mount(move || {
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let active_composer: NodeId = EuvChatComposer::new(draft_sig, streaming_sig, tokens)
            .models(vec![
                "Model-Alpha".to_string(),
                "Model-Beta".to_string(),
                "Model-Gamma".to_string(),
            ])
            .selected_model(model_sig)
            .on_send(move |text: &str| {
                sent_cb.borrow_mut().push(text.to_string());
            })
            .on_stop(move || {
                stopped_cb.set(stopped_cb.get() + 1);
            })
            .mount();
        let disabled_composer: NodeId =
            EuvChatComposer::new(disabled_draft, disabled_stream, tokens)
                .models(vec!["Locked-Model".to_string(), "Other-Model".to_string()])
                .selected_model(disabled_model)
                .disabled(true)
                .on_send(move |_: &str| {
                    disabled_sent_cb.set(disabled_sent_cb.get() + 1);
                })
                .mount();
        let thread: NodeId = EuvChatThread::new(thread_msgs, tokens)
            .max_height(260.0)
            .mount();
        view! {
            column {
                style: col_st
                { active_composer }
                { disabled_composer }
                { thread }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("chat init");
    click_button_label(&mut app, "Model-Alpha");
    assert_eq!(model_sig.get_untracked(), 1);
    let active_input: NodeId = find_first_input_node(&app).expect("composer input");
    click_node_center(&mut app, active_input);
    let long_multiline: String = (0..12usize)
        .map(|line_idx: usize| format!("Line {line_idx}: multiline composer content"))
        .collect::<Vec<String>>()
        .join("\n");
    let _: bool = draft_sig.set(long_multiline);
    let _: FrameStats = app.step_frame().expect("multiline draft frame");
    let input_h: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(active_input)
                .map(|r: Rect| r.get_height())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(input_h <= 180.0 + 8.0);
    let input_pt: Point = node_center(&app, active_input);
    dispatch_scroll_at(&mut app, input_pt, Point::new(0.0, 48.0));
    let shift_mods: Modifiers = Modifiers::new(true, false, false, false);
    dispatch_key(&mut app, KeyCode::Enter, shift_mods);
    assert!(sent_log.borrow().is_empty());
    let count_visible_send: fn(&App) -> usize = |app_ref: &App| -> usize {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut total: usize = 0;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid)
                        && node.a11y_props_ref().is_some_and(|p: &A11yProps| {
                            p.get_role() == A11yRole::Button && p.get_label().as_str() == "Send"
                        })
                    {
                        total += 1;
                    }
                }
                total
            },
            0,
        )
    };
    let send_before_stream: usize = count_visible_send(&app);
    let _: bool = draft_sig.set(String::new());
    let _: bool = streaming_sig.set(true);
    let _: FrameStats = app.step_frame().expect("streaming frame");
    assert_eq!(
        count_visible_send(&app) + 1,
        send_before_stream,
        "streaming composer must hide its Send button while showing Stop"
    );
    assert!(find_visible_button(&app, "Stop").is_some());
    click_button_label(&mut app, "Stop");
    assert_eq!(stopped_count.get(), 1);
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().expect("stop stream frame");
    assert_eq!(count_visible_send(&app), send_before_stream);
    click_button_label(&mut app, "Locked-Model");
    assert_eq!(disabled_model.get_untracked(), 0);
    assert_eq!(disabled_sent.get(), 0);
    let thread_scroll: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let mut found: Option<NodeId> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::ScrollView)
                    {
                        found = Some(nid);
                    }
                }
                found
            },
            None,
        )
        .expect("chat thread scroll");
    let thread_pt: Point = node_center(&app, thread_scroll);
    dispatch_scroll_at(&mut app, thread_pt, Point::new(0.0, -120.0));
    let _: FrameStats = app.step_frame().expect("jump pill frame");
    assert!(find_visible_button(&app, "Jump to latest").is_some());
    click_button_label(&mut app, "Jump to latest");
    assert!(find_visible_button(&app, "Jump to latest").is_none());
    reset_media_studio_env();
}

#[test]
fn ai_dev_diff_log_json_and_rich_toolbar_interactions_scroll_and_boundaries() {
    reset_media_studio_env();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut old_lines: String = String::new();
    let mut new_lines: String = String::new();
    for idx in 0..80usize {
        old_lines.push_str(&format!(
            "let long_identifier_alpha_{idx:03}: usize = compute_wide_matrix_value({idx}, \"original_payload_segment_for_horizontal_scroll\");\n"
        ));
        if idx % 5 == 0 {
            new_lines.push_str(&format!(
                "let long_identifier_beta_{idx:03}: usize = compute_wide_matrix_value({idx}, \"modified_payload_segment_for_horizontal_scroll\");\n"
            ));
        } else {
            new_lines.push_str(&format!(
                "let long_identifier_alpha_{idx:03}: usize = compute_wide_matrix_value({idx}, \"original_payload_segment_for_horizontal_scroll\");\n"
            ));
        }
    }
    let mut log_vec: Vec<LogEntry> = Vec::with_capacity(60);
    for idx in 0..60u64 {
        let lvl: LogLevel = if idx % 3 == 0 {
            LogLevel::Error
        } else {
            LogLevel::Info
        };
        log_vec.push(LogEntry::new(
            idx,
            format!("12:00:{:02}", idx % 60),
            lvl,
            "worker".to_string(),
            format!("Structured log record #{idx}"),
        ));
    }
    let log_sig: Signal<Vec<LogEntry>> = Signal::new(log_vec);
    let cleared_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let cleared_cb: Rc<Cell<usize>> = Rc::clone(&cleared_hits);
    let mut deep_json: String = String::new();
    for _ in 0..72usize {
        deep_json.push_str("{\"k\":");
    }
    deep_json.push('1');
    for _ in 0..72usize {
        deep_json.push('}');
    }
    let valid_json: String = "{\"service\":\"euv\",\"metrics\":{\"fps\":120,\"nodes\":42},\"items\":[1,2,3,4,5,6,7,8,9,10]}".to_string();
    let active_formats: Signal<Vec<RichFormatAction>> = Signal::new(vec![RichFormatAction::Bold]);
    let can_undo: Signal<bool> = Signal::new(false);
    let can_redo: Signal<bool> = Signal::new(false);
    let toolbar_actions: Rc<RefCell<Vec<RichFormatAction>>> = Rc::new(RefCell::new(Vec::new()));
    let toolbar_cb: Rc<RefCell<Vec<RichFormatAction>>> = Rc::clone(&toolbar_actions);
    let mut app: App = create_headless_app(1100, 3400);
    let _: NodeId = app.mount(move || {
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let diff_node: NodeId = EuvDiffViewer::new(old_lines, new_lines, tokens)
            .mode(DiffViewMode::Unified)
            .max_height(180.0)
            .mount();
        let log_node: NodeId = EuvLogViewer::new(log_sig, tokens)
            .viewport_height(140.0)
            .on_clear(move || {
                cleared_cb.set(cleared_cb.get() + 1);
            })
            .mount();
        let json_valid_node: NodeId = EuvJsonTree::new(valid_json, tokens)
            .title("Valid JSON".to_string())
            .mount();
        let json_deep_node: NodeId = EuvJsonTree::new(deep_json, tokens)
            .title("Deep JSON".to_string())
            .mount();
        let json_invalid_node: NodeId = EuvJsonTree::new("{broken: [1, 2".to_string(), tokens)
            .title("Broken JSON".to_string())
            .mount();
        let toolbar_node: NodeId = EuvRichTextToolbar::new(active_formats, tokens)
            .can_undo(can_undo)
            .can_redo(can_redo)
            .on_action(move |act: RichFormatAction| {
                toolbar_cb.borrow_mut().push(act);
            })
            .mount();
        view! {
            column {
                style: col_st
                { diff_node }
                { log_node }
                { json_valid_node }
                { json_deep_node }
                { json_invalid_node }
                { toolbar_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("ai dev init");
    let diff_scroll: NodeId = find_first_scroll_view(&app).expect("diff scroll view");
    let diff_pt: Point = node_center(&app, diff_scroll);
    dispatch_scroll_at(&mut app, diff_pt, Point::new(40.0, 96.0));
    click_button_label(&mut app, "Side-by-Side");
    let after_sbs_texts: Vec<String> = collect_visible_texts(&app);
    assert!(after_sbs_texts.iter().any(|txt: &String| txt == "Original"));
    click_button_label(&mut app, "Unified");
    let log_scroll: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid)
                        && matches!(node.get_kind(), NodeKind::ScrollView)
                        && node
                            .a11y_props_ref()
                            .is_some_and(|props: &A11yProps| props.get_role() == A11yRole::List)
                    {
                        return Some(nid);
                    }
                }
                None
            },
            None,
        )
        .expect("log scroll");
    let log_pt: Point = node_center(&app, log_scroll);
    dispatch_scroll_at(&mut app, log_pt, Point::new(0.0, -48.0));
    assert!(find_visible_button(&app, "Paused").is_some());
    click_button_label(&mut app, "INFO");
    click_button_label(&mut app, "Clear");
    assert!(log_sig.get_untracked().is_empty());
    assert_eq!(cleared_hits.get(), 1);
    let json_scroll: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut last_sv: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid)
                    && matches!(node.get_kind(), NodeKind::ScrollView)
                    && nid != diff_scroll
                    && nid != log_scroll
                {
                    last_sv = Some(nid);
                    break;
                }
            }
            last_sv
        },
        None,
    );
    if let Some(jsv) = json_scroll {
        let jsv_pt: Point = node_center(&app, jsv);
        dispatch_scroll_at(&mut app, jsv_pt, Point::new(0.0, 36.0));
    }
    let json_search_input: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid)
                    && let NodeKind::Input(input_state) = node.get_kind()
                    && input_state.get_placeholder().contains("Filter keys")
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    );
    if let Some(search_id) = json_search_input {
        click_node_center(&mut app, search_id);
        let wid_json: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::TextInput(wid_json, "fps".to_string()));
        let _: FrameStats = app.step_frame().expect("json search filter frame");
        let filtered_texts: Vec<String> = collect_visible_texts(&app);
        assert!(
            filtered_texts
                .iter()
                .any(|txt: &String| txt.contains("fps"))
        );
    }
    click_button_label(&mut app, "Collapse all");
    click_button_label(&mut app, "Expand all");
    click_button_label(&mut app, "Toggle bold formatting");
    click_button_label(&mut app, "Toggle italic formatting");
    click_button_label(&mut app, "Toggle inline code formatting");
    click_button_label(&mut app, "Undo last edit");
    click_button_label(&mut app, "Redo last edit");
    assert_eq!(
        toolbar_actions.borrow().as_slice(),
        &[
            RichFormatAction::Bold,
            RichFormatAction::Italic,
            RichFormatAction::Code
        ]
    );
    let _: bool = can_undo.set(true);
    let _: bool = can_redo.set(true);
    let _: FrameStats = app.step_frame().expect("undo redo enabled");
    click_button_label(&mut app, "Undo last edit");
    click_button_label(&mut app, "Redo last edit");
    assert_eq!(
        toolbar_actions.borrow().as_slice(),
        &[
            RichFormatAction::Bold,
            RichFormatAction::Italic,
            RichFormatAction::Code,
            RichFormatAction::Undo,
            RichFormatAction::Redo
        ]
    );
    reset_media_studio_env();
}

#[test]
fn echart_mermaid_dev_inspector_and_studio_viewports_interactions_malformed_and_theme() {
    reset_media_studio_env();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
    let tokens: ThemeTokens = theme.current_tokens();
    let nan_chart_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Boundary Chart"))
        .toolbox(EuvChartToolbox::default())
        .x_axis(EuvChartAxis::category(vec![
            "A".to_string(),
            "B".to_string(),
            "C".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "NaNSeries",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                f32::NAN,
                f32::INFINITY,
                42.0,
            ])),
        ));
    let fluid_solver: Signal<EuvFluidSolverKind> = Signal::new(EuvFluidSolverKind::OceanBuoyancy);
    let fluid_fs: Signal<bool> = Signal::new(false);
    let fluid_status: Signal<String> = Signal::new(String::new());
    let rt_preset: Signal<EuvRaytracePreset> = Signal::new(EuvRaytracePreset::CornellBox);
    let rt_mode: Signal<RtIntegratorMode> = Signal::new(RtIntegratorMode::PathTrace);
    let rt_denoise: Signal<bool> = Signal::new(true);
    let rt_fs: Signal<bool> = Signal::new(false);
    let rt_stats: Signal<RaytraceStats> = Signal::new(RaytraceStats::default());
    let studio_toggle: Signal<bool> = Signal::new(true);
    let mut app: App = create_headless_app(1200, 4000);
    let theme_mount: UiThemeState = theme.clone();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let chart_node: NodeId = EuvEChart::new(nan_chart_opt, tokens)
            .style(style! {
                Height::Size(Length::Number(200.0))
            })
            .mount();
        let empty_chart: NodeId = EuvEChart::new(EuvChartOption::default(), tokens)
            .style(style! {
                Height::Size(Length::Number(140.0))
            })
            .mount();
        let mermaid_valid: NodeId =
            EuvMermaid::new("flowchart LR\nStart --> Finish".to_string(), tokens).mount();
        let mermaid_malformed: NodeId =
            EuvMermaid::new("<<<invalid syntax>>>\n-->".to_string(), tokens).mount();
        let hud_tl: NodeId = EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens)
            .corner(EuvInspectorCorner::TopLeft)
            .compact(true)
            .mount();
        let hud_tr: NodeId = EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens)
            .corner(EuvInspectorCorner::TopRight)
            .mount();
        let hud_bl: NodeId = EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens)
            .corner(EuvInspectorCorner::BottomLeft)
            .compact(true)
            .mount();
        let hud_br: NodeId = EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens)
            .corner(EuvInspectorCorner::BottomRight)
            .mount();
        let fluid_vp: NodeId = EuvFluidViewport::new(tokens)
            .solver_sig(fluid_solver)
            .fullscreen_sig(fluid_fs)
            .status_sig(fluid_status)
            .min_height(160.0)
            .mount();
        let rt_vp: NodeId = EuvRaytraceViewport::new(tokens)
            .preset_sig(rt_preset)
            .integrator_sig(rt_mode)
            .denoiser_sig(rt_denoise)
            .fullscreen_sig(rt_fs)
            .stats_sig(rt_stats)
            .render_width(80)
            .render_height(45)
            .min_height(160.0)
            .mount();
        let studio: NodeId = EuvSceneStudio::new("Studio Check".to_string(), rt_vp, tokens)
            .wrap_viewport_frame(false)
            .inspector_groups(vec![
                EuvPropertyGroup::new("Render".to_string())
                    .field(EuvPropertyField::bool_field("Denoise", studio_toggle)),
            ])
            .telemetry_items(vec![EuvDescriptionItem::new(
                "Mode".to_string(),
                "Software".to_string(),
            )])
            .mount();
        view! {
            column {
                style: col_st
                { chart_node }
                { empty_chart }
                { mermaid_valid }
                { mermaid_malformed }
                { hud_tl }
                { hud_tr }
                { hud_bl }
                { hud_br }
                { fluid_vp }
                { studio }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("studio init");
    click_button_label(&mut app, FULLSCREEN_BTN_ENTER_LABEL);
    assert!(is_fullscreen_active());
    dispatch_key(&mut app, KeyCode::Escape, Modifiers::default());
    assert!(!is_fullscreen_active());
    assert_eq!(
        app.get_window_state().get_fullscreen(),
        FullscreenMode::Windowed
    );
    let fluid_canvas: NodeId =
        find_first_canvas_with_a11y(&app, "Interactive Fluid Simulation Canvas")
            .expect("fluid canvas");
    let fc: Point = node_center(&app, fluid_canvas);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(fc.get_x(), fc.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fc.get_x() + 24.0, fc.get_y() - 12.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(fc.get_x() + 24.0, fc.get_y() - 12.0),
    ));
    let _: FrameStats = app.step_frame().expect("fluid drag frame");
    dispatch_key(&mut app, KeyCode::Character('2'), Modifiers::default());
    assert_eq!(fluid_solver.get_untracked(), EuvFluidSolverKind::SphLiquid);
    dispatch_key(&mut app, KeyCode::Character('3'), Modifiers::default());
    assert_eq!(fluid_solver.get_untracked(), EuvFluidSolverKind::MacDye);
    dispatch_key(&mut app, KeyCode::Space, Modifiers::default());
    let rt_canvas: NodeId =
        find_first_canvas_with_a11y(&app, "Interactive Raytrace Canvas").expect("rt canvas");
    let rc: Point = node_center(&app, rt_canvas);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(rc.get_x(), rc.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(rc.get_x() + 30.0, rc.get_y() + 10.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(rc.get_x() + 30.0, rc.get_y() + 10.0),
    ));
    let _: FrameStats = app.step_frame().expect("rt orbit frame");
    assert!(rt_stats.get_untracked().get_total_rays() > 0);
    dispatch_key(&mut app, KeyCode::Character('2'), Modifiers::default());
    assert_eq!(rt_preset.get_untracked(), EuvRaytracePreset::GlassGallery);
    dispatch_key(&mut app, KeyCode::Character('m'), Modifiers::default());
    assert_eq!(rt_mode.get_untracked(), RtIntegratorMode::Whitted);
    dispatch_key(&mut app, KeyCode::Character('d'), Modifiers::default());
    assert!(!rt_denoise.get_untracked());
    theme.select_scheme(DesignScheme::Material);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("studio theme switch");
    reset_media_studio_env();
}
