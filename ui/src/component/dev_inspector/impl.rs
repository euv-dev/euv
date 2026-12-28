use super::*;

/// Default 60 FPS nominal developer telemetry snapshot.
impl Default for EuvInspectorSnapshot {
    /// Creates a nominal 60 FPS baseline telemetry snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `EuvInspectorSnapshot`.
    fn default() -> Self {
        let mut snap: Self = Self::new(60.0, 16.6, 16.6, 0, 0, 0, 0);
        let _: &mut Self = snap.set_theme_label(DEV_INSPECTOR_DEFAULT_THEME_LABEL.to_string());
        snap
    }
}

/// Corner string conversion helpers for `EuvInspectorCorner`.
impl EuvInspectorCorner {
    /// Returns the canonical kebab-case corner identifier string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Corner enum reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Kebab-case corner identifier.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::TopLeft => DEV_INSPECTOR_CORNER_TOP_LEFT,
            Self::TopRight => DEV_INSPECTOR_CORNER_TOP_RIGHT,
            Self::BottomLeft => DEV_INSPECTOR_CORNER_BOTTOM_LEFT,
            Self::BottomRight => DEV_INSPECTOR_CORNER_BOTTOM_RIGHT,
            Self::Custom(_) => DEV_INSPECTOR_CORNER_CUSTOM,
        }
    }
}

/// Telemetry classification, concise formatting, and crisp high-contrast scene rendering for `EuvDevInspectorHud`.
impl EuvDevInspectorHud {
    /// Classifies `fps` into a concise semantic badge label and `EuvTone`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Measured frames per second.
    ///
    /// # Returns
    ///
    /// - `(&'static str, EuvTone)` - Badge label and tone pair.
    #[must_use]
    pub fn fps_badge_spec(fps: f32) -> (&'static str, EuvTone) {
        if fps >= DEV_INSPECTOR_FPS_HIGH {
            (DEV_INSPECTOR_STATUS_ULTRA, EuvTone::Success)
        } else if fps >= DEV_INSPECTOR_FPS_GOOD {
            (DEV_INSPECTOR_STATUS_SMOOTH, EuvTone::Primary)
        } else if fps >= DEV_INSPECTOR_FPS_WARN {
            (DEV_INSPECTOR_STATUS_FAIR, EuvTone::Warning)
        } else {
            (DEV_INSPECTOR_STATUS_SLOW, EuvTone::Destructive)
        }
    }

    /// Formats a compact one-line telemetry summary string for compact HUD mode and screen readers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspector HUD descriptor reference.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted single-line telemetry summary.
    #[must_use]
    pub fn summary_line(&self) -> String {
        let snap: &EuvInspectorSnapshot = self.get_snapshot();
        format!(
            "{:.0} {} | {:.1}ms (p95 {:.1}ms) | {} {} ({} {}) | {} KB",
            snap.get_fps(),
            DEV_INSPECTOR_LABEL_FPS,
            snap.get_frame_time_ms(),
            snap.get_p95_frame_ms(),
            snap.get_scene_nodes(),
            DEV_INSPECTOR_LABEL_NODES,
            snap.get_dirty_nodes(),
            DEV_INSPECTOR_LABEL_DIRTY,
            snap.get_memory_kb(),
        )
    }

    /// Mounts a single labeled tabular-monospace metric cell directly into `tree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active retained scene tree.
    /// - `&str` - Short uppercase/title metric caption.
    /// - `String` - Formatted metric value string.
    /// - `(ThemePalette, ThemeGeometry)` - Resolved theme palette and geometry pair.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted metric cell container node.
    fn mount_metric_cell(
        tree: &mut SceneTree,
        caption: &str,
        value: String,
        theme_pair: (ThemePalette, ThemeGeometry),
    ) -> NodeId {
        let (pal, geom): (ThemePalette, ThemeGeometry) = theme_pair;
        let muted_surface: SurfaceColors = pal.surface(SurfaceRole::Muted);
        let caption_size: f32 = (geom.get_font_body() - 3.0).max(10.0);
        let value_size: f32 = (geom.get_font_body() - 1.0).max(11.5);
        let cell_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(DEV_INSPECTOR_CELL_MIN_WIDTH_PX))
            Space::Padding(Edges::new(5.0, 8.0, 5.0, 8.0))
            Space::Gap(Length::Number(2.0))
            Paint::Background(muted_surface.get_bg())
            Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_sm()))
        };
        let cap_st: Style = style! {
            Text::Size(Length::Number(caption_size))
            Text::Weight(FontWeight::Medium)
            Text::Color(pal.get_muted_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let val_st: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(value_size))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(muted_surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let cell: NodeId = tree.create_view(cell_st);
        let cap_node: NodeId = tree.create_text(caption.to_string(), cap_st);
        let val_node: NodeId = tree.create_text(value, val_st);
        tree.append_child(cell, cap_node);
        tree.append_child(cell, val_node);
        cell
    }

    /// Renders `EuvDevInspectorHud` into the active `Context` with crisp high-contrast surfaces, zero backdrop blur, and full status accessibility semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspector HUD descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root HUD card node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let pal: ThemePalette = tokens.get_palette();
        let geom: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = pal.surface(SurfaceRole::Card);
        let snap: &EuvInspectorSnapshot = self.get_snapshot();
        let compact: bool = self.get_compact();
        let corner: EuvInspectorCorner = self.get_corner();
        let heading: String = if self.get_title().trim().is_empty() {
            DEV_INSPECTOR_DEFAULT_TITLE.to_string()
        } else {
            self.get_title().clone()
        };
        let theme_caption: String = if snap.get_theme_label().trim().is_empty() {
            DEV_INSPECTOR_DEFAULT_THEME_LABEL.to_string()
        } else {
            snap.get_theme_label().clone()
        };
        let (badge_label, badge_tone): (&'static str, EuvTone) =
            Self::fps_badge_spec(snap.get_fps());
        let summary_text: String = self.summary_line();
        let min_w: f32 = if compact {
            DEV_INSPECTOR_COMPACT_MIN_WIDTH_PX
        } else {
            DEV_INSPECTOR_MIN_WIDTH_PX
        };
        let mut root_st: Style = tokens.card_style();
        let _: &mut LayoutStyle = root_st
            .get_mut_layout()
            .set_min_width(Length::Number(min_w))
            .set_padding(Edges::new(10.0, 12.0, 10.0, 12.0))
            .set_row_gap(8.0)
            .set_column_gap(8.0)
            .set_flex_shrink(0.0);
        if let EuvInspectorCorner::Custom(anchor) = corner {
            let _: &mut LayoutStyle = root_st
                .get_mut_layout()
                .set_top(anchor.get_top())
                .set_right(anchor.get_right())
                .set_bottom(anchor.get_bottom())
                .set_left(anchor.get_left());
        }
        let parts: &EuvPartStyles = self.get_parts();
        root_st = parts.apply_root(root_st, self.get_style());
        let header_st: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(8.0))
            },
        );
        let title_st: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number((geom.get_font_body()).max(12.5)))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(card_surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            },
        );
        let compact_st: Style = parts.apply(
            EuvUiPart::Text,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number((geom.get_font_body() - 2.0).max(11.0)))
                Text::Color(pal.get_muted_foreground())
                Text::Overflow(TextOverflow::Ellipsis)
            },
        );
        let row_st: Style = parts.apply(
            EuvUiPart::Row,
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(6.0))
            },
        );
        let mut badge_desc: EuvBadge = EuvBadge::new(badge_label.to_string(), badge_tone, tokens);
        let _: &mut EuvBadge = badge_desc.set_style(parts.get(EuvUiPart::Badge));
        let status_badge: NodeId = badge_desc.mount();
        let a11y_label: String = format!("{heading}: {summary_text}");
        let a11y_hint: String = format!("{} ({})", theme_caption, corner.as_str());
        let fps_val: String = format!("{:.1}", snap.get_fps());
        let frame_val: String = format!("{:.2}ms", snap.get_frame_time_ms());
        let p95_val: String = format!("{:.2}ms", snap.get_p95_frame_ms());
        let nodes_val: String = format!("{}", snap.get_scene_nodes());
        let dirty_val: String = format!("{}", snap.get_dirty_nodes());
        let mem_val: String = format!("{} KB", snap.get_memory_kb());
        let plugins_val: String = format!("{}", snap.get_active_plugins());
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(root_st);
                let mut a11y: A11yProps = A11yProps::new(A11yRole::Status, a11y_label);
                let _: &mut A11yProps = a11y.set_hint(a11y_hint);
                if let Some(node) = tree.get_node_mut(root) {
                    let _: &mut SceneNode = node.set_a11y(Some(a11y));
                }
                let header: NodeId = tree.create_view(header_st);
                let title_node: NodeId = tree.create_text(heading, title_st);
                tree.append_child(header, title_node);
                tree.append_child(header, status_badge);
                tree.append_child(root, header);
                if compact {
                    let line_node: NodeId = tree.create_text(summary_text, compact_st);
                    tree.append_child(root, line_node);
                } else {
                    let top_metrics: NodeId = tree.create_view(row_st);
                    let c_fps: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_FPS,
                        fps_val,
                        (pal, geom),
                    );
                    let c_frame: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_FRAME,
                        frame_val,
                        (pal, geom),
                    );
                    let c_p95: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_P95,
                        p95_val,
                        (pal, geom),
                    );
                    let c_nodes: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_NODES,
                        nodes_val,
                        (pal, geom),
                    );
                    tree.append_child(top_metrics, c_fps);
                    tree.append_child(top_metrics, c_frame);
                    tree.append_child(top_metrics, c_p95);
                    tree.append_child(top_metrics, c_nodes);
                    tree.append_child(root, top_metrics);
                    let bottom_metrics: NodeId = tree.create_view(row_st);
                    let c_dirty: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_DIRTY,
                        dirty_val,
                        (pal, geom),
                    );
                    let c_mem: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_MEM,
                        mem_val,
                        (pal, geom),
                    );
                    let c_plugins: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_PLUGINS,
                        plugins_val,
                        (pal, geom),
                    );
                    let c_theme: NodeId = Self::mount_metric_cell(
                        tree,
                        DEV_INSPECTOR_LABEL_THEME,
                        theme_caption,
                        (pal, geom),
                    );
                    tree.append_child(bottom_metrics, c_dirty);
                    tree.append_child(bottom_metrics, c_mem);
                    tree.append_child(bottom_metrics, c_plugins);
                    tree.append_child(bottom_metrics, c_theme);
                    tree.append_child(root, bottom_metrics);
                }
                root
            },
            NodeId::default(),
        )
    }
}
