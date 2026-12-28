use super::*;

/// Fluent slot and section builders for `EuvSceneStudio`.
impl EuvSceneStudio {
    /// Binds a controlled fullscreen signal forwarded to `EuvGameViewportFrame` when `wrap_viewport_frame` is enabled.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source scene studio descriptor.
    /// - `Signal<bool>` - Controlled fullscreen toggle signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated studio descriptor.
    #[must_use]
    pub fn fullscreen_sig(mut self, fullscreen_sig: Signal<bool>) -> Self {
        self.set_fullscreen_sig(Some(fullscreen_sig));
        self
    }

    /// Appends a child node to the extra sections rendered below the primary studio workspace.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source scene studio descriptor.
    /// - `NodeId` - Mounted extra section node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated studio descriptor.
    #[must_use]
    pub fn section(mut self, section: NodeId) -> Self {
        self.get_mut_extra_sections().push(section);
        self
    }

    /// Appends a toolbar item to the leading (left) slot of the studio `EuvToolbar`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source scene studio descriptor.
    /// - `NodeId` - Mounted toolbar item handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated studio descriptor.
    #[must_use]
    pub fn toolbar_left_item(mut self, item: NodeId) -> Self {
        self.get_mut_toolbar_left().push(item);
        self
    }

    /// Appends a toolbar item to the trailing (right) slot of the studio `EuvToolbar`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source scene studio descriptor.
    /// - `NodeId` - Mounted toolbar item handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated studio descriptor.
    #[must_use]
    pub fn toolbar_right_item(mut self, item: NodeId) -> Self {
        self.get_mut_toolbar_right().push(item);
        self
    }
}

/// Component rendering implementation for [`EuvSceneStudio`].
impl EuvSceneStudio {
    /// Renders `EuvSceneStudio` by declaratively composing `EuvPageScaffold`, `EuvToolbar`, optional `EuvGameViewportFrame`, `EuvPropertyInspector`, and `EuvDescriptions`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene studio descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted studio page scaffold root node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let parts: &EuvPartStyles = self.get_parts();
        let opt_style: Option<Style> = parts.root_override(self.get_style());
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let content_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let sidebar_ov: Option<Style> = parts.get(EuvUiPart::Sidebar);
        let viewport_node: NodeId = self.get_viewport();
        let wrap_frame: bool = self.get_wrap_viewport_frame();
        let min_stage_h: f32 = self.get_min_stage_height();
        let Self {
            title,
            subtitle,
            eyebrow,
            badge,
            fullscreen_sig,
            toolbar_left,
            toolbar_center,
            toolbar_right,
            inspector_title,
            inspector_groups,
            telemetry_title,
            telemetry_items,
            extra_sections,
            ..
        } = self;
        let has_toolbar: bool =
            !toolbar_left.is_empty() || !toolbar_center.is_empty() || !toolbar_right.is_empty();
        let toolbar_opt: Option<NodeId> = if has_toolbar {
            let mut tb: EuvToolbar = EuvToolbar::new(base_tokens).surface(true);
            for &item in toolbar_left.iter() {
                tb = tb.left_item(item);
            }
            for &item in toolbar_center.iter() {
                tb = tb.center_item(item);
            }
            for &item in toolbar_right.iter() {
                tb = tb.right_item(item);
            }
            let _: &mut EuvToolbar = tb.set_style(toolbar_ov);
            Some(tb.mount())
        } else {
            None
        };
        let stage_node: NodeId = if wrap_frame {
            let mut frame: EuvGameViewportFrame =
                EuvGameViewportFrame::new(viewport_node, base_tokens)
                    .min_height(min_stage_h)
                    .title(title.clone());
            if let Some(fs_sig) = *fullscreen_sig {
                frame = frame.fullscreen_sig(fs_sig);
            }
            frame.mount()
        } else {
            viewport_node
        };
        let has_inspector: bool = !inspector_groups.is_empty();
        let has_telemetry: bool = !telemetry_items.is_empty();
        let mut rail_children: Vec<NodeId> = Vec::new();
        if has_inspector {
            let insp_heading: String = if inspector_title.trim().is_empty() {
                SCENE_STUDIO_INSPECTOR_TITLE.to_string()
            } else {
                inspector_title.clone()
            };
            let insp_node: NodeId =
                EuvPropertyInspector::new(inspector_groups.clone(), base_tokens)
                    .title(insp_heading)
                    .mount();
            rail_children.push(insp_node);
        }
        if has_telemetry {
            let tel_heading: String = if telemetry_title.trim().is_empty() {
                SCENE_STUDIO_TELEMETRY_TITLE.to_string()
            } else {
                telemetry_title.clone()
            };
            let desc_node: NodeId = EuvDescriptions::new(telemetry_items.clone(), base_tokens)
                .title(tel_heading)
                .columns(1)
                .bordered(true)
                .mount();
            rail_children.push(desc_node);
        }
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let has_rail: bool = !rail_children.is_empty();
        let workspace_style = move || -> Style {
            let expanded: bool = matches!(bp_sig.get(), Breakpoint::Expanded);
            let base: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
                Flex::AlignItems(AlignItems::Start)
            };
            if expanded && has_rail {
                base.row()
            } else {
                base.column()
            }
        };
        let stage_col_style = move || -> Style {
            let expanded: bool = matches!(bp_sig.get(), Breakpoint::Expanded);
            let base: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_MD))
                Width::Min(Length::Number(0.0))
            };
            let resolved: Style = if expanded && has_rail {
                base.flex_grow(1.0).flex_shrink(1.0)
            } else {
                base.width(Length::Percent(100.0))
            };
            resolved.with_overrides(content_ov)
        };
        let rail_col_style = move || -> Style {
            let expanded: bool = matches!(bp_sig.get(), Breakpoint::Expanded);
            let base: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_MD))
                Flex::Shrink(FlexFactor::None)
                Width::Min(Length::Number(0.0))
            };
            let resolved: Style = if expanded {
                base.width(Length::Number(SCENE_STUDIO_RAIL_WIDTH))
            } else {
                base.width(Length::Percent(100.0))
            };
            resolved.with_overrides(sidebar_ov)
        };
        let workspace_node: NodeId = view! {
            view {
                bind_style: workspace_style
                role: A11yRole::Region
                a11y_label: SCENE_STUDIO_WORKSPACE_A11Y.to_string()
                column {
                    bind_style: stage_col_style
                    { stage_node }
                }
                if has_rail {
                    column {
                        bind_style: rail_col_style
                        ..rail_children
                    }
                }
            }
        };
        let mut scaffold: EuvPageScaffold = EuvPageScaffold::new(title.clone(), base_tokens)
            .subtitle(subtitle.clone())
            .eyebrow(eyebrow.clone())
            .badge(badge.clone())
            .style(opt_style)
            .parts(parts.clone());
        if let Some(tb_node) = toolbar_opt {
            scaffold = scaffold.child(tb_node);
        }
        scaffold = scaffold.child(workspace_node);
        for &sec in extra_sections.iter() {
            scaffold = scaffold.child(sec);
        }
        scaffold.mount()
    }
}
