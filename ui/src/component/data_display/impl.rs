use super::*;

/// Component rendering implementation for [`EuvTag`].
impl EuvTag {
    /// Renders `EuvTag` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let tone: EuvTone = self.get_tone();
        let (accent, _): (Color, Color) = tone.colors(theme_palette);
        let muted_surface: SurfaceColors = match tone {
            EuvTone::Custom(colors) => colors,
            _ => theme_palette.surface(SurfaceRole::Muted),
        };
        let border_col: Color = match tone {
            EuvTone::Neutral => theme_palette.get_border(),
            EuvTone::Custom(colors) => colors.get_border(),
            _ => accent,
        };
        let Self { label, .. } = self;
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_shrink(1.0)
            .set_width(Length::FitContent)
            .set_min_width(Length::Number(0.0))
            .set_max_width(Length::Percent(100.0))
            .set_height(Length::Number(24.0))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_padding(Edges::symmetric(0.0, SPACE_SM))
            .set_overflow(Overflow::Hidden);
        row_st
            .get_mut_paint()
            .set_background(Some(muted_surface.get_bg()))
            .set_border(Border::new(
                geometry.get_border_width().max(0.0),
                border_col,
            ))
            .set_radius(CornerRadius::all(RADIUS_PILL));
        let parts: &EuvPartStyles = self.get_parts();
        row_st = parts.apply_root(parts.apply(EuvUiPart::Tag, row_st), self.get_style());
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_layout()
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_max_width(Length::Percent(100.0))
            .set_overflow(Overflow::Hidden);
        txt_st
            .get_mut_text()
            .set_font_size(12.0)
            .set_weight(FontWeight::Medium)
            .set_color(muted_surface.get_fg())
            .set_align(TextAlign::Center)
            .set_overflow(TextOverflow::Ellipsis);
        txt_st = parts.apply(EuvUiPart::Label, parts.apply(EuvUiPart::Text, txt_st));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(label.clone(), txt_st);
                tree.append_child(root, txt_id);
                root
            },
            NodeId::default(),
        )
    }
}

/// Component rendering implementation for [`EuvAvatar`].
impl EuvAvatar {
    /// Renders `EuvAvatar` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = live_tokens_untracked(self.get_tokens()).get_palette();
        let primary_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Primary);
        let sz: f32 = self.get_size();
        let Self { initials, .. } = self;
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Number(sz))
            .set_height(Length::Number(sz))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_overflow(Overflow::Hidden);
        row_st
            .get_mut_paint()
            .set_background(Some(primary_surface.get_bg()))
            .set_radius(CornerRadius::all(RADIUS_PILL));
        let parts: &EuvPartStyles = self.get_parts();
        row_st = parts.apply_root(parts.apply(EuvUiPart::Avatar, row_st), self.get_style());
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_text()
            .set_font_size((sz * 0.42).max(10.0))
            .set_weight(FontWeight::Bold)
            .set_color(primary_surface.get_fg())
            .set_align(TextAlign::Center);
        txt_st = parts.apply(EuvUiPart::Label, parts.apply(EuvUiPart::Text, txt_st));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(initials.clone(), txt_st);
                tree.append_child(root, txt_id);
                root
            },
            NodeId::default(),
        )
    }
}

/// Vector glyph constructor for `EuvIcon`.
impl EuvIcon {
    /// Creates a crisp native vector `EuvIcon` rendered directly via `DisplayList` primitives.
    ///
    /// # Arguments
    ///
    /// - `EuvIconName` - Built-in vector glyph variant.
    /// - `f32` - Square icon box size in logical pixels.
    /// - `Color` - Foreground stroke color.
    ///
    /// # Returns
    ///
    /// - `Self` - Vector icon descriptor.
    #[must_use]
    pub fn vector(icon: EuvIconName, size: f32, color: Color) -> Self {
        Self {
            symbol: String::new(),
            size,
            style: Some(style! {
                Text::Color(color)
            }),
            icon: Some(icon),
            parts: EuvPartStyles::default(),
        }
    }
}

/// Component rendering implementation for [`EuvIcon`].
impl EuvIcon {
    /// Renders `EuvIcon` into the ambient framework-managed `Context`.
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
        let sz: f32 = self.get_size();
        let fallback_tokens: ThemeTokens = ThemeTokens::resolve(
            DesignScheme::default(),
            ctx.get_theme_mode().get_untracked(),
        );
        let mount_tokens: ThemeTokens = live_tokens_untracked(fallback_tokens);
        let parts: &EuvPartStyles = self.get_parts();
        let user_style: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Icon),
            parts.root_override(self.get_style()),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let theme_foreground: Color = mount_tokens.get_palette().get_foreground();
        let explicit_color: Option<Color> = EuvPartStyles::combine_optional(user_style, text_ov)
            .map(|computed_style: Style| computed_style.get_text().get_color())
            .filter(|color: &Color| {
                *color != theme_foreground && *color != TextStyle::default().get_color()
            });
        let color: Color =
            explicit_color.unwrap_or_else(|| mount_tokens.get_palette().get_foreground());
        if let Some(icon_name) = self.get_icon() {
            let paint_icon = move |bounds: Rect, display_list: &mut DisplayList| {
                let live_tok: ThemeTokens = live_tokens_untracked(mount_tokens);
                let resolved_color: Color =
                    explicit_color.unwrap_or_else(|| live_tok.get_palette().get_foreground());
                draw_euv_icon(icon_name, bounds, display_list, resolved_color);
            };
            let canvas_st: Style = style! {
                Width::Size(Length::Number(sz))
                Height::Size(Length::Number(sz))
            }
            .with_overrides(user_style);
            let canvas_node: NodeId = view! {
                canvas {
                    style: canvas_st
                    painter: paint_icon
                }
            };
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[canvas_node]);
            });
            return canvas_node;
        }
        let Self { symbol, .. } = self;
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Number(sz))
            .set_height(Length::Number(sz))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center);
        row_st = row_st.with_overrides(user_style);
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_text()
            .set_font_size(sz * 0.78)
            .set_weight(FontWeight::SemiBold)
            .set_color(color);
        txt_st = txt_st.with_overrides(text_ov);
        let (root, txt_id): (NodeId, NodeId) = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(symbol.clone(), txt_st);
                tree.append_child(root, txt_id);
                (root, txt_id)
            },
            (NodeId::default(), NodeId::default()),
        );
        let handle: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(fallback_tokens);
                let next_color: Color =
                    explicit_color.unwrap_or_else(|| live_tok.get_palette().get_foreground());
                handle.mutate(move |tree: &mut SceneTree| {
                    if let Some(text_node) = tree.get_node_mut(txt_id) {
                        let text: &mut TextStyle = text_node.get_mut_style().get_mut_text();
                        let _: &mut TextStyle = text.set_color(next_color);
                        EuvPartStyles::reapply_text_overrides(text, text_ov);
                        tree.mark_dirty(txt_id, DIRTY_PAINT);
                    }
                });
            })
        });
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            mark_theme_owned(tree, &[root, txt_id]);
            tree.attach_scope(root, scope);
        });
        root
    }
}

/// Component rendering implementation for [`EuvKbd`].
impl EuvKbd {
    /// Renders `EuvKbd` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let muted_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Muted);
        let Self { key, .. } = self;
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_shrink(0.0)
            .set_width(Length::FitContent)
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_padding(Edges::symmetric(2.0, 6.0))
            .set_overflow(Overflow::Hidden);
        row_st
            .get_mut_paint()
            .set_background(Some(muted_surface.get_bg()))
            .set_border(Border::new(
                geometry.get_border_width().max(0.0),
                theme_palette.get_border(),
            ))
            .set_radius(CornerRadius::all(geometry.get_radius_sm().max(0.0)));
        let parts: &EuvPartStyles = self.get_parts();
        row_st = parts.apply_root(
            parts.apply(EuvUiPart::Badge, parts.apply(EuvUiPart::Code, row_st)),
            self.get_style(),
        );
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_text()
            .set_family(FontFamily::Monospace)
            .set_font_size(11.0)
            .set_color(muted_surface.get_fg())
            .set_align(TextAlign::Center)
            .set_overflow(TextOverflow::Clip);
        txt_st = parts.apply(EuvUiPart::Label, parts.apply(EuvUiPart::Text, txt_st));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(key.clone(), txt_st);
                tree.append_child(root, txt_id);
                root
            },
            NodeId::default(),
        )
    }
}

/// Component rendering implementation for [`EuvTypography`].
impl EuvTypography {
    /// Renders `EuvTypography` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let variant: EuvTypographyVariant = self.get_variant();
        let Self { text, .. } = self;
        let mut style: Style = Style::default();
        let node_text_style: &mut TextStyle = style.get_mut_text();
        match variant {
            EuvTypographyVariant::H1 => {
                node_text_style
                    .set_font_size(geometry.get_font_title())
                    .set_weight(FontWeight::Bold)
                    .set_color(theme_palette.get_foreground());
            }
            EuvTypographyVariant::H2 => {
                node_text_style
                    .set_font_size(geometry.get_font_heading())
                    .set_weight(FontWeight::Bold)
                    .set_color(theme_palette.get_foreground());
            }
            EuvTypographyVariant::H3 => {
                node_text_style
                    .set_font_size(15.0)
                    .set_weight(FontWeight::SemiBold)
                    .set_color(theme_palette.get_foreground());
            }
            EuvTypographyVariant::Body => {
                node_text_style
                    .set_font_size(geometry.get_font_body())
                    .set_color(theme_palette.get_foreground());
            }
            EuvTypographyVariant::Caption => {
                node_text_style
                    .set_font_size(12.0)
                    .set_color(theme_palette.get_muted_foreground());
            }
            EuvTypographyVariant::Custom(custom_text) => {
                *node_text_style = custom_text;
            }
        }
        let parts: &EuvPartStyles = self.get_parts();
        let final_style: Style =
            parts.apply_root(parts.apply(EuvUiPart::Text, style), self.get_style());
        view! {
            text {
                style: final_style
                { text.as_str() }
            }
        }
    }
}

/// Component rendering implementation for [`EuvEmpty`].
impl EuvEmpty {
    /// Renders `EuvEmpty` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let Self {
            title, description, ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let column_fifth_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Empty,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::all(SPACE_2XL))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_lg()))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
            self.get_style(),
        );
        let text_seventh_style: Style = parts.apply(
            EuvUiPart::Icon,
            style! {
                Text::Size(Length::Number(20.0))
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        let text_eighth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(15.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(theme_palette.get_foreground())
                Text::Align(TextAlign::Center)
            },
        );
        let text_ninth_style: Style = parts.apply(
            EuvUiPart::Description,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(theme_palette.get_muted_foreground())
                Text::Align(TextAlign::Center)
            },
        );
        view! {
            column {
                style: column_fifth_style
                text {
                    style: text_seventh_style
                    { EMPTY_ICON_GLYPH }
                }
                text {
                    style: text_eighth_style
                    { title.as_str() }
                }
                text {
                    style: text_ninth_style
                    { description.as_str() }
                }
            }
        }
    }
}

/// Component rendering implementation for [`EuvSkeleton`].
impl EuvSkeleton {
    /// Renders `EuvSkeleton` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = live_tok.get_palette();
        let geometry: ThemeGeometry = live_tok.get_geometry();
        let box_st: Style = self.get_parts().apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Max(Length::Percent(100.0))
                Height::Size(Length::Number(16.0))
                Paint::Background(theme_palette.get_secondary())
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
            },
            self.get_style(),
        );
        view! {
            view {
                style: box_st
                a11y_hidden: true
            }
        }
    }
}

/// Component rendering implementation for [`EuvSpinner`].
impl EuvSpinner {
    /// Renders `EuvSpinner` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let sz: f32 = self.get_size();
        let paint_spinner = move |bounds: Rect, display_list: &mut DisplayList| {
            let primary: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_primary();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            let outer_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.42).max(4.0);
            let inner_r: f32 = outer_r * 0.56;
            let stroke_w: f32 = (outer_r * 0.24).clamp(1.6, 3.2);
            for &(cos_a, sin_a, alpha) in SPINNER_SPOKES.iter() {
                display_list.push(DrawCommand::Line {
                    from: Point::new(cx + cos_a * inner_r, cy + sin_a * inner_r),
                    to: Point::new(cx + cos_a * outer_r, cy + sin_a * outer_r),
                    color: primary.multiply_alpha(alpha),
                    width: stroke_w,
                });
            }
        };
        let parts: &EuvPartStyles = self.get_parts();
        let canvas_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Indicator,
                style! {
                    Width::Size(Length::Number(sz))
                    Height::Size(Length::Number(sz))
                    Paint::Radius(Length::Number(RADIUS_PILL))
                },
            ),
            self.get_style(),
        );
        view! {
            canvas {
                style: canvas_style
                painter: paint_spinner
            }
        }
    }
}

/// Component rendering implementation for [`EuvTimeline`].
impl EuvTimeline {
    /// Renders `EuvTimeline` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let theme_palette: ThemePalette = live_tokens_untracked(self.get_tokens()).get_palette();
        let Self { items, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let column_tertiary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
            },
            self.get_style(),
        );
        let timeline_row_style: Style = parts.apply(
            EuvUiPart::Item,
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(SPACE_MD))
            },
        );
        let view_secondary_style: Style = parts.apply(
            EuvUiPart::Indicator,
            style! {
                Width::Size(Length::Number(10.0))
                Height::Size(Length::Number(10.0))
                Space::Margin(Edges::new(5.0, 0.0, 0.0, 0.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(theme_palette.get_primary())
                Paint::Radius(Length::Number(RADIUS_PILL))
            },
        );
        let column_quaternary_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(2.0))
            },
        );
        let text_quaternary_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(theme_palette.get_foreground())
            },
        );
        let text_fifth_style: Style = parts.apply(
            EuvUiPart::Subtitle,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(11.0))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        let text_sixth_style: Style = parts.apply(
            EuvUiPart::Description,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(13.0))
                Text::Overflow(TextOverflow::Wrap)
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        view! {
            column {
                style: column_tertiary_style
                for item in items.iter() {
                    row {
                        style: timeline_row_style
                        view {
                            style: view_secondary_style
                        }
                        column {
                            style: column_quaternary_style
                            text {
                                style: text_quaternary_style
                                { item.get_title().as_str() }
                            }
                            text {
                                style: text_fifth_style
                                { item.get_timestamp().as_str() }
                            }
                            text {
                                style: text_sixth_style
                                { item.get_detail().as_str() }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Component rendering implementation for [`EuvList`].
impl EuvList {
    /// Renders `EuvList` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let Self { items, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let column_secondary_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::List,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Paint::Background(theme_palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
            self.get_style(),
        );
        let view_style: Style = parts.apply(
            EuvUiPart::Divider,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(geometry.get_border_width().max(1.0)))
                Paint::Background(theme_palette.get_border())
            },
        );
        let row_secondary_style: Style = parts.apply(
            EuvUiPart::Item,
            parts.apply(
                EuvUiPart::Row,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
        );
        let text_tertiary_style: Style = parts.apply(
            EuvUiPart::Text,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(theme_palette.get_foreground())
            },
        );
        view! {
            column {
                style: column_secondary_style
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        view {
                            style: view_style
                        }
                    }
                    row {
                        style: row_secondary_style
                        text {
                            style: text_tertiary_style
                            { item.as_str() }
                        }
                    }
                }
            }
        }
    }
}

/// Builder helpers for `EuvTreeNode`.
impl EuvTreeNode {
    /// Returns the optional explicit selection identifier attached to this tree node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tree node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Explicit selection identifier when configured.
    #[must_use]
    pub fn node_id(&self) -> Option<&str> {
        self.try_get_id().as_deref()
    }
}

/// Builder, state-color helpers, and recursive rendering methods for `EuvTree`.
impl EuvTree {
    /// Resolves `(row_bg, label_fg)` colors for a tree row under `palette` and `is_selected`.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the tree row is selected.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Contrast-safe row background and label foreground colors.
    #[must_use]
    pub fn row_colors(palette: ThemePalette, is_selected: bool) -> (Color, Color) {
        if is_selected {
            let surface: SurfaceColors = palette.surface(SurfaceRole::Accent);
            (surface.get_bg(), surface.get_fg())
        } else {
            let card_surface: SurfaceColors = palette.surface(SurfaceRole::Card);
            (COLOR_TRANSPARENT, card_surface.get_fg())
        }
    }

    /// Binds an optional controlled signal receiving the most recently selected tree node label.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tree component.
    /// - `Signal<Option<String>>` - Selected node label signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated interactive tree.
    #[must_use]
    pub fn selected(mut self, selected: Signal<Option<String>>) -> Self {
        self.set_selected(Some(selected));
        self
    }

    /// Configures whether branch nodes start expanded (`true`, default) or collapsed (`false`, showing only level-1 entries initially).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tree component.
    /// - `bool` - `true` to expand all branches initially; `false` to collapse all branches initially.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated interactive tree.
    #[must_use]
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.set_collapsed_by_default(!expanded);
        self
    }

    /// Recursively builds interactive indented VS Code Explorer-style tree row nodes for `nodes` with mathematically centered disclosure chevrons.
    ///
    /// # Arguments
    ///
    /// - `&[EuvTreeNode]` - Sibling tree nodes.
    /// - `usize` - Current indentation depth.
    /// - `(ThemeTokens, ThemePalette, ThemeGeometry)` - Active fallback tokens, palette, and geometry.
    /// - `Option<Signal<Option<String>>>` - Optional active selection signal.
    /// - `Option<&str>` - Initial selected label snapshot for first-paint styling.
    /// - `bool` - Initial expanded state for branch nodes.
    /// - `&mut Vec<(NodeId, NodeId, Option<NodeId>, String)>` - Collector of `(row_node, label_node, chevron_node, select_key)` tuples for O(1) selector binding.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted sibling tree nodes ready for spread attachment.
    fn build_branch(
        nodes: &[EuvTreeNode],
        depth: usize,
        theme: (ThemeTokens, ThemePalette, ThemeGeometry),
        selected: Option<Signal<Option<String>>>,
        init_selected: Option<&str>,
        init_expanded: bool,
        bound_rows: &mut Vec<(NodeId, NodeId, Option<NodeId>, String)>,
    ) -> Vec<NodeId> {
        let ctx: Context = Context::current();
        let scene_for_branch: SceneHandle = ctx.get_scene().clone();
        let (base_tokens, palette, geom): (ThemeTokens, ThemePalette, ThemeGeometry) = theme;
        let row_radius: f32 = geom.get_radius_sm().min(4.0);
        let hover_surf: SurfaceColors =
            palette.interaction_colors(InteractionRole::GhostSurface, false, true, false);
        let guide_color: Color = palette.get_border().with_alpha(120);
        let mut out: Vec<NodeId> = Vec::with_capacity(nodes.len() * 2);
        for node in nodes.iter() {
            let has_children: bool = !node.get_children().is_empty();
            let expanded: Signal<bool> = Signal::new(init_expanded);
            let indent: f32 = (depth as f32) * TREE_INDENT_STEP;
            let label_str: String = node.get_label().clone();
            let select_key: String = node
                .node_id()
                .map(str::to_string)
                .unwrap_or_else(|| label_str.clone());
            let lbl_click: String = select_key.clone();
            let is_init_sel: bool = init_selected == Some(select_key.as_str());
            let (init_bg, init_fg): (Color, Color) = Self::row_colors(palette, is_init_sel);
            let chevron_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let chevron_for_click: Rc<Cell<NodeId>> = Rc::clone(&chevron_cell);
            let scene_for_click: WeakSceneHandle = scene_for_branch.downgrade();
            let on_row_click = move |_: &Event| {
                if has_children {
                    let _: bool = expanded.set(!expanded.get_untracked());
                    let chev_id: NodeId = chevron_for_click.get();
                    if chev_id != NodeId::default() {
                        scene_for_click.with_write(
                            |tree: &mut SceneTree| {
                                tree.mark_dirty(chev_id, DIRTY_PAINT);
                            },
                            (),
                        );
                    }
                }
                if let Some(sel_sig) = selected {
                    let _: bool = sel_sig.set_if_changed(Some(lbl_click.clone()));
                }
            };
            let label_weight: FontWeight = if has_children {
                FontWeight::Medium
            } else {
                FontWeight::Normal
            };
            let label_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Flex::AlignSelf(AlignSelf::Center)
                Text::Size(Length::Number(13.0))
                Text::Weight(label_weight)
                Text::Color(init_fg)
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let label_node: NodeId = view! {
                text {
                    style: label_style
                    { label_str.clone() }
                }
            };
            let left_pad: f32 = if has_children {
                SPACE_SM + indent
            } else {
                SPACE_SM + indent + TREE_CHEVRON_SLOT_WIDTH
            };
            let row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(TREE_ROW_HEIGHT))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, left_pad))
                Paint::Radius(Length::Number(row_radius))
                Paint::Background(init_bg)
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let mut chevron_node_opt: Option<NodeId> = None;
            let row: NodeId = if has_children {
                let lbl_for_paint: String = select_key.clone();
                let chevron_style: Style = style! {
                    Width::Size(Length::Number(TREE_CHEVRON_SIZE))
                    Height::Size(Length::Number(TREE_CHEVRON_SIZE))
                    Flex::Shrink(FlexFactor::None)
                    Flex::AlignSelf(AlignSelf::Center)
                };
                let paint_chevron = move |bounds: Rect, display_list: &mut DisplayList| {
                    let live_palette: ThemePalette =
                        live_tokens_untracked(base_tokens).get_palette();
                    let is_sel_now: bool = selected.is_some_and(|sig: Signal<Option<String>>| {
                        sig.get_untracked().as_deref() == Some(lbl_for_paint.as_str())
                    });
                    let (_, icon_fg): (Color, Color) = Self::row_colors(live_palette, is_sel_now);
                    let stroke_col: Color = if is_sel_now {
                        icon_fg
                    } else {
                        live_palette.get_muted_foreground()
                    };
                    draw_disclosure_chevron(
                        expanded.get_untracked(),
                        bounds,
                        display_list,
                        stroke_col,
                    );
                };
                let mut chev_id: NodeId = NodeId::default();
                let row_built: NodeId = view! {
                    row {
                        style: row_style
                        role: A11yRole::Button
                        a11y_label: label_str.clone()
                        focusable: true
                        on_click: on_row_click
                        canvas {
                            node_ref: chev_id
                            style: chevron_style
                            painter: paint_chevron
                        }
                        { label_node }
                    }
                };
                chevron_cell.set(chev_id);
                chevron_node_opt = Some(chev_id);
                row_built
            } else {
                view! {
                    row {
                        style: row_style
                        role: A11yRole::Link
                        a11y_label: label_str.clone()
                        focusable: true
                        on_click: on_row_click
                        { label_node }
                    }
                }
            };
            if !is_init_sel {
                let mut hov_paint: PaintStyle = row_style.get_paint();
                let _: &mut PaintStyle = hov_paint.set_background(Some(hover_surf.get_bg()));
                scene_for_branch.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(scene_node) = tree.get_node_mut(row) {
                            let _: &mut SceneNode = scene_node.set_hover_style(Some(hov_paint));
                        }
                    },
                    (),
                );
            }
            if selected.is_some() {
                bound_rows.push((row, label_node, chevron_node_opt, select_key));
            }
            out.push(row);
            if has_children {
                let child_nodes: Vec<NodeId> = Self::build_branch(
                    node.get_children(),
                    depth + 1,
                    theme,
                    selected,
                    init_selected,
                    init_expanded,
                    bound_rows,
                );
                let guide_margin_left: f32 = SPACE_SM + indent + TREE_CHEVRON_SIZE * 0.5;
                let guide_st: Style = style! {
                    Width::Size(Length::Number(1.0))
                    Flex::AlignSelf(AlignSelf::Stretch)
                    Flex::Shrink(FlexFactor::None)
                    Space::Margin(Edges::new(0.0, 0.0, 0.0, guide_margin_left))
                    Paint::Background(guide_color)
                };
                let mut child_col_st: Style = Style::default();
                child_col_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_min_width(Length::Number(0.0))
                    .set_margin(Edges::new(0.0, 0.0, 0.0, -(guide_margin_left + 1.0)))
                    .set_row_gap(CONTROL_INSET);
                let mut branch_base: Style = Style::default();
                branch_base
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Percent(100.0))
                    .set_align_items(AlignItems::Stretch);
                let branch_style = move || -> Style {
                    let mut computed_style: Style = branch_base;
                    computed_style
                        .get_mut_layout()
                        .set_display(if expanded.get() {
                            Display::Flex
                        } else {
                            Display::None
                        });
                    computed_style
                };
                let branch_box: NodeId = view! {
                    row {
                        bind_style: branch_style
                        view {
                            style: guide_st
                        }
                        column {
                            style: child_col_st
                            ..child_nodes
                        }
                    }
                };
                out.push(branch_box);
            }
        }
        out
    }
}

/// Component rendering implementation for [`EuvTree`].
impl EuvTree {
    /// Renders `EuvTree` into the ambient framework-managed `Context`.
    ///
    /// Selected rows and their labels are theme-owned and repainted from `use_live_tokens()` with contrast-safe
    /// `SurfaceRole::Accent` pairing so selection state stays crisp across live theme switches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let Self {
            roots,
            selected,
            collapsed_by_default,
            ..
        } = self;
        let init_selected: Option<String> =
            selected.and_then(|sig: Signal<Option<String>>| sig.get_untracked());
        let mut bound_rows: Vec<(NodeId, NodeId, Option<NodeId>, String)> = Vec::new();
        let branch_nodes: Vec<NodeId> = Self::build_branch(
            roots,
            0,
            (base_tokens, theme_palette, geometry),
            *selected,
            init_selected.as_deref(),
            !*collapsed_by_default,
            &mut bound_rows,
        );
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_XS))
                Space::Gap(Length::Number(CONTROL_INSET))
                Paint::Background(theme_palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: column_style
                ..branch_nodes
            }
        };
        if !bound_rows.is_empty()
            && (item_ov.is_some() || active_item_ov.is_some() || label_ov.is_some())
        {
            let ctx_init: Context = Context::current();
            ctx_init.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for (row_node, label_node, _, lbl_cmp) in bound_rows.iter() {
                        let is_init_sel: bool = init_selected.as_deref() == Some(lbl_cmp.as_str());
                        let eff_row_ov: Option<Style> = if is_init_sel {
                            EuvPartStyles::combine_optional(item_ov, active_item_ov)
                        } else {
                            item_ov
                        };
                        EuvPartStyles::apply_override_to_tree_node(tree, *row_node, eff_row_ov);
                        EuvPartStyles::apply_override_to_tree_node(tree, *label_node, label_ov);
                    }
                },
                (),
            );
        }
        if let Some(sel_sig) = *selected
            && !bound_rows.is_empty()
        {
            let ctx: Context = Context::current();
            let scene: SceneHandle = ctx.get_scene().clone();
            let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(bound_rows.len() * 3);
            for &(row_id, lbl_id, chev_opt, _) in bound_rows.iter() {
                owned_nodes.push(row_id);
                owned_nodes.push(lbl_id);
                if let Some(chev_id) = chev_opt {
                    owned_nodes.push(chev_id);
                }
            }
            let init_key: ThemeKey = init_tok.key();
            let (tree_scope, _): (Scope, ()) = Scope::run(|_: Scope| {
                let sel: Rc<Selector<Option<String>>> =
                    Rc::new(Selector::new(move || sel_sig.get()));
                let sel_cleanup: Rc<Selector<Option<String>>> = Rc::clone(&sel);
                ReactiveRuntime::on_cleanup(move || {
                    sel_cleanup.dispose();
                });
                for (row_node, label_node, chev_opt, lbl_cmp) in bound_rows.into_iter() {
                    let sel_row: Rc<Selector<Option<String>>> = Rc::clone(&sel);
                    let scene_row: SceneHandle = scene.clone();
                    let init_is_sel: bool = init_selected.as_deref() == Some(lbl_cmp.as_str());
                    let prev_state: Cell<(bool, ThemeKey)> = Cell::new((init_is_sel, init_key));
                    let _: Effect = Effect::new(move || {
                        let is_sel: bool = sel_row.is_selected(Some(lbl_cmp.clone()));
                        let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                        let (prev_sel, prev_key): (bool, ThemeKey) =
                            prev_state.replace((is_sel, live_tok.key()));
                        if prev_sel == is_sel && prev_key == live_tok.key() {
                            return;
                        }
                        let live_palette: ThemePalette = live_tok.get_palette();
                        let (bg_color, fg_color): (Color, Color) =
                            Self::row_colors(live_palette, is_sel);
                        let hover_bg: Color = live_palette
                            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
                            .get_bg();
                        scene_row.with_write(
                            |tree: &mut SceneTree| {
                                let state_row_ov: Option<Style> = if is_sel {
                                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                                } else {
                                    item_ov
                                };
                                if let Some(node) = tree.get_node_mut(row_node) {
                                    let paint: &mut PaintStyle =
                                        node.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle = paint.set_background(Some(bg_color));
                                    EuvPartStyles::reapply_paint_overrides(paint, state_row_ov);
                                    if is_sel {
                                        let _: &mut SceneNode = node.set_hover_style(None);
                                    } else {
                                        let mut hover_paint: PaintStyle = *paint;
                                        let _: &mut PaintStyle =
                                            hover_paint.set_background(Some(hover_bg));
                                        EuvPartStyles::reapply_paint_overrides(
                                            &mut hover_paint,
                                            item_ov,
                                        );
                                        let _: &mut SceneNode =
                                            node.set_hover_style(Some(hover_paint));
                                    }
                                    tree.mark_dirty(row_node, DIRTY_PAINT);
                                }
                                if let Some(node) = tree.get_node_mut(label_node) {
                                    let text: &mut TextStyle = node.get_mut_style().get_mut_text();
                                    let _: &mut TextStyle = text.set_color(fg_color);
                                    EuvPartStyles::reapply_text_overrides(text, label_ov);
                                    tree.mark_dirty(label_node, DIRTY_PAINT);
                                }
                                if let Some(chev_id) = chev_opt {
                                    tree.mark_dirty(chev_id, DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    });
                }
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(tree, owned_nodes.as_slice());
                    tree.attach_scope(root, tree_scope);
                },
                (),
            );
        }
        root
    }
}

/// Static associated API wrappers on `EuvIcon`.
impl EuvIcon {
    /// Draws a crisp native vector icon glyph for `name` directly into `dl` inside `bounds` with zero font-rasterization overhead.
    ///
    /// # Arguments
    ///
    /// - `EuvIconName` - Built-in vector icon variant to render.
    /// - `Rect` - Target logical bounding box.
    /// - `&mut DisplayList` - Destination vector draw command list.
    /// - `Color` - Foreground stroke and accent fill color.
    pub fn draw(name: EuvIconName, bounds: Rect, display_list: &mut DisplayList, color: Color) {
        draw_euv_icon(name, bounds, display_list, color)
    }

    /// Draws a crisp VS Code Codicon-style disclosure chevron (`›` collapsed, `⌄` expanded) mathematically centered at the exact vertical and horizontal midpoint of `bounds`.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` for expanded down-pointing chevron, `false` for collapsed right-pointing chevron.
    /// - `Rect` - Target logical bounding box.
    /// - `&mut DisplayList` - Destination vector draw command list.
    /// - `Color` - Foreground stroke color.
    pub fn draw_disclosure_chevron(
        expanded: bool,
        bounds: Rect,
        display_list: &mut DisplayList,
        color: Color,
    ) {
        draw_disclosure_chevron(expanded, bounds, display_list, color)
    }
}
