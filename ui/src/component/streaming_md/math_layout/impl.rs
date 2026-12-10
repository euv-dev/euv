use super::*;

/// Metric helper methods on `MathBoxMetrics`.
impl MathBoxMetrics {
    /// Returns the total vertical height (`ascent + descent`) in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Measured math box metrics.
    ///
    /// # Returns
    ///
    /// - `f32` - Total vertical box height.
    #[must_use]
    pub fn total_height(&self) -> f32 {
        self.get_ascent() + self.get_descent()
    }
}

/// Component rendering implementation for [`EuvMathCanvas`].
impl EuvMathCanvas {
    /// Renders `EuvMathCanvas` as a crisp reactive themed vector canvas into the active `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Math canvas component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root container node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let display_mode: bool = self.get_display_mode();
        let raw_font: f32 = self.get_font_size();
        let font_size: f32 = if raw_font > 0.0 {
            raw_font
        } else if display_mode {
            MATH_DEFAULT_DISPLAY_FONT_SIZE
        } else {
            MATH_DEFAULT_INLINE_FONT_SIZE
        };
        let Self {
            expression, style, ..
        } = self;
        let parsed: Rc<MathNode> = Rc::new(parse_latex_math(expression.as_str()));
        let metrics: MathBoxMetrics = measure_math_node(&parsed, font_size);
        let pad_x: f32 = if display_mode { MATH_CANVAS_PAD_X } else { 4.0 };
        let pad_y: f32 = if display_mode { MATH_CANVAS_PAD_Y } else { 3.0 };
        let canvas_w: f32 = (metrics.get_width() + pad_x * 2.0).max(24.0);
        let canvas_h: f32 = (metrics.total_height() + pad_y * 2.0).max(font_size + pad_y * 2.0);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let init_surface: SurfaceColors = init_palette.surface(SurfaceRole::Muted);
        let a11y_label: String = format!("{MATH_A11Y_PREFIX}{expression}");
        let container_st: Style = if display_mode {
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Paint::Background(init_surface.get_bg())
                Paint::Border(Border::new(init_geom.get_border_width(), init_surface.get_border()))
                Paint::Radius(Length::Number(init_geom.get_radius_md()))
                Layout::Overflow(Overflow::Scroll)
            }
            .with_overrides(*style)
        } else {
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(1.0, 3.0))
                Paint::Background(init_surface.get_bg())
                Paint::Radius(Length::Number(init_geom.get_radius_sm()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(*style)
        };
        let canvas_st: Style = style! {
            Width::Size(Length::Number(canvas_w))
            Height::Size(Length::Number(canvas_h))
            Flex::Shrink(FlexFactor::None)
        };
        let parsed_paint: Rc<MathNode> = Rc::clone(&parsed);
        let paint_math = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_surface: SurfaceColors = live_tok.get_palette().surface(SurfaceRole::Muted);
            let origin_x: f32 =
                bounds.get_x() + ((bounds.get_width() - metrics.get_width()) * 0.5).max(pad_x);
            let baseline_y: f32 = bounds.get_y()
                + ((bounds.get_height() - metrics.total_height()) * 0.5).max(pad_y)
                + metrics.get_ascent();
            let _: MathBoxMetrics = paint_math_node(
                &parsed_paint,
                Point::new(origin_x, baseline_y),
                font_size,
                live_surface.get_fg(),
                display_list,
            );
        };
        let mut root_node: NodeId = NodeId::default();
        let mut canvas_node: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            row {
                node_ref: root_node
                style: container_st
                role: A11yRole::Group
                a11y_label: a11y_label.clone()
                canvas {
                    node_ref: canvas_node
                    style: canvas_st
                    role: A11yRole::Canvas
                    a11y_label: a11y_label
                    painter: paint_math
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                if prev_key.replace(tok.key()) == tok.key() {
                    return;
                }
                let pal: ThemePalette = tok.get_palette();
                let geom: ThemeGeometry = tok.get_geometry();
                let surf: SurfaceColors = pal.surface(SurfaceRole::Muted);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint.set_background(Some(surf.get_bg()));
                            if display_mode {
                                let _: &mut PaintStyle = paint.set_border(Border::new(
                                    geom.get_border_width(),
                                    surf.get_border(),
                                ));
                            }
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        tree.mark_dirty(canvas_node, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node, canvas_node]);
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}
