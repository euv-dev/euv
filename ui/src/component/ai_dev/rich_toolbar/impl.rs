use super::*;

/// Fluent builder helpers for `EuvRichTextToolbar`.
impl EuvRichTextToolbar {
    /// Binds a reactive signal enabling or disabling the Undo action button.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `Signal<bool>` - Undo availability signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn can_undo(mut self, enabled: Signal<bool>) -> Self {
        let _: &mut Self = self.set_can_undo(Some(enabled));
        self
    }

    /// Binds a reactive signal enabling or disabling the Redo action button.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `Signal<bool>` - Redo availability signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn can_redo(mut self, enabled: Signal<bool>) -> Self {
        let _: &mut Self = self.set_can_redo(Some(enabled));
        self
    }

    /// Registers a callback invoked whenever any formatting or history button is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source toolbar.
    /// - `CallbackFn` - Action callback receiving `RichFormatAction`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated toolbar.
    #[must_use]
    pub fn on_action<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(RichFormatAction) + 'static,
    {
        let _: &mut Self = self.set_on_action(Some(Rc::new(handler)));
        self
    }
}

/// Internal button-group rendering helper for `EuvRichTextToolbar`.
impl EuvRichTextToolbar {
    /// Mounts a single vertical hairline divider between toolbar button groups.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted hairline divider handle.
    fn mount_divider(tokens: ThemeTokens) -> NodeId {
        let pal: ThemePalette = tokens.get_palette();
        let geom: ThemeGeometry = tokens.get_geometry();
        let div_st: Style = style! {
            Width::Size(Length::Number(geom.get_border_width().max(1.0)))
            Height::Size(Length::Number(RTB_DIVIDER_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(pal.get_border())
        };
        view! {
            view {
                style: div_st
            }
        }
    }

    /// Mounts a single hover-invariant formatting action button with active-state highlight and accessibility metadata.
    ///
    /// # Arguments
    ///
    /// - `RichFormatAction` - Toolbar command variant.
    /// - `bool` - `true` when this formatting mode is currently active.
    /// - `bool` - `true` when the button is disabled.
    /// - `ThemeTokens` - Active theme tokens.
    /// - `Option<RichFormatCallback>` - Optional click action callback.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted action button node handle.
    fn mount_action_button(
        action: RichFormatAction,
        active: bool,
        disabled: bool,
        tokens: ThemeTokens,
        on_action: Option<RichFormatCallback>,
    ) -> NodeId {
        let ctx: Context = Context::current();
        let (lbl, a11y_lbl): (&'static str, &'static str) = rich_format_action_labels(action);
        let mut btn: EuvButton = EuvButton::new(lbl.to_string(), tokens)
            .small()
            .disabled(disabled);
        if !active {
            btn = btn.ghost();
        }
        let node: NodeId = btn
            .on_click(move |_: &Event| {
                if let Some(cb) = &on_action {
                    cb(action);
                }
            })
            .mount();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(scene_node) = tree.get_node_mut(node) {
                    let mut a11y: A11yProps =
                        A11yProps::new(A11yRole::Button, a11y_lbl.to_string());
                    let _: &mut A11yProps = a11y.set_disabled(disabled);
                    let _: &mut A11yProps = a11y.set_checked(Some(active));
                    let _: &mut SceneNode = scene_node.set_a11y(Some(a11y));
                }
            },
            (),
        );
        node
    }
}

/// Component rendering implementation for [`EuvRichTextToolbar`].
impl EuvRichTextToolbar {
    /// Renders `EuvRichTextToolbar` with grouped formatting controls, reactive active-format highlights, and 34-theme reactivity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Toolbar component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted toolbar container root handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let card_surf: SurfaceColors = init_pal.surface(SurfaceRole::Card);
        let active_sig: Signal<Vec<RichFormatAction>> = self.get_active_formats();
        let undo_sig: Option<Signal<bool>> = self.get_can_undo();
        let redo_sig: Option<Signal<bool>> = self.get_can_redo();
        let Self {
            style,
            parts,
            on_action,
            ..
        } = self;
        let root_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Toolbar),
            parts.root_override(*style),
        );
        let item_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Action),
            parts.get(EuvUiPart::Item),
        );
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let divider_ov: Option<Style> = parts.get(EuvUiPart::Divider);
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(card_surf.get_bg())
            Paint::Border(Border::new(init_geom.get_border_width(), card_surf.get_border()))
            Paint::Radius(Length::Number(init_geom.get_radius_md()))
        }
        .with_overrides(root_ov);
        let mut root_node: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            row {
                node_ref: root_node
                style: root_st
                role: A11yRole::Group
                a11y_label: RTB_A11Y_ROOT.to_string()
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let ctx_render: Context = ctx.clone();
        let cb_opt: Option<RichFormatCallback> = on_action.as_ref().map(Rc::clone);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let active_list: Vec<RichFormatAction> = active_sig.get();
                let allow_undo: bool = undo_sig.is_none_or(|sig: Signal<bool>| sig.get());
                let allow_redo: bool = redo_sig.is_none_or(|sig: Signal<bool>| sig.get());
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = tok.get_palette();
                let gm: ThemeGeometry = tok.get_geometry();
                let surf: SurfaceColors = pal.surface(SurfaceRole::Card);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(surf.get_bg()))
                                .set_border(Border::new(gm.get_border_width(), surf.get_border()));
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                root_ov,
                            );
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
                let inline_group: [RichFormatAction; 4] = [
                    RichFormatAction::Bold,
                    RichFormatAction::Italic,
                    RichFormatAction::Strike,
                    RichFormatAction::Code,
                ];
                let block_group: [RichFormatAction; 3] = [
                    RichFormatAction::Heading,
                    RichFormatAction::Quote,
                    RichFormatAction::List,
                ];
                let insert_group: [RichFormatAction; 2] =
                    [RichFormatAction::Link, RichFormatAction::Table];
                let (children, child_ovs): (Vec<NodeId>, Vec<(NodeId, Option<Style>)>) =
                    Context::with(ctx_render.clone(), || {
                        let mut out: Vec<NodeId> = Vec::with_capacity(14);
                        let mut ovs: Vec<(NodeId, Option<Style>)> = Vec::with_capacity(14);
                        for act in inline_group.into_iter() {
                            let is_act: bool = active_list.contains(&act);
                            let btn_id: NodeId = Self::mount_action_button(
                                act,
                                is_act,
                                false,
                                tok,
                                cb_opt.as_ref().map(Rc::clone),
                            );
                            out.push(btn_id);
                            ovs.push((
                                btn_id,
                                if is_act {
                                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                                } else {
                                    item_ov
                                },
                            ));
                        }
                        let div_a: NodeId = Self::mount_divider(tok);
                        out.push(div_a);
                        ovs.push((div_a, divider_ov));
                        for act in block_group.into_iter() {
                            let is_act: bool = active_list.contains(&act);
                            let btn_id: NodeId = Self::mount_action_button(
                                act,
                                is_act,
                                false,
                                tok,
                                cb_opt.as_ref().map(Rc::clone),
                            );
                            out.push(btn_id);
                            ovs.push((
                                btn_id,
                                if is_act {
                                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                                } else {
                                    item_ov
                                },
                            ));
                        }
                        let div_b: NodeId = Self::mount_divider(tok);
                        out.push(div_b);
                        ovs.push((div_b, divider_ov));
                        for act in insert_group.into_iter() {
                            let is_act: bool = active_list.contains(&act);
                            let btn_id: NodeId = Self::mount_action_button(
                                act,
                                is_act,
                                false,
                                tok,
                                cb_opt.as_ref().map(Rc::clone),
                            );
                            out.push(btn_id);
                            ovs.push((
                                btn_id,
                                if is_act {
                                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                                } else {
                                    item_ov
                                },
                            ));
                        }
                        let div_c: NodeId = Self::mount_divider(tok);
                        out.push(div_c);
                        ovs.push((div_c, divider_ov));
                        let undo_id: NodeId = Self::mount_action_button(
                            RichFormatAction::Undo,
                            false,
                            !allow_undo,
                            tok,
                            cb_opt.as_ref().map(Rc::clone),
                        );
                        out.push(undo_id);
                        ovs.push((undo_id, item_ov));
                        let redo_id: NodeId = Self::mount_action_button(
                            RichFormatAction::Redo,
                            false,
                            !allow_redo,
                            tok,
                            cb_opt.as_ref().map(Rc::clone),
                        );
                        out.push(redo_id);
                        ovs.push((redo_id, item_ov));
                        (out, ovs)
                    });
                handle.replace_children_safe(root_node, &children);
                if item_ov.is_some() || active_item_ov.is_some() || divider_ov.is_some() {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            for (cid, ov) in child_ovs {
                                EuvPartStyles::apply_override_to_tree_node(tree, cid, ov);
                            }
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node]);
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}

/// Static associated API wrappers on `EuvRichTextToolbar`.
impl EuvRichTextToolbar {
    /// Returns `(button_label, a11y_label)` for a `RichFormatAction`.
    ///
    /// # Arguments
    ///
    /// - `RichFormatAction` - Toolbar action variant.
    ///
    /// # Returns
    ///
    /// - `(&'static str, &'static str)` - Visible compact label and descriptive accessibility label.
    #[must_use]
    pub fn action_labels(action: RichFormatAction) -> (&'static str, &'static str) {
        rich_format_action_labels(action)
    }

    /// Applies a Markdown formatting action to `selection` (or inserts a clean template when empty).
    ///
    /// # Arguments
    ///
    /// - `&str` - Selected text snippet (may be empty).
    /// - `RichFormatAction` - Formatting transformation to apply.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted Markdown string.
    #[must_use]
    pub fn apply_markdown_format(selection: &str, action: RichFormatAction) -> String {
        apply_markdown_format(selection, action)
    }
}
