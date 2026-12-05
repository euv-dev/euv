use super::*;

/// Fluent builder helpers for `EuvDiffViewer`.
impl EuvDiffViewer {
    /// Sets the left/original header label.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source diff viewer.
    /// - `TextValue` - Original file or revision title.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn old_title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_old_title(title.into());
        self
    }

    /// Sets the right/modified header label.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source diff viewer.
    /// - `TextValue` - Modified file or revision title.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn new_title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_new_title(title.into());
        self
    }

    /// Sets the initial layout presentation mode (`Unified` or `SideBySide`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source diff viewer.
    /// - `DiffViewMode` - Presentation mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn mode(mut self, mode: DiffViewMode) -> Self {
        let _: &mut Self = self.set_mode(mode);
        self
    }

    /// Sets the number of unchanged context lines displayed around each changed hunk.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source diff viewer.
    /// - `usize` - Context line count.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn context_lines(mut self, count: usize) -> Self {
        let _: &mut Self = self.set_context_lines(count);
        self
    }

    /// Configures whether long unchanged context runs start collapsed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source diff viewer.
    /// - `bool` - `true` to collapse unchanged runs.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn collapse_unchanged(mut self, collapse: bool) -> Self {
        let _: &mut Self = self.set_collapse_unchanged(collapse);
        self
    }
}

/// Internal diff row mounting helpers on `EuvDiffViewer`.
impl EuvDiffViewer {
    /// Mounts one unified diff line with dual line number gutters and inline word-level highlight spans.
    ///
    /// # Arguments
    ///
    /// - `&DiffLine` - Line entry to render.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted unified diff row handle.
    fn mount_unified_row(line: &DiffLine, tokens: ThemeTokens) -> NodeId {
        let mut ctx: Context = current_context();
        let palette: ThemePalette = tokens.get_palette();
        let (row_bg, word_bg, fg_col, sign_col): (Color, Color, Color, Color) =
            diff_line_colors(line.get_kind(), palette);
        let old_str: String = line
            .get_old_line()
            .map(|num: usize| num.to_string())
            .unwrap_or_default();
        let new_str: String = line
            .get_new_line()
            .map(|num: usize| num.to_string())
            .unwrap_or_default();
        let sign: &'static str = match line.get_kind() {
            DiffLineKind::Added => "+",
            DiffLineKind::Removed => "-",
            DiffLineKind::Context => " ",
        };
        let row_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            Gap(SPACE_XS)
            Padding(Edges::symmetric(2.0, SPACE_SM))
            Background(row_bg)
        };
        let gutter_st: Style = style! {
            Width(Length::Px(DIFF_GUTTER_WIDTH))
            FlexShrink(0.0)
            FontFamily::Monospace
            FontSize(11.5)
            TextAlign::Right
            TextColor(palette.get_muted_foreground())
        };
        let sign_st: Style = style! {
            Width(Length::Px(14.0))
            FlexShrink(0.0)
            FontFamily::Monospace
            FontSize(12.0)
            FontWeight::Bold
            TextAlign::Center
            TextColor(sign_col)
        };
        let content_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
        };
        let mut spans_row: NodeId = NodeId::default();
        let row_node: NodeId = view! {
            row {
                style: row_st
                text {
                    style: gutter_st
                    { old_str }
                }
                text {
                    style: gutter_st
                    { new_str }
                }
                text {
                    style: sign_st
                    { sign.to_string() }
                }
                row {
                    node_ref: spans_row
                    style: content_st
                }
            }
        };
        let span_nodes: Vec<NodeId> = line
            .get_word_spans()
            .iter()
            .map(|sp: &DiffWordSpan| {
                let mut sp_st: Style = style! {
                    FontFamily::Monospace
                    FontSize(12.0)
                    TextColor(fg_col)
                };
                if sp.get_changed() {
                    let _: &mut PaintStyle = sp_st
                        .get_mut_paint()
                        .set_background(Some(word_bg))
                        .set_radius(CornerRadius::all(3.0));
                }
                view! {
                    text {
                        style: sp_st
                        { sp.get_text().clone() }
                    }
                }
            })
            .collect();
        if !span_nodes.is_empty() {
            ctx.append_many(spans_row, span_nodes.as_slice());
        }
        row_node
    }

    /// Mounts one half-pane cell inside a Side-by-Side diff row.
    ///
    /// # Arguments
    ///
    /// - `Option<&DiffLine>` - Optional line occupying this side (`None` renders a neutral blank filler).
    /// - `bool` - `true` for left (old) column, `false` for right (new) column.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted half-pane node handle.
    fn mount_side_cell(line_opt: Option<&DiffLine>, is_left: bool, tokens: ThemeTokens) -> NodeId {
        let mut ctx: Context = current_context();
        let palette: ThemePalette = tokens.get_palette();
        let Some(line) = line_opt else {
            let blank_st: Style = style! {
                FlexGrow(1.0)
                FlexShrink(1.0)
                FlexBasis(Length::Px(0.0))
                MinWidth(Length::Px(0.0))
                Padding(Edges::symmetric(2.0, SPACE_SM))
                Background(palette.get_muted())
            };
            return view! {
                row {
                    style: blank_st
                }
            };
        };
        let (row_bg, word_bg, fg_col, _): (Color, Color, Color, Color) =
            diff_line_colors(line.get_kind(), palette);
        let num_str: String = if is_left {
            line.get_old_line()
        } else {
            line.get_new_line()
        }
        .map(|num: usize| num.to_string())
        .unwrap_or_default();
        let cell_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            FlexBasis(Length::Px(0.0))
            MinWidth(Length::Px(0.0))
            FlexDirection::Row
            AlignItems::Center
            Gap(SPACE_XS)
            Padding(Edges::symmetric(2.0, SPACE_SM))
            Background(row_bg)
        };
        let num_st: Style = style! {
            Width(Length::Px(DIFF_GUTTER_WIDTH))
            FlexShrink(0.0)
            FontFamily::Monospace
            FontSize(11.5)
            TextAlign::Right
            TextColor(palette.get_muted_foreground())
        };
        let spans_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FlexDirection::Row
            FlexWrap::Wrap
            AlignItems::Center
        };
        let mut spans_host: NodeId = NodeId::default();
        let cell_node: NodeId = view! {
            row {
                style: cell_st
                text {
                    style: num_st
                    { num_str }
                }
                row {
                    node_ref: spans_host
                    style: spans_st
                }
            }
        };
        let span_nodes: Vec<NodeId> = line
            .get_word_spans()
            .iter()
            .map(|sp: &DiffWordSpan| {
                let mut sp_st: Style = style! {
                    FontFamily::Monospace
                    FontSize(12.0)
                    TextColor(fg_col)
                };
                if sp.get_changed() {
                    let _: &mut PaintStyle = sp_st
                        .get_mut_paint()
                        .set_background(Some(word_bg))
                        .set_radius(CornerRadius::all(3.0));
                }
                view! {
                    text {
                        style: sp_st
                        { sp.get_text().clone() }
                    }
                }
            })
            .collect();
        if !span_nodes.is_empty() {
            ctx.append_many(spans_host, span_nodes.as_slice());
        }
        cell_node
    }

    /// Mounts all lines of one visible hunk in either Unified or Side-by-Side layout.
    ///
    /// # Arguments
    ///
    /// - `&[DiffLine]` - Hunk line slice.
    /// - `DiffViewMode` - Active layout mode.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted row handles.
    fn mount_hunk_rows(lines: &[DiffLine], mode: DiffViewMode, tokens: ThemeTokens) -> Vec<NodeId> {
        if mode == DiffViewMode::Unified {
            return lines
                .iter()
                .map(|ln: &DiffLine| Self::mount_unified_row(ln, tokens))
                .collect();
        }
        let mut rows: Vec<NodeId> = Vec::new();
        let mut idx: usize = 0;
        let pair_row_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Stretch
            Gap(SPACE_XS)
        };
        while idx < lines.len() {
            if lines[idx].get_kind() == DiffLineKind::Context {
                let left_cell: NodeId = Self::mount_side_cell(Some(&lines[idx]), true, tokens);
                let right_cell: NodeId = Self::mount_side_cell(Some(&lines[idx]), false, tokens);
                rows.push(view! {
                    row {
                        style: pair_row_st
                        { left_cell }
                        { right_cell }
                    }
                });
                idx += 1;
                continue;
            }
            let rem_start: usize = idx;
            while idx < lines.len() && lines[idx].get_kind() == DiffLineKind::Removed {
                idx += 1;
            }
            let rem_end: usize = idx;
            let add_start: usize = idx;
            while idx < lines.len() && lines[idx].get_kind() == DiffLineKind::Added {
                idx += 1;
            }
            let add_end: usize = idx;
            let max_pair: usize = (rem_end - rem_start).max(add_end - add_start);
            let mut p_i: usize = 0;
            while p_i < max_pair {
                let left_opt: Option<&DiffLine> = if rem_start + p_i < rem_end {
                    Some(&lines[rem_start + p_i])
                } else {
                    None
                };
                let right_opt: Option<&DiffLine> = if add_start + p_i < add_end {
                    Some(&lines[add_start + p_i])
                } else {
                    None
                };
                let left_cell: NodeId = Self::mount_side_cell(left_opt, true, tokens);
                let right_cell: NodeId = Self::mount_side_cell(right_opt, false, tokens);
                rows.push(view! {
                    row {
                        style: pair_row_st
                        { left_cell }
                        { right_cell }
                    }
                });
                p_i += 1;
            }
        }
        rows
    }
}

/// Declarative `#[component]` implementation for `EuvDiffViewer`.
#[component]
/// Inherent implementation of [`EuvDiffViewer`].
impl EuvDiffViewer {
    /// Renders `EuvDiffViewer` with interactive Unified/Side-by-Side toggle, summary badges, collapsible unchanged blocks, and reactive 34-theme updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Diff viewer component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted diff viewer root handle.
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let card_surf: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let context_lines: usize = self.get_context_lines();
        let collapse_unchanged: bool = self.get_collapse_unchanged();
        let init_mode: DiffViewMode = self.get_mode();
        let Self {
            old_text,
            new_text,
            old_title,
            new_title,
            style,
            ..
        } = self;
        let left_title: String = if old_title.is_empty() {
            DIFF_DEFAULT_OLD_TITLE.to_string()
        } else {
            old_title.clone()
        };
        let right_title: String = if new_title.is_empty() {
            DIFF_DEFAULT_NEW_TITLE.to_string()
        } else {
            new_title.clone()
        };
        let header_title: String = format!("{left_title} -> {right_title}");
        let lines: Vec<DiffLine> = compute_line_diff(old_text.as_str(), new_text.as_str());
        let summary: DiffSummary = summarize_diff(lines.as_slice());
        let hunks: Rc<Vec<DiffHunk>> = Rc::new(if collapse_unchanged {
            group_diff_hunks(lines.as_slice(), context_lines)
        } else {
            vec![DiffHunk::new(
                1,
                old_text.lines().count(),
                1,
                new_text.lines().count(),
                lines,
                0,
            )]
        });
        let mode_sig: Signal<DiffViewMode> = Signal::new(init_mode);
        let expanded_hunks_sig: Signal<Vec<usize>> = Signal::new(Vec::new());
        let root_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(SPACE_SM)
            Padding(Edges::all(SPACE_MD))
            Background(card_surf.get_bg())
            Border::new(init_geom.get_border_width(), card_surf.get_border())
            Radius(init_geom.get_radius_lg())
        }
        .with_overrides(*style);
        let header_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Stretch
            JustifyContent::SpaceBetween
            FlexWrap::Wrap
            Gap(SPACE_SM)
        };
        let title_group_st: Style = style! {
            FlexDirection::Row
            AlignItems::Stretch
            Gap(SPACE_SM)
        };
        let accent_bar_st: Style = style! {
            Width(Length::Px(DIFF_ACCENT_BAR_WIDTH))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(init_palette.get_primary())
            Radius(RADIUS_PILL)
        };
        let title_txt_st: Style = style! {
            AlignSelf::Center
            FontSize(14.0)
            FontWeight::SemiBold
            TextColor(card_surf.get_fg())
        };
        let controls_st: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            FlexWrap::Wrap
            Gap(SPACE_XS)
        };
        let body_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Column
            Gap(2.0)
            Overflow::Scroll
        };
        let added_badge: NodeId = EuvBadge::new(
            format!("+{}", summary.get_added()),
            EuvTone::Success,
            base_tokens,
        )
        .mount();
        let removed_badge: NodeId = EuvBadge::new(
            format!("-{}", summary.get_removed()),
            EuvTone::Destructive,
            base_tokens,
        )
        .mount();
        let mut root_node: NodeId = NodeId::default();
        let mut mode_host: NodeId = NodeId::default();
        let mut body_host: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Region
                a11y_label: DIFF_A11Y_ROOT.to_string()
                row {
                    style: header_st
                    row {
                        style: title_group_st
                        view {
                            style: accent_bar_st
                        }
                        text {
                            style: title_txt_st
                            { header_title }
                        }
                    }
                    row {
                        style: controls_st
                        { added_badge }
                        { removed_badge }
                        row {
                            node_ref: mode_host
                            style: controls_st
                        }
                    }
                }
                column {
                    node_ref: body_host
                    style: body_st
                }
            }
        };
        let handle_body: SceneHandle = ctx.get_scene().clone();
        let handle_mode: SceneHandle = ctx.get_scene().clone();
        let ctx_render: Context = ctx.clone();
        let ctx_mode: Context = ctx.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let cur_mode: DiffViewMode = mode_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let btns: Vec<NodeId> = with_context(ctx_mode.clone(), || {
                    let unified_btn: NodeId = if cur_mode == DiffViewMode::Unified {
                        EuvButton::new(DIFF_BTN_UNIFIED.to_string(), tok)
                            .small()
                            .on_click(move |_: &UiEvent| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::Unified);
                            })
                            .mount()
                    } else {
                        EuvButton::new(DIFF_BTN_UNIFIED.to_string(), tok)
                            .outline()
                            .small()
                            .on_click(move |_: &UiEvent| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::Unified);
                            })
                            .mount()
                    };
                    let sbs_btn: NodeId = if cur_mode == DiffViewMode::SideBySide {
                        EuvButton::new(DIFF_BTN_SIDE_BY_SIDE.to_string(), tok)
                            .small()
                            .on_click(move |_: &UiEvent| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::SideBySide);
                            })
                            .mount()
                    } else {
                        EuvButton::new(DIFF_BTN_SIDE_BY_SIDE.to_string(), tok)
                            .outline()
                            .small()
                            .on_click(move |_: &UiEvent| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::SideBySide);
                            })
                            .mount()
                    };
                    vec![unified_btn, sbs_btn]
                });
                handle_mode.replace_children_safe(mode_host, btns);
            });
            Effect::new(move || {
                let cur_mode: DiffViewMode = mode_sig.get();
                let expanded_list: Vec<usize> = expanded_hunks_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = tok.get_palette();
                let gm: ThemeGeometry = tok.get_geometry();
                let surf: SurfaceColors = pal.surface(SurfaceRole::Card);
                handle_body.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(surf.get_bg()))
                                .set_border(Border::new(gm.get_border_width(), surf.get_border()));
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
                let rows: Vec<NodeId> = with_context(ctx_render.clone(), || {
                    if hunks.is_empty() {
                        let empty_st: Style = style! {
                            FontSize(12.5)
                            TextColor(pal.get_muted_foreground())
                            Padding(Edges::all(SPACE_SM))
                        };
                        return vec![view! {
                            text {
                                style: empty_st
                                { DIFF_EMPTY_IDENTICAL.to_string() }
                            }
                        }];
                    }
                    let mut built: Vec<NodeId> = Vec::new();
                    for (h_idx, hunk) in hunks.iter().enumerate() {
                        let is_collapsed: bool =
                            hunk.get_collapsed_unchanged() > 0 && !expanded_list.contains(&h_idx);
                        if is_collapsed {
                            let count: usize = hunk.get_collapsed_unchanged();
                            let btn_lbl: String = format!("Expand {count} unchanged lines");
                            let collapse_row_st: Style = style! {
                                Width(Length::Percent(100.0))
                                FlexDirection::Row
                                JustifyContent::Center
                                Padding(Edges::symmetric(SPACE_XS, 0.0))
                                Background(pal.get_muted())
                                Radius(gm.get_radius_sm())
                            };
                            let expand_btn: NodeId = EuvButton::new(btn_lbl, tok)
                                .ghost()
                                .small()
                                .on_click(move |_: &UiEvent| {
                                    let mut next: Vec<usize> = expanded_hunks_sig.get_untracked();
                                    if !next.contains(&h_idx) {
                                        next.push(h_idx);
                                        let _: bool = expanded_hunks_sig.set(next);
                                    }
                                })
                                .mount();
                            built.push(view! {
                                row {
                                    style: collapse_row_st
                                    { expand_btn }
                                }
                            });
                        } else {
                            let hunk_rows: Vec<NodeId> =
                                Self::mount_hunk_rows(hunk.get_lines().as_slice(), cur_mode, tok);
                            built.extend(hunk_rows);
                        }
                    }
                    built
                });
                handle_body.replace_children_safe(body_host, rows);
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
