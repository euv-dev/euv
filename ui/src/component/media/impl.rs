use super::*;

/// Constructors and fluent builders for `EuvImage`.
impl EuvImage {
    /// Creates a new `EuvImage` with sensible defaults (`MediaFit::Contain`, `160px` height).
    ///
    /// # Arguments
    ///
    /// - `ImageAsset` - Decoded image asset.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvImage`.
    #[must_use]
    pub fn new(asset: ImageAsset, tokens: ThemeTokens) -> Self {
        let cap: String = asset.get_alt_text().clone();
        Self {
            asset,
            fit: MediaFit::Contain,
            caption: cap,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvImage`].
impl EuvImage {
    /// Renders `EuvImage` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let inner_radius: f32 = concentric_radius(geometry.get_radius_lg(), SPACE_MD);
        let parts: &EuvPartStyles = self.get_parts();
        let h_px: f32 = resolve_media_viewport_height(self.get_style(), parts, 160.0);
        let format_lbl: String = self.get_asset().get_metadata().get_format_label().clone();
        let img_buf: ImageBuffer = self.get_asset().get_buffer().clone();
        let caption: String = if self.get_caption().is_empty() {
            self.get_asset().get_alt_text().clone()
        } else {
            self.get_caption().clone()
        };
        let aspect: f32 =
            (img_buf.get_width().max(1) as f32) / (img_buf.get_height().max(1) as f32);
        let fit_w: f32 = (h_px * aspect).round().max(48.0);
        let column_twelfth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            strip_media_viewport_height_for_card_root(self.get_style()),
        );
        let row_eleventh_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let text_seventeenth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geometry.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
            },
        );
        let row_twelfth_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(h_px))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(palette.get_media_surface())
                Paint::Radius(Length::Number(inner_radius))
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let image_fifth_style: Style = style! {
            Width::Size(Length::Number(fit_w))
            Width::Max(Length::Percent(100.0))
            Height::Size(Length::Number(h_px))
        };
        view! {
            column {
                style: column_twelfth_style
                row {
                    style: row_eleventh_style
                    text {
                        style: text_seventeenth_style
                        { caption }
                    }
                    EuvBadge {
                        label: format_lbl
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                }
                row {
                    style: row_twelfth_style
                    image {
                        source: img_buf
                        style: image_fifth_style
                    }
                }
            }
        }
    }
}

/// Constructors for `EuvSvgView`.
impl EuvSvgView {
    /// Creates a native `EuvSvgView` for `document`.
    ///
    /// # Arguments
    ///
    /// - `SvgDocument` - Parsed and rasterized SVG vector asset.
    /// - `String` - Display label.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvSvgView`.
    #[must_use]
    pub fn new(document: SvgDocument, label: String, tokens: ThemeTokens) -> Self {
        Self {
            document,
            label,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvSvgView`].
impl EuvSvgView {
    /// Renders `EuvSvgView` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let inner_radius: f32 = concentric_radius(geometry.get_radius_lg(), SPACE_MD);
        let badge_txt: String = format!(
            "SVG · {}×{} · {} prims",
            self.get_document().get_view_box_width() as u32,
            self.get_document().get_view_box_height() as u32,
            self.get_document().get_primitive_count()
        );
        let label: String = self.get_label().clone();
        let svg_doc: Rc<SvgDocument> = Rc::new(self.get_document().clone());
        let parts: &EuvPartStyles = self.get_parts();
        let svg_h: f32 = resolve_media_viewport_height(self.get_style(), parts, 160.0);
        let svg_aspect: f32 =
            (svg_doc.get_view_box_width().max(1.0)) / (svg_doc.get_view_box_height().max(1.0));
        let svg_fit_w: f32 = (svg_h * svg_aspect).round().max(48.0);
        let svg_cache: RefCell<Option<SvgPaintCacheEntry>> = RefCell::new(None);
        let paint_svg = move |bounds: Rect, draw_commands: &mut DisplayList| {
            let live_scale: f32 = ViewportMetrics::clamp_scale(draw_commands.get_scale_factor());
            let (phys_w, phys_h): (u32, u32) = resolve_svg_physical_dimensions(bounds, live_scale);
            let scale_bits: u32 = live_scale.to_bits();
            if let Ok(guard) = svg_cache.try_borrow()
                && let Some(cached) = guard.as_ref()
                && cached.bounds == bounds
                && cached.scale_bits == scale_bits
                && cached.physical_width == phys_w
                && cached.physical_height == phys_h
            {
                draw_commands
                    .get_mut_commands()
                    .extend_from_slice(cached.commands.as_slice());
                return;
            }
            let mut scratch: DisplayList = DisplayList::default();
            scratch.reset(
                Size::new(bounds.get_width(), bounds.get_height()),
                live_scale,
            );
            let _: usize = paint_svg_document_lossless(&svg_doc, bounds, &mut scratch);
            let cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
            draw_commands
                .get_mut_commands()
                .extend_from_slice(cmds.as_slice());
            if let Ok(mut guard) = svg_cache.try_borrow_mut() {
                *guard = Some(SvgPaintCacheEntry {
                    bounds,
                    scale_bits,
                    physical_width: phys_w,
                    physical_height: phys_h,
                    commands: cmds,
                });
            }
        };
        let column_eleventh_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            strip_media_viewport_height_for_card_root(self.get_style()),
        );
        let row_ninth_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let text_sixteenth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geometry.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
            },
        );
        let row_tenth_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(svg_h))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(palette.get_media_surface())
                Paint::Radius(Length::Number(inner_radius))
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let svg_canvas_style: Style = style! {
            Width::Size(Length::Number(svg_fit_w))
            Width::Max(Length::Percent(100.0))
            Height::Size(Length::Number(svg_h))
        };
        view! {
            column {
                style: column_eleventh_style
                row {
                    style: row_ninth_style
                    text {
                        style: text_sixteenth_style
                        { label }
                    }
                    EuvBadge {
                        label: badge_txt
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                }
                row {
                    style: row_tenth_style
                    canvas {
                        style: svg_canvas_style
                        painter: paint_svg
                    }
                }
            }
        }
    }
}

/// Constructors for `EuvGifPlayer`.
impl EuvGifPlayer {
    /// Creates an interactive animated GIF player bound to `state`.
    ///
    /// # Arguments
    ///
    /// - `Signal<GifAnimation>` - Reactive GIF animation signal.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvGifPlayer`.
    #[must_use]
    pub fn new(state: Signal<GifAnimation>, tokens: ThemeTokens) -> Self {
        Self {
            state,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvGifPlayer`].
impl EuvGifPlayer {
    /// Renders `EuvGifPlayer` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let inner_radius: f32 = concentric_radius(init_g.get_radius_lg(), SPACE_MD);
        let sig: Signal<GifAnimation> = self.get_state();
        let parts: &EuvPartStyles = self.get_parts();
        let h_px: f32 = resolve_media_viewport_height(self.get_style(), parts, 150.0);
        let init_anim: GifAnimation = sig.get_untracked();
        let init_total: usize = init_anim.get_frames().len().max(1);
        let init_cur: usize = (init_anim.get_current_frame() % init_total) + 1;
        let init_playing: bool = init_anim.get_playing();
        let init_buf: ImageBuffer = init_anim.active_image();
        let init_aspect: f32 =
            (init_buf.get_width().max(1) as f32) / (init_buf.get_height().max(1) as f32);
        let init_fit_w: f32 = (h_px * init_aspect).round().max(48.0);
        let on_toggle_gif = move |_: &Event| {
            let mut next: GifAnimation = sig.get_untracked();
            let cur_p: bool = next.get_playing();
            next.set_playing(!cur_p);
            let _: bool = sig.set(next);
        };
        let on_next_frame = move |_: &Event| {
            let mut next: GifAnimation = sig.get_untracked();
            next.next_frame();
            let _: bool = sig.set(next);
        };
        let text_title_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(init_g.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(init_p.get_card_foreground())
            },
        );
        let title_node: NodeId = view! {
            text {
                style: text_title_style
                { init_anim.get_metadata().get_title().clone() }
            }
        };
        let badge_node: NodeId = view! {
            EuvBadge {
                label: format!("GIF · Frame {init_cur}/{init_total}")
                tone: if init_playing { EuvTone::Success } else { EuvTone::Neutral }
                tokens: init_tok
            }
        };
        let row_hdr_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let header_row: NodeId = view! {
            row {
                style: row_hdr_style
                { title_node }
                { badge_node }
            }
        };
        let image_style: Style = style! {
            Width::Size(Length::Number(init_fit_w))
            Width::Max(Length::Percent(100.0))
            Height::Size(Length::Number(h_px))
        };
        let image_node: NodeId = view! {
            image {
                source: init_buf
                style: image_style
            }
        };
        let viewport_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(h_px))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(init_p.get_media_surface())
                Paint::Radius(Length::Number(inner_radius))
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let viewport_row: NodeId = view! {
            row {
                style: viewport_style
                { image_node }
            }
        };
        let toggle_btn: NodeId = view! {
            EuvButton {
                label: if init_playing {
                    LABEL_PAUSE_GIF.to_string()
                } else {
                    LABEL_PLAY_GIF.to_string()
                }
                tokens: init_tok
                small()
                on_click: on_toggle_gif
            }
        };
        let next_btn: NodeId = view! {
            EuvButton {
                label: LABEL_NEXT_FRAME.to_string()
                tokens: init_tok
                secondary()
                small()
                on_click: on_next_frame
            }
        };
        let controls_row: NodeId = view! {
            EuvActionRow {
                { toggle_btn }
                { next_btn }
            }
        };
        let column_tenth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(init_p.get_card())
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Paint::Radius(Length::Number(init_g.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            strip_media_viewport_height_for_card_root(self.get_style()),
        );
        let root: NodeId = view! {
            column {
                style: column_tenth_style
                { header_row }
                { viewport_row }
                { controls_row }
            }
        };
        let scene_gif: SceneHandle = ctx.get_scene().clone();
        let first_run: Cell<bool> = Cell::new(true);
        let prev_playing: Cell<bool> = Cell::new(init_playing);
        let (gif_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let anim: GifAnimation = sig.get();
                if first_run.replace(false) {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let total_f: usize = anim.get_frames().len().max(1);
                let cur_f: usize = (anim.get_current_frame() % total_f) + 1;
                let is_playing: bool = anim.get_playing();
                let gif_buf: ImageBuffer = anim.active_image();
                let gif_aspect: f32 =
                    (gif_buf.get_width().max(1) as f32) / (gif_buf.get_height().max(1) as f32);
                let gif_fit_w: f32 = (h_px * gif_aspect).round().max(48.0);
                let title_str: String = anim.get_metadata().get_title().clone();
                let badge_lbl: String = format!("GIF · Frame {cur_f}/{total_f}");
                let badge_tone: EuvTone = if is_playing {
                    EuvTone::Success
                } else {
                    EuvTone::Neutral
                };
                let playing_changed: bool = prev_playing.replace(is_playing) != is_playing;
                scene_gif.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text(title_node, title_str);
                        update_media_badge_in_tree(tree, badge_node, badge_lbl, badge_tone, live_p);
                        tree.set_image(image_node, gif_buf);
                        if let Some(img_n) = tree.get_node_mut(image_node) {
                            let _: &mut LayoutStyle = img_n
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(gif_fit_w));
                            tree.mark_dirty(image_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if playing_changed {
                            update_media_button_label_in_tree(
                                tree,
                                toggle_btn,
                                if is_playing {
                                    LABEL_PAUSE_GIF
                                } else {
                                    LABEL_PLAY_GIF
                                },
                            );
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.attach_scope(root, gif_scope),
            (),
        );
        root
    }
}

/// Constructors for `EuvLivePhoto`.
impl EuvLivePhoto {
    /// Creates an interactive LIVE Photo component bound to `state`.
    ///
    /// # Arguments
    ///
    /// - `Signal<LivePhotoAsset>` - Reactive LIVE Photo signal.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvLivePhoto`.
    #[must_use]
    pub fn new(state: Signal<LivePhotoAsset>, tokens: ThemeTokens) -> Self {
        Self {
            state,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvLivePhoto`].
impl EuvLivePhoto {
    /// Renders `EuvLivePhoto` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let sig: Signal<LivePhotoAsset> = self.get_state();
        let parts: &EuvPartStyles = self.get_parts();
        let h_px: f32 = resolve_media_viewport_height(self.get_style(), parts, 150.0);
        let gesture_sig: Signal<Option<GestureEvent>> = ctx.get_gesture();
        let border_pad: f32 = 2.0;
        let on_press_start = move |_: &Event| {
            let mut next: LivePhotoAsset = sig.get_untracked();
            next.set_motion_playing(true);
            next.step_ms(120);
            let _: bool = sig.set(next);
        };
        let on_press_end = move |_: &Event| {
            let mut next: LivePhotoAsset = sig.get_untracked();
            next.set_motion_playing(false);
            let _: bool = sig.set(next);
        };
        let on_press_cancel = move |_: &Event| {
            let mut next: LivePhotoAsset = sig.get_untracked();
            next.set_motion_playing(false);
            let _: bool = sig.set(next);
        };
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let content_ov: Option<Style> = parts.get(EuvUiPart::Content);
        let build_live_header = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let live: LivePhotoAsset = sig.get();
            let active: bool = live.get_active_motion();
            vec![{
                let row_sixth_style: Style = style! {
                    Flex::Wrap(FlexWrap::Wrap)
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                }
                .with_overrides(header_ov);
                let text_fourteenth_style: Style = style! {
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(live_g.get_font_body()))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(live_p.get_card_foreground())
                }
                .with_overrides(title_ov);
                view! {
                    row {
                        style: row_sixth_style
                        text {
                            style: text_fourteenth_style
                            { live.get_metadata().get_title().clone() }
                        }
                        EuvBadge {
                            label: if active {
                                LABEL_LIVE_PLAYING.to_string()
                            } else {
                                LABEL_LIVE_PHOTO.to_string()
                            }
                            tone: if active { EuvTone::Warning } else { EuvTone::Primary }
                            tokens: live_tok
                        }
                    }
                }
            }]
        };
        let live_vp_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let viewport_radius: f32 = concentric_radius(live_g.get_radius_lg(), SPACE_MD);
            let active: bool = sig.get().get_active_motion();
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(h_px))
                Space::Padding(Edges::all(border_pad))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(live_p.get_media_surface())
                Paint::Radius(Length::Number(viewport_radius))
                Paint::Border(Border::new(if active {
                    2.0
                    } else {
                        live_g.get_border_width()
                    }, if active {
                        live_p.get_warning()
                    } else {
                        live_p.get_border()
                }))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(content_ov)
        };
        let build_live_image = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let viewport_radius: f32 = concentric_radius(live_g.get_radius_lg(), SPACE_MD);
            let live: LivePhotoAsset = sig.get();
            let live_buf: ImageBuffer = live.active_image();
            let live_aspect: f32 =
                (live_buf.get_width().max(1) as f32) / (live_buf.get_height().max(1) as f32);
            let inner_h: f32 = (h_px - border_pad * 2.0).max(48.0);
            let live_fit_w: f32 = (inner_h * live_aspect).round().max(48.0);
            let image_radius: f32 = concentric_radius(viewport_radius, border_pad);
            vec![{
                let image_secondary_style: Style = style! {
                    Width::Size(Length::Number(live_fit_w))
                    Width::Max(Length::Percent(100.0))
                    Height::Size(Length::Number(inner_h))
                    Paint::Radius(Length::Number(image_radius))
                };
                view! {
                    image {
                        source: live_buf
                        style: image_secondary_style
                    }
                }
            }]
        };
        let build_live_controls = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live: LivePhotoAsset = sig.get();
            let active: bool = live.get_active_motion();
            let muted: bool = live.get_muted();
            let on_toggle_live = move |_: &Event| {
                let mut next: LivePhotoAsset = sig.get_untracked();
                let next_active: bool = !next.get_active_motion();
                next.set_motion_playing(next_active);
                if next_active {
                    next.step_ms(120);
                }
                let _: bool = sig.set(next);
            };
            let on_toggle_mute = move |_: &Event| {
                let mut next: LivePhotoAsset = sig.get_untracked();
                let cur_m: bool = next.get_muted();
                next.set_muted(!cur_m);
                let _: bool = sig.set(next);
            };
            vec![view! {
                EuvActionRow {
                    EuvButton {
                        label: if active {
                            LABEL_STOP_LIVE.to_string()
                        } else {
                            LABEL_TRIGGER_LIVE.to_string()
                        }
                        tokens: live_tok
                        small()
                        on_click: on_toggle_live
                    }
                    EuvButton {
                        label: if muted {
                            LABEL_UNMUTE.to_string()
                        } else {
                            LABEL_MUTE.to_string()
                        }
                        tokens: live_tok
                        outline()
                        small()
                        on_click: on_toggle_mute
                    }
                }
            }]
        };
        let mut live_vp: NodeId = NodeId::default();
        let column_eighth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(init_p.get_card())
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Paint::Radius(Length::Number(init_g.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            strip_media_viewport_height_for_card_root(self.get_style()),
        );
        let column_ninth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let host: NodeId = view! {
            column {
                style: column_eighth_style
                column {
                    style: column_ninth_style
                    bind_children: build_live_header
                }
                row {
                    node_ref: live_vp
                    bind_style: live_vp_style
                    on_pointer_down: on_press_start
                    on_pointer_up: on_press_end
                    bind_children: build_live_image
                }
                column {
                    style: column_ninth_style
                    bind_children: build_live_controls
                }
            }
        };
        ctx.on_pointer_cancel(live_vp, on_press_cancel);
        let scene_live: SceneHandle = ctx.get_scene().clone();
        let (g_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let last_seq: Rc<Cell<u64>> = Rc::new(Cell::new(
                gesture_sig
                    .get_untracked()
                    .map(|ui_event: GestureEvent| ui_event.get_sequence())
                    .unwrap_or(0),
            ));
            Effect::new(move || {
                if let Some(dispatched_event) = gesture_sig.get()
                    && dispatched_event.get_sequence()
                        != last_seq.replace(dispatched_event.get_sequence())
                    && dispatched_event.get_kind() == GestureEventKind::LongPress
                {
                    let targets_host: bool = scene_live.with_read(
                        |tree: &SceneTree| {
                            if !tree.is_node_visible(host) {
                                return false;
                            }
                            if dispatched_event.get_kind() == GestureEventKind::Pinch {
                                return true;
                            }
                            if let Some(bounds) = tree.node_screen_bounds(host)
                                && bounds.get_width() > 0.0
                                && bounds.get_height() > 0.0
                            {
                                let orig: Point = dispatched_event.get_origin();
                                let cur: Point = dispatched_event.get_position();
                                let in_orig: bool = orig.get_x() >= bounds.get_x()
                                    && orig.get_x() <= bounds.right()
                                    && orig.get_y() >= bounds.get_y()
                                    && orig.get_y() <= bounds.bottom();
                                let in_cur: bool = cur.get_x() >= bounds.get_x()
                                    && cur.get_x() <= bounds.right()
                                    && cur.get_y() >= bounds.get_y()
                                    && cur.get_y() <= bounds.bottom();
                                return in_orig || in_cur;
                            }
                            true
                        },
                        false,
                    );
                    if !targets_host {
                        return;
                    }
                    let mut next: LivePhotoAsset = sig.get_untracked();
                    next.set_motion_playing(true);
                    next.step_ms(120);
                    let _: bool = sig.set(next);
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[live_vp]);
                tree.attach_scope(host, g_scope);
            },
            (),
        );
        host
    }
}

/// Constructors for `EuvVideoPlayer`.
impl EuvVideoPlayer {
    /// Creates an interactive cross-platform video player bound to `state`.
    ///
    /// # Arguments
    ///
    /// - `Signal<VideoTrack>` - Reactive video track signal.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvVideoPlayer`.
    #[must_use]
    pub fn new(state: Signal<VideoTrack>, tokens: ThemeTokens) -> Self {
        Self {
            state,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvVideoPlayer`].
impl EuvVideoPlayer {
    /// Renders `EuvVideoPlayer` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let inner_radius: f32 = concentric_radius(init_g.get_radius_lg(), SPACE_MD);
        let sig: Signal<VideoTrack> = self.get_state();
        let parts: &EuvPartStyles = self.get_parts();
        let h_px: f32 = resolve_media_viewport_height(self.get_style(), parts, 184.0);
        let init_track: VideoTrack = sig.get_untracked();
        let init_playing: bool = init_track.get_state() == PlaybackState::Playing;
        let init_dur: f32 = init_track.get_metadata().get_duration_secs().max(0.1);
        let init_cur: f32 = init_track.get_current_time_secs();
        let init_rate: f32 = init_track.get_playback_rate();
        let init_muted: bool = init_track.get_muted();
        let init_buf: ImageBuffer = init_track.active_frame();
        let init_aspect: f32 =
            (init_buf.get_width().max(1) as f32) / (init_buf.get_height().max(1) as f32);
        let init_fit_w: f32 = (h_px * init_aspect).round().max(48.0);
        let init_caption: String = format!(
            "CC: {}  [{:02}:{:02} / {:02}:{:02}]",
            init_track.active_caption(),
            (init_cur as u32) / 60,
            (init_cur as u32) % 60,
            (init_dur as u32) / 60,
            (init_dur as u32) % 60
        );
        let progress_cell: Rc<Cell<f32>> =
            Rc::new(Cell::new((init_cur / init_dur).clamp(0.0, 1.0)));
        let progress_for_paint: Rc<Cell<f32>> = Rc::clone(&progress_cell);
        let paint_vid_progress = move |bounds: Rect, list: &mut DisplayList| {
            let cur_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            paint_media_progress_bar(bounds, list, progress_for_paint.get(), cur_p);
        };
        let on_toggle_play = move |_: &Event| {
            let mut next: VideoTrack = sig.get_untracked();
            next.toggle_play();
            if next.get_state() == PlaybackState::Playing {
                next.step(1.0);
            }
            let _: bool = sig.set(next);
        };
        let on_seek_back = move |_: &Event| {
            let mut next: VideoTrack = sig.get_untracked();
            let cur_t: f32 = next.get_current_time_secs();
            next.seek(cur_t - 3.0);
            let _: bool = sig.set(next);
        };
        let on_seek_fwd = move |_: &Event| {
            let mut next: VideoTrack = sig.get_untracked();
            let cur_t: f32 = next.get_current_time_secs();
            next.seek(cur_t + 3.0);
            let _: bool = sig.set(next);
        };
        let on_cycle_rate = move |_: &Event| {
            let mut next: VideoTrack = sig.get_untracked();
            let cur_r: f32 = next.get_playback_rate();
            let next_r: f32 = if cur_r < 1.25 {
                1.5
            } else if cur_r < 1.75 {
                2.0
            } else {
                1.0
            };
            next.set_playback_rate(next_r);
            let _: bool = sig.set(next);
        };
        let on_toggle_mute = move |_: &Event| {
            let mut next: VideoTrack = sig.get_untracked();
            let cur_m: bool = next.get_muted();
            next.set_muted(!cur_m);
            let _: bool = sig.set(next);
        };
        let title_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(init_g.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(init_p.get_card_foreground())
            },
        );
        let title_node: NodeId = view! {
            text {
                style: title_style
                { init_track.get_metadata().get_title().clone() }
            }
        };
        let badge_node: NodeId = view! {
            EuvBadge {
                label: init_track.get_metadata().get_format_label().clone()
                tone: if init_playing { EuvTone::Success } else { EuvTone::Primary }
                tokens: init_tok
            }
        };
        let header_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let header_row: NodeId = view! {
            row {
                style: header_style
                { title_node }
                { badge_node }
            }
        };
        let image_style: Style = style! {
            Width::Size(Length::Number(init_fit_w))
            Width::Max(Length::Percent(100.0))
            Height::Size(Length::Number(h_px))
        };
        let image_node: NodeId = view! {
            image {
                source: init_buf
                style: image_style
            }
        };
        let viewport_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(h_px))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(init_p.get_media_surface())
                Paint::Radius(Length::Number(inner_radius))
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let viewport_row: NodeId = view! {
            row {
                style: viewport_style
                { image_node }
            }
        };
        let caption_style: Style = parts.apply(
            EuvUiPart::Subtitle,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(init_p.get_muted_foreground())
            },
        );
        let caption_node: NodeId = view! {
            text {
                style: caption_style
                { init_caption }
            }
        };
        let progress_style: Style = parts.apply(
            EuvUiPart::Track,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(8.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let progress_canvas: NodeId = view! {
            canvas {
                style: progress_style
                painter: paint_vid_progress
            }
        };
        let play_btn: NodeId = view! {
            EuvButton {
                label: if init_playing {
                    LABEL_PAUSE_VIDEO.to_string()
                } else {
                    LABEL_PLAY_VIDEO.to_string()
                }
                tokens: init_tok
                small()
                on_click: on_toggle_play
            }
        };
        let seek_back_btn: NodeId = view! {
            EuvButton {
                label: LABEL_SEEK_BACK_3S.to_string()
                tokens: init_tok
                secondary()
                small()
                on_click: on_seek_back
            }
        };
        let seek_fwd_btn: NodeId = view! {
            EuvButton {
                label: LABEL_SEEK_FWD_3S.to_string()
                tokens: init_tok
                secondary()
                small()
                on_click: on_seek_fwd
            }
        };
        let rate_btn: NodeId = view! {
            EuvButton {
                label: format!("{init_rate:.1}x")
                tokens: init_tok
                outline()
                small()
                on_click: on_cycle_rate
            }
        };
        let mute_btn: NodeId = view! {
            EuvButton {
                label: if init_muted {
                    LABEL_UNMUTE.to_string()
                } else {
                    LABEL_MUTE.to_string()
                }
                tokens: init_tok
                ghost()
                small()
                on_click: on_toggle_mute
            }
        };
        let controls_row: NodeId = view! {
            EuvActionRow {
                { play_btn }
                { seek_back_btn }
                { seek_fwd_btn }
                { rate_btn }
                { mute_btn }
            }
        };
        let column_seventh_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(init_p.get_card())
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Paint::Radius(Length::Number(init_g.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            strip_media_viewport_height_for_card_root(self.get_style()),
        );
        let root: NodeId = view! {
            column {
                style: column_seventh_style
                { header_row }
                { viewport_row }
                { caption_node }
                { progress_canvas }
                { controls_row }
            }
        };
        let scene_vid: SceneHandle = ctx.get_scene().clone();
        let first_run: Cell<bool> = Cell::new(true);
        let prev_playing: Cell<bool> = Cell::new(init_playing);
        let prev_rate_tenths: Cell<u32> = Cell::new((init_rate * 10.0).round() as u32);
        let prev_muted: Cell<bool> = Cell::new(init_muted);
        let (vid_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let track: VideoTrack = sig.get();
                if first_run.replace(false) {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let playing: bool = track.get_state() == PlaybackState::Playing;
                let dur: f32 = track.get_metadata().get_duration_secs().max(0.1);
                let cur: f32 = track.get_current_time_secs();
                let rate: f32 = track.get_playback_rate();
                let rate_tenths: u32 = (rate * 10.0).round() as u32;
                let muted: bool = track.get_muted();
                let vid_buf: ImageBuffer = track.active_frame();
                let vid_aspect: f32 =
                    (vid_buf.get_width().max(1) as f32) / (vid_buf.get_height().max(1) as f32);
                let vid_fit_w: f32 = (h_px * vid_aspect).round().max(48.0);
                let caption_text: String = format!(
                    "CC: {}  [{:02}:{:02} / {:02}:{:02}]",
                    track.active_caption(),
                    (cur as u32) / 60,
                    (cur as u32) % 60,
                    (dur as u32) / 60,
                    (dur as u32) % 60
                );
                progress_cell.set((cur / dur).clamp(0.0, 1.0));
                let title_str: String = track.get_metadata().get_title().clone();
                let fmt_lbl: String = track.get_metadata().get_format_label().clone();
                let badge_tone: EuvTone = if playing {
                    EuvTone::Success
                } else {
                    EuvTone::Primary
                };
                let play_changed: bool = prev_playing.replace(playing) != playing;
                let rate_changed: bool = prev_rate_tenths.replace(rate_tenths) != rate_tenths;
                let mute_changed: bool = prev_muted.replace(muted) != muted;
                scene_vid.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text(title_node, title_str);
                        update_media_badge_in_tree(tree, badge_node, fmt_lbl, badge_tone, live_p);
                        tree.set_image(image_node, vid_buf);
                        if let Some(img_n) = tree.get_node_mut(image_node) {
                            let _: &mut LayoutStyle = img_n
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(vid_fit_w));
                            tree.mark_dirty(image_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        tree.set_text(caption_node, caption_text);
                        tree.mark_dirty(progress_canvas, DIRTY_PAINT);
                        if play_changed {
                            update_media_button_label_in_tree(
                                tree,
                                play_btn,
                                if playing {
                                    LABEL_PAUSE_VIDEO
                                } else {
                                    LABEL_PLAY_VIDEO
                                },
                            );
                        }
                        if rate_changed {
                            update_media_button_label_in_tree(
                                tree,
                                rate_btn,
                                &format!("{rate:.1}x"),
                            );
                        }
                        if mute_changed {
                            update_media_button_label_in_tree(
                                tree,
                                mute_btn,
                                if muted { LABEL_UNMUTE } else { LABEL_MUTE },
                            );
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.attach_scope(root, vid_scope),
            (),
        );
        root
    }
}

/// Constructors for `EuvAudioPlayer`.
impl EuvAudioPlayer {
    /// Creates an interactive studio audio player bound to `state`.
    ///
    /// # Arguments
    ///
    /// - `Signal<AudioTrack>` - Reactive audio track signal.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvAudioPlayer`.
    #[must_use]
    pub fn new(state: Signal<AudioTrack>, tokens: ThemeTokens) -> Self {
        Self {
            state,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvAudioPlayer`].
impl EuvAudioPlayer {
    /// Renders `EuvAudioPlayer` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let inner_radius: f32 = concentric_radius(init_g.get_radius_lg(), SPACE_MD);
        let sig: Signal<AudioTrack> = self.get_state();
        let init_track: AudioTrack = sig.get_untracked();
        let init_playing: bool = init_track.get_state() == PlaybackState::Playing;
        let init_dur: f32 = init_track.get_metadata().get_duration_secs().max(0.1);
        let init_cur: f32 = init_track.get_current_time_secs();
        let init_frac: f32 = (init_cur / init_dur).clamp(0.0, 1.0);
        let init_muted: bool = init_track.get_muted();
        let progress_cell: Rc<Cell<f32>> = Rc::new(Cell::new(init_frac));
        let progress_for_paint: Rc<Cell<f32>> = Rc::clone(&progress_cell);
        let paint_waveform = move |bounds: Rect, list: &mut DisplayList| {
            let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_p: ThemePalette = cur_tok.get_palette();
            let cur_g: ThemeGeometry = cur_tok.get_geometry();
            let box_radius: f32 = concentric_radius(cur_g.get_radius_lg(), SPACE_MD);
            let track: AudioTrack = sig.get_untracked();
            let dur: f32 = track.get_metadata().get_duration_secs().max(0.1);
            let frac: f32 = (track.get_current_time_secs() / dur).clamp(0.0, 1.0);
            let peaks: &[f32] = track.get_waveform_peaks();
            list.push(DrawCommand::FillRoundedRect {
                rect: bounds,
                color: cur_p.get_muted(),
                radius: CornerRadius::all(box_radius),
                border: Border::default(),
            });
            let bar_count: usize = peaks.len().max(1);
            let pad_x: f32 = 8.0;
            let usable_w: f32 = (bounds.get_width() - pad_x * 2.0).max(16.0);
            let slot_w: f32 = usable_w / (bar_count as f32);
            let bar_w: f32 = (slot_w * 0.62).max(2.0);
            let max_h: f32 = (bounds.get_height() - 12.0).max(8.0);
            let played_idx: usize = ((bar_count as f32) * frac).round() as usize;
            let wave_active: Color = cur_p.get_primary();
            let wave_idle: Color = cur_p.get_border();
            for (idx, amp) in peaks.iter().copied().enumerate() {
                let bh: f32 = (amp.clamp(0.1, 1.0) * max_h).max(4.0);
                let bx: f32 = bounds.get_x() + pad_x + (idx as f32) * slot_w;
                let by: f32 = bounds.get_y() + (bounds.get_height() - bh) * 0.5;
                list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(bx, by, bar_w, bh),
                    color: if idx <= played_idx {
                        wave_active
                    } else {
                        wave_idle
                    },
                    radius: CornerRadius::all(RADIUS_PILL),
                    border: Border::default(),
                });
            }
        };
        let paint_audio_progress = move |bounds: Rect, list: &mut DisplayList| {
            let cur_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            paint_media_progress_bar(bounds, list, progress_for_paint.get(), cur_p);
        };
        let on_toggle_play = move |_: &Event| {
            let mut next: AudioTrack = sig.get_untracked();
            next.toggle_play();
            if next.get_state() == PlaybackState::Playing {
                next.step(1.5);
            }
            let _: bool = sig.set(next);
        };
        let on_seek_back = move |_: &Event| {
            let mut next: AudioTrack = sig.get_untracked();
            let cur_t: f32 = next.get_current_time_secs();
            next.seek(cur_t - 2.0);
            let _: bool = sig.set(next);
        };
        let on_seek_fwd = move |_: &Event| {
            let mut next: AudioTrack = sig.get_untracked();
            let cur_t: f32 = next.get_current_time_secs();
            next.seek(cur_t + 2.0);
            let _: bool = sig.set(next);
        };
        let on_toggle_mute = move |_: &Event| {
            let mut next: AudioTrack = sig.get_untracked();
            let cur_m: bool = next.get_muted();
            next.set_muted(!cur_m);
            let _: bool = sig.set(next);
        };
        let parts: &EuvPartStyles = self.get_parts();
        let title_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(init_g.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(init_p.get_card_foreground())
            },
        );
        let title_node: NodeId = view! {
            text {
                style: title_style
                { init_track.get_metadata().get_title().clone() }
            }
        };
        let badge_node: NodeId = view! {
            EuvBadge {
                label: init_track.get_metadata().get_format_label().clone()
                tone: EuvTone::Primary
                tokens: init_tok
            }
        };
        let header_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let header_row: NodeId = view! {
            row {
                style: header_style
                { title_node }
                { badge_node }
            }
        };
        let canvas_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(56.0))
                Paint::Radius(Length::Number(inner_radius))
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let wave_canvas: NodeId = view! {
            canvas {
                style: canvas_style
                painter: paint_waveform
            }
        };
        let progress_style: Style = parts.apply(
            EuvUiPart::Track,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(8.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let progress_canvas: NodeId = view! {
            canvas {
                style: progress_style
                painter: paint_audio_progress
            }
        };
        let time_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(init_p.get_muted_foreground())
        };
        let time_node: NodeId = view! {
            text {
                style: time_style
                { format!(
                    "{:02}:{:02} / {:02}:{:02} · {} samples",
                    (init_cur as u32) / 60,
                    (init_cur as u32) % 60,
                    (init_dur as u32) / 60,
                    (init_dur as u32) % 60,
                    init_track.get_samples().len()
                ) }
            }
        };
        let play_btn: NodeId = view! {
            EuvButton {
                label: if init_playing {
                    LABEL_PAUSE_AUDIO.to_string()
                } else {
                    LABEL_PLAY_AUDIO.to_string()
                }
                tokens: init_tok
                small()
                on_click: on_toggle_play
            }
        };
        let seek_back_btn: NodeId = view! {
            EuvButton {
                label: LABEL_SEEK_BACK_2S.to_string()
                tokens: init_tok
                secondary()
                small()
                on_click: on_seek_back
            }
        };
        let seek_fwd_btn: NodeId = view! {
            EuvButton {
                label: LABEL_SEEK_FWD_2S.to_string()
                tokens: init_tok
                secondary()
                small()
                on_click: on_seek_fwd
            }
        };
        let mute_btn: NodeId = view! {
            EuvButton {
                label: if init_muted {
                    LABEL_UNMUTE_AUDIO.to_string()
                } else {
                    LABEL_MUTE_AUDIO.to_string()
                }
                tokens: init_tok
                outline()
                small()
                on_click: on_toggle_mute
            }
        };
        let controls_row: NodeId = view! {
            EuvActionRow {
                { play_btn }
                { seek_back_btn }
                { seek_fwd_btn }
                { mute_btn }
            }
        };
        let column_sixth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(init_p.get_card())
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Paint::Radius(Length::Number(init_g.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: column_sixth_style
                { header_row }
                { wave_canvas }
                { progress_canvas }
                { time_node }
                { controls_row }
            }
        };
        let scene_audio: SceneHandle = ctx.get_scene().clone();
        let first_run: Cell<bool> = Cell::new(true);
        let prev_playing: Cell<bool> = Cell::new(init_playing);
        let prev_muted: Cell<bool> = Cell::new(init_muted);
        let (audio_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let track: AudioTrack = sig.get();
                if first_run.replace(false) {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let playing: bool = track.get_state() == PlaybackState::Playing;
                let dur: f32 = track.get_metadata().get_duration_secs().max(0.1);
                let cur: f32 = track.get_current_time_secs();
                let muted: bool = track.get_muted();
                progress_cell.set((cur / dur).clamp(0.0, 1.0));
                let title_str: String = track.get_metadata().get_title().clone();
                let fmt_lbl: String = track.get_metadata().get_format_label().clone();
                let time_str: String = format!(
                    "{:02}:{:02} / {:02}:{:02} · {} samples",
                    (cur as u32) / 60,
                    (cur as u32) % 60,
                    (dur as u32) / 60,
                    (dur as u32) % 60,
                    track.get_samples().len()
                );
                let play_changed: bool = prev_playing.replace(playing) != playing;
                let mute_changed: bool = prev_muted.replace(muted) != muted;
                scene_audio.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text(title_node, title_str);
                        update_media_badge_in_tree(
                            tree,
                            badge_node,
                            fmt_lbl,
                            EuvTone::Primary,
                            live_p,
                        );
                        tree.mark_dirty(wave_canvas, DIRTY_PAINT);
                        tree.mark_dirty(progress_canvas, DIRTY_PAINT);
                        tree.set_text(time_node, time_str);
                        if play_changed {
                            update_media_button_label_in_tree(
                                tree,
                                play_btn,
                                if playing {
                                    LABEL_PAUSE_AUDIO
                                } else {
                                    LABEL_PLAY_AUDIO
                                },
                            );
                        }
                        if mute_changed {
                            update_media_button_label_in_tree(
                                tree,
                                mute_btn,
                                if muted {
                                    LABEL_UNMUTE_AUDIO
                                } else {
                                    LABEL_MUTE_AUDIO
                                },
                            );
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.attach_scope(root, audio_scope),
            (),
        );
        root
    }
}

/// Constructors for `EuvPdfViewer`.
impl EuvPdfViewer {
    /// Creates an interactive multi-page PDF viewer bound to `state`.
    ///
    /// # Arguments
    ///
    /// - `Signal<PdfDocument>` - Reactive PDF document signal.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvPdfViewer`.
    #[must_use]
    pub fn new(state: Signal<PdfDocument>, tokens: ThemeTokens) -> Self {
        Self {
            state,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvPdfViewer`].
impl EuvPdfViewer {
    /// Renders `EuvPdfViewer` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let inner_radius: f32 = concentric_radius(init_g.get_radius_lg(), SPACE_MD);
        let sig: Signal<PdfDocument> = self.get_state();
        let gesture_sig: Signal<Option<GestureEvent>> = ctx.get_gesture();
        let init_doc: PdfDocument = sig.get_untracked();
        let init_total: usize = init_doc.get_pages().len().max(1);
        let init_page: usize = init_doc.get_current_page().min(init_total - 1);
        let init_zoom_pct: u32 = (init_doc.get_zoom() * 100.0).round() as u32;
        let on_prev_page = move |_: &Event| {
            let mut next: PdfDocument = sig.get_untracked();
            next.prev_page();
            let _: bool = sig.set(next);
        };
        let on_next_page = move |_: &Event| {
            let mut next: PdfDocument = sig.get_untracked();
            next.next_page();
            let _: bool = sig.set(next);
        };
        let on_zoom_out = move |_: &Event| {
            let mut next: PdfDocument = sig.get_untracked();
            next.adjust_zoom(-0.25);
            let _: bool = sig.set(next);
        };
        let on_zoom_in = move |_: &Event| {
            let mut next: PdfDocument = sig.get_untracked();
            next.adjust_zoom(0.25);
            let _: bool = sig.set(next);
        };
        let parts: &EuvPartStyles = self.get_parts();
        let title_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(init_g.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(init_p.get_card_foreground())
            },
        );
        let title_node: NodeId = view! {
            text {
                style: title_style
                { init_doc.get_title().clone() }
            }
        };
        let badge_node: NodeId = view! {
            EuvBadge {
                label: format!(
                    "PDF {} · Page {}/{} · {}%",
                    init_doc.get_version(),
                    init_page + 1,
                    init_total,
                    init_zoom_pct
                )
                tone: EuvTone::Destructive
                tokens: init_tok
            }
        };
        let header_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let header_row: NodeId = view! {
            row {
                style: header_style
                { title_node }
                { badge_node }
            }
        };
        let controls_row: NodeId = view! {
            EuvActionRow {
                EuvButton {
                    label: LABEL_PREV_PAGE.to_string()
                    tokens: init_tok
                    secondary()
                    small()
                    on_click: on_prev_page
                }
                EuvButton {
                    label: LABEL_NEXT_PAGE.to_string()
                    tokens: init_tok
                    secondary()
                    small()
                    on_click: on_next_page
                }
                EuvButton {
                    label: LABEL_ZOOM_OUT.to_string()
                    tokens: init_tok
                    outline()
                    small()
                    on_click: on_zoom_out
                }
                EuvButton {
                    label: LABEL_ZOOM_IN.to_string()
                    tokens: init_tok
                    outline()
                    small()
                    on_click: on_zoom_in
                }
            }
        };
        let page_surface_style: Style = parts.apply(
            EuvUiPart::Body,
            parts.apply(
                EuvUiPart::Content,
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Flex::AlignItems(AlignItems::Start)
                    Width::Size(Length::Percent(100.0))
                    Height::Max(Length::Number(PDF_PAGE_MAX_HEIGHT))
                    Space::Padding(Edges::all(SPACE_LG))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(init_p.get_muted())
                    Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                    Paint::Radius(Length::Number(inner_radius))
                    Layout::Overflow(Overflow::Scroll)
                },
            ),
        );
        let page_surface: NodeId = view! {
            scroll {
                style: page_surface_style
            }
        };
        let column_quaternary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(init_p.get_card())
                Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
                Paint::Radius(Length::Number(init_g.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let host: NodeId = view! {
            column {
                style: column_quaternary_style
                { header_row }
                { controls_row }
                { page_surface }
            }
        };
        let scene_pdf_content: SceneHandle = ctx.get_scene().clone();
        let (pdf_content_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let doc: PdfDocument = sig.get();
                let total_pages: usize = doc.get_pages().len().max(1);
                let cur_page: usize = doc.get_current_page().min(total_pages - 1);
                let zoom_scale: f32 = doc.get_zoom().max(0.25);
                let zoom_pct: u32 = (zoom_scale * 100.0).round() as u32;
                let sheet_width_pct: f32 = (zoom_scale * 100.0).max(100.0);
                let heading_size: f32 = (15.0 * zoom_scale).clamp(13.0, 22.0);
                let body_size: f32 = (13.0 * zoom_scale).clamp(11.0, 18.0);
                let footer_size: f32 = (12.0 * zoom_scale).clamp(10.0, 18.0);
                let page_sheet_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Flex::Shrink(FlexFactor::None)
                    Width::Size(Length::Percent(sheet_width_pct))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let pdf_heading_block_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number(heading_size))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(live_p.get_foreground())
                };
                let pdf_body_block_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number(body_size))
                    Text::Weight(FontWeight::Normal)
                    Text::Color(live_p.get_muted_foreground())
                };
                let footer_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number(footer_size))
                    Text::Color(live_p.get_muted_foreground())
                };
                let page_blocks: Vec<String> = doc
                    .active_page()
                    .map(|pg: &PdfPage| pg.get_text_blocks().clone())
                    .unwrap_or_default();
                let badge_lbl: String = format!(
                    "PDF {} · Page {}/{} · {}%",
                    doc.get_version(),
                    cur_page + 1,
                    total_pages,
                    zoom_pct
                );
                let title_str: String = doc.get_title().clone();
                let author_str: String = format!("Author: {} · A4 (595×842 pt)", doc.get_author());
                scene_pdf_content.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text(title_node, title_str);
                        update_media_badge_in_tree(
                            tree,
                            badge_node,
                            badge_lbl,
                            EuvTone::Destructive,
                            live_p,
                        );
                        let mut kids: Vec<NodeId> = Vec::with_capacity(page_blocks.len() + 1);
                        for (b_idx, block) in page_blocks.into_iter().enumerate() {
                            let st: Style = if b_idx == 0 {
                                pdf_heading_block_style
                            } else {
                                pdf_body_block_style
                            };
                            kids.push(tree.create_text(block, st));
                        }
                        kids.push(tree.create_text(author_str, footer_style));
                        let sheet_node: NodeId = tree.create_node(NodeKind::View, page_sheet_style);
                        tree.replace_children(sheet_node, kids);
                        tree.replace_children(page_surface, vec![sheet_node]);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.attach_scope(host, pdf_content_scope),
            (),
        );
        let scene_pdf: SceneHandle = ctx.get_scene().clone();
        let (pdf_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let last_seq: Rc<Cell<u64>> = Rc::new(Cell::new(
                gesture_sig
                    .get_untracked()
                    .map(|ui_event: GestureEvent| ui_event.get_sequence())
                    .unwrap_or(0),
            ));
            Effect::new(move || {
                if let Some(dispatched_event) = gesture_sig.get()
                    && dispatched_event.get_sequence()
                        != last_seq.replace(dispatched_event.get_sequence())
                {
                    let targets_host: bool = scene_pdf.with_read(
                        |tree: &SceneTree| {
                            if !tree.is_node_visible(host) {
                                return false;
                            }
                            if dispatched_event.get_kind() == GestureEventKind::Pinch {
                                return true;
                            }
                            if let Some(bounds) = tree.node_screen_bounds(host)
                                && bounds.get_width() > 0.0
                                && bounds.get_height() > 0.0
                            {
                                let orig: Point = dispatched_event.get_origin();
                                let cur: Point = dispatched_event.get_position();
                                let in_orig: bool = orig.get_x() >= bounds.get_x()
                                    && orig.get_x() <= bounds.right()
                                    && orig.get_y() >= bounds.get_y()
                                    && orig.get_y() <= bounds.bottom();
                                let in_cur: bool = cur.get_x() >= bounds.get_x()
                                    && cur.get_x() <= bounds.right()
                                    && cur.get_y() >= bounds.get_y()
                                    && cur.get_y() <= bounds.bottom();
                                return in_orig || in_cur;
                            }
                            true
                        },
                        false,
                    );
                    if !targets_host {
                        return;
                    }
                    match dispatched_event.get_kind() {
                        GestureEventKind::SwipeLeft => {
                            let mut next: PdfDocument = sig.get_untracked();
                            next.next_page();
                            let _: bool = sig.set(next);
                        }
                        GestureEventKind::SwipeRight => {
                            let mut next: PdfDocument = sig.get_untracked();
                            next.prev_page();
                            let _: bool = sig.set(next);
                        }
                        GestureEventKind::Pinch => {
                            let mut next: PdfDocument = sig.get_untracked();
                            let delta: f32 = if dispatched_event.get_scale() > 1.0 {
                                0.25
                            } else {
                                -0.25
                            };
                            next.adjust_zoom(delta);
                            let _: bool = sig.set(next);
                        }
                        _ => {}
                    }
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(host, pdf_scope);
            },
            (),
        );
        host
    }
}

/// Constructors and hyperlink callback builder for `EuvHtmlView`.
impl EuvHtmlView {
    /// Creates a native sanitized HTML5 viewer for `document`.
    ///
    /// # Arguments
    ///
    /// - `HtmlDocument` - Parsed HTML document.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvHtmlView`.
    #[must_use]
    pub fn new(document: HtmlDocument, tokens: ThemeTokens) -> Self {
        Self {
            document,
            on_link: None,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }

    /// Registers a native Rust callback invoked when a rendered HTML hyperlink is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Builder value.
    /// - `CallbackFn` - Closure receiving the clicked hyperlink `href` string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated `EuvHtmlView`.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(String) + 'static,
    {
        self.set_on_link(Some(Rc::new(RefCell::new(callback))));
        self
    }
}

/// Component rendering implementation for [`EuvHtmlView`].
impl EuvHtmlView {
    /// Renders `EuvHtmlView` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let inner_radius: f32 = concentric_radius(geometry.get_radius_lg(), SPACE_MD);
        let muted_surface: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let code_fg: Color =
            palette.readable_foreground_with(palette.get_primary(), muted_surface.get_bg());
        let Self {
            document, on_link, ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let row_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let text_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(geometry.get_font_body()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
            },
        );
        let html_h1_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(18.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
        };
        let html_h2_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(16.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
        };
        let html_h3_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(14.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
        };
        let text_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(geometry.get_font_body()))
            Text::Color(palette.get_muted_foreground())
        };
        let column_secondary_style: Style = parts.apply(
            EuvUiPart::Quote,
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Paint::Background(muted_surface.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_primary()))
                Paint::Radius(Length::Number(inner_radius))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let text_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(geometry.get_font_body()))
            Text::Color(muted_surface.get_fg())
        };
        let column_tertiary_style: Style = parts.apply(
            EuvUiPart::Code,
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(muted_surface.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(inner_radius))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let text_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.5))
            Text::Color(code_fg)
        };
        let text_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(geometry.get_font_body()))
            Text::Color(palette.get_card_foreground())
        };
        let text_seventh_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(palette.get_muted_foreground())
        };
        view! {
            column {
                style: column_style
                row {
                    style: row_style
                    text {
                        style: text_style
                        { document.get_title().clone() }
                    }
                    EuvBadge {
                        label: format!(
                            "HTML5 · {} blocks · {} links",
                            document.get_blocks().len(),
                            document.get_links_count()
                        )
                        tone: EuvTone::Success
                        tokens: tokens
                    }
                }
                for block in document.get_blocks().iter() {
                    match block.get_kind() {
                        HtmlNodeKind::Heading(level) => text {
                            style: if level <= 1 {
                                html_h1_style
                            } else if level == 2 {
                                html_h2_style
                            } else {
                                html_h3_style
                            }
                            { block.get_text().clone() }
                        },
                        HtmlNodeKind::Paragraph => text {
                            style: text_tertiary_style
                            { block.get_text().clone() }
                        },
                        HtmlNodeKind::Blockquote => column {
                            style: column_secondary_style
                            text {
                                style: text_quaternary_style
                                { block.get_text().clone() }
                            }
                        },
                        HtmlNodeKind::CodeBlock => column {
                            style: column_tertiary_style
                            text {
                                style: text_fifth_style
                                { block.get_text().clone() }
                            }
                        },
                        HtmlNodeKind::ListItem => text {
                            style: text_sixth_style
                            { format!("• {}", block.get_text()) }
                        },
                        HtmlNodeKind::Link => EuvButton {
                            label: block.get_text().clone()
                            tokens: tokens
                            outline()
                            small()
                            on_click: {
                                let href_str: String =
                                block.href_url().unwrap_or_else(|| block.get_text().clone());
                                let cb_opt: Option<HtmlLinkCallback> = on_link.clone();
                                move |_: &Event| {
                                    if let Some(callback_fn) = cb_opt.as_ref()
                                    && let Ok(mut handler_fn) = callback_fn.try_borrow_mut()
                                    {
                                        handler_fn(href_str.clone());
                                    } else {
                                        let _: bool = SystemCapabilities::open_external_url(&href_str);
                                    }
                                }
                            }
                        },
                        HtmlNodeKind::Image => text {
                            style: text_seventh_style
                            { format!("[Image: {}]", block.get_text()) }
                        },
                        HtmlNodeKind::HorizontalRule => EuvDivider {
                            tokens: tokens
                        },
                    }
                }
            }
        }
    }
}
