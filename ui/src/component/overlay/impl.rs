use super::*;

/// Component rendering implementation for [`EuvModal`].
impl EuvModal {
    /// Renders `EuvModal` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let open: Signal<bool> = self.get_open();
        let body: NodeId = self.get_body();
        let Self {
            title,
            style,
            parts,
            ..
        } = self;
        let scrim_ov: Option<Style> = EuvPartStyles::combine_optional(
            EuvPartStyles::combine_optional(
                parts.get(EuvUiPart::Overlay),
                parts.get(EuvUiPart::Backdrop),
            ),
            parts.root_override(*style),
        );
        let dialog_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Panel),
            parts.get(EuvUiPart::Dialog),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let title_owned: String = title.clone();
        let init_open: bool = open.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe_pad: Edges = safe_area_edges(safe_sig.get_untracked());
        let mut dialog: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let portal_secondary_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(init_safe_pad)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(theme_palette.get_overlay())
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL))
            Layout::Display(if init_open { Display::Flex } else { Display::None })
        }
        .with_overrides(scrim_ov);
        let column_style: Style = style! {
            Width::Size(Length::Percent(92.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Number(460.0))
            Height::Max(Length::Percent(82.0))
            Space::Padding(Edges::all(SPACE_XL))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_xl()))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopEvent(Toggle::On)
        }
        .with_overrides(dialog_ov);
        let text_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::None)
            Text::Size(Length::Number(geometry.get_font_heading()))
            Text::Weight(FontWeight::Bold)
            Text::Overflow(TextOverflow::Wrap)
            Text::Color(card_s.get_fg())
        }
        .with_overrides(title_ov);
        let body_scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Scroll)
        }
        .with_overrides(body_ov);
        let body_manages_scroll: bool = ctx.get_scene().with_read(
            |tree: &SceneTree| {
                let Some(body_node) = tree.get_node(body) else {
                    return false;
                };
                let body_lay: LayoutStyle = body_node.style_ref().get_layout();
                if body_lay.get_flex_shrink() <= 0.0
                    || body_lay.get_min_height() != Length::Number(0.0)
                {
                    return false;
                }
                let mut stack: Vec<NodeId> = vec![body];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            return true;
                        }
                        for child in tree.children_iter(nid) {
                            stack.push(child);
                        }
                    }
                }
                false
            },
            false,
        );
        let backdrop: NodeId = view! {
            portal {
                style: portal_secondary_style
                column {
                    node_ref: dialog
                    style: column_style
                    role: A11yRole::Dialog
                    a11y_label: title_owned.clone()
                    a11y_modal: true
                    text {
                        node_ref: title_node
                        style: text_secondary_style
                        role: A11yRole::Heading
                        a11y_label: title_owned.clone()
                        a11y_heading_level: 2
                        { title_owned.clone() }
                    }
                    if body_manages_scroll {
                        { body }
                    } else {
                        scroll {
                            style: body_scroll_style
                            { body }
                        }
                    }
                }
            }
        };
        ctx.on_click(backdrop, move |ui_event: &Event| {
            if ui_event.get_target() == backdrop {
                let _: bool = open.set_if_changed(false);
            }
        });
        attach_floating_portal_close_keys(&mut ctx, open, &[backdrop, dialog]);
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let handle_safe: SceneHandle = handle.clone();
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(open, MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
            let _: Effect = Effect::new(move || {
                let next_pad: Edges = safe_area_edges(safe_sig.get());
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(backdrop)
                            && node.style_ref().get_layout().get_padding() != next_pad
                        {
                            let _: &mut LayoutStyle =
                                node.get_mut_style().get_mut_layout().set_padding(next_pad);
                            tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = bind_overlay_card_theme_effect(
                base_tokens,
                init_tok.key(),
                handle_theme,
                (Some(backdrop), dialog, Some(title_node), None),
                (scrim_ov, dialog_ov, title_ov, None),
                true,
            );
            bind_modal_open_effect(handle, open, backdrop, dialog, init_open)
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[backdrop, dialog, title_node]);
                }
                tree.attach_scope(backdrop, scope);
            },
            (),
        );
        backdrop
    }
}

/// Contrast-safe tone surface helpers for `EuvToast`.
impl EuvToast {
    /// Resolves paired `(bg, fg, border)` colors for `tone` with guaranteed readable foreground contrast.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `EuvTone` - Semantic notification tone.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Contrast-safe surface color triple.
    #[must_use]
    pub fn surface_colors(palette: ThemePalette, tone: EuvTone) -> SurfaceColors {
        palette.surface(tone_to_surface_role(tone))
    }

    /// Attaches an interactive click handler to this toast notification banner.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toast.
    /// - `CallbackFn` - Click callback invoked when the banner is clicked.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive clickable toast.
    #[must_use]
    pub fn on_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.set_on_click(Some(Rc::new(RefCell::new(handler))));
        self
    }
}

/// Component rendering implementation for [`EuvToast`].
impl EuvToast {
    /// Renders `EuvToast` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let tone: EuvTone = self.get_tone();
        let init_surface: SurfaceColors = Self::surface_colors(theme_palette, tone);
        let visible: Signal<bool> = self.get_visible();
        let Self {
            message,
            on_click,
            style,
            parts,
            ..
        } = self;
        let toast_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Panel),
            parts.root_override(*style),
        );
        let text_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Label),
            parts.get(EuvUiPart::Text),
        );
        let message_owned: String = message.clone();
        let click_handler: Option<EventHandler> = on_click.clone();
        let clickable: bool = click_handler.is_some();
        let init_vis: bool = visible.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let mut msg_node: NodeId = NodeId::default();
        let portal_pe: PointerEvents = if clickable && init_vis {
            PointerEvents::Auto
        } else {
            PointerEvents::None
        };
        let portal_cursor: CursorIcon = if clickable {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        };
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(92.0))
            Layout::Display(if init_vis { Display::Flex } else { Display::None })
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(None, Some(SPACE_LG + init_safe.get_right()), Some(SPACE_LG + init_safe.get_bottom()), None))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_LG))
            Paint::Background(init_surface.get_bg())
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(portal_pe)
            Interact::Cursor(portal_cursor)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_TOAST))
        }
        .with_overrides(toast_ov);
        let text_style: Style = style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Medium)
            Text::Overflow(TextOverflow::Wrap)
            Text::Color(init_surface.get_fg())
        }
        .with_overrides(text_ov);
        let toast_live: A11yLiveRegion = match tone {
            EuvTone::Destructive => A11yLiveRegion::Assertive,
            _ => A11yLiveRegion::Polite,
        };
        let toast: NodeId = view! {
            portal {
                style: portal_style
                role: A11yRole::Alert
                a11y_label: message_owned.clone()
                a11y_live_region: toast_live
                text {
                    node_ref: msg_node
                    style: text_style
                    { message_owned }
                }
            }
        };
        if let Some(handler) = click_handler {
            ctx.on_click(toast, move |ev: &Event| {
                if let Ok(mut cb) = handler.try_borrow_mut() {
                    cb(ev);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_safe: SceneHandle = handle.clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_vis: Rc<Cell<bool>> = Rc::new(Cell::new(init_vis));
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = bind_live_theme_effect(
                base_tokens,
                init_tok.key(),
                handle_theme,
                move |tree: &mut SceneTree, tok: ThemeTokens| {
                    let live_surface: SurfaceColors = Self::surface_colors(tok.get_palette(), tone);
                    if let Some(item_count) = tree.get_node_mut(toast) {
                        let _: &mut PaintStyle = item_count
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(live_surface.get_bg()))
                            .set_shadow(None);
                        EuvPartStyles::reapply_paint_overrides(
                            item_count.get_mut_style().get_mut_paint(),
                            toast_ov,
                        );
                        tree.mark_dirty(toast, DIRTY_PAINT);
                    }
                    if let Some(node_entry) = tree.get_node_mut(msg_node) {
                        let _: &mut TextStyle = node_entry
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(live_surface.get_fg());
                        EuvPartStyles::reapply_text_overrides(
                            node_entry.get_mut_style().get_mut_text(),
                            text_ov,
                        );
                        tree.mark_dirty(msg_node, DIRTY_PAINT);
                    }
                },
            );
            let _: Effect = Effect::new(move || {
                let safe: SafeAreaInsets = safe_sig.get();
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(normal_vec) = tree.get_node_mut(toast) {
                            normal_vec
                                .get_mut_style()
                                .get_mut_layout()
                                .set_right(Some(SPACE_LG + safe.get_right()))
                                .set_bottom(Some(SPACE_LG + safe.get_bottom()));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(toast, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_vis: bool = visible.get();
                let was_vis: bool = prev_vis.replace(is_vis);
                if is_vis == was_vis {
                    return;
                }
                if is_vis {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_shown: bool = !is_node_hidden(tree, toast);
                            let (op, tx, ty, scale_factor): (f32, f32, f32, f32) = if was_shown {
                                read_node_paint_state(tree, toast, (0.0, 0.0, 22.0, 0.92))
                            } else {
                                (0.0, 0.0, 22.0, 0.92)
                            };
                            tree.cancel_subtree_transitions(toast);
                            if let Some(total_len) = tree.get_node_mut(toast) {
                                let st: &mut Style = total_len.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                if clickable {
                                    st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
                                }
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(toast, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    toast,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 0.0),
                                    op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_scale(scale_factor, 1.0)
                                .set_easing(MOTION_EASE_ENTER)
                                .to_owned(),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            if is_node_hidden(tree, toast) {
                                return;
                            }
                            let (op, tx, ty, dpi_scale): (f32, f32, f32, f32) =
                                read_node_paint_state(tree, toast, (1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(toast);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    toast,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 18.0),
                                    op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_scale(dpi_scale, 0.94)
                                .set_easing(MOTION_EASE_EXIT)
                                .to_owned(),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[toast, msg_node]);
                }
                tree.attach_scope(toast, scope);
            },
            (),
        );
        toast
    }
}
