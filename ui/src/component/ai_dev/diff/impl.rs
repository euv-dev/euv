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
    /// Mounts syntax-highlighted inline code spans combining `CodeThemePalette` Eva colors with VS Code word-diff highlights.
    ///
    /// # Arguments
    ///
    /// - `&DiffLine` - Line entry containing text and inline word diff spans.
    /// - `CodeLang` - Pre-resolved code tokenizer language.
    /// - `(CodeThemePalette, ThemePalette)` - Resolved Eva code palette and active theme palette.
    /// - `(Color, Color)` - `(row_bg, word_bg)` surfaces for WCAG AA readability guards.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted monospace syntax-colored inline span nodes.
    fn mount_code_spans(
        line: &DiffLine,
        code_lang: CodeLang,
        palettes: (CodeThemePalette, ThemePalette),
        surfaces: (Color, Color),
    ) -> Vec<NodeId> {
        let (eva, palette): (CodeThemePalette, ThemePalette) = palettes;
        let (row_bg, word_bg): (Color, Color) = surfaces;
        let segments: Vec<(String, CodeTokenKind, bool)> = intersect_diff_syntax_and_words(
            line.get_text().as_str(),
            line.get_word_spans().as_slice(),
            code_lang,
        );
        if segments.is_empty() {
            let empty_st: Style = style! {
                FlexShrink(0.0)
                FontFamily::Monospace
                FontSize(CODE_FONT_SIZE)
                LineHeight(DIFF_CODE_LINE_HEIGHT)
                TextColor(eva.get_foreground())
                TextOverflow::Clip
                TextSelectMode::SelectAndCopy
            };
            return vec![view! {
                text {
                    style: empty_st
                    { " ".to_string() }
                }
            }];
        }
        segments
            .into_iter()
            .map(
                |(seg_text, tok_kind, changed): (String, CodeTokenKind, bool)| {
                    let rendered_text: String = if seg_text.contains('\t') {
                        seg_text.replace('\t', DIFF_TAB_SPACES)
                    } else {
                        seg_text
                    };
                    let (raw_fg, tok_weight): (Color, FontWeight) = eva.token_style(tok_kind);
                    let eff_bg: Color = if changed { word_bg } else { row_bg };
                    let safe_fg: Color = if contrast_ratio(raw_fg, eff_bg) >= CONTRAST_MIN_TEXT {
                        raw_fg
                    } else {
                        palette.readable_foreground_with(raw_fg, eff_bg)
                    };
                    let mut sp_st: Style = style! {
                        FlexShrink(0.0)
                        FontFamily::Monospace
                        FontSize(CODE_FONT_SIZE)
                        LineHeight(DIFF_CODE_LINE_HEIGHT)
                        tok_weight
                        TextColor(safe_fg)
                        TextOverflow::Clip
                        TextSelectMode::SelectAndCopy
                    };
                    if tok_kind == CodeTokenKind::Comment {
                        let _: &mut TextStyle = sp_st.get_mut_text().set_italic(true);
                    }
                    if changed {
                        let _: &mut PaintStyle = sp_st
                            .get_mut_paint()
                            .set_background(Some(word_bg))
                            .set_radius(CornerRadius::all(2.0));
                    }
                    view! {
                        text {
                            style: sp_st
                            { rendered_text }
                        }
                    }
                },
            )
            .collect()
    }

    /// Mounts one VS Code-styled unified diff line with gutter accent bar, dual line numbers, vertical divider, `+/-` sign column, and syntax-highlighted word diff spans.
    ///
    /// # Arguments
    ///
    /// - `&DiffLine` - Line entry to render.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted unified diff row handle.
    fn mount_unified_row(line: &DiffLine, code_lang: CodeLang, tokens: ThemeTokens) -> NodeId {
        let mut ctx: Context = current_context();
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let (row_bg, gutter_bg, word_bg, sign_col, bar_col): (Color, Color, Color, Color, Color) =
            diff_vscode_line_colors(line.get_kind(), eva, palette);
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
            MinHeight(Length::Px(DIFF_LINE_HEIGHT))
            FlexDirection::Row
            AlignItems::Stretch
            Background(row_bg)
            Overflow::Hidden
        };
        let bar_st: Style = style! {
            Width(Length::Px(DIFF_GUTTER_ACCENT_WIDTH))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(bar_col)
        };
        let gutter_wrap_st: Style = style! {
            FlexDirection::Row
            AlignItems::Center
            FlexShrink(0.0)
            Padding(Edges::symmetric(0.0, SPACE_XS))
            Gap(SPACE_XS)
            Background(gutter_bg)
            TextSelectMode::None
        };
        let gutter_fg: Color =
            if contrast_ratio(eva.get_line_number(), gutter_bg) >= CONTRAST_MIN_TEXT {
                eva.get_line_number()
            } else {
                palette.readable_foreground_with(eva.get_line_number(), gutter_bg)
            };
        let safe_sign_fg: Color = if contrast_ratio(sign_col, row_bg) >= CONTRAST_MIN_TEXT {
            sign_col
        } else {
            palette.readable_foreground_with(sign_col, row_bg)
        };
        let gutter_st: Style = style! {
            Width(Length::Px(DIFF_GUTTER_WIDTH))
            FlexShrink(0.0)
            AlignSelf::Center
            FontFamily::Monospace
            FontSize(11.5)
            LineHeight(DIFF_CODE_LINE_HEIGHT)
            TextAlign::Right
            TextColor(gutter_fg)
            TextOverflow::Clip
            TextSelectMode::None
        };
        let divider_st: Style = style! {
            Width(Length::Px(1.0))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(eva.get_border())
        };
        let sign_st: Style = style! {
            Width(Length::Px(DIFF_SIGN_WIDTH))
            FlexShrink(0.0)
            AlignSelf::Center
            FontFamily::Monospace
            FontSize(CODE_FONT_SIZE)
            LineHeight(DIFF_CODE_LINE_HEIGHT)
            FontWeight::Bold
            TextAlign::Center
            TextColor(safe_sign_fg)
            TextOverflow::Clip
            TextSelectMode::None
        };
        let content_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FlexDirection::Row
            FlexWrap::NoWrap
            AlignItems::Center
            Padding(Edges::new(0.0, SPACE_SM, 0.0, 2.0))
            Overflow::Scroll
        };
        let mut spans_row: NodeId = NodeId::default();
        let row_node: NodeId = view! {
            row {
                style: row_st
                view {
                    style: bar_st
                }
                row {
                    style: gutter_wrap_st
                    text {
                        style: gutter_st
                        { old_str }
                    }
                    text {
                        style: gutter_st
                        { new_str }
                    }
                }
                view {
                    style: divider_st
                }
                text {
                    style: sign_st
                    { sign.to_string() }
                }
                scroll {
                    node_ref: spans_row
                    style: content_st
                }
            }
        };
        let span_nodes: Vec<NodeId> =
            Self::mount_code_spans(line, code_lang, (eva, palette), (row_bg, word_bg));
        if !span_nodes.is_empty() {
            ctx.append_many(spans_row, span_nodes.as_slice());
        }
        row_node
    }

    /// Mounts one VS Code-styled half-pane cell inside a Side-by-Side diff row.
    ///
    /// # Arguments
    ///
    /// - `Option<&DiffLine>` - Optional line occupying this side (`None` renders a VS Code muted blank filler).
    /// - `bool` - `true` for left (old) column, `false` for right (new) column.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted half-pane node handle.
    fn mount_side_cell(
        line_opt: Option<&DiffLine>,
        is_left: bool,
        code_lang: CodeLang,
        tokens: ThemeTokens,
    ) -> NodeId {
        let mut ctx: Context = current_context();
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Some(line) = line_opt else {
            let blank_bg: Color = blend_over(
                eva.get_border().with_alpha(DIFF_BLANK_TINT_ALPHA),
                eva.get_header_bg(),
            );
            let blank_st: Style = style! {
                FlexGrow(1.0)
                FlexShrink(1.0)
                FlexBasis(Length::Px(0.0))
                MinWidth(Length::Px(0.0))
                MinHeight(Length::Px(DIFF_LINE_HEIGHT))
                FlexDirection::Row
                AlignItems::Stretch
                Background(blank_bg)
                Overflow::Hidden
            };
            let blank_bar_st: Style = style! {
                Width(Length::Px(DIFF_GUTTER_ACCENT_WIDTH))
                AlignSelf::Stretch
                FlexShrink(0.0)
                Background(COLOR_TRANSPARENT)
            };
            let blank_gutter_st: Style = style! {
                Width(Length::Px(DIFF_GUTTER_WIDTH + SPACE_XS * 2.0))
                AlignSelf::Stretch
                FlexShrink(0.0)
                Background(eva.get_header_bg())
            };
            let blank_div_st: Style = style! {
                Width(Length::Px(1.0))
                AlignSelf::Stretch
                FlexShrink(0.0)
                Background(eva.get_border())
            };
            return view! {
                row {
                    style: blank_st
                    view {
                        style: blank_bar_st
                    }
                    view {
                        style: blank_gutter_st
                    }
                    view {
                        style: blank_div_st
                    }
                }
            };
        };
        let (row_bg, gutter_bg, word_bg, sign_col, bar_col): (Color, Color, Color, Color, Color) =
            diff_vscode_line_colors(line.get_kind(), eva, palette);
        let num_str: String = if is_left {
            line.get_old_line()
        } else {
            line.get_new_line()
        }
        .map(|num: usize| num.to_string())
        .unwrap_or_default();
        let sign: &'static str = match line.get_kind() {
            DiffLineKind::Added => "+",
            DiffLineKind::Removed => "-",
            DiffLineKind::Context => " ",
        };
        let cell_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            FlexBasis(Length::Px(0.0))
            MinWidth(Length::Px(0.0))
            MinHeight(Length::Px(DIFF_LINE_HEIGHT))
            FlexDirection::Row
            AlignItems::Stretch
            Background(row_bg)
            Overflow::Hidden
        };
        let bar_st: Style = style! {
            Width(Length::Px(DIFF_GUTTER_ACCENT_WIDTH))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(bar_col)
        };
        let num_wrap_st: Style = style! {
            Width(Length::Px(DIFF_GUTTER_WIDTH + SPACE_XS * 2.0))
            FlexShrink(0.0)
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::End
            Padding(Edges::symmetric(0.0, SPACE_XS))
            Background(gutter_bg)
            TextSelectMode::None
        };
        let side_gutter_fg: Color =
            if contrast_ratio(eva.get_line_number(), gutter_bg) >= CONTRAST_MIN_TEXT {
                eva.get_line_number()
            } else {
                palette.readable_foreground_with(eva.get_line_number(), gutter_bg)
            };
        let side_sign_fg: Color = if contrast_ratio(sign_col, row_bg) >= CONTRAST_MIN_TEXT {
            sign_col
        } else {
            palette.readable_foreground_with(sign_col, row_bg)
        };
        let num_st: Style = style! {
            AlignSelf::Center
            FontFamily::Monospace
            FontSize(11.5)
            LineHeight(DIFF_CODE_LINE_HEIGHT)
            TextAlign::Right
            TextColor(side_gutter_fg)
            TextOverflow::Clip
            TextSelectMode::None
        };
        let div_st: Style = style! {
            Width(Length::Px(1.0))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(eva.get_border())
        };
        let sign_st: Style = style! {
            Width(Length::Px(DIFF_SIGN_WIDTH))
            FlexShrink(0.0)
            AlignSelf::Center
            FontFamily::Monospace
            FontSize(CODE_FONT_SIZE)
            LineHeight(DIFF_CODE_LINE_HEIGHT)
            FontWeight::Bold
            TextAlign::Center
            TextColor(side_sign_fg)
            TextOverflow::Clip
            TextSelectMode::None
        };
        let spans_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FlexDirection::Row
            FlexWrap::NoWrap
            AlignItems::Center
            Padding(Edges::new(0.0, SPACE_SM, 0.0, 2.0))
            Overflow::Scroll
        };
        let mut spans_host: NodeId = NodeId::default();
        let cell_node: NodeId = view! {
            row {
                style: cell_st
                view {
                    style: bar_st
                }
                row {
                    style: num_wrap_st
                    text {
                        style: num_st
                        { num_str }
                    }
                }
                view {
                    style: div_st
                }
                text {
                    style: sign_st
                    { sign.to_string() }
                }
                scroll {
                    node_ref: spans_host
                    style: spans_st
                }
            }
        };
        let span_nodes: Vec<NodeId> =
            Self::mount_code_spans(line, code_lang, (eva, palette), (row_bg, word_bg));
        if !span_nodes.is_empty() {
            ctx.append_many(spans_host, span_nodes.as_slice());
        }
        cell_node
    }

    /// Mounts all lines of one visible hunk in either Unified or Side-by-Side VS Code layout.
    ///
    /// # Arguments
    ///
    /// - `&[DiffLine]` - Hunk line slice.
    /// - `DiffViewMode` - Active layout mode.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted row handles.
    fn mount_hunk_rows(
        lines: &[DiffLine],
        mode: DiffViewMode,
        code_lang: CodeLang,
        tokens: ThemeTokens,
    ) -> Vec<NodeId> {
        if mode == DiffViewMode::Unified {
            return lines
                .iter()
                .map(|ln: &DiffLine| Self::mount_unified_row(ln, code_lang, tokens))
                .collect();
        }
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let mut rows: Vec<NodeId> = Vec::new();
        let mut idx: usize = 0;
        let pair_row_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Stretch
            Gap(0.0)
        };
        let split_div_st: Style = style! {
            Width(Length::Px(1.0))
            AlignSelf::Stretch
            FlexShrink(0.0)
            Background(eva.get_border())
        };
        while idx < lines.len() {
            if lines[idx].get_kind() == DiffLineKind::Context {
                let left_cell: NodeId =
                    Self::mount_side_cell(Some(&lines[idx]), true, code_lang, tokens);
                let right_cell: NodeId =
                    Self::mount_side_cell(Some(&lines[idx]), false, code_lang, tokens);
                rows.push(view! {
                    row {
                        style: pair_row_st
                        { left_cell }
                        view {
                            style: split_div_st
                        }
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
            let mut pair_index: usize = 0;
            while pair_index < max_pair {
                let left_opt: Option<&DiffLine> = if rem_start + pair_index < rem_end {
                    Some(&lines[rem_start + pair_index])
                } else {
                    None
                };
                let right_opt: Option<&DiffLine> = if add_start + pair_index < add_end {
                    Some(&lines[add_start + pair_index])
                } else {
                    None
                };
                let left_cell: NodeId = Self::mount_side_cell(left_opt, true, code_lang, tokens);
                let right_cell: NodeId = Self::mount_side_cell(right_opt, false, code_lang, tokens);
                rows.push(view! {
                    row {
                        style: pair_row_st
                        { left_cell }
                        view {
                            style: split_div_st
                        }
                        { right_cell }
                    }
                });
                pair_index += 1;
            }
        }
        rows
    }
}

/// Declarative `#[component]` implementation for `EuvDiffViewer`.
#[component]
/// Inherent implementation of [`EuvDiffViewer`].
impl EuvDiffViewer {
    /// Renders `EuvDiffViewer` using `EuvCodeBlock`'s VS Code `Eva Light Bold` / `Eva Dark Bold` chrome, syntax highlighting, Unified/Side-by-Side diff layout, inline word highlights, and collapsible unchanged blocks.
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
        let init_pal: ThemePalette = init_tok.get_palette();
        let init_geom: ThemeGeometry = init_tok.get_geometry();
        let init_eva: CodeThemePalette = CodeThemePalette::resolve(init_tok.get_mode());
        let init_header_surface: SurfaceColors = resolve_toolbar_header_surface(init_pal);
        let init_action_surface: SurfaceColors =
            resolve_toolbar_action_surface(init_pal, false, false);
        let border_width: f32 = init_geom.get_border_width().max(1.0);
        let outer_rad: f32 = init_geom.get_radius_md().max(0.0);
        let inner_rad: f32 = concentric_radius(outer_rad, border_width);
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
        let sample_src: &str = if new_text.is_empty() {
            old_text.as_str()
        } else {
            new_text.as_str()
        };
        let (lang_badge_lbl, code_lang): (String, CodeLang) =
            resolve_diff_code_lang(left_title.as_str(), right_title.as_str(), sample_src);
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
            Gap(0.0)
            Padding(Edges::all(0.0))
            Background(init_eva.get_background())
            Border::new(border_width, init_pal.get_border())
            Radius(outer_rad)
            Overflow::Hidden
        }
        .with_overrides(*style);
        let mut header_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexDirection::Row
            AlignItems::Center
            JustifyContent::SpaceBetween
            FlexWrap::Wrap
            Gap(SPACE_SM)
            Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Background(init_header_surface.get_bg())
            Overflow::Hidden
            TextSelectMode::None
        };
        let _: &mut PaintStyle = header_st
            .get_mut_paint()
            .set_radius(CornerRadius::new(inner_rad, inner_rad, 0.0, 0.0));
        let title_group_st: Style = style! {
            FlexDirection::Row
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            AlignItems::Center
            Gap(SPACE_SM)
            Overflow::Hidden
        };
        let dots_st: Style = style! {
            FlexDirection::Row
            FlexShrink(0.0)
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let dot_red_style: Style = style! {
            Width(Length::Px(9.0))
            Height(Length::Px(9.0))
            Radius(RADIUS_PILL)
            Background(Color::hex(CODE_DOT_RED))
        };
        let dot_yellow_style: Style = style! {
            Width(Length::Px(9.0))
            Height(Length::Px(9.0))
            Radius(RADIUS_PILL)
            Background(Color::hex(CODE_DOT_YELLOW))
        };
        let dot_green_style: Style = style! {
            Width(Length::Px(9.0))
            Height(Length::Px(9.0))
            Radius(RADIUS_PILL)
            Background(Color::hex(CODE_DOT_GREEN))
        };
        let title_txt_st: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            AlignSelf::Center
            FontSize(12.0)
            FontWeight::SemiBold
            TextColor(init_header_surface.get_fg())
            Overflow::Hidden
            TextOverflow::Ellipsis
        };
        let controls_st: Style = style! {
            FlexDirection::Row
            FlexShrink(0.0)
            AlignItems::Center
            FlexWrap::Wrap
            Gap(SPACE_XS)
        };
        let pill_st: Style = toolbar_action_badge_style(init_tok);
        let init_pill_bg: Color = init_action_surface.get_bg();
        let init_lang_fg: Color = init_action_surface.get_fg();
        let init_add_fg: Color =
            if contrast_ratio(init_eva.get_diff_add(), init_pill_bg) >= CONTRAST_MIN_TEXT {
                init_eva.get_diff_add()
            } else {
                init_pal.readable_foreground_with(init_eva.get_diff_add(), init_pill_bg)
            };
        let init_del_fg: Color =
            if contrast_ratio(init_eva.get_diff_del(), init_pill_bg) >= CONTRAST_MIN_TEXT {
                init_eva.get_diff_del()
            } else {
                init_pal.readable_foreground_with(init_eva.get_diff_del(), init_pill_bg)
            };
        let lang_txt_st: Style = style! {
            FontSize(10.5)
            FontWeight::Bold
            TextColor(init_lang_fg)
            TextOverflow::Clip
        };
        let add_txt_st: Style = style! {
            FontFamily::Monospace
            FontSize(11.0)
            FontWeight::Bold
            TextColor(init_add_fg)
            TextOverflow::Clip
        };
        let del_txt_st: Style = style! {
            FontFamily::Monospace
            FontSize(11.0)
            FontWeight::Bold
            TextColor(init_del_fg)
            TextOverflow::Clip
        };
        let header_div_st: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(1.0))
            FlexShrink(0.0)
            Background(init_pal.get_border())
        };
        let body_st: Style = style! {
            Width(Length::Percent(100.0))
            FlexShrink(1.0)
            MinHeight(Length::Px(0.0))
            FlexDirection::Column
            Gap(0.0)
            Padding(Edges::symmetric(SPACE_XS, 0.0))
            Overflow::Scroll
        };
        let added_label: String = format!("+{}", summary.get_added());
        let removed_label: String = format!("-{}", summary.get_removed());
        let mut root_node: NodeId = NodeId::default();
        let mut header_node: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let mut lang_pill_node: NodeId = NodeId::default();
        let mut lang_txt_node: NodeId = NodeId::default();
        let mut add_pill_node: NodeId = NodeId::default();
        let mut add_txt_node: NodeId = NodeId::default();
        let mut del_pill_node: NodeId = NodeId::default();
        let mut del_txt_node: NodeId = NodeId::default();
        let mut header_div_node: NodeId = NodeId::default();
        let mut mode_host: NodeId = NodeId::default();
        let mut body_host: NodeId = NodeId::default();
        let mounted: NodeId = view! {
            column {
                node_ref: root_node
                style: root_st
                role: A11yRole::Region
                a11y_label: DIFF_A11Y_ROOT.to_string()
                row {
                    node_ref: header_node
                    style: header_st
                    row {
                        style: title_group_st
                        row {
                            style: dots_st
                            view {
                                style: dot_red_style
                            }
                            view {
                                style: dot_yellow_style
                            }
                            view {
                                style: dot_green_style
                            }
                        }
                        text {
                            node_ref: title_node
                            style: title_txt_st
                            { header_title }
                        }
                    }
                    row {
                        style: controls_st
                        row {
                            node_ref: lang_pill_node
                            style: pill_st
                            text {
                                node_ref: lang_txt_node
                                style: lang_txt_st
                                { lang_badge_lbl }
                            }
                        }
                        row {
                            node_ref: add_pill_node
                            style: pill_st
                            text {
                                node_ref: add_txt_node
                                style: add_txt_st
                                { added_label }
                            }
                        }
                        row {
                            node_ref: del_pill_node
                            style: pill_st
                            text {
                                node_ref: del_txt_node
                                style: del_txt_st
                                { removed_label }
                            }
                        }
                        row {
                            node_ref: mode_host
                            style: controls_st
                        }
                    }
                }
                view {
                    node_ref: header_div_node
                    style: header_div_st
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
        let left_title_rc: Rc<str> = Rc::from(left_title.as_str());
        let right_title_rc: Rc<str> = Rc::from(right_title.as_str());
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
                let live_pal: ThemePalette = tok.get_palette();
                let geometry: ThemeGeometry = tok.get_geometry();
                let eva: CodeThemePalette = CodeThemePalette::resolve(tok.get_mode());
                let live_header_surface: SurfaceColors = resolve_toolbar_header_surface(live_pal);
                let live_action_surface: SurfaceColors =
                    resolve_toolbar_action_surface(live_pal, false, false);
                let live_pill_bg: Color = live_action_surface.get_bg();
                let safe_lang_fg: Color = live_action_surface.get_fg();
                let safe_add_fg: Color =
                    if contrast_ratio(eva.get_diff_add(), live_pill_bg) >= CONTRAST_MIN_TEXT {
                        eva.get_diff_add()
                    } else {
                        live_pal.readable_foreground_with(eva.get_diff_add(), live_pill_bg)
                    };
                let safe_del_fg: Color =
                    if contrast_ratio(eva.get_diff_del(), live_pill_bg) >= CONTRAST_MIN_TEXT {
                        eva.get_diff_del()
                    } else {
                        live_pal.readable_foreground_with(eva.get_diff_del(), live_pill_bg)
                    };
                let cur_border_width: f32 = geometry.get_border_width().max(1.0);
                let cur_outer_radius: f32 = geometry.get_radius_md().max(0.0);
                let cur_inner_radius: f32 = concentric_radius(cur_outer_radius, cur_border_width);
                handle_body.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(root_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(eva.get_background()))
                                .set_border(Border::new(cur_border_width, live_pal.get_border()))
                                .set_radius(CornerRadius::all(cur_outer_radius));
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(header_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_header_surface.get_bg()))
                                .set_radius(CornerRadius::new(
                                    cur_inner_radius,
                                    cur_inner_radius,
                                    0.0,
                                    0.0,
                                ));
                            tree.mark_dirty(header_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(title_node) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(live_header_surface.get_fg());
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                        for pill_id in [lang_pill_node, add_pill_node, del_pill_node] {
                            if let Some(node) = tree.get_node_mut(pill_id) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_action_surface.get_bg()))
                                    .set_border(Border::new(
                                        geometry.get_border_width(),
                                        live_action_surface.get_border(),
                                    ))
                                    .set_radius(CornerRadius::all(geometry.get_radius_sm()));
                                tree.mark_dirty(pill_id, DIRTY_PAINT);
                            }
                        }
                        if let Some(node) = tree.get_node_mut(lang_txt_node) {
                            let _: &mut TextStyle =
                                node.get_mut_style().get_mut_text().set_color(safe_lang_fg);
                            tree.mark_dirty(lang_txt_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(add_txt_node) {
                            let _: &mut TextStyle =
                                node.get_mut_style().get_mut_text().set_color(safe_add_fg);
                            tree.mark_dirty(add_txt_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(del_txt_node) {
                            let _: &mut TextStyle =
                                node.get_mut_style().get_mut_text().set_color(safe_del_fg);
                            tree.mark_dirty(del_txt_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(header_div_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_pal.get_border()));
                            tree.mark_dirty(header_div_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
                let rows: Vec<NodeId> = with_context(ctx_render.clone(), || {
                    if hunks.is_empty() {
                        let empty_st: Style = style! {
                            FontSize(12.5)
                            TextColor(eva.get_line_number())
                            Padding(Edges::all(SPACE_MD))
                        };
                        return vec![view! {
                            text {
                                style: empty_st
                                { DIFF_EMPTY_IDENTICAL.to_string() }
                            }
                        }];
                    }
                    let mut built: Vec<NodeId> = Vec::new();
                    if cur_mode == DiffViewMode::SideBySide {
                        let sub_bar_st: Style = style! {
                            Width(Length::Percent(100.0))
                            Height(Length::Px(26.0))
                            FlexDirection::Row
                            AlignItems::Stretch
                            Background(eva.get_header_bg())
                        };
                        let sub_half_st: Style = style! {
                            FlexGrow(1.0)
                            FlexShrink(1.0)
                            FlexBasis(Length::Px(0.0))
                            MinWidth(Length::Px(0.0))
                            FlexDirection::Row
                            AlignItems::Center
                            Padding(Edges::symmetric(0.0, SPACE_SM))
                        };
                        let sub_div_st: Style = style! {
                            Width(Length::Px(1.0))
                            AlignSelf::Stretch
                            FlexShrink(0.0)
                            Background(eva.get_border())
                        };
                        let safe_sub_fg: Color =
                            if contrast_ratio(eva.get_line_number(), eva.get_header_bg())
                                >= CONTRAST_MIN_TEXT
                            {
                                eva.get_line_number()
                            } else {
                                live_pal.readable_foreground_with(
                                    eva.get_line_number(),
                                    eva.get_header_bg(),
                                )
                            };
                        let sub_lbl_st: Style = style! {
                            AlignSelf::Center
                            FontFamily::Monospace
                            FontSize(11.0)
                            FontWeight::SemiBold
                            TextColor(safe_sub_fg)
                            Overflow::Hidden
                            TextOverflow::Ellipsis
                        };
                        let sub_hairline_st: Style = style! {
                            Width(Length::Percent(100.0))
                            Height(Length::Px(1.0))
                            FlexShrink(0.0)
                            Background(eva.get_border())
                        };
                        built.push(view! {
                            column {
                                row {
                                    style: sub_bar_st
                                    row {
                                        style: sub_half_st
                                        text {
                                            style: sub_lbl_st
                                            { left_title_rc.to_string() }
                                        }
                                    }
                                    view {
                                        style: sub_div_st
                                    }
                                    row {
                                        style: sub_half_st
                                        text {
                                            style: sub_lbl_st
                                            { right_title_rc.to_string() }
                                        }
                                    }
                                }
                                view {
                                    style: sub_hairline_st
                                }
                            }
                        });
                    }
                    for (hunk_index, hunk) in hunks.iter().enumerate() {
                        let is_collapsed: bool = hunk.get_collapsed_unchanged() > 0
                            && !expanded_list.contains(&hunk_index);
                        if is_collapsed {
                            let count: usize = hunk.get_collapsed_unchanged();
                            let btn_lbl: String = format!("Expand {count} unchanged lines");
                            let collapse_wrap_st: Style = style! {
                                Width(Length::Percent(100.0))
                                FlexDirection::Column
                                Gap(0.0)
                            };
                            let collapse_line_st: Style = style! {
                                Width(Length::Percent(100.0))
                                Height(Length::Px(1.0))
                                Background(eva.get_border())
                            };
                            let collapse_row_st: Style = style! {
                                Width(Length::Percent(100.0))
                                Height(Length::Px(28.0))
                                FlexDirection::Row
                                JustifyContent::Center
                                AlignItems::Center
                                Gap(SPACE_XS)
                                Background(eva.get_header_bg())
                                CursorIcon::Pointer
                            };
                            let chev_st: Style = style! {
                                Width(Length::Px(TREE_CHEVRON_SIZE))
                                Height(Length::Px(TREE_CHEVRON_SIZE))
                                FlexShrink(0.0)
                                AlignSelf::Center
                            };
                            let safe_fold_fg: Color =
                                if contrast_ratio(eva.get_function(), eva.get_header_bg())
                                    >= CONTRAST_MIN_TEXT
                                {
                                    eva.get_function()
                                } else {
                                    live_pal.readable_foreground_with(
                                        eva.get_function(),
                                        eva.get_header_bg(),
                                    )
                                };
                            let fold_txt_st: Style = style! {
                                AlignSelf::Center
                                FontFamily::Monospace
                                FontSize(11.5)
                                FontWeight::Medium
                                TextColor(safe_fold_fg)
                            };
                            let chev_col: Color = safe_fold_fg;
                            let paint_fold_chev = move |bounds: Rect, list: &mut DisplayList| {
                                draw_disclosure_chevron(false, bounds, list, chev_col);
                            };
                            let on_expand = move |_: &UiEvent| {
                                let mut next: Vec<usize> = expanded_hunks_sig.get_untracked();
                                if !next.contains(&hunk_index) {
                                    next.push(hunk_index);
                                    let _: bool = expanded_hunks_sig.set(next);
                                }
                            };
                            built.push(view! {
                                column {
                                    style: collapse_wrap_st
                                    view {
                                        style: collapse_line_st
                                    }
                                    row {
                                        style: collapse_row_st
                                        role: A11yRole::Button
                                        a11y_label: btn_lbl.clone()
                                        on_click: on_expand
                                        canvas {
                                            style: chev_st
                                            painter: paint_fold_chev
                                        }
                                        text {
                                            style: fold_txt_st
                                            { btn_lbl }
                                        }
                                    }
                                    view {
                                        style: collapse_line_st
                                    }
                                }
                            });
                        } else {
                            let hunk_rows: Vec<NodeId> = Self::mount_hunk_rows(
                                hunk.get_lines().as_slice(),
                                cur_mode,
                                code_lang,
                                tok,
                            );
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
                mark_theme_owned(
                    tree,
                    &[
                        root_node,
                        header_node,
                        title_node,
                        lang_pill_node,
                        lang_txt_node,
                        add_pill_node,
                        add_txt_node,
                        del_pill_node,
                        del_txt_node,
                        header_div_node,
                    ],
                );
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}
