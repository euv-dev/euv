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

    /// Sets the interactive text selection mode for diff code lines (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `TextSelectMode` - Interaction policy for code text.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        let _: &mut Self = self.set_text_select(Some(mode));
        self
    }

    /// Controls whether diff code lines are selectable (header and line-number gutters remain non-selectable).
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether code text supports selection and copying.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Sets an explicit syntax highlighting language (`EuvCodeLanguage`, built-in variant, or custom string passthrough).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source diff viewer.
    /// - `LangValue` - Explicit `EuvCodeLanguage` or string tag converted via `Into<EuvCodeLanguage>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn language<LangValue>(mut self, language: LangValue) -> Self
    where
        LangValue: Into<EuvCodeLanguage>,
    {
        let _: &mut Self = self.set_language(language.into());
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

    /// Caps the diff body height in logical pixels and enables internal vertical scrolling.
    ///
    /// # Arguments
    ///
    /// - `f32` - Maximum logical body height in pixels (clamped to `>= 48.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn max_height(mut self, height_px: f32) -> Self {
        let sanitized: Option<f32> = if height_px.is_finite() && height_px > 0.0 {
            Some(height_px.max(48.0))
        } else {
            None
        };
        let _: &mut Self = self.set_max_height(sanitized);
        self
    }

    /// Configures whether the diff viewer fills its parent height and scrolls long diffs internally.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to fill available parent height.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated diff viewer.
    #[must_use]
    pub fn fill_height(mut self, fill: bool) -> Self {
        let _: &mut Self = self.set_fill_height(fill);
        self
    }
}

/// Internal diff row mounting helpers on `EuvDiffViewer`.
impl EuvDiffViewer {
    /// Mounts syntax-highlighted inline code spans combining exact VS Code `Eva Light Bold` / `Eva Dark Bold` colors and font weights with inline word-diff highlights and active find-match highlights.
    ///
    /// # Arguments
    ///
    /// - `&DiffLine` - Line entry containing text and inline word diff spans.
    /// - `CodeLang` - Pre-resolved code tokenizer language.
    /// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
    /// - `(CodeThemePalette, Color)` - Tuple of `(eva, word_bg)`.
    /// - `(&[(usize, usize, bool)], CodeFindTheme)` - Sorted expanded-line find match intervals and VS Code find theme.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted monospace syntax-colored inline span nodes.
    fn mount_code_spans(
        line: &DiffLine,
        code_lang: CodeLang,
        tok_state: &mut CodeTokenizerState,
        colors: (CodeThemePalette, Color),
        find_spec: (&[(usize, usize, bool)], CodeFindTheme),
    ) -> Vec<NodeId> {
        let (eva, word_bg): (CodeThemePalette, Color) = colors;
        let (line_intervals, find_theme): (&[(usize, usize, bool)], CodeFindTheme) = find_spec;
        let raw_line: &str = line.get_text().as_str();
        let segments: Vec<(String, CodeTokenKind, bool)> = intersect_diff_syntax_and_words_stateful(
            raw_line,
            line.get_word_spans().as_slice(),
            code_lang,
            tok_state,
        );
        if segments.is_empty() {
            let empty_st: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(CODE_FONT_SIZE))
                Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
                Text::Color(eva.get_foreground())
                Text::Overflow(TextOverflow::Clip)
            };
            return vec![view! {
                text {
                    style: empty_st
                    { " ".to_string() }
                }
            }];
        }
        let mut out_nodes: Vec<NodeId> = Vec::with_capacity(segments.len());
        let mut raw_offset: usize = 0;
        for (seg_text, tok_kind, changed) in segments.into_iter() {
            let seg_raw_len: usize = seg_text.len();
            let rendered_text: String = if seg_text.contains('\t') {
                seg_text.replace('\t', DIFF_TAB_SPACES)
            } else {
                seg_text
            };
            let exp_start: usize = map_raw_byte_to_expanded(raw_line, 4, raw_offset);
            let exp_end: usize = exp_start + rendered_text.len();
            raw_offset += seg_raw_len;
            let (tok_fg, tok_weight): (Color, FontWeight) = eva.token_style(tok_kind);
            let is_italic: bool = CodeThemePalette::token_is_italic(tok_kind);
            if line_intervals.is_empty() {
                let mut sp_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(CODE_FONT_SIZE))
                    Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
                    Text::Weight(tok_weight)
                    Text::Color(tok_fg)
                    Text::Overflow(TextOverflow::Clip)
                };
                if is_italic {
                    let _: &mut TextStyle = sp_st.get_mut_text().set_italic(true);
                }
                if changed {
                    let _: &mut PaintStyle = sp_st
                        .get_mut_paint()
                        .set_background(Some(word_bg))
                        .set_radius(CornerRadius::all(2.0));
                }
                out_nodes.push(view! {
                    text {
                        style: sp_st
                        { rendered_text }
                    }
                });
                continue;
            }
            let pieces: Vec<(usize, usize, CodeFindMatchHighlight)> =
                split_span_by_find_intervals(exp_start, exp_end, line_intervals);
            for (p_start, p_end, hl) in pieces {
                let rel_start: usize = p_start.saturating_sub(exp_start).min(rendered_text.len());
                let rel_end: usize = p_end.saturating_sub(exp_start).min(rendered_text.len());
                if rel_end <= rel_start {
                    continue;
                }
                let slice_text: String = rendered_text[rel_start..rel_end].to_string();
                let mut sp_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Text::Family(FontFamily::Monospace)
                    Text::Size(Length::Number(CODE_FONT_SIZE))
                    Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
                    Text::Weight(tok_weight)
                    Text::Color(tok_fg)
                    Text::Overflow(TextOverflow::Clip)
                };
                if is_italic {
                    let _: &mut TextStyle = sp_st.get_mut_text().set_italic(true);
                }
                match hl {
                    CodeFindMatchHighlight::None => {
                        if changed {
                            let _: &mut PaintStyle = sp_st
                                .get_mut_paint()
                                .set_background(Some(word_bg))
                                .set_radius(CornerRadius::all(2.0));
                        }
                    }
                    CodeFindMatchHighlight::Other => {
                        let _: &mut PaintStyle = sp_st
                            .get_mut_paint()
                            .set_background(Some(find_theme.get_match_other_bg()))
                            .set_radius(CornerRadius::all(2.0));
                    }
                    CodeFindMatchHighlight::Current => {
                        let _: &mut TextStyle = sp_st
                            .get_mut_text()
                            .set_color(find_theme.get_match_current_fg());
                        let _: &mut PaintStyle = sp_st
                            .get_mut_paint()
                            .set_background(Some(find_theme.get_match_current_bg()))
                            .set_radius(CornerRadius::all(2.0));
                    }
                    CodeFindMatchHighlight::Custom(bg_col) => {
                        let _: &mut PaintStyle = sp_st
                            .get_mut_paint()
                            .set_background(Some(bg_col))
                            .set_radius(CornerRadius::all(2.0));
                    }
                }
                out_nodes.push(view! {
                    text {
                        style: sp_st
                        { slice_text }
                    }
                });
            }
        }
        out_nodes
    }

    /// Mounts one VS Code-styled unified diff line as separate `(gutter_row, code_row)` handles so line numbers stay pinned while all code rows share a single horizontal scroll container.
    ///
    /// # Arguments
    ///
    /// - `&DiffLine` - Line entry to render.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
    /// - `ThemeTokens` - Active theme tokens.
    /// - `&[(usize, usize, bool)]` - Sorted expanded-line find match intervals.
    ///
    /// # Returns
    ///
    /// - `(NodeId, NodeId)` - Mounted `(gutter_row, code_row)` handles.
    fn mount_unified_line_parts(
        line: &DiffLine,
        code_lang: CodeLang,
        tok_state: &mut CodeTokenizerState,
        tokens: ThemeTokens,
        line_intervals: &[(usize, usize, bool)],
    ) -> (NodeId, NodeId) {
        let mut ctx: Context = Context::current();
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
        let gutter_row_st: Style = style! {
            Height::Size(Length::Number(DIFF_LINE_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Paint::Background(row_bg)
            Text::SelectMode(TextSelectMode::None)
        };
        let bar_st: Style = style! {
            Width::Size(Length::Number(DIFF_GUTTER_ACCENT_WIDTH))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(bar_col)
        };
        let gutter_wrap_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
            Space::Padding(Edges::symmetric(0.0, SPACE_XS))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(gutter_bg)
            Text::SelectMode(TextSelectMode::None)
        };
        let gutter_st: Style = style! {
            Width::Size(Length::Number(DIFF_GUTTER_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
            Text::Align(TextAlign::Right)
            Text::Color(eva.get_line_number())
            Text::Overflow(TextOverflow::Clip)
            Text::SelectMode(TextSelectMode::None)
        };
        let sign_st: Style = style! {
            Width::Size(Length::Number(DIFF_SIGN_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(CODE_FONT_SIZE))
            Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
            Text::Weight(FontWeight::Normal)
            Text::Align(TextAlign::Center)
            Text::Color(sign_col)
            Text::Overflow(TextOverflow::Clip)
            Text::SelectMode(TextSelectMode::None)
        };
        let gutter_row: NodeId = view! {
            row {
                style: gutter_row_st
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
                text {
                    style: sign_st
                    { sign.to_string() }
                }
            }
        };
        let code_row_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Height::Size(Length::Number(DIFF_LINE_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, 4.0))
            Paint::Background(row_bg)
        };
        let mut code_row: NodeId = NodeId::default();
        let _: NodeId = view! {
            row {
                node_ref: code_row
                style: code_row_st
            }
        };
        let find_theme: CodeFindTheme = CodeFindTheme::resolve(tokens);
        let span_nodes: Vec<NodeId> = Self::mount_code_spans(
            line,
            code_lang,
            tok_state,
            (eva, word_bg),
            (line_intervals, find_theme),
        );
        if !span_nodes.is_empty() {
            ctx.append_many(code_row, span_nodes.as_slice());
        }
        (gutter_row, code_row)
    }

    /// Mounts one VS Code-styled Side-by-Side half-pane line as separate `(gutter_row, code_or_filler_row)` handles so each pane shares a single horizontal scroll container with zero per-line scrollbars.
    ///
    /// # Arguments
    ///
    /// - `Option<&DiffLine>` - Optional line occupying this side (`None` renders a clean recessed neutral filler row).
    /// - `bool` - `true` for left (old) pane, `false` for right (new) pane.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
    /// - `ThemeTokens` - Active theme tokens.
    /// - `&[(usize, usize, bool)]` - Sorted expanded-line find match intervals.
    ///
    /// # Returns
    ///
    /// - `(NodeId, NodeId)` - Mounted `(gutter_row, code_row)` handles for this pane.
    fn mount_side_line_parts(
        line_opt: Option<&DiffLine>,
        is_left: bool,
        code_lang: CodeLang,
        tok_state: &mut CodeTokenizerState,
        tokens: ThemeTokens,
        line_intervals: &[(usize, usize, bool)],
    ) -> (NodeId, NodeId) {
        let mut ctx: Context = Context::current();
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Some(line) = line_opt else {
            let filler_bg: Color = eva.get_header_bg();
            let blank_gutter_row_st: Style = style! {
                Height::Size(Length::Number(DIFF_LINE_HEIGHT))
                Flex::Shrink(FlexFactor::None)
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Stretch)
                Paint::Background(filler_bg)
                Text::SelectMode(TextSelectMode::None)
            };
            let blank_bar_st: Style = style! {
                Width::Size(Length::Number(DIFF_GUTTER_ACCENT_WIDTH))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Background(COLOR_TRANSPARENT)
            };
            let blank_gutter_st: Style = style! {
                Width::Size(Length::Number(DIFF_GUTTER_WIDTH + SPACE_XS * 2.0 + DIFF_SIGN_WIDTH))
                Flex::AlignSelf(AlignSelf::Stretch)
                Flex::Shrink(FlexFactor::None)
                Paint::Background(filler_bg)
            };
            let gutter_row: NodeId = view! {
                row {
                    style: blank_gutter_row_st
                    view {
                        style: blank_bar_st
                    }
                    view {
                        style: blank_gutter_st
                    }
                }
            };
            let filler_st: Style = style! {
                Width::Min(Length::Percent(100.0))
                Height::Size(Length::Number(DIFF_LINE_HEIGHT))
                Flex::Shrink(FlexFactor::None)
                Flex::AlignSelf(AlignSelf::Stretch)
                Paint::Background(filler_bg)
                Text::SelectMode(TextSelectMode::None)
            };
            let filler_row: NodeId = view! {
                view {
                    style: filler_st
                }
            };
            return (gutter_row, filler_row);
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
        let gutter_row_st: Style = style! {
            Height::Size(Length::Number(DIFF_LINE_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Paint::Background(row_bg)
            Text::SelectMode(TextSelectMode::None)
        };
        let bar_st: Style = style! {
            Width::Size(Length::Number(DIFF_GUTTER_ACCENT_WIDTH))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(bar_col)
        };
        let num_wrap_st: Style = style! {
            Width::Size(Length::Number(DIFF_GUTTER_WIDTH + SPACE_XS * 2.0))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::End)
            Space::Padding(Edges::symmetric(0.0, SPACE_XS))
            Paint::Background(gutter_bg)
            Text::SelectMode(TextSelectMode::None)
        };
        let num_st: Style = style! {
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
            Text::Align(TextAlign::Right)
            Text::Color(eva.get_line_number())
            Text::Overflow(TextOverflow::Clip)
            Text::SelectMode(TextSelectMode::None)
        };
        let sign_st: Style = style! {
            Width::Size(Length::Number(DIFF_SIGN_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(CODE_FONT_SIZE))
            Text::LineHeight(LineHeight::Number(DIFF_CODE_LINE_HEIGHT))
            Text::Weight(FontWeight::Normal)
            Text::Align(TextAlign::Center)
            Text::Color(sign_col)
            Text::Overflow(TextOverflow::Clip)
            Text::SelectMode(TextSelectMode::None)
        };
        let gutter_row: NodeId = view! {
            row {
                style: gutter_row_st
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
                text {
                    style: sign_st
                    { sign.to_string() }
                }
            }
        };
        let code_row_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Height::Size(Length::Number(DIFF_LINE_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(0.0, SPACE_SM, 0.0, 4.0))
            Paint::Background(row_bg)
        };
        let mut code_row: NodeId = NodeId::default();
        let _: NodeId = view! {
            row {
                node_ref: code_row
                style: code_row_st
            }
        };
        let find_theme: CodeFindTheme = CodeFindTheme::resolve(tokens);
        let span_nodes: Vec<NodeId> = Self::mount_code_spans(
            line,
            code_lang,
            tok_state,
            (eva, word_bg),
            (line_intervals, find_theme),
        );
        if !span_nodes.is_empty() {
            ctx.append_many(code_row, span_nodes.as_slice());
        }
        (gutter_row, code_row)
    }

    /// Mounts the pinned gutter slice of a collapsed unchanged hunk bar aligned in height with its code-pane counterpart.
    ///
    /// # Arguments
    ///
    /// - `CodeThemePalette` - Resolved Eva palette.
    /// - `usize` - Hunk index expanded on click.
    /// - `Signal<Vec<usize>>` - Expanded hunk index list signal.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted `DIFF_COLLAPSE_TOTAL_HEIGHT` gutter bar handle.
    fn mount_collapsed_gutter_bar(
        eva: CodeThemePalette,
        hunk_index: usize,
        expanded_hunks_sig: Signal<Vec<usize>>,
    ) -> NodeId {
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(DIFF_COLLAPSE_TOTAL_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(0.0))
            Interact::Cursor(CursorIcon::Pointer)
            Text::SelectMode(TextSelectMode::None)
        };
        let line_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(eva.get_border())
        };
        let mid_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(DIFF_COLLAPSE_ROW_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(eva.get_diff_unchanged_bg())
        };
        let on_expand = move |_: &Event| {
            let mut next: Vec<usize> = expanded_hunks_sig.get_untracked();
            if !next.contains(&hunk_index) {
                next.push(hunk_index);
                let _: bool = expanded_hunks_sig.set(next);
            }
        };
        view! {
            column {
                style: wrap_st
                on_click: on_expand
                view {
                    style: line_st
                }
                view {
                    style: mid_st
                }
                view {
                    style: line_st
                }
            }
        }
    }

    /// Mounts the code-pane slice of a collapsed unchanged hunk bar with disclosure chevron and click-to-expand button.
    ///
    /// # Arguments
    ///
    /// - `CodeThemePalette` - Resolved Eva palette.
    /// - `usize` - Number of collapsed unchanged lines.
    /// - `usize` - Hunk index expanded on click.
    /// - `Signal<Vec<usize>>` - Expanded hunk index list signal.
    /// - `bool` - `true` to show the label and disclosure chevron, `false` for a synchronized blank companion bar.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted `DIFF_COLLAPSE_TOTAL_HEIGHT` code-pane bar handle.
    fn mount_collapsed_code_bar(
        eva: CodeThemePalette,
        count: usize,
        hunk_index: usize,
        expanded_hunks_sig: Signal<Vec<usize>>,
        show_label: bool,
    ) -> NodeId {
        let btn_lbl: String = format!("Expand {count} unchanged lines");
        let wrap_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Height::Size(Length::Number(DIFF_COLLAPSE_TOTAL_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(0.0))
        };
        let line_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(eva.get_border())
        };
        let row_st: Style = style! {
            Width::Min(Length::Percent(100.0))
            Height::Size(Length::Number(DIFF_COLLAPSE_ROW_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::Direction(FlexDirection::Row)
            Flex::JustifyContent(JustifyContent::Start)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(eva.get_diff_unchanged_bg())
            Interact::Cursor(CursorIcon::Pointer)
        };
        let on_expand = move |_: &Event| {
            let mut next: Vec<usize> = expanded_hunks_sig.get_untracked();
            if !next.contains(&hunk_index) {
                next.push(hunk_index);
                let _: bool = expanded_hunks_sig.set(next);
            }
        };
        if !show_label {
            return view! {
                column {
                    style: wrap_st
                    view {
                        style: line_st
                    }
                    row {
                        style: row_st
                        on_click: on_expand
                    }
                    view {
                        style: line_st
                    }
                }
            };
        }
        let chev_st: Style = style! {
            Width::Size(Length::Number(TREE_CHEVRON_SIZE))
            Height::Size(Length::Number(TREE_CHEVRON_SIZE))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
        };
        let fold_fg: Color = eva.get_diff_unchanged_fg();
        let fold_txt_st: Style = style! {
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::Normal)
            Text::Color(fold_fg)
        };
        let paint_fold_chev = move |bounds: Rect, list: &mut DisplayList| {
            EuvIcon::draw_disclosure_chevron(false, bounds, list, fold_fg);
        };
        view! {
            column {
                style: wrap_st
                view {
                    style: line_st
                }
                row {
                    style: row_st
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
                    style: line_st
                }
            }
        }
    }

    /// Wraps a pinned gutter row list and a synchronized code row list into one VS Code split pane with a single shared horizontal `ScrollView`.
    ///
    /// # Arguments
    ///
    /// - `Vec<NodeId>` - Pinned gutter rows.
    /// - `Vec<NodeId>` - Horizontally scrollable code rows.
    /// - `CodeThemePalette` - Resolved Eva palette.
    /// - `f32` - Exact fixed pinned gutter width in logical pixels.
    /// - `(bool, bool)` - Tuple `(half_width, fill_parent_height)` controlling split-pane width and full-height bottom anchoring.
    /// - `TextSelectMode` - Selection behavior for code rows.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted split pane handle containing exactly one `ScrollView`.
    fn mount_split_diff_pane(
        gutter_rows: Vec<NodeId>,
        code_rows: Vec<NodeId>,
        eva: CodeThemePalette,
        gutter_width: f32,
        layout_flags: (bool, bool),
        select_mode: TextSelectMode,
    ) -> NodeId {
        let (half_width, fill_parent_height): (bool, bool) = layout_flags;
        let mut ctx: Context = Context::current();
        let mut pane_st: Style = if half_width {
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
            }
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Stretch)
                Space::Gap(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
            }
        };
        if fill_parent_height {
            let _: &mut LayoutStyle = pane_st
                .get_mut_layout()
                .set_min_height(Length::Percent(100.0));
            if !half_width {
                let _: &mut LayoutStyle = pane_st
                    .get_mut_layout()
                    .set_flex_grow(1.0)
                    .set_flex_shrink(0.0);
            }
        }
        let gutter_col_st: Style = style! {
            Width::Size(Length::Number(gutter_width))
            Width::Min(Length::Number(gutter_width))
            Width::Max(Length::Number(gutter_width))
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::new(0.0, 0.0, DIFF_HSCROLL_BOTTOM_PAD, 0.0))
            Text::SelectMode(TextSelectMode::None)
        };
        let divider_st: Style = style! {
            Width::Size(Length::Number(1.0))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(eva.get_border())
        };
        let mut code_h_scroll_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Start)
            Layout::Overflow(Overflow::Scroll)
        };
        if fill_parent_height {
            let _: &mut LayoutStyle = code_h_scroll_st
                .get_mut_layout()
                .set_min_height(Length::Percent(100.0));
        }
        let code_col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Min(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Stretch)
            Flex::Shrink(FlexFactor::None)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::new(0.0, 0.0, DIFF_HSCROLL_BOTTOM_PAD, 0.0))
            Text::SelectMode(select_mode)
        };
        let mut gutter_col: NodeId = NodeId::default();
        let mut code_col: NodeId = NodeId::default();
        let pane_node: NodeId = view! {
            row {
                style: pane_st
                column {
                    node_ref: gutter_col
                    style: gutter_col_st
                }
                view {
                    style: divider_st
                }
                scroll {
                    style: code_h_scroll_st
                    column {
                        node_ref: code_col
                        style: code_col_st
                    }
                }
            }
        };
        if !gutter_rows.is_empty() {
            ctx.append_many(gutter_col, gutter_rows.as_slice());
        }
        if !code_rows.is_empty() {
            ctx.append_many(code_col, code_rows.as_slice());
        }
        pane_node
    }

    /// Mounts all hunks in single-column Unified mode with one pinned gutter column and one shared horizontal `ScrollView`.
    ///
    /// # Arguments
    ///
    /// - `&[DiffHunk]` - Computed diff hunks.
    /// - `&[usize]` - Expanded collapsed-hunk indices.
    /// - `Signal<Vec<usize>>` - Expanded hunk index list signal.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `ThemeTokens` - Active theme tokens.
    /// - `(TextSelectMode, bool)` - Tuple `(select_mode, fill_parent_height)` for code row selection and full-height bottom anchoring.
    /// - `&CodeFindState` - Active find widget state for inline match highlights.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted Unified diff body node.
    fn mount_unified_body(
        hunks: &[DiffHunk],
        expanded_list: &[usize],
        expanded_hunks_sig: Signal<Vec<usize>>,
        code_lang: CodeLang,
        tokens: ThemeTokens,
        body_opts: (TextSelectMode, bool),
        find_state: &CodeFindState,
    ) -> NodeId {
        let (select_mode, fill_parent_height): (TextSelectMode, bool) = body_opts;
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let mut gutter_rows: Vec<NodeId> = Vec::new();
        let mut code_rows: Vec<NodeId> = Vec::new();
        let mut flat_line_idx: usize = 0;
        for (hunk_index, hunk) in hunks.iter().enumerate() {
            let hunk_len: usize = hunk.get_lines().len();
            let is_collapsed: bool =
                hunk.get_collapsed_unchanged() > 0 && !expanded_list.contains(&hunk_index);
            if is_collapsed {
                let count: usize = hunk.get_collapsed_unchanged();
                gutter_rows.push(Self::mount_collapsed_gutter_bar(
                    eva,
                    hunk_index,
                    expanded_hunks_sig,
                ));
                code_rows.push(Self::mount_collapsed_code_bar(
                    eva,
                    count,
                    hunk_index,
                    expanded_hunks_sig,
                    true,
                ));
                flat_line_idx += hunk_len;
                continue;
            }
            let mut left_state: CodeTokenizerState = CodeTokenizerState::default();
            let mut right_state: CodeTokenizerState = CodeTokenizerState::default();
            for ln in hunk.get_lines().iter() {
                let active_state: &mut CodeTokenizerState = match ln.get_kind() {
                    DiffLineKind::Removed => &mut left_state,
                    DiffLineKind::Added => &mut right_state,
                    DiffLineKind::Context => {
                        let _: Vec<CodeSpan> = tokenize_code_line_stateful(
                            ln.get_text().as_str(),
                            code_lang,
                            &mut left_state,
                        );
                        &mut right_state
                    }
                };
                let intervals: Vec<(usize, usize, bool)> = collect_line_find_intervals(
                    find_state,
                    flat_line_idx,
                    0,
                    ln.get_text().as_str(),
                    4,
                );
                let (g_row, c_row): (NodeId, NodeId) = Self::mount_unified_line_parts(
                    ln,
                    code_lang,
                    active_state,
                    tokens,
                    intervals.as_slice(),
                );
                gutter_rows.push(g_row);
                code_rows.push(c_row);
                flat_line_idx += 1;
            }
        }
        Self::mount_split_diff_pane(
            gutter_rows,
            code_rows,
            eva,
            DIFF_UNIFIED_GUTTER_COL_WIDTH,
            (false, fill_parent_height),
            select_mode,
        )
    }

    /// Mounts all hunks in two-column Side-by-Side mode with one pinned gutter and one horizontal `ScrollView` per pane.
    ///
    /// # Arguments
    ///
    /// - `&[DiffHunk]` - Computed diff hunks.
    /// - `&[usize]` - Expanded collapsed-hunk indices.
    /// - `Signal<Vec<usize>>` - Expanded hunk index list signal.
    /// - `CodeLang` - Resolved syntax highlighting language.
    /// - `ThemeTokens` - Active theme tokens.
    /// - `(TextSelectMode, bool)` - Tuple `(select_mode, fill_parent_height)` for code row selection and full-height bottom anchoring.
    /// - `&CodeFindState` - Active find widget state for inline match highlights.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted Side-by-Side split row node.
    fn mount_side_by_side_body(
        hunks: &[DiffHunk],
        expanded_list: &[usize],
        expanded_hunks_sig: Signal<Vec<usize>>,
        code_lang: CodeLang,
        tokens: ThemeTokens,
        body_opts: (TextSelectMode, bool),
        find_state: &CodeFindState,
    ) -> NodeId {
        let (select_mode, fill_parent_height): (TextSelectMode, bool) = body_opts;
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let mut left_gutters: Vec<NodeId> = Vec::new();
        let mut left_codes: Vec<NodeId> = Vec::new();
        let mut right_gutters: Vec<NodeId> = Vec::new();
        let mut right_codes: Vec<NodeId> = Vec::new();
        let mut hunk_flat_base: usize = 0;
        for (hunk_index, hunk) in hunks.iter().enumerate() {
            let lines: &[DiffLine] = hunk.get_lines().as_slice();
            let is_collapsed: bool =
                hunk.get_collapsed_unchanged() > 0 && !expanded_list.contains(&hunk_index);
            if is_collapsed {
                let count: usize = hunk.get_collapsed_unchanged();
                left_gutters.push(Self::mount_collapsed_gutter_bar(
                    eva,
                    hunk_index,
                    expanded_hunks_sig,
                ));
                left_codes.push(Self::mount_collapsed_code_bar(
                    eva,
                    count,
                    hunk_index,
                    expanded_hunks_sig,
                    true,
                ));
                right_gutters.push(Self::mount_collapsed_gutter_bar(
                    eva,
                    hunk_index,
                    expanded_hunks_sig,
                ));
                right_codes.push(Self::mount_collapsed_code_bar(
                    eva,
                    count,
                    hunk_index,
                    expanded_hunks_sig,
                    false,
                ));
                hunk_flat_base += lines.len();
                continue;
            }
            let mut left_state: CodeTokenizerState = CodeTokenizerState::default();
            let mut right_state: CodeTokenizerState = CodeTokenizerState::default();
            let mut idx: usize = 0;
            while idx < lines.len() {
                if lines[idx].get_kind() == DiffLineKind::Context {
                    let intervals: Vec<(usize, usize, bool)> = collect_line_find_intervals(
                        find_state,
                        hunk_flat_base + idx,
                        0,
                        lines[idx].get_text().as_str(),
                        4,
                    );
                    let (lg, lc): (NodeId, NodeId) = Self::mount_side_line_parts(
                        Some(&lines[idx]),
                        true,
                        code_lang,
                        &mut left_state,
                        tokens,
                        intervals.as_slice(),
                    );
                    let (rg, rc): (NodeId, NodeId) = Self::mount_side_line_parts(
                        Some(&lines[idx]),
                        false,
                        code_lang,
                        &mut right_state,
                        tokens,
                        intervals.as_slice(),
                    );
                    left_gutters.push(lg);
                    left_codes.push(lc);
                    right_gutters.push(rg);
                    right_codes.push(rc);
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
                    let left_intervals: Vec<(usize, usize, bool)> = left_opt
                        .map(|ln: &DiffLine| {
                            collect_line_find_intervals(
                                find_state,
                                hunk_flat_base + rem_start + pair_index,
                                0,
                                ln.get_text().as_str(),
                                4,
                            )
                        })
                        .unwrap_or_default();
                    let right_intervals: Vec<(usize, usize, bool)> = right_opt
                        .map(|ln: &DiffLine| {
                            collect_line_find_intervals(
                                find_state,
                                hunk_flat_base + add_start + pair_index,
                                0,
                                ln.get_text().as_str(),
                                4,
                            )
                        })
                        .unwrap_or_default();
                    let (lg, lc): (NodeId, NodeId) = Self::mount_side_line_parts(
                        left_opt,
                        true,
                        code_lang,
                        &mut left_state,
                        tokens,
                        left_intervals.as_slice(),
                    );
                    let (rg, rc): (NodeId, NodeId) = Self::mount_side_line_parts(
                        right_opt,
                        false,
                        code_lang,
                        &mut right_state,
                        tokens,
                        right_intervals.as_slice(),
                    );
                    left_gutters.push(lg);
                    left_codes.push(lc);
                    right_gutters.push(rg);
                    right_codes.push(rc);
                    pair_index += 1;
                }
            }
            hunk_flat_base += lines.len();
        }
        let left_pane: NodeId = Self::mount_split_diff_pane(
            left_gutters,
            left_codes,
            eva,
            DIFF_SIDE_GUTTER_COL_WIDTH,
            (true, fill_parent_height),
            select_mode,
        );
        let right_pane: NodeId = Self::mount_split_diff_pane(
            right_gutters,
            right_codes,
            eva,
            DIFF_SIDE_GUTTER_COL_WIDTH,
            (true, fill_parent_height),
            select_mode,
        );
        let mut split_row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
        };
        if fill_parent_height {
            let _: &mut LayoutStyle = split_row_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_flex_shrink(0.0);
        }
        let split_div_st: Style = style! {
            Width::Size(Length::Number(1.0))
            Flex::AlignSelf(AlignSelf::Stretch)
            Flex::Shrink(FlexFactor::None)
            Paint::Background(eva.get_border())
        };
        view! {
            row {
                style: split_row_st
                { left_pane }
                view {
                    style: split_div_st
                }
                { right_pane }
            }
        }
    }
}

/// Component rendering implementation for [`EuvDiffViewer`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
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
        let diff_select_mode: TextSelectMode =
            self.get_text_select().unwrap_or(TextSelectMode::None);
        let max_body_height: Option<f32> = self.get_max_height();
        let fill_parent_height: bool = self.get_fill_height();
        let scrollable_body: bool = max_body_height.is_some() || fill_parent_height;
        let Self {
            old_text,
            new_text,
            old_title,
            new_title,
            language,
            style,
            parts,
            ..
        } = self;
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let badge_ov: Option<Style> = parts.get(EuvUiPart::Badge);
        let divider_ov: Option<Style> = parts.get(EuvUiPart::Divider);
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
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
        let sample_src: &str = if new_text.is_empty() {
            old_text.as_str()
        } else {
            new_text.as_str()
        };
        let (_lang_badge_lbl, code_lang): (String, CodeLang) = resolve_diff_code_lang(
            language,
            left_title.as_str(),
            right_title.as_str(),
            sample_src,
        );
        let lines: Vec<DiffLine> = compute_line_diff(old_text.as_str(), new_text.as_str());
        let summary: DiffSummary = summarize_diff(lines.as_slice());
        let added_count: usize = summary.get_added();
        let removed_count: usize = summary.get_removed();
        let diff_is_identical: bool = added_count == 0 && removed_count == 0;
        let total_changed: usize = added_count.saturating_add(removed_count);
        let diff_single_sided: bool = total_changed >= 4
            && (added_count == 0
                || removed_count == 0
                || added_count > removed_count.saturating_mul(4)
                || removed_count > added_count.saturating_mul(4));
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
        let style_override: Option<Style> = parts.root_override(*style);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let mode_sig: Signal<DiffViewMode> = Signal::new(init_mode);
        let expanded_hunks_sig: Signal<Vec<usize>> = Signal::new(Vec::new());
        let diff_find_sig: Signal<CodeFindState> = Signal::new(CodeFindState::default());
        let mut root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Max(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::all(0.0))
            Paint::Background(init_eva.get_background())
            Paint::Border(Border::new(border_width, init_pal.get_border()))
            Paint::Radius(Length::Number(outer_rad))
            Layout::Overflow(Overflow::Hidden)
            Text::SelectMode(TextSelectMode::None)
        };
        if fill_parent_height {
            let _: &mut LayoutStyle = root_st
                .get_mut_layout()
                .set_height(Length::Percent(100.0))
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_min_height(Length::Number(0.0));
        }
        let root_st: Style = root_st.with_overrides(style_override);
        let mut header_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::Shrink(FlexFactor::None)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(init_header_surface.get_bg())
            Layout::Overflow(Overflow::Hidden)
            Text::SelectMode(TextSelectMode::None)
        };
        let _: &mut PaintStyle = header_st
            .get_mut_paint()
            .set_radius(CornerRadius::new(inner_rad, inner_rad, 0.0, 0.0));
        header_st = header_st.with_overrides(header_ov);
        let dots_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let dot_red_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_pal.get_destructive())
        };
        let dot_yellow_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_pal.get_warning())
        };
        let dot_green_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_pal.get_success())
        };
        let controls_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::Wrap(FlexWrap::NoWrap)
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(toolbar_ov);
        let pill_st: Style =
            EuvFullscreenButton::toolbar_action_badge_style(init_tok).with_overrides(badge_ov);
        let init_pill_bg: Color = init_action_surface.get_bg();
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
        let add_txt_st: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(init_add_fg)
            Text::Overflow(TextOverflow::Clip)
        };
        let del_txt_st: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(init_del_fg)
            Text::Overflow(TextOverflow::Clip)
        };
        let header_div_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(init_pal.get_border())
        }
        .with_overrides(divider_ov);
        let mut body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(0.0))
            Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
            Layout::Overflow(Overflow::Hidden)
        };
        if fill_parent_height {
            let _: &mut LayoutStyle = body_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_flex_basis(Length::Number(0.0));
        }
        if let Some(cap_h) = max_body_height {
            let _: &mut LayoutStyle = body_st
                .get_mut_layout()
                .set_max_height(Length::Number(cap_h.max(48.0)));
        }
        if scrollable_body {
            let _: &mut LayoutStyle = body_st.get_mut_layout().set_overflow(Overflow::Scroll);
        }
        body_st = body_st.with_overrides(body_ov);
        let added_label: String = format!("+{}", summary.get_added());
        let removed_label: String = format!("-{}", summary.get_removed());
        let mut root_node: NodeId = NodeId::default();
        let mut header_node: NodeId = NodeId::default();
        let mut dot_red_node: NodeId = NodeId::default();
        let mut dot_yellow_node: NodeId = NodeId::default();
        let mut dot_green_node: NodeId = NodeId::default();
        let mut add_pill_node: NodeId = NodeId::default();
        let mut add_txt_node: NodeId = NodeId::default();
        let mut del_pill_node: NodeId = NodeId::default();
        let mut del_txt_node: NodeId = NodeId::default();
        let mut header_div_node: NodeId = NodeId::default();
        let mut mode_host: NodeId = NodeId::default();
        let mut body_host: NodeId = NodeId::default();
        let body_host_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let hunks_for_search: Rc<Vec<DiffHunk>> = Rc::clone(&hunks);
        let diff_run_search: CodeFindSearchCallback = Rc::new(
            move |query: &str, opts: CodeFindOptions| -> CodeFindResult {
                let mut all_lines: Vec<&str> = Vec::new();
                for hunk in hunks_for_search.iter() {
                    for ln in hunk.get_lines().iter() {
                        all_lines.push(ln.get_text().as_str());
                    }
                }
                CodeFindState::search_lines(all_lines.as_slice(), query, opts)
            },
        );
        let hunks_for_reveal: Rc<Vec<DiffHunk>> = Rc::clone(&hunks);
        let reveal_scene: SceneHandle = ctx.get_scene().clone();
        let reveal_body_slot: Rc<Cell<NodeId>> = Rc::clone(&body_host_slot);
        let diff_on_reveal: CodeFindRevealCallback = Rc::new(move |m: CodeFindMatch| {
            let target_flat: usize = m.get_line_index();
            let mut base: usize = 0;
            let mut target_hunk: Option<usize> = None;
            for (hi, hunk) in hunks_for_reveal.iter().enumerate() {
                let len: usize = hunk.get_lines().len();
                if target_flat >= base && target_flat < base + len {
                    target_hunk = Some(hi);
                    break;
                }
                base += len;
            }
            let mut expanded: Vec<usize> = expanded_hunks_sig.get_untracked();
            if let Some(hi) = target_hunk
                && hunks_for_reveal[hi].get_collapsed_unchanged() > 0
                && !expanded.contains(&hi)
            {
                expanded.push(hi);
                let _: bool = expanded_hunks_sig.set_if_changed(expanded.clone());
            }
            let raw_mode: DiffViewMode = mode_sig.get_untracked();
            let vp_w: f32 = vp_sig.get_untracked().get_width();
            let avail_w: f32 = resolve_diff_available_width(vp_w, style_override);
            let cur_mode: DiffViewMode = if raw_mode == DiffViewMode::Auto && diff_single_sided {
                DiffViewMode::Unified
            } else {
                resolve_effective_diff_mode(raw_mode, avail_w)
            };
            let mut y_acc: f32 = if cur_mode == DiffViewMode::SideBySide {
                27.0
            } else {
                0.0
            };
            let mut cursor: usize = 0;
            for (hi, hunk) in hunks_for_reveal.iter().enumerate() {
                let lines_slice: &[DiffLine] = hunk.get_lines().as_slice();
                let is_col: bool = hunk.get_collapsed_unchanged() > 0 && !expanded.contains(&hi);
                if target_flat >= cursor && target_flat < cursor + lines_slice.len() {
                    let rel: usize = target_flat - cursor;
                    y_acc += (rel as f32) * DIFF_LINE_HEIGHT;
                    break;
                }
                if is_col {
                    y_acc += DIFF_COLLAPSE_TOTAL_HEIGHT;
                } else {
                    y_acc += (lines_slice.len() as f32) * DIFF_LINE_HEIGHT;
                }
                cursor += lines_slice.len();
            }
            let b_host: NodeId = reveal_body_slot.get();
            if b_host != NodeId::default() {
                reveal_scene.with_write(
                    |sc_tree: &mut SceneTree| {
                        if let Some(sn) = sc_tree.get_node(b_host)
                            && matches!(sn.get_kind(), NodeKind::ScrollView)
                        {
                            let vp_h: f32 = sn.get_layout_box().get_bounds().get_height();
                            let scroll_y: f32 = (y_acc - vp_h * 0.35).max(0.0);
                            sc_tree.set_scroll_offset(b_host, Point::new(0.0, scroll_y));
                        }
                    },
                    (),
                );
            }
            Context::notify_frame_needed();
        });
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
                        style: dots_st
                        view {
                            node_ref: dot_red_node
                            style: dot_red_style
                        }
                        view {
                            node_ref: dot_yellow_node
                            style: dot_yellow_style
                        }
                        view {
                            node_ref: dot_green_node
                            style: dot_green_style
                        }
                    }
                    row {
                        style: controls_st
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
                if scrollable_body {
                    scroll {
                        node_ref: body_host
                        style: body_st
                    }
                } else {
                    column {
                        node_ref: body_host
                        style: body_st
                    }
                }
            }
        };
        body_host_slot.set(body_host);
        let handle_body: SceneHandle = ctx.get_scene().clone();
        let handle_mode: SceneHandle = ctx.get_scene().clone();
        let ctx_render: Context = ctx.clone();
        let ctx_mode: Context = ctx.clone();
        let left_title_rc: Rc<str> = Rc::from(left_title.as_str());
        let right_title_rc: Rc<str> = Rc::from(right_title.as_str());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let raw_mode: DiffViewMode = mode_sig.get();
                let vp_w: f32 = vp_sig.get().get_width();
                let avail_w: f32 = resolve_diff_available_width(vp_w, style_override);
                let cur_mode: DiffViewMode = if raw_mode == DiffViewMode::Auto && diff_single_sided
                {
                    DiffViewMode::Unified
                } else {
                    resolve_effective_diff_mode(raw_mode, avail_w)
                };
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let i18n_diff: UiI18nStrings = UiI18nStrings::use_global().get();
                let btns: Vec<NodeId> = Context::with(ctx_mode.clone(), || {
                    let unified_btn: NodeId = if cur_mode == DiffViewMode::Unified {
                        EuvButton::new(i18n_diff.get_diff_unified().to_string(), tok)
                            .small()
                            .on_click(move |_: &Event| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::Unified);
                            })
                            .mount()
                    } else {
                        EuvButton::new(i18n_diff.get_diff_unified().to_string(), tok)
                            .outline()
                            .small()
                            .on_click(move |_: &Event| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::Unified);
                            })
                            .mount()
                    };
                    let sbs_btn: NodeId = if cur_mode == DiffViewMode::SideBySide {
                        EuvButton::new(i18n_diff.get_diff_side_by_side().to_string(), tok)
                            .small()
                            .on_click(move |_: &Event| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::SideBySide);
                            })
                            .mount()
                    } else {
                        EuvButton::new(i18n_diff.get_diff_side_by_side().to_string(), tok)
                            .outline()
                            .small()
                            .on_click(move |_: &Event| {
                                let _: bool = mode_sig.set_if_changed(DiffViewMode::SideBySide);
                            })
                            .mount()
                    };
                    vec![unified_btn, sbs_btn]
                });
                handle_mode.replace_children_safe(mode_host, &btns);
            });
            Effect::new(move || {
                let raw_mode: DiffViewMode = mode_sig.get();
                let vp_w: f32 = vp_sig.get().get_width();
                let avail_w: f32 = resolve_diff_available_width(vp_w, style_override);
                let cur_mode: DiffViewMode = if raw_mode == DiffViewMode::Auto && diff_single_sided
                {
                    DiffViewMode::Unified
                } else {
                    resolve_effective_diff_mode(raw_mode, avail_w)
                };
                let expanded_list: Vec<usize> = expanded_hunks_sig.get();
                let find_state: CodeFindState = diff_find_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_pal: ThemePalette = tok.get_palette();
                let geometry: ThemeGeometry = tok.get_geometry();
                let eva: CodeThemePalette = CodeThemePalette::resolve(tok.get_mode());
                let live_header_surface: SurfaceColors = resolve_toolbar_header_surface(live_pal);
                let live_action_surface: SurfaceColors =
                    resolve_toolbar_action_surface(live_pal, false, false);
                let live_pill_bg: Color = live_action_surface.get_bg();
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
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                style_override,
                            );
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
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                header_ov,
                            );
                            tree.mark_dirty(header_node, DIRTY_PAINT);
                        }
                        for (dot_id, dot_c) in [
                            (dot_red_node, live_pal.get_destructive()),
                            (dot_yellow_node, live_pal.get_warning()),
                            (dot_green_node, live_pal.get_success()),
                        ] {
                            if let Some(node) = tree.get_node_mut(dot_id) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_c));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                        }
                        for pill_id in [add_pill_node, del_pill_node] {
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
                                EuvPartStyles::reapply_paint_overrides(
                                    node.get_mut_style().get_mut_paint(),
                                    badge_ov,
                                );
                                tree.mark_dirty(pill_id, DIRTY_PAINT);
                            }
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
                            EuvPartStyles::reapply_paint_overrides(
                                node.get_mut_style().get_mut_paint(),
                                divider_ov,
                            );
                            tree.mark_dirty(header_div_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
                let rows: Vec<NodeId> = Context::with(ctx_render.clone(), || {
                    if hunks.is_empty() || diff_is_identical {
                        let empty_st: Style = style! {
                            Text::Size(Length::Number(12.5))
                            Text::Color(eva.get_line_number())
                            Space::Padding(Edges::all(SPACE_MD))
                        }
                        .with_overrides(empty_ov);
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
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Number(26.0))
                            Flex::Direction(FlexDirection::Row)
                            Flex::AlignItems(AlignItems::Stretch)
                            Paint::Background(eva.get_header_bg())
                        };
                        let sub_half_st: Style = style! {
                            Flex::Grow(FlexFactor::One)
                            Flex::Shrink(FlexFactor::One)
                            Flex::Basis(Length::Number(0.0))
                            Width::Min(Length::Number(0.0))
                            Flex::Direction(FlexDirection::Row)
                            Flex::AlignItems(AlignItems::Center)
                            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                        };
                        let sub_div_st: Style = style! {
                            Width::Size(Length::Number(1.0))
                            Flex::AlignSelf(AlignSelf::Stretch)
                            Flex::Shrink(FlexFactor::None)
                            Paint::Background(eva.get_border())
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
                            Flex::AlignSelf(AlignSelf::Center)
                            Text::Family(FontFamily::Monospace)
                            Text::Size(Length::Number(11.0))
                            Text::Weight(FontWeight::SemiBold)
                            Text::Color(safe_sub_fg)
                            Layout::Overflow(Overflow::Hidden)
                            Text::Overflow(TextOverflow::Ellipsis)
                        };
                        let sub_hairline_st: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Number(1.0))
                            Flex::Shrink(FlexFactor::None)
                            Paint::Background(eva.get_border())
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
                        built.push(Self::mount_side_by_side_body(
                            hunks.as_slice(),
                            expanded_list.as_slice(),
                            expanded_hunks_sig,
                            code_lang,
                            tok,
                            (diff_select_mode, fill_parent_height),
                            &find_state,
                        ));
                    } else {
                        built.push(Self::mount_unified_body(
                            hunks.as_slice(),
                            expanded_list.as_slice(),
                            expanded_hunks_sig,
                            code_lang,
                            tok,
                            (diff_select_mode, fill_parent_height),
                            &find_state,
                        ));
                    }
                    built
                });
                handle_body.replace_children_safe(body_host, &rows);
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(
                    tree,
                    &[
                        root_node,
                        header_node,
                        dot_red_node,
                        dot_yellow_node,
                        dot_green_node,
                        add_pill_node,
                        add_txt_node,
                        del_pill_node,
                        del_txt_node,
                        header_div_node,
                    ],
                );
                attach_code_find_shortcut_in_tree(
                    tree,
                    (root_node, body_host, body_host),
                    (ctx.get_scene().clone(), base_tokens),
                    diff_find_sig,
                    diff_run_search,
                    diff_on_reveal,
                    (None, None),
                );
                tree.attach_scope(mounted, scope);
            },
            (),
        );
        mounted
    }
}

/// Static associated API wrappers on `EuvDiffViewer`.
impl EuvDiffViewer {
    /// Computes inline word-level diff spans between a paired removed line and added line using Patience LIS + linear-space Myers diff.
    ///
    /// # Arguments
    ///
    /// - `&str` - Original line text.
    /// - `&str` - Modified line text.
    ///
    /// # Returns
    ///
    /// - `(Vec<DiffWordSpan>, Vec<DiffWordSpan>)` - `(old_line_spans, new_line_spans)`.
    #[must_use]
    pub fn compute_word_diff(
        old_line: &str,
        new_line: &str,
    ) -> (Vec<DiffWordSpan>, Vec<DiffWordSpan>) {
        compute_word_diff(old_line, new_line)
    }

    /// Computes a minimal line diff between `old_text` and `new_text` using Patience LIS anchors + linear-space Myers divide-and-conquer with paired inline word highlights.
    ///
    /// # Arguments
    ///
    /// - `&str` - Original multi-line text.
    /// - `&str` - Modified multi-line text.
    ///
    /// # Returns
    ///
    /// - `Vec<DiffLine>` - Ordered edit script with dual line numbers and inline word spans.
    #[must_use]
    pub fn compute_line_diff(old_text: &str, new_text: &str) -> Vec<DiffLine> {
        compute_line_diff(old_text, new_text)
    }

    /// Summarizes total added, removed, and unchanged line counts for a computed diff.
    ///
    /// # Arguments
    ///
    /// - `&[DiffLine]` - Computed line diff sequence.
    ///
    /// # Returns
    ///
    /// - `DiffSummary` - Aggregate line counts.
    #[must_use]
    pub fn summarize_diff(lines: &[DiffLine]) -> DiffSummary {
        summarize_diff(lines)
    }

    /// Groups a flat line diff into visible hunks and collapsed unchanged context blocks.
    ///
    /// # Arguments
    ///
    /// - `&[DiffLine]` - Computed flat diff lines.
    /// - `usize` - Number of unchanged context lines preserved around each edit (`0` defaults to `3`).
    ///
    /// # Returns
    ///
    /// - `Vec<DiffHunk>` - Ordered visible and collapsed diff hunks.
    #[must_use]
    pub fn group_diff_hunks(lines: &[DiffLine], context_lines: usize) -> Vec<DiffHunk> {
        group_diff_hunks(lines, context_lines)
    }

    /// Resolves theme-safe WCAG AA `(row_bg, word_bg, fg_text, sign_color)` colors for a diff line kind across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `DiffLineKind` - Line change classification.
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color, Color)` - `(row_bg, word_highlight_bg, readable_fg, gutter_sign_color)`.
    #[must_use]
    pub fn diff_line_colors(
        kind: DiffLineKind,
        palette: ThemePalette,
    ) -> (Color, Color, Color, Color) {
        diff_line_colors(kind, palette)
    }

    /// Resolves `DiffViewMode::Auto` into two-column `SideBySide` when `available_width >= DIFF_SIDE_BY_SIDE_MIN_WIDTH` or single-column `Unified` when narrower, preserving explicit user-selected modes.
    ///
    /// # Arguments
    ///
    /// - `DiffViewMode` - Requested or user-selected diff presentation mode.
    /// - `f32` - Available logical container or viewport width in pixels.
    ///
    /// # Returns
    ///
    /// - `DiffViewMode` - Concrete `DiffViewMode::SideBySide` or `DiffViewMode::Unified`.
    #[inline(always)]
    #[must_use]
    pub fn resolve_effective_diff_mode(mode: DiffViewMode, available_width: f32) -> DiffViewMode {
        resolve_effective_diff_mode(mode, available_width)
    }

    /// Intersects syntax-highlighted `CodeSpan` ranges with word-level `DiffWordSpan` change flags so VS Code diff lines preserve full Eva syntax coloring alongside inline word highlights.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw source line text.
    /// - `&[DiffWordSpan]` - Inline word-level diff spans covering the exact bytes of `line_text`.
    /// - `&EuvCodeLanguage` - Language identifier for Eva tokenization.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, CodeTokenKind, bool)>` - Ordered `(slice, token_kind, word_changed)` triples.
    #[must_use]
    pub fn intersect_diff_syntax_and_words(
        line_text: &str,
        word_spans: &[DiffWordSpan],
        lang: &EuvCodeLanguage,
    ) -> Vec<(String, CodeTokenKind, bool)> {
        intersect_diff_syntax_and_words(line_text, word_spans, lang.to_code_lang())
    }
}
