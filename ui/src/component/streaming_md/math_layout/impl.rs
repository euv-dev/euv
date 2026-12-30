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
        let ctx: Context = Context::current();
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
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(*style);
        let container_st: Style = if display_mode {
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Max(Length::Number(MATH_DISPLAY_MAX_HEIGHT))
                Flex::Direction(FlexDirection::Column)
                Flex::AlignItems(AlignItems::Start)
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Paint::Background(init_surface.get_bg())
                Paint::Border(Border::new(init_geom.get_border_width(), init_surface.get_border()))
                Paint::Radius(Length::Number(init_geom.get_radius_md()))
                Layout::Overflow(Overflow::Scroll)
            }
            .with_overrides(root_ov)
        } else {
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(1.0, 3.0))
                Paint::Background(init_surface.get_bg())
                Paint::Radius(Length::Number(init_geom.get_radius_sm()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(root_ov)
        };
        let display_inner_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
        };
        let canvas_st: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Number(canvas_w))
                Height::Size(Length::Number(canvas_h))
                Flex::Shrink(FlexFactor::None)
            },
        );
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
        let mounted: NodeId = if display_mode {
            view! {
                scroll {
                    node_ref: root_node
                    style: container_st
                    role: A11yRole::Group
                    a11y_label: a11y_label.clone()
                    column {
                        style: display_inner_st
                        canvas {
                            node_ref: canvas_node
                            style: canvas_st
                            role: A11yRole::Canvas
                            a11y_label: a11y_label
                            painter: paint_math
                        }
                    }
                }
            }
        } else {
            view! {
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
                            EuvPartStyles::reapply_paint_overrides(paint, root_ov);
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

/// Static associated API wrappers on `EuvMathCanvas`.
impl EuvMathCanvas {
    /// Parses a LaTeX mathematical expression into a structured `MathNode` AST without panicking on partial or malformed syntax.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw LaTeX expression (without surrounding `$` or `$$` delimiters).
    ///
    /// # Returns
    ///
    /// - `MathNode` - Structured mathematical AST ready for recursive measurement and vector rendering.
    #[must_use]
    pub fn parse_latex(input: &str) -> MathNode {
        parse_latex_math(input)
    }

    /// Recursively computes exact `(width, ascent, descent)` bounding metrics for `node` at `font_size`.
    ///
    /// # Arguments
    ///
    /// - `&MathNode` - Structured LaTeX AST node.
    /// - `f32` - Logical font size in pixels.
    ///
    /// # Returns
    ///
    /// - `MathBoxMetrics` - Strictly finite baseline-relative bounding metrics.
    #[must_use]
    pub fn measure_node(node: &MathNode, font_size: f32) -> MathBoxMetrics {
        measure_math_node(node, font_size)
    }

    /// Computes all positioned bounding rectangles produced when laying out `node` at `origin`.
    ///
    /// # Arguments
    ///
    /// - `&MathNode` - Structured LaTeX AST node.
    /// - `Point` - `(left_x, baseline_y)` layout origin.
    /// - `f32` - Logical font size in pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<MathPaintBox>` - Ordered bounding rectangles of text runs and vector rules.
    #[must_use]
    pub fn layout_boxes(node: &MathNode, origin: Point, font_size: f32) -> Vec<MathPaintBox> {
        layout_math_boxes(node, origin, font_size)
    }

    /// Renders a structured `MathNode` AST onto `display_list` with crisp vector primitives and `TextRun` commands.
    ///
    /// # Arguments
    ///
    /// - `&MathNode` - Structured LaTeX AST node.
    /// - `Point` - `(left_x, baseline_y)` anchor point in logical canvas pixels.
    /// - `f32` - Logical font size in pixels.
    /// - `Color` - Foreground ink color.
    /// - `&mut DisplayList` - Target backend-agnostic vector display list.
    ///
    /// # Returns
    ///
    /// - `MathBoxMetrics` - Measured bounding metrics of the painted expression.
    pub fn paint_node(
        node: &MathNode,
        origin: Point,
        font_size: f32,
        color: Color,
        display_list: &mut DisplayList,
    ) -> MathBoxMetrics {
        paint_math_node(node, origin, font_size, color, display_list)
    }
}
