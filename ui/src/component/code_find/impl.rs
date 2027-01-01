use super::*;

/// VS Code `Eva Light Bold` / `Eva Dark Bold` and live-theme resolver for [`CodeFindTheme`].
impl CodeFindTheme {
    /// Resolves VS Code `.find-widget` colors and corner radii aligned with `Eva Light Bold` / `Eva Dark Bold` and the live `ThemeTokens` scheme.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens supplying mode (`Light` / `Dark`), design scheme, palette, and geometry.
    ///
    /// # Returns
    ///
    /// - `Self` - Theme-harmonized, WCAG-verified find widget palette.
    #[must_use]
    pub fn resolve(tokens: ThemeTokens) -> Self {
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let is_dark: bool = tokens.get_mode() == ThemeMode::Dark;
        let is_default_scheme: bool = tokens.get_scheme() == DesignScheme::Shadcn;
        let widget_bg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_WIDGET_BG)
        } else {
            Color::hex(CODE_FIND_LIGHT_WIDGET_BG)
        };
        let widget_border: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_WIDGET_BORDER)
        } else {
            Color::hex(CODE_FIND_LIGHT_WIDGET_BORDER)
        };
        let raw_widget_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_WIDGET_FG)
        } else {
            Color::hex(CODE_FIND_LIGHT_WIDGET_FG)
        };
        let widget_fg: Color = if contrast_ratio(raw_widget_fg, widget_bg) >= CONTRAST_MIN_TEXT {
            raw_widget_fg
        } else {
            palette.readable_foreground_with(raw_widget_fg, widget_bg)
        };
        let widget_shadow: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_SHADOW).with_alpha(150)
        } else {
            Color::hex(CODE_FIND_LIGHT_SHADOW).with_alpha(120)
        };
        let input_bg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_INPUT_BG)
        } else {
            Color::hex(CODE_FIND_LIGHT_INPUT_BG)
        };
        let input_border: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_INPUT_BORDER)
        } else {
            Color::hex(CODE_FIND_LIGHT_INPUT_BORDER)
        };
        let raw_input_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_INPUT_FG)
        } else {
            Color::hex(CODE_FIND_LIGHT_INPUT_FG)
        };
        let input_fg: Color = if contrast_ratio(raw_input_fg, input_bg) >= CONTRAST_MIN_TEXT {
            raw_input_fg
        } else {
            palette.readable_foreground_with(raw_input_fg, input_bg)
        };
        let input_placeholder: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_INPUT_PLACEHOLDER)
        } else {
            Color::hex(CODE_FIND_LIGHT_INPUT_PLACEHOLDER)
        };
        let eva_focus: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_FOCUS_BORDER)
        } else {
            Color::hex(CODE_FIND_LIGHT_FOCUS_BORDER)
        };
        let focus_border: Color = if is_default_scheme {
            eva_focus
        } else {
            palette.get_primary()
        };
        let eva_active_bg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_OPT_ACTIVE_BG).with_alpha(CODE_FIND_DARK_OPT_ACTIVE_BG_ALPHA)
        } else {
            Color::hex(CODE_FIND_LIGHT_OPT_ACTIVE_BG)
                .with_alpha(CODE_FIND_LIGHT_OPT_ACTIVE_BG_ALPHA)
        };
        let option_active_bg: Color = if is_default_scheme {
            eva_active_bg
        } else {
            let alpha: u8 = if is_dark {
                CODE_FIND_DARK_OPT_ACTIVE_BG_ALPHA
            } else {
                CODE_FIND_LIGHT_OPT_ACTIVE_BG_ALPHA
            };
            palette.get_primary().with_alpha(alpha)
        };
        let active_composited: Color = option_active_bg.blend_over(input_bg);
        let raw_active_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_OPT_ACTIVE_FG)
        } else {
            Color::hex(CODE_FIND_LIGHT_OPT_ACTIVE_FG)
        };
        let option_active_fg: Color =
            if contrast_ratio(raw_active_fg, active_composited) >= CONTRAST_MIN_TEXT {
                raw_active_fg
            } else {
                palette.readable_foreground_with(raw_active_fg, active_composited)
            };
        let option_hover_bg: Color = if is_default_scheme {
            if is_dark {
                Color::hex(CODE_FIND_DARK_OPT_HOVER_BG)
                    .with_alpha(CODE_FIND_DARK_OPT_HOVER_BG_ALPHA)
            } else {
                Color::hex(CODE_FIND_LIGHT_OPT_HOVER_BG)
                    .with_alpha(CODE_FIND_LIGHT_OPT_HOVER_BG_ALPHA)
            }
        } else {
            let hover_alpha: u8 = if is_dark { 96 } else { 52 };
            palette.get_primary().with_alpha(hover_alpha)
        };
        let raw_icon_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_ICON_FG)
        } else {
            Color::hex(CODE_FIND_LIGHT_ICON_FG)
        };
        let icon_fg: Color = if contrast_ratio(raw_icon_fg, widget_bg) >= CONTRAST_MIN_TEXT {
            raw_icon_fg
        } else {
            palette.readable_foreground_with(raw_icon_fg, widget_bg)
        };
        let disabled_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_DISABLED_FG).with_alpha(CODE_FIND_DARK_DISABLED_FG_ALPHA)
        } else {
            Color::hex(CODE_FIND_LIGHT_DISABLED_FG).with_alpha(CODE_FIND_LIGHT_DISABLED_FG_ALPHA)
        };
        let raw_error_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_ERROR_FG)
        } else {
            Color::hex(CODE_FIND_LIGHT_ERROR_FG)
        };
        let error_fg: Color = if contrast_ratio(raw_error_fg, widget_bg) >= CONTRAST_MIN_TEXT {
            raw_error_fg
        } else {
            palette.readable_foreground_with(raw_error_fg, widget_bg)
        };
        let match_current_bg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG)
        } else {
            Color::hex(CODE_FIND_LIGHT_MATCH_CURRENT_BG)
        };
        let match_current_fg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_MATCH_CURRENT_FG)
        } else {
            Color::hex(CODE_FIND_LIGHT_MATCH_CURRENT_FG)
        };
        let match_other_bg: Color = if is_dark {
            Color::hex(CODE_FIND_DARK_MATCH_OTHER_BG)
        } else {
            Color::hex(CODE_FIND_LIGHT_MATCH_OTHER_BG)
        };
        let widget_radius: f32 = if is_default_scheme {
            CODE_FIND_RADIUS_PX
        } else {
            geometry.get_radius_sm().clamp(2.0, 10.0)
        };
        let button_radius: f32 = if is_default_scheme {
            CODE_FIND_BTN_RADIUS_PX
        } else {
            (widget_radius - 2.0).clamp(2.0, 6.0)
        };
        Self {
            widget_bg,
            widget_border,
            widget_fg,
            widget_shadow,
            input_bg,
            input_border,
            input_fg,
            input_placeholder,
            focus_border,
            option_active_bg,
            option_active_fg,
            option_hover_bg,
            icon_fg,
            disabled_fg,
            error_fg,
            match_current_bg,
            match_current_fg,
            match_other_bg,
            widget_radius,
            button_radius,
        }
    }
}

/// Accessors for [`CodeFindResult`].
impl CodeFindResult {
    /// Returns any regular-expression syntax error reported during search evaluation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Evaluated search result.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error message when regex compilation failed.
    #[must_use]
    pub fn regex_error(&self) -> Option<&str> {
        let Self { regex_error, .. } = self;
        regex_error.as_deref()
    }
}

/// Query execution, navigation, option toggles, and formatting helpers for [`CodeFindState`].
impl CodeFindState {
    /// Searches an ordered slice of source lines with the given query and VS Code find options.
    ///
    /// # Arguments
    ///
    /// - `&[&str]` - Logical source lines to search.
    /// - `&str` - Search query string.
    /// - `CodeFindOptions` - Active Match Case, Whole Word, and Regex toggles.
    ///
    /// # Returns
    ///
    /// - `CodeFindResult` - Ordered document matches or regex compilation error.
    #[must_use]
    pub fn search_lines(lines: &[&str], query: &str, options: CodeFindOptions) -> CodeFindResult {
        search_lines_internal(lines, query, options, 0)
    }

    /// Searches raw multi-line source code with the given query and VS Code find options.
    ///
    /// # Arguments
    ///
    /// - `&str` - Multi-line source text.
    /// - `&str` - Search query string.
    /// - `CodeFindOptions` - Active Match Case, Whole Word, and Regex toggles.
    ///
    /// # Returns
    ///
    /// - `CodeFindResult` - Ordered document matches or regex compilation error.
    #[must_use]
    pub fn search_code(code: &str, query: &str, options: CodeFindOptions) -> CodeFindResult {
        search_code_text_internal(code, query, options)
    }

    /// Returns any active regular-expression compilation error message.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active find widget state.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error description when the regex query is invalid.
    #[must_use]
    pub fn regex_error(&self) -> Option<&str> {
        let Self { regex_error, .. } = self;
        regex_error.as_deref()
    }

    /// Returns `true` when at least one search match exists.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active find widget state.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `matches` is non-empty.
    #[must_use]
    pub fn has_matches(&self) -> bool {
        !self.get_matches().is_empty()
    }

    /// Returns the currently selected match if any matches exist.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active find widget state.
    ///
    /// # Returns
    ///
    /// - `Option<CodeFindMatch>` - Active match descriptor.
    #[must_use]
    pub fn active_match(&self) -> Option<CodeFindMatch> {
        let matches: &Vec<CodeFindMatch> = self.get_matches();
        if matches.is_empty() {
            return None;
        }
        let idx: usize = self.get_active_index().min(matches.len() - 1);
        Some(matches[idx])
    }

    /// Formats the VS Code match counter text (`""` when query empty, `"No results"` when zero hits, or `"1 of N"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active find widget state.
    /// - `&UiI18nStrings` - Active localized UI strings.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted counter caption.
    #[must_use]
    pub fn counter_label(&self, i18n: &UiI18nStrings) -> String {
        if self.get_query().is_empty() {
            return i18n.get_find_no_results().to_string();
        }
        let total: usize = self.get_matches().len();
        if total == 0 {
            return i18n.get_find_no_results().to_string();
        }
        let cur: usize = self.get_active_index().min(total - 1) + 1;
        format!("{cur}{}{total}", i18n.get_find_of_sep())
    }

    /// Replaces the current match list and error message while clamping or preserving `active_index`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable find widget state.
    /// - `CodeFindResult` - Freshly evaluated match result.
    pub fn apply_search(&mut self, result: CodeFindResult) {
        let CodeFindResult {
            matches,
            regex_error,
        } = result;
        let next_idx: usize = if matches.is_empty() {
            0
        } else {
            self.get_active_index().min(matches.len() - 1)
        };
        let _: &mut Self = self
            .set_matches(matches)
            .set_active_index(next_idx)
            .set_regex_error(regex_error);
    }

    /// Advances `active_index` to the next match with wrap-around and returns the new active match.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable find widget state.
    ///
    /// # Returns
    ///
    /// - `Option<CodeFindMatch>` - Newly selected match, or `None` when zero matches exist.
    pub fn step_next(&mut self) -> Option<CodeFindMatch> {
        let total: usize = self.get_matches().len();
        if total == 0 {
            return None;
        }
        let next: usize = (self.get_active_index() + 1) % total;
        let _: &mut Self = self.set_active_index(next);
        self.active_match()
    }

    /// Moves `active_index` to the previous match with wrap-around and returns the new active match.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable find widget state.
    ///
    /// # Returns
    ///
    /// - `Option<CodeFindMatch>` - Newly selected match, or `None` when zero matches exist.
    pub fn step_prev(&mut self) -> Option<CodeFindMatch> {
        let total: usize = self.get_matches().len();
        if total == 0 {
            return None;
        }
        let cur: usize = self.get_active_index().min(total - 1);
        let prev: usize = if cur == 0 { total - 1 } else { cur - 1 };
        let _: &mut Self = self.set_active_index(prev);
        self.active_match()
    }

    /// Toggles the `Match Case` (`Aa`) search option.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable find widget state.
    pub fn toggle_match_case(&mut self) {
        let mut opts: CodeFindOptions = self.get_options();
        let next_val: bool = !opts.get_match_case();
        let _: &mut CodeFindOptions = opts.set_match_case(next_val);
        let _: &mut Self = self.set_options(opts);
    }

    /// Toggles the `Match Whole Word` (`ab`) search option.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable find widget state.
    pub fn toggle_whole_word(&mut self) {
        let mut opts: CodeFindOptions = self.get_options();
        let next_val: bool = !opts.get_whole_word();
        let _: &mut CodeFindOptions = opts.set_whole_word(next_val);
        let _: &mut Self = self.set_options(opts);
    }

    /// Toggles the `Use Regular Expression` (`.*`) search option.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable find widget state.
    pub fn toggle_use_regex(&mut self) {
        let mut opts: CodeFindOptions = self.get_options();
        let next_val: bool = !opts.get_use_regex();
        let _: &mut CodeFindOptions = opts.set_use_regex(next_val);
        let _: &mut Self = self.set_options(opts);
    }
}
