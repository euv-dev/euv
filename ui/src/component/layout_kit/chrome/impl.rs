use super::*;

/// Slot builders for `EuvToolbar`.
impl EuvToolbar {
    /// Appends a node to the left-aligned toolbar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `NodeId` - Mounted item node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn left_item(mut self, node: NodeId) -> Self {
        self.get_mut_left().push(node);
        self
    }

    /// Appends a node to the center-aligned toolbar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `NodeId` - Mounted item node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn center_item(mut self, node: NodeId) -> Self {
        self.get_mut_center().push(node);
        self
    }

    /// Appends a node to the right-aligned toolbar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `NodeId` - Mounted item node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn right_item(mut self, node: NodeId) -> Self {
        self.get_mut_right().push(node);
        self
    }

    /// Appends a nested declarative child node to the left toolbar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `NodeId` - Mounted child node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_left().push(node);
        self
    }
    /// Enables or disables the elevated card surface and border chrome.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `bool` - Whether the card surface chrome is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn surface(mut self, surface: bool) -> Self {
        self.set_surface(Some(surface));
        self
    }

    /// Sets the inter-item gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.set_gap(Some(gap));
        self
    }
}

/// Component rendering implementation for [`EuvToolbar`].
impl EuvToolbar {
    /// Renders `EuvToolbar` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Toolbar descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted toolbar root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Toolbar),
            parts.root_override(self.get_style()),
        );
        let sticky_on: bool = self.get_sticky();
        let Self {
            left,
            center,
            right,
            surface,
            gap,
            ..
        } = self;
        let surface_on: bool = surface.unwrap_or(true);
        let gap_val: f32 = gap.unwrap_or(SPACE_SM).max(0.0);
        let left_vec: Vec<NodeId> = left.clone();
        let center_vec: Vec<NodeId> = center.clone();
        let right_vec: Vec<NodeId> = right.clone();
        let has_left: bool = !left_vec.is_empty();
        let has_center: bool = !center_vec.is_empty();
        let has_right: bool = !right_vec.is_empty();
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(gap_val))
            };
            if surface_on {
                let _: &mut LayoutStyle = st
                    .get_mut_layout()
                    .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD));
                let _: &mut PaintStyle = st
                    .get_mut_paint()
                    .set_background(Some(card_s.get_bg()))
                    .set_border(Border::new(geo.get_border_width(), card_s.get_border()))
                    .set_radius(CornerRadius::all(geo.get_radius_md()));
            }
            if sticky_on {
                let _: &mut LayoutStyle = st
                    .get_mut_layout()
                    .set_position(Position::Relative)
                    .set_z_index(Z_INDEX_CHROME);
            }
            st.with_overrides(opt_style)
        };
        let slot_left_style: Style = parts.apply(
            EuvUiPart::Leading,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(gap_val))
            },
        );
        let slot_center_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(gap_val))
            },
        );
        let slot_right_style: Style = parts.apply(
            EuvUiPart::Trailing,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::End)
                Space::Gap(Length::Number(gap_val))
            },
        );
        view! {
            row {
                bind_style: root_style
                role: A11yRole::Group
                a11y_label: TOOLBAR_A11Y_LABEL.to_string()
                if has_left {
                    row {
                        style: slot_left_style
                        ..left_vec
                    }
                }
                if has_center {
                    row {
                        style: slot_center_style
                        ..center_vec
                    }
                }
                if has_right {
                    row {
                        style: slot_right_style
                        ..right_vec
                    }
                }
            }
        }
    }
}

/// Slot builders for `EuvActionBar`.
impl EuvActionBar {
    /// Appends a node to the leading action bar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source action bar.
    /// - `NodeId` - Mounted item node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated action bar.
    #[must_use]
    pub fn leading_item(mut self, node: NodeId) -> Self {
        self.get_mut_leading().push(node);
        self
    }

    /// Appends a node to the trailing action bar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source action bar.
    /// - `NodeId` - Mounted item node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated action bar.
    #[must_use]
    pub fn trailing_item(mut self, node: NodeId) -> Self {
        self.get_mut_trailing().push(node);
        self
    }

    /// Appends a nested declarative child node to the trailing action bar slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source action bar.
    /// - `NodeId` - Mounted child node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated action bar.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_trailing().push(node);
        self
    }
    /// Enables or disables the bordered card surface background.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source action bar.
    /// - `bool` - Whether the card surface is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated action bar.
    #[must_use]
    pub fn surface(mut self, surface: bool) -> Self {
        self.set_surface(Some(surface));
        self
    }

    /// Sets the inter-item gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source action bar.
    /// - `f32` - Gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated action bar.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.set_gap(Some(gap));
        self
    }
}

/// Component rendering implementation for [`EuvActionBar`].
impl EuvActionBar {
    /// Renders `EuvActionBar` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Action bar descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted action bar root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Actions),
            parts.root_override(self.get_style()),
        );
        let Self {
            leading,
            trailing,
            surface,
            gap,
            ..
        } = self;
        let surface_on: bool = surface.unwrap_or(true);
        let gap_val: f32 = gap.unwrap_or(SPACE_SM).max(0.0);
        let leading_vec: Vec<NodeId> = leading.clone();
        let trailing_vec: Vec<NodeId> = trailing.clone();
        let has_leading: bool = !leading_vec.is_empty();
        let has_trailing: bool = !trailing_vec.is_empty();
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(gap_val))
            };
            if surface_on {
                let _: &mut LayoutStyle = st
                    .get_mut_layout()
                    .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD));
                let _: &mut PaintStyle = st
                    .get_mut_paint()
                    .set_background(Some(card_s.get_bg()))
                    .set_border(Border::new(geo.get_border_width(), card_s.get_border()))
                    .set_radius(CornerRadius::all(geo.get_radius_md()));
            }
            st.with_overrides(opt_style)
        };
        let leading_group_style: Style = parts.apply(
            EuvUiPart::Leading,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(gap_val))
            },
        );
        let trailing_group_style: Style = parts.apply(
            EuvUiPart::Trailing,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(gap_val))
            },
        );
        view! {
            row {
                bind_style: root_style
                role: A11yRole::Group
                a11y_label: ACTION_BAR_A11Y_LABEL.to_string()
                if has_leading {
                    row {
                        style: leading_group_style
                        ..leading_vec
                    }
                }
                if has_trailing {
                    row {
                        style: trailing_group_style
                        ..trailing_vec
                    }
                }
            }
        }
    }
}

/// Threshold and theme color helpers for `EuvBackToTop`.
impl EuvBackToTop {
    /// Attaches an optional target scroll container `NodeId` whose scroll offset is reset on click.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source back-to-top button.
    /// - `NodeId` - Target scrollable container node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated back-to-top button.
    #[must_use]
    pub fn target_scroll_node(mut self, node: NodeId) -> Self {
        self.set_target_scroll_node(Some(node));
        self
    }

    /// Sets the scroll offset visibility threshold in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source back-to-top button.
    /// - `f32` - Threshold in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated back-to-top button.
    #[must_use]
    pub fn threshold_px(mut self, threshold_px: f32) -> Self {
        self.set_threshold_px(Some(threshold_px));
        self
    }

    /// Returns `true` when `scroll_y` meets or exceeds `threshold_px` with finite inputs.
    ///
    /// # Arguments
    ///
    /// - `f32` - Current vertical scroll offset in logical pixels.
    /// - `f32` - Visibility activation threshold in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the floating button should be displayed.
    #[must_use]
    pub fn should_show(scroll_y: f32, threshold_px: f32) -> bool {
        let safe_thresh: f32 = if threshold_px.is_finite() {
            threshold_px.max(0.0)
        } else {
            BACK_TO_TOP_DEFAULT_THRESHOLD
        };
        scroll_y.is_finite() && scroll_y >= safe_thresh
    }

    /// Resolves `(bg, fg, border)` colors for `EuvBackToTop` with strict hover-invariant text and border.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether the pointer is hovering the button.
    /// - `bool` - Whether the pointer is pressing the button.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired contrast-safe colors for the button.
    #[must_use]
    pub fn button_colors(palette: ThemePalette, hovered: bool, pressed: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, pressed)
    }
}

/// Component rendering implementation for [`EuvBackToTop`].
impl EuvBackToTop {
    /// Renders `EuvBackToTop` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Back-to-top descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted floating button node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let icon_ov: Option<Style> = parts.get(EuvUiPart::Icon);
        let scroll_sig: Signal<f32> = self.get_scroll_offset();
        let Self {
            target_scroll_node,
            threshold_px,
            label,
            ..
        } = self;
        let threshold_val: f32 = threshold_px.unwrap_or(BACK_TO_TOP_DEFAULT_THRESHOLD);
        let target_node_opt: Option<NodeId> = *target_scroll_node;
        let display_label: String = if label.trim().is_empty() {
            BACK_TO_TOP_DEFAULT_LABEL.to_string()
        } else {
            label.clone()
        };
        let hovered: Signal<bool> = Signal::new(false);
        let pressed: Signal<bool> = Signal::new(false);
        let scene_click: WeakSceneHandle = ctx.get_scene().downgrade();
        let on_enter = move |_: &Event| {
            let _: bool = hovered.set_if_changed(true);
        };
        let on_leave = move |_: &Event| {
            let _: bool = hovered.set_if_changed(false);
            let _: bool = pressed.set_if_changed(false);
        };
        let on_down = move |_: &Event| {
            let _: bool = pressed.set_if_changed(true);
        };
        let on_up = move |_: &Event| {
            let _: bool = pressed.set_if_changed(false);
        };
        let on_click = move |_: &Event| {
            let _: bool = scroll_sig.set_if_changed(0.0);
            if let Some(target_id) = target_node_opt {
                scene_click.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(target_id, Point::new(0.0, 0.0));
                        tree.mark_dirty(target_id, DIRTY_PAINT);
                    },
                    (),
                );
            }
        };
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_geo: ThemeGeometry = init_tok.get_geometry();
        let init_visible: bool = Self::should_show(scroll_sig.get_untracked(), threshold_val);
        let init_surface: SurfaceColors = Self::button_colors(init_tok.get_palette(), false, false);
        let init_btn_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(None, Some(BACK_TO_TOP_EDGE_OFFSET), Some(BACK_TO_TOP_EDGE_OFFSET), None))
            Flex::Direction(FlexDirection::Row)
            Height::Size(Length::Number(init_geo.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_surface.get_bg())
            Paint::Border(Border::new(init_geo.get_border_width(), init_surface.get_border()))
            Interact::Cursor(CursorIcon::Pointer)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
            Layout::Display(if init_visible { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_visible { PointerEvents::Auto } else { PointerEvents::None })
        }
        .with_overrides(opt_style);
        let init_lbl_style: Style = style! {
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(init_surface.get_fg())
        }
        .with_overrides(label_ov);
        let paint_up_arrow = move |bounds: Rect, display_list: &mut DisplayList| {
            let live: ThemeTokens = live_tokens_untracked(base_tokens);
            let mut fg: Color = Self::button_colors(live.get_palette(), false, false).get_fg();
            if let Some(ov) = icon_ov
                && ov.get_text().get_color() != TextStyle::default().get_color()
            {
                fg = ov.get_text().get_color();
            }
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let top_y: f32 = bounds.get_y() + bounds.get_height() * 0.22;
            let bot_y: f32 = bounds.get_y() + bounds.get_height() * 0.78;
            let wing_x: f32 = bounds.get_width() * 0.26;
            let wing_y: f32 = bounds.get_y() + bounds.get_height() * 0.48;
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, bot_y),
                to: Point::new(cx, top_y),
                color: fg,
                width: 1.8,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - wing_x, wing_y),
                to: Point::new(cx, top_y),
                color: fg,
                width: 1.8,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx + wing_x, wing_y),
                to: Point::new(cx, top_y),
                color: fg,
                width: 1.8,
            });
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(BACK_TO_TOP_ICON_SIZE))
            Height::Size(Length::Number(BACK_TO_TOP_ICON_SIZE))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(icon_ov);
        let a11y_lbl: String = display_label.clone();
        let mut icon_node: NodeId = NodeId::default();
        let mut lbl_node: NodeId = NodeId::default();
        let root_node: NodeId = view! {
            row {
                style: init_btn_style
                role: A11yRole::Button
                a11y_label: a11y_lbl
                on_pointer_enter: on_enter
                on_pointer_leave: on_leave
                on_pointer_down: on_down
                on_pointer_up: on_up
                on_click: on_click
                canvas {
                    node_ref: icon_node
                    style: icon_style
                    painter: paint_up_arrow
                }
                text {
                    node_ref: lbl_node
                    style: init_lbl_style
                    { display_label }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(bool, bool, bool, ThemeKey)> =
            Cell::new((init_visible, false, false, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let visible: bool = Self::should_show(scroll_sig.get(), threshold_val);
                let is_hov: bool = hovered.get();
                let is_press: bool = pressed.get();
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let (old_vis, old_hov, old_press, old_key): (bool, bool, bool, ThemeKey) =
                    prev_state.replace((visible, is_hov, is_press, live.key()));
                if old_vis == visible
                    && old_hov == is_hov
                    && old_press == is_press
                    && old_key == live.key()
                {
                    return;
                }
                let vis_changed: bool = old_vis != visible;
                let theme_changed: bool = old_key != live.key();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let geo: ThemeGeometry = live.get_geometry();
                        let surf: SurfaceColors =
                            Self::button_colors(live.get_palette(), is_hov, is_press);
                        if let Some(btn_n) = tree.get_node_mut(root_node) {
                            let st: &mut Style = btn_n.get_mut_style();
                            if vis_changed {
                                let _: &mut LayoutStyle =
                                    st.get_mut_layout().set_display(if visible {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                            }
                            let _: &mut PaintStyle = st
                                .get_mut_paint()
                                .set_background(Some(surf.get_bg()))
                                .set_border(Border::new(geo.get_border_width(), surf.get_border()))
                                .set_pointer_events(if visible {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                });
                            EuvPartStyles::reapply_visual_overrides(st, opt_style);
                            let dirty: u16 = if vis_changed {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(root_node, dirty);
                        }
                        if theme_changed {
                            let idle_surf: SurfaceColors =
                                Self::button_colors(live.get_palette(), false, false);
                            if let Some(ln) = tree.get_node_mut(lbl_node) {
                                let _: &mut TextStyle = ln
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(idle_surf.get_fg());
                                EuvPartStyles::reapply_text_overrides(
                                    ln.get_mut_style().get_mut_text(),
                                    label_ov,
                                );
                                tree.mark_dirty(lbl_node, DIRTY_PAINT);
                            }
                            tree.mark_dirty(icon_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node, icon_node, lbl_node]);
                tree.attach_scope(root_node, scope);
            },
            (),
        );
        root_node
    }
}

/// Depth builder for `EuvAnchorItem`.
impl EuvAnchorItem {
    /// Sets the visual nesting depth of this anchor item (`0` = top level).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source anchor item.
    /// - `u8` - Indentation nesting depth.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated anchor item.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.set_depth(depth);
        self
    }
}

/// Callback builder and color resolver for `EuvAnchorNav`.
impl EuvAnchorNav {
    /// Registers a click-to-jump callback invoked with the activated anchor identifier.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source anchor navigation rail.
    /// - `CallbackFn` - Selection callback receiving the activated anchor slug.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated anchor navigation rail.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_select(Some(Rc::new(callback)));
        self
    }

    /// Resolves `(row_bg, rail_color, label_fg)` for an anchor row with strict hover-invariant text and rail colors.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this item matches the active anchor ID.
    /// - `bool` - Whether the pointer is hovering this item.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color)` - Paired row background, left accent rail color, and foreground ink color.
    #[must_use]
    pub fn item_colors(
        palette: ThemePalette,
        active: bool,
        hovered: bool,
    ) -> (Color, Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::NavItem, active, hovered, false);
        let rail: Color = if active {
            surface.get_border()
        } else {
            palette.get_border()
        };
        (surface.get_bg(), rail, surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvAnchorNav`].
impl EuvAnchorNav {
    /// Renders `EuvAnchorNav` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Anchor navigation descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted anchor navigation root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let active_id: Signal<String> = self.get_active_id();
        let Self {
            items,
            title,
            on_select,
            ..
        } = self;
        let heading: String = if title.trim().is_empty() {
            ANCHOR_NAV_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let item_id: String = item.get_id().clone();
            let item_label: String = item.get_label().clone();
            let indent: f32 = f32::from(item.get_depth().min(4)) * ANCHOR_NAV_INDENT_STEP;
            let cb_opt: Option<EuvAnchorSelectCallback> = on_select.clone();
            let id_for_click: String = item_id.clone();
            let on_pick = move |_: &Event| {
                let _: bool = active_id.set_if_changed(id_for_click.clone());
                if let Some(cb) = cb_opt.as_ref() {
                    cb(&id_for_click);
                }
            };
            let on_enter = move |_: &Event| {
                let _: bool = hovered_idx.set_if_changed(Some(idx));
            };
            let on_leave = move |_: &Event| {
                if hovered_idx.get_untracked() == Some(idx) {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            };
            let id_row: String = item_id.clone();
            let row_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let is_active: bool = active_id.get() == id_row;
                let is_hov: bool = hovered_idx.get() == Some(idx);
                let (bg, _, _): (Color, Color, Color) =
                    Self::item_colors(live.get_palette(), is_active, is_hov);
                let row_radius: f32 =
                    concentric_radius(live.get_geometry().get_radius_lg(), CONTROL_INSET);
                let cur_ov: Option<Style> = {
                    let base_ov: Option<Style> = if is_active {
                        EuvPartStyles::combine_optional(item_ov, active_item_ov)
                    } else {
                        item_ov
                    };
                    if is_hov {
                        EuvPartStyles::combine_optional(base_ov, hover_ov)
                    } else {
                        base_ov
                    }
                };
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::new(5.0, SPACE_SM, 5.0, SPACE_XS + indent))
                    Flex::AlignItems(AlignItems::Stretch)
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Radius(Length::Number(row_radius))
                    Paint::Background(bg)
                    Interact::Cursor(CursorIcon::Pointer)
                    Layout::Overflow(Overflow::Hidden)
                }
                .with_overrides(cur_ov)
            };
            let id_rail: String = item_id.clone();
            let rail_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let is_active: bool = active_id.get() == id_rail;
                let (_, rail_col, _): (Color, Color, Color) =
                    Self::item_colors(live.get_palette(), is_active, false);
                style! {
                    Width::Size(Length::Number(ANCHOR_NAV_RAIL_WIDTH))
                    Height::Min(Length::Number(14.0))
                    Flex::AlignSelf(AlignSelf::Stretch)
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(rail_col)
                }
                .with_overrides(indicator_ov)
            };
            let id_txt: String = item_id;
            let lbl_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let is_active: bool = active_id.get() == id_txt;
                let (_, _, fg): (Color, Color, Color) =
                    Self::item_colors(live.get_palette(), is_active, false);
                style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(13.0))
                    Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Normal })
                    Text::Color(fg)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(label_ov)
            };
            let a11y_item: String = item_label.clone();
            let row_node: NodeId = view! {
                row {
                    bind_style: row_style
                    role: A11yRole::Link
                    a11y_label: a11y_item
                    on_click: on_pick
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    view {
                        bind_style: rail_style
                    }
                    text {
                        bind_style: lbl_style
                        { item_label }
                    }
                }
            };
            row_nodes.push(row_node);
        }
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geo: ThemeGeometry = live.get_geometry();
            let card_s: SurfaceColors = pal.surface(SurfaceRole::Card);
            let st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(card_s.get_bg())
                Paint::Border(Border::new(geo.get_border_width(), card_s.get_border()))
                Paint::Radius(Length::Number(geo.get_radius_lg()))
            };
            st.with_overrides(opt_style)
        };
        let heading_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::new(0.0, 0.0, SPACE_XS, 0.0))
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live.get_palette().get_muted_foreground())
            }
            .with_overrides(title_ov)
        };
        let a11y_nav: String = heading.clone();
        view! {
            column {
                bind_style: root_style
                role: A11yRole::Navigation
                a11y_label: a11y_nav
                text {
                    bind_style: heading_style
                    { heading }
                }
                ..row_nodes
            }
        }
    }
}

/// Pin-state builders and evaluator for `EuvAffix`.
impl EuvAffix {
    /// Binds a scroll offset signal observed to activate pinned elevation semantics.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source affix container.
    /// - `Signal<f32>` - Vertical scroll offset signal in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated affix container.
    #[must_use]
    pub fn scroll_offset(mut self, signal: Signal<f32>) -> Self {
        self.set_scroll_offset(Some(signal));
        self
    }

    /// Binds an output reactive signal synchronized with the container's current pinned state.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source affix container.
    /// - `Signal<bool>` - Reactive pinned flag signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated affix container.
    #[must_use]
    pub fn pinned(mut self, signal: Signal<bool>) -> Self {
        self.set_pinned(Some(signal));
        self
    }

    /// Sets the layer stacking z-index applied while pinned.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source affix container.
    /// - `i32` - Layer stacking z-index.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated affix container.
    #[must_use]
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.set_z_index(Some(z_index));
        self
    }

    /// Evaluates whether a container configured at `offset_top` should be pinned for `scroll_y`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Current vertical scroll offset in logical pixels.
    /// - `f32` - Pin threshold top offset in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when scrolled past `offset_top`.
    #[must_use]
    pub fn is_pinned(scroll_y: f32, offset_top: f32) -> bool {
        let safe_off: f32 = if offset_top.is_finite() {
            offset_top.max(0.0)
        } else {
            0.0
        };
        scroll_y.is_finite() && scroll_y > safe_off
    }
}

/// Component rendering implementation for [`EuvAffix`].
impl EuvAffix {
    /// Renders `EuvAffix` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Affix container descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted affix container root node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let opt_style: Option<Style> = self.get_parts().root_override(self.get_style());
        let offset_top: f32 = self.get_offset_top().max(0.0);
        let child_node: NodeId = self.get_child();
        let Self {
            scroll_offset,
            pinned,
            z_index,
            ..
        } = self;
        let z_val: i32 = z_index.unwrap_or(Z_INDEX_CHROME);
        let scroll_sig_opt: Option<Signal<f32>> = *scroll_offset;
        let pinned_sig: Signal<bool> = pinned.unwrap_or_else(|| Signal::new(false));
        let affix_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let geo: ThemeGeometry = live.get_geometry();
            let is_pin: bool = pinned_sig.get();
            let mut st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Layout::Position(Position::Relative)
                Layout::ZIndex(ZIndex::Layer(if is_pin { z_val } else { Z_INDEX_CONTENT }))
            };
            if is_pin {
                let card_s: SurfaceColors = live.get_palette().surface(SurfaceRole::Card);
                let _: &mut PaintStyle = st
                    .get_mut_paint()
                    .set_background(Some(card_s.get_bg()))
                    .set_border(Border::new(geo.get_border_width(), card_s.get_border()));
                let _: &mut LayoutStyle = st.get_mut_layout().set_top(Some(offset_top));
            }
            st.with_overrides(opt_style)
        };
        let root: NodeId = view! {
            column {
                bind_style: affix_style
                role: A11yRole::Region
                a11y_label: AFFIX_A11Y_LABEL.to_string()
                { child_node }
            }
        };
        if let Some(scroll_sig) = scroll_sig_opt {
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let next_pin: bool = Self::is_pinned(scroll_sig.get(), offset_top);
                    let _: bool = pinned_sig.set_if_changed(next_pin);
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(root, scope);
                },
                (),
            );
        }
        root
    }
}

/// Fluent configuration builders and theme-aware opacity helpers for `EuvWatermark`.
impl EuvWatermark {
    /// Sets the diagonal watermark slant angle in degrees.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source watermark overlay.
    /// - `f32` - Slant angle in degrees.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated watermark overlay.
    #[must_use]
    pub fn angle_deg(mut self, angle_deg: f32) -> Self {
        self.set_angle_deg(Some(angle_deg));
        self
    }

    /// Sets the normalized watermark opacity in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source watermark overlay.
    /// - `f32` - Opacity in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated watermark overlay.
    #[must_use]
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.set_opacity(Some(opacity));
        self
    }

    /// Sets the horizontal tile spacing in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source watermark overlay.
    /// - `f32` - Horizontal tile spacing in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated watermark overlay.
    #[must_use]
    pub fn spacing_x(mut self, spacing_x: f32) -> Self {
        self.set_spacing_x(Some(spacing_x));
        self
    }

    /// Sets the vertical tile spacing in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source watermark overlay.
    /// - `f32` - Vertical tile spacing in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated watermark overlay.
    #[must_use]
    pub fn spacing_y(mut self, spacing_y: f32) -> Self {
        self.set_spacing_y(Some(spacing_y));
        self
    }

    /// Sets the watermark font size in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source watermark overlay.
    /// - `f32` - Font size in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated watermark overlay.
    #[must_use]
    pub fn font_size(mut self, font_size: f32) -> Self {
        self.set_font_size(Some(font_size));
        self
    }

    /// Resolves a readable, non-intrusive 8-bit alpha channel for the watermark based on `opacity` and `ThemeMode`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized requested opacity in `[0.0, 1.0]`.
    /// - `ThemeMode` - Active Light or Dark appearance mode.
    ///
    /// # Returns
    ///
    /// - `u8` - Theme-calibrated watermark alpha channel in `[0, 255]`.
    #[must_use]
    pub fn resolved_alpha(opacity: f32, mode: ThemeMode) -> u8 {
        let clamped: f32 = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            WATERMARK_DEFAULT_OPACITY
        };
        let mode_gain: f32 = match mode {
            ThemeMode::Light => 1.0,
            ThemeMode::Dark => 0.85,
        };
        ((clamped * mode_gain) * 255.0).round().clamp(0.0, 255.0) as u8
    }
}

/// Component rendering implementation for [`EuvWatermark`].
impl EuvWatermark {
    /// Renders `EuvWatermark` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Watermark descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted non-interactive watermark canvas overlay node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Overlay),
            parts.root_override(self.get_style()),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let Self {
            text,
            angle_deg,
            opacity,
            spacing_x,
            spacing_y,
            font_size,
            ..
        } = self;
        let angle_deg: f32 = angle_deg.unwrap_or(WATERMARK_DEFAULT_ANGLE_DEG);
        let opacity_val: f32 = opacity.unwrap_or(WATERMARK_DEFAULT_OPACITY);
        let raw_sx: f32 = spacing_x.unwrap_or(WATERMARK_DEFAULT_SPACING_X);
        let step_x: f32 = if raw_sx.is_finite() {
            raw_sx.max(WATERMARK_MIN_SPACING_X)
        } else {
            WATERMARK_DEFAULT_SPACING_X
        };
        let raw_sy: f32 = spacing_y.unwrap_or(WATERMARK_DEFAULT_SPACING_Y);
        let step_y: f32 = if raw_sy.is_finite() {
            raw_sy.max(WATERMARK_MIN_SPACING_Y)
        } else {
            WATERMARK_DEFAULT_SPACING_Y
        };
        let raw_fs: f32 = font_size.unwrap_or(WATERMARK_DEFAULT_FONT_SIZE);
        let font_sz: f32 = if raw_fs.is_finite() {
            raw_fs.clamp(10.0, 48.0)
        } else {
            WATERMARK_DEFAULT_FONT_SIZE
        };
        let watermark_text: String = text.clone();
        let overlay_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let alpha: u8 = Self::resolved_alpha(opacity_val, live.get_mode());
            let tint: Color = live.get_palette().get_foreground().with_alpha(alpha);
            let st: Style = style! {
                Layout::Position(Position::Absolute)
                Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
                Interact::PointerEvents(PointerEvents::None)
                Text::Color(tint)
                Layout::Overflow(Overflow::Hidden)
            };
            st.with_overrides(opt_style)
        };
        let paint_watermark = move |bounds: Rect, display_list: &mut DisplayList| {
            if watermark_text.trim().is_empty()
                || bounds.get_width() <= 1.0
                || bounds.get_height() <= 1.0
            {
                return;
            }
            let live: ThemeTokens = live_tokens_untracked(base_tokens);
            let alpha: u8 = Self::resolved_alpha(opacity_val, live.get_mode());
            if alpha == 0 {
                return;
            }
            let ink: Color = live.get_palette().get_foreground().with_alpha(alpha);
            let guide_ink: Color = live
                .get_palette()
                .get_foreground()
                .with_alpha((alpha / 2).max(1));
            let rad: f32 = angle_deg.to_radians();
            let dir_x: f32 = rad.cos();
            let dir_y: f32 = rad.sin();
            let mut text_st: TextStyle = TextStyle::default();
            let _: &mut TextStyle = text_st
                .set_font_size(font_sz)
                .set_weight(FontWeight::SemiBold)
                .set_color(ink)
                .set_overflow(TextOverflow::Clip);
            EuvPartStyles::reapply_text_overrides(&mut text_st, text_ov);
            display_list.push(DrawCommand::PushClip(bounds));
            let cols: usize = ((bounds.get_width() / step_x).ceil() as usize).min(32) + 1;
            let rows: usize = ((bounds.get_height() / step_y).ceil() as usize).min(32) + 1;
            let tile_w: f32 = step_x * 0.9;
            let tile_h: f32 = font_sz * 1.6;
            for row_idx in 0..rows {
                let stagger: f32 = if row_idx % 2 == 1 { step_x * 0.5 } else { 0.0 };
                let py: f32 = bounds.get_y() + (row_idx as f32) * step_y + SPACE_MD;
                for col_idx in 0..cols {
                    let px: f32 = bounds.get_x() + (col_idx as f32) * step_x + stagger;
                    let slant_y: f32 = py + (col_idx as f32) * dir_y * 12.0;
                    let tick_len: f32 = 18.0;
                    display_list.push(DrawCommand::Line {
                        from: Point::new(px, slant_y + tile_h),
                        to: Point::new(px + dir_x * tick_len, slant_y + tile_h + dir_y * tick_len),
                        color: guide_ink,
                        width: 1.0,
                    });
                    display_list.push(DrawCommand::TextRun {
                        rect: Rect::new(px, slant_y, tile_w, tile_h),
                        text: watermark_text.clone(),
                        style: text_st,
                    });
                }
            }
            display_list.push(DrawCommand::PopClip);
        };
        view! {
            canvas {
                bind_style: overlay_style
                role: A11yRole::Image
                a11y_label: WATERMARK_A11Y_LABEL.to_string()
                painter: paint_watermark
            }
        }
    }
}
