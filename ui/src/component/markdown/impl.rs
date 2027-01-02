use super::*;

/// Resolution, display, and conversion methods for `EuvCodeLanguage`.
impl EuvCodeLanguage {
    /// Returns the canonical lowercase identifier for built-in variants or the trimmed raw string for `Custom`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code language reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Canonical language identifier (`""` for `Auto`).
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => CODE_LANG_AUTO_ID,
            Self::Custom(raw) => raw.as_str(),
            other => {
                for (variant, canonical, _, _) in CODE_LANGUAGE_ENTRIES.iter() {
                    if variant == other {
                        return canonical;
                    }
                }
                CODE_DEFAULT_LANG
            }
        }
    }

    /// Returns the human-readable display name for built-in variants or the raw passthrough string for `Custom`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code language reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Human-readable language display name.
    #[must_use]
    pub fn display_name(&self) -> &str {
        match self {
            Self::Auto => CODE_LANG_AUTO_DISPLAY,
            Self::Custom(raw) => raw.as_str(),
            other => {
                for (variant, _, display, _) in CODE_LANGUAGE_ENTRIES.iter() {
                    if variant == other {
                        return display;
                    }
                }
                CODE_DEFAULT_LANG
            }
        }
    }

    /// Returns `true` when this language is `EuvCodeLanguage::Auto`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code language reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Auto`.
    #[inline(always)]
    #[must_use]
    pub fn is_auto(&self) -> bool {
        matches!(self, Self::Auto)
    }

    /// Returns `true` when this language is a `Custom(...)` passthrough value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code language reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Custom`.
    #[inline(always)]
    #[must_use]
    pub fn is_custom(&self) -> bool {
        matches!(self, Self::Custom(_))
    }

    /// Maps this `EuvCodeLanguage` onto the Eva Bold tokenizer's pre-resolved `CodeLang`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code language reference.
    ///
    /// # Returns
    ///
    /// - `CodeLang` - Pre-resolved syntax tokenizer language.
    #[inline(always)]
    #[must_use]
    pub(crate) fn to_code_lang(&self) -> CodeLang {
        match self {
            Self::Rust => CodeLang::Rust,
            Self::Diff => CodeLang::Diff,
            Self::Json | Self::Jsonc | Self::Json5 => CodeLang::Json,
            Self::Toml | Self::Ini | Self::Env | Self::Properties => CodeLang::Toml,
            Self::Yaml => CodeLang::Yaml,
            _ => CodeLang::Generic,
        }
    }

    /// Matches `raw` case-insensitively against known built-in `EuvCodeLanguage` entries without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw language identifier, alias, or file extension.
    ///
    /// # Returns
    ///
    /// - `Option<&'static Self>` - Reference to the matching built-in variant, or `None` when blank or unknown.
    #[must_use]
    pub(crate) fn lookup_known(raw: &str) -> Option<&'static Self> {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        for (variant, canonical, _, aliases) in CODE_LANGUAGE_ENTRIES.iter() {
            if trimmed.eq_ignore_ascii_case(canonical)
                || aliases
                    .iter()
                    .any(|alias: &&str| trimmed.eq_ignore_ascii_case(alias))
            {
                return Some(variant);
            }
        }
        None
    }

    /// Resolves a filename or path (such as `"src/main.rs"`, `"Dockerfile"`, or `"Cargo.toml"`) into a matching `EuvCodeLanguage`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Filename or file path.
    ///
    /// # Returns
    ///
    /// - `Self` - Matched built-in language, or `Self::Auto` when unrecognized.
    #[must_use]
    pub fn from_filename(filename: &str) -> Self {
        let trimmed: &str = filename.trim().trim_end_matches([')', ']', '>']).trim();
        let base: &str = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
        if base.eq_ignore_ascii_case(CODE_FILE_DOCKERFILE) {
            return Self::Dockerfile;
        }
        if base.eq_ignore_ascii_case(CODE_FILE_MAKEFILE) {
            return Self::Makefile;
        }
        if base.eq_ignore_ascii_case(CODE_FILE_CMAKELISTS) {
            return Self::CMake;
        }
        if base.eq_ignore_ascii_case(CODE_FILE_JENKINSFILE) {
            return Self::Jenkinsfile;
        }
        if let Some((_, ext)) = base.rsplit_once('.')
            && !ext.is_empty()
            && let Some(resolved) = Self::lookup_known(ext)
        {
            return resolved.clone();
        }
        Self::Auto
    }
}

/// Case-insensitive string parser into `EuvCodeLanguage` with lossless `Custom(String)` passthrough.
impl From<&str> for EuvCodeLanguage {
    /// Parses `raw` into a known built-in `EuvCodeLanguage` variant (matching canonical names and aliases case-insensitively), `Auto` when blank, or `Custom(trimmed)` for unmaintained languages.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw language identifier or alias.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved `EuvCodeLanguage`.
    fn from(raw: &str) -> Self {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return Self::Auto;
        }
        Self::lookup_known(trimmed)
            .cloned()
            .unwrap_or_else(|| Self::Custom(trimmed.to_string()))
    }
}

/// Owned `String` conversion into `EuvCodeLanguage` preserving unmaintained tags in `Custom(String)`.
impl From<String> for EuvCodeLanguage {
    /// Converts an owned `String` into a built-in `EuvCodeLanguage` variant or lossless `Custom(String)`.
    ///
    /// # Arguments
    ///
    /// - `String` - Owned language identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved `EuvCodeLanguage`.
    fn from(raw: String) -> Self {
        Self::from(raw.as_str())
    }
}

/// `fmt::Display` formatting for `EuvCodeLanguage` using `as_str()`.
impl fmt::Display for EuvCodeLanguage {
    /// Writes the canonical or custom language identifier to `formatter`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code language reference.
    /// - `&mut fmt::Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting result.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Zero-allocation language resolver for `CodeLang`.
impl CodeLang {
    /// Resolves a raw language hint string into its `CodeLang` variant without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw language hint (e.g. `"rust"`, `"JSON"`, `"diff"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-resolved `CodeLang` variant.
    #[inline(always)]
    #[must_use]
    pub fn from_name(language: &str) -> Self {
        EuvCodeLanguage::lookup_known(language)
            .map(EuvCodeLanguage::to_code_lang)
            .unwrap_or(Self::Generic)
    }
}

/// Exact VS Code `Eva Light Bold` / `Eva Dark Bold` palette resolution for `CodeThemePalette`.
impl CodeThemePalette {
    /// Resolves the exact VS Code `Eva Light Bold` or `Eva Dark Bold` palette for `mode`.
    ///
    /// # Arguments
    ///
    /// - `ThemeMode` - Active light or dark theme mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Exact Eva theme color palette.
    #[inline(always)]
    #[must_use]
    pub fn resolve(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                theme_name: CODE_THEME_LABEL_LIGHT,
                background: Color::hex(EVA_LIGHT_BG),
                header_bg: Color::hex(EVA_LIGHT_HEADER_BG),
                border: Color::hex(EVA_LIGHT_BORDER),
                foreground: Color::hex(EVA_LIGHT_FG),
                line_number: Color::hex(EVA_LIGHT_LINE_NUM),
                line_number_active: Color::hex(EVA_LIGHT_LINE_NUM_ACTIVE),
                line_highlight: Color::hex(EVA_LIGHT_LINE_HL),
                comment: Color::hex(EVA_LIGHT_COMMENT),
                keyword: Color::hex(EVA_LIGHT_KEYWORD),
                control: Color::hex(EVA_LIGHT_CONTROL),
                self_keyword: Color::hex(EVA_LIGHT_SELF),
                operator: Color::hex(EVA_LIGHT_OPERATOR),
                string: Color::hex(EVA_LIGHT_STRING),
                escape: Color::hex(EVA_LIGHT_ESCAPE),
                number: Color::hex(EVA_LIGHT_NUMBER),
                constant: Color::hex(EVA_LIGHT_CONSTANT),
                function: Color::hex(EVA_LIGHT_FUNCTION),
                ty: Color::hex(EVA_LIGHT_TYPE),
                primitive: Color::hex(EVA_LIGHT_PRIMITIVE),
                parameter: Color::hex(EVA_LIGHT_PARAM),
                property: Color::hex(EVA_LIGHT_PROPERTY),
                punctuation: Color::hex(EVA_LIGHT_PUNCT).with_alpha(EVA_LIGHT_PUNCT_ALPHA),
                punct_colon: Color::hex(EVA_LIGHT_PUNCT_COLON),
                punct_semi: Color::hex(EVA_LIGHT_PUNCT_SEMI),
                punct_dot: Color::hex(EVA_LIGHT_PUNCT_DOT).with_alpha(EVA_LIGHT_PUNCT_DOT_ALPHA),
                inline_code_bg: Color::hex(EVA_LIGHT_INLINE_CODE_BG),
                inline_code_fg: Color::hex(EVA_LIGHT_INLINE_CODE_FG),
                quote_bg: Color::hex(EVA_LIGHT_QUOTE_BG),
                quote_border: Color::hex(EVA_LIGHT_QUOTE_BORDER),
                link: Color::hex(EVA_LIGHT_LINK),
                diff_add: Color::hex(EVA_LIGHT_DIFF_ADD),
                diff_gutter_add: Color::hex(EVA_LIGHT_DIFF_ADD),
                diff_del: Color::hex(EVA_LIGHT_DIFF_DEL),
                diff_header: Color::hex(EVA_LIGHT_DIFF_HEADER),
                diff_add_line: Color::hex(EVA_LIGHT_DIFF_ADD)
                    .with_alpha(EVA_LIGHT_DIFF_ADD_LINE_ALPHA),
                diff_add_text: Color::hex(EVA_LIGHT_DIFF_ADD)
                    .with_alpha(EVA_LIGHT_DIFF_ADD_TEXT_ALPHA),
                diff_del_line: Color::hex(EVA_LIGHT_DIFF_DEL)
                    .with_alpha(EVA_LIGHT_DIFF_DEL_LINE_ALPHA),
                diff_del_text: Color::hex(EVA_LIGHT_DIFF_DEL)
                    .with_alpha(EVA_LIGHT_DIFF_DEL_TEXT_ALPHA),
                diff_diagonal: Color::hex(EVA_LIGHT_DIFF_DIAGONAL),
                diff_unchanged_bg: Color::hex(EVA_LIGHT_DIFF_UNCHANGED_BG),
                diff_unchanged_fg: Color::hex(EVA_LIGHT_DIFF_UNCHANGED_FG),
                brackets: [
                    Color::hex(EVA_LIGHT_BRACKETS_RGB[0]).with_alpha(EVA_LIGHT_PUNCT_DOT_ALPHA),
                    Color::hex(EVA_LIGHT_BRACKETS_RGB[1]),
                    Color::hex(EVA_LIGHT_BRACKETS_RGB[2]),
                    Color::hex(EVA_LIGHT_BRACKETS_RGB[3]),
                    Color::hex(EVA_LIGHT_BRACKETS_RGB[4]),
                    Color::hex(EVA_LIGHT_BRACKETS_RGB[5]),
                ],
            },
            ThemeMode::Dark => Self {
                theme_name: CODE_THEME_LABEL_DARK,
                background: Color::hex(EVA_DARK_BG),
                header_bg: Color::hex(EVA_DARK_HEADER_BG),
                border: Color::hex(EVA_DARK_BORDER),
                foreground: Color::hex(EVA_DARK_FG),
                line_number: Color::hex(EVA_DARK_LINE_NUM),
                line_number_active: Color::hex(EVA_DARK_LINE_NUM_ACTIVE),
                line_highlight: Color::hex(EVA_DARK_LINE_HL),
                comment: Color::hex(EVA_DARK_COMMENT),
                keyword: Color::hex(EVA_DARK_KEYWORD),
                control: Color::hex(EVA_DARK_CONTROL),
                self_keyword: Color::hex(EVA_DARK_SELF),
                operator: Color::hex(EVA_DARK_OPERATOR),
                string: Color::hex(EVA_DARK_STRING),
                escape: Color::hex(EVA_DARK_ESCAPE),
                number: Color::hex(EVA_DARK_NUMBER),
                constant: Color::hex(EVA_DARK_CONSTANT),
                function: Color::hex(EVA_DARK_FUNCTION),
                ty: Color::hex(EVA_DARK_TYPE),
                primitive: Color::hex(EVA_DARK_PRIMITIVE),
                parameter: Color::hex(EVA_DARK_PARAM),
                property: Color::hex(EVA_DARK_PROPERTY),
                punctuation: Color::hex(EVA_DARK_PUNCT),
                punct_colon: Color::hex(EVA_DARK_PUNCT_COLON),
                punct_semi: Color::hex(EVA_DARK_PUNCT_SEMI),
                punct_dot: Color::hex(EVA_DARK_PUNCT_DOT),
                inline_code_bg: Color::hex(EVA_DARK_INLINE_CODE_BG),
                inline_code_fg: Color::hex(EVA_DARK_INLINE_CODE_FG),
                quote_bg: Color::hex(EVA_DARK_QUOTE_BG),
                quote_border: Color::hex(EVA_DARK_QUOTE_BORDER),
                link: Color::hex(EVA_DARK_LINK),
                diff_add: Color::hex(EVA_DARK_DIFF_ADD),
                diff_gutter_add: Color::hex(EVA_DARK_DIFF_GUTTER_ADD),
                diff_del: Color::hex(EVA_DARK_DIFF_DEL),
                diff_header: Color::hex(EVA_DARK_DIFF_HEADER),
                diff_add_line: Color::hex(EVA_DARK_DIFF_ADD)
                    .with_alpha(EVA_DARK_DIFF_ADD_LINE_ALPHA),
                diff_add_text: Color::hex(EVA_DARK_DIFF_ADD)
                    .with_alpha(EVA_DARK_DIFF_ADD_TEXT_ALPHA),
                diff_del_line: Color::hex(EVA_DARK_DIFF_DEL)
                    .with_alpha(EVA_DARK_DIFF_DEL_LINE_ALPHA),
                diff_del_text: Color::hex(EVA_DARK_DIFF_DEL)
                    .with_alpha(EVA_DARK_DIFF_DEL_TEXT_ALPHA),
                diff_diagonal: Color::hex(EVA_DARK_DIFF_DIAGONAL),
                diff_unchanged_bg: Color::hex(EVA_DARK_DIFF_UNCHANGED_BG),
                diff_unchanged_fg: Color::hex(EVA_DARK_DIFF_UNCHANGED_FG),
                brackets: [
                    Color::hex(EVA_DARK_BRACKETS_RGB[0]),
                    Color::hex(EVA_DARK_BRACKETS_RGB[1]),
                    Color::hex(EVA_DARK_BRACKETS_RGB[2]),
                    Color::hex(EVA_DARK_BRACKETS_RGB[3]),
                    Color::hex(EVA_DARK_BRACKETS_RGB[4]),
                    Color::hex(EVA_DARK_BRACKETS_RGB[5]),
                ],
            },
        }
    }

    /// Returns the exact bracket pair color for nesting slot `slot % 6`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resolved Eva palette reference.
    /// - `u8` - Zero-based nesting depth slot.
    ///
    /// # Returns
    ///
    /// - `Color` - Exact `editorBracketHighlight.foreground1..6` color.
    #[inline(always)]
    #[must_use]
    pub fn bracket_color(&self, slot: u8) -> Color {
        self.get_brackets()[(slot as usize) % 6]
    }

    /// Returns whether `kind` renders in italic style in VS Code `Eva Light Bold` / `Eva Dark Bold`.
    ///
    /// # Arguments
    ///
    /// - `CodeTokenKind` - Token classification.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when italic (`CodeTokenKind::Comment`).
    #[inline(always)]
    #[must_use]
    pub const fn token_is_italic(kind: CodeTokenKind) -> bool {
        matches!(kind, CodeTokenKind::Comment)
    }

    /// Returns whether opaque background `bg` is one of the authentic VS Code `Eva Light Bold` / `Eva Dark Bold` code or diff editor surfaces.
    ///
    /// # Arguments
    ///
    /// - `Color` - Effective composited opaque background color.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `bg` matches an Eva Light/Dark Bold code editor, inline code, or diff row/word tint surface.
    #[must_use]
    pub fn is_eva_editor_surface(bg: Color) -> bool {
        let rgb: (u8, u8, u8) = (bg.get_red(), bg.get_green(), bg.get_blue());
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let eva: Self = Self::resolve(mode);
            let base: Color = eva.get_background();
            let surfaces: [Color; 9] = [
                base,
                eva.get_header_bg(),
                eva.get_line_highlight(),
                eva.get_inline_code_bg(),
                eva.get_diff_unchanged_bg(),
                blend_over(eva.get_diff_add_line(), base),
                blend_over(eva.get_diff_add_text(), base),
                blend_over(eva.get_diff_del_line(), base),
                blend_over(eva.get_diff_del_text(), base),
            ];
            for candidate in surfaces.into_iter() {
                if rgb.0.abs_diff(candidate.get_red()) <= 1
                    && rgb.1.abs_diff(candidate.get_green()) <= 1
                    && rgb.2.abs_diff(candidate.get_blue()) <= 1
                {
                    return true;
                }
            }
        }
        false
    }

    /// Returns `(Color, FontWeight)` matching the exact VS Code `Eva Light Bold` / `Eva Dark Bold` TextMate rule for `kind`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resolved Eva palette reference.
    /// - `CodeTokenKind` - Token classification.
    ///
    /// # Returns
    ///
    /// - `(Color, FontWeight)` - Exact token color and font weight.
    #[inline(always)]
    #[must_use]
    pub fn token_style(&self, kind: CodeTokenKind) -> (Color, FontWeight) {
        match kind {
            CodeTokenKind::Plain => (self.get_foreground(), FontWeight::Normal),
            CodeTokenKind::Keyword => (self.get_keyword(), FontWeight::Bold),
            CodeTokenKind::Control => (self.get_control(), FontWeight::Bold),
            CodeTokenKind::Constant => (self.get_number(), FontWeight::Normal),
            CodeTokenKind::SelfKeyword => (self.get_self_keyword(), FontWeight::Bold),
            CodeTokenKind::Operator | CodeTokenKind::AssignOperator => {
                (self.get_operator(), FontWeight::Normal)
            }
            CodeTokenKind::Type => (self.get_ty(), FontWeight::Normal),
            CodeTokenKind::PrimitiveType => (self.get_primitive(), FontWeight::Normal),
            CodeTokenKind::Function | CodeTokenKind::Macro => {
                (self.get_function(), FontWeight::Bold)
            }
            CodeTokenKind::LifetimePunct => (self.get_function(), FontWeight::Normal),
            CodeTokenKind::String => (self.get_string(), FontWeight::Normal),
            CodeTokenKind::Escape => (self.get_escape(), FontWeight::Normal),
            CodeTokenKind::Number => (self.get_number(), FontWeight::Normal),
            CodeTokenKind::Parameter => (self.get_parameter(), FontWeight::Normal),
            CodeTokenKind::Comment => (self.get_comment(), FontWeight::Normal),
            CodeTokenKind::Property => (self.get_property(), FontWeight::Normal),
            CodeTokenKind::Punctuation => (self.get_punctuation(), FontWeight::Normal),
            CodeTokenKind::Colon => (self.get_punct_colon(), FontWeight::Normal),
            CodeTokenKind::Terminator => (self.get_punct_semi(), FontWeight::Normal),
            CodeTokenKind::AccessorDot => (self.get_punct_dot(), FontWeight::Bold),
            CodeTokenKind::Bracket(slot) => (self.bracket_color(slot), FontWeight::Normal),
            CodeTokenKind::DiffAdd => (self.get_diff_add(), FontWeight::Normal),
            CodeTokenKind::DiffDel => (self.get_diff_del(), FontWeight::Normal),
            CodeTokenKind::DiffHeader => (self.get_diff_header(), FontWeight::Normal),
            CodeTokenKind::Custom(color) => (color, FontWeight::Normal),
        }
    }
}

/// Optional checkbox state accessor for `EuvMarkdownListItem`.
impl EuvMarkdownListItem {
    /// Returns the optional GFM checkbox state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - List item reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - `Some(checked)` for checklist items, `None` otherwise.
    #[must_use]
    pub fn checked_state(&self) -> Option<bool> {
        let Self { checked, .. } = *self;
        checked
    }
}

/// Constructors for custom `EuvCodeBlock` header actions.
impl EuvCodeBlockAction {
    /// Creates an icon-only top-right header action button with an accessible label and click callback.
    ///
    /// # Arguments
    ///
    /// - `EuvIconName` - Native vector icon glyph rendered inside the button.
    /// - `LabelStr` - Accessible button label.
    /// - `CallbackFn` - Click callback invoked when the user activates this action.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured icon-only header action descriptor.
    #[must_use]
    pub fn icon<LabelStr, CallbackFn>(
        icon: EuvIconName,
        label: LabelStr,
        on_click: CallbackFn,
    ) -> Self
    where
        LabelStr: Into<String>,
        CallbackFn: Fn(&Event) + 'static,
    {
        Self {
            label: label.into(),
            icon: Some(icon),
            show_label: false,
            on_click: Some(Rc::new(on_click)),
        }
    }

    /// Creates a text-labeled top-right header action button with a click callback.
    ///
    /// # Arguments
    ///
    /// - `LabelStr` - Visible and accessible button label.
    /// - `CallbackFn` - Click callback invoked when the user activates this action.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured text-labeled header action descriptor.
    #[must_use]
    pub fn text<LabelStr, CallbackFn>(label: LabelStr, on_click: CallbackFn) -> Self
    where
        LabelStr: Into<String>,
        CallbackFn: Fn(&Event) + 'static,
    {
        Self {
            label: label.into(),
            icon: None,
            show_label: true,
            on_click: Some(Rc::new(on_click)),
        }
    }

    /// Creates an icon-and-text top-right header action button with a click callback.
    ///
    /// # Arguments
    ///
    /// - `EuvIconName` - Native vector icon glyph rendered before the label.
    /// - `LabelStr` - Visible and accessible button label.
    /// - `CallbackFn` - Click callback invoked when the user activates this action.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured icon-and-text header action descriptor.
    #[must_use]
    pub fn icon_text<LabelStr, CallbackFn>(
        icon: EuvIconName,
        label: LabelStr,
        on_click: CallbackFn,
    ) -> Self
    where
        LabelStr: Into<String>,
        CallbackFn: Fn(&Event) + 'static,
    {
        Self {
            label: label.into(),
            icon: Some(icon),
            show_label: true,
            on_click: Some(Rc::new(on_click)),
        }
    }
}

/// Line-offset and 64-line tokenizer-checkpoint indexing methods for `CodeBlockVirtualIndex`.
impl CodeBlockVirtualIndex {
    /// Scans `code` once in O(N) bytes to record exact line byte ranges and maximum column width without creating any `SceneNode`s.
    ///
    /// # Arguments
    ///
    /// - `Rc<str>` - Immutable source code buffer.
    /// - `CodeLang` - Pre-resolved syntax highlighting language.
    ///
    /// # Returns
    ///
    /// - `Self` - Indexed virtual code table with initial checkpoint at line `0`.
    #[must_use]
    pub(crate) fn new(code: Rc<str>, lang: CodeLang) -> Self {
        let bytes: &[u8] = code.as_bytes();
        let est_lines: usize = (bytes.len() / 32).max(1);
        let mut line_ranges: Vec<(usize, usize)> = Vec::with_capacity(est_lines);
        let mut max_cols: usize = 0;
        let mut line_start: usize = 0;
        let mut idx: usize = 0;
        while idx < bytes.len() {
            if bytes[idx] == b'\n' {
                let mut line_end: usize = idx;
                if line_end > line_start && bytes[line_end - 1] == b'\r' {
                    line_end -= 1;
                }
                let slice: &str = &code[line_start..line_end];
                let cols: usize = Self::measure_line_cols(slice);
                if cols > max_cols {
                    max_cols = cols;
                }
                line_ranges.push((line_start, line_end));
                line_start = idx + 1;
            }
            idx += 1;
        }
        if line_start < bytes.len() || line_ranges.is_empty() {
            let mut line_end: usize = bytes.len();
            if line_end > line_start && bytes[line_end - 1] == b'\r' {
                line_end -= 1;
            }
            let slice: &str = &code[line_start..line_end];
            let cols: usize = Self::measure_line_cols(slice);
            if cols > max_cols {
                max_cols = cols;
            }
            line_ranges.push((line_start, line_end));
        }
        Self {
            code,
            lang,
            line_ranges,
            max_cols,
            checkpoints: RefCell::new(vec![CodeTokenizerState::default()]),
        }
    }

    /// Estimates monospace visual column count for a single line (counting tabs as 2 spaces).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source code line slice.
    ///
    /// # Returns
    ///
    /// - `usize` - Visual column width.
    #[must_use]
    fn measure_line_cols(line: &str) -> usize {
        if line.is_ascii() {
            let mut cols: usize = line.len();
            for byte_val in line.bytes() {
                if byte_val == b'\t' {
                    cols += 1;
                }
            }
            cols
        } else {
            line.chars()
                .map(|ch: char| {
                    if ch == '\t' {
                        2
                    } else if ch.is_ascii() {
                        1
                    } else {
                        2
                    }
                })
                .sum()
        }
    }

    /// Returns total logical line count in the indexed source buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Total line count (`>= 1`).
    #[must_use]
    pub fn line_count(&self) -> usize {
        let Self { line_ranges, .. } = self;
        line_ranges.len()
    }

    /// Returns the maximum monospace column width observed across all lines.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Maximum line width in monospace columns.
    #[must_use]
    pub fn max_cols(&self) -> usize {
        let Self { max_cols, .. } = self;
        *max_cols
    }

    /// Returns the number of cached 64-line tokenizer state checkpoints materialized so far.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Cached checkpoint count (`>= 1`).
    #[must_use]
    pub fn checkpoint_count(&self) -> usize {
        let Self { checkpoints, .. } = self;
        checkpoints
            .try_borrow()
            .map(|guard: Ref<'_, Vec<CodeTokenizerState>>| guard.len())
            .unwrap_or(0)
    }

    /// Returns the borrowed source text for 0-based `line_idx` (or `""` if out of range).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    /// - `usize` - 0-based line index.
    ///
    /// # Returns
    ///
    /// - `&str` - Borrowed line slice.
    #[must_use]
    pub fn line_text(&self, line_idx: usize) -> &str {
        let Self {
            code, line_ranges, ..
        } = self;
        let Some(&(start, end)) = line_ranges.get(line_idx) else {
            return "";
        };
        &code[start..end]
    }

    /// Computes the exact cross-line `CodeTokenizerState` entering 0-based `line_idx` using lazily cached 64-line checkpoints.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    /// - `usize` - Target 0-based line index.
    ///
    /// # Returns
    ///
    /// - `CodeTokenizerState` - Exact tokenizer state entering `line_idx`.
    #[must_use]
    pub fn state_at_line(&self, line_idx: usize) -> CodeTokenizerState {
        let clamped_idx: usize = line_idx.min(self.line_count());
        let target_cp: usize = clamped_idx / CODE_TOKENIZER_CHECKPOINT_STRIDE;
        let base_state: CodeTokenizerState = {
            let Self {
                lang, checkpoints, ..
            } = self;
            if let Ok(mut guard) = checkpoints.try_borrow_mut() {
                if guard.is_empty() {
                    guard.push(CodeTokenizerState::default());
                }
                while guard.len() <= target_cp {
                    let prev_cp: usize = guard.len() - 1;
                    let mut st: CodeTokenizerState = guard[prev_cp];
                    let start_line: usize = prev_cp * CODE_TOKENIZER_CHECKPOINT_STRIDE;
                    let end_line: usize =
                        (start_line + CODE_TOKENIZER_CHECKPOINT_STRIDE).min(self.line_count());
                    for row_i in start_line..end_line {
                        let raw_line: &str = self.line_text(row_i);
                        let trimmed: &str = raw_line.trim_start_matches([' ', '\t']);
                        if !trimmed.is_empty() && trimmed.len() <= 2_048 {
                            scan_code_line_ranges_stateful(
                                trimmed,
                                *lang,
                                &mut st,
                                |_s: usize, _e: usize, _k: CodeTokenKind| {},
                            );
                        }
                    }
                    guard.push(st);
                }
                guard[target_cp]
            } else {
                CodeTokenizerState::default()
            }
        };
        let Self { lang, .. } = self;
        let mut cur_state: CodeTokenizerState = base_state;
        let cp_start: usize = target_cp * CODE_TOKENIZER_CHECKPOINT_STRIDE;
        for row_i in cp_start..clamped_idx {
            let raw_line: &str = self.line_text(row_i);
            let trimmed: &str = raw_line.trim_start_matches([' ', '\t']);
            if !trimmed.is_empty() && trimmed.len() <= 2_048 {
                scan_code_line_ranges_stateful(
                    trimmed,
                    *lang,
                    &mut cur_state,
                    |_s: usize, _e: usize, _k: CodeTokenKind| {},
                );
            }
        }
        cur_state
    }

    /// Tokenizes lines `[start_line..end_line)` using cached 64-line checkpoints, producing spans identical to full-file sequential highlighting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    /// - `usize` - Inclusive 0-based start line index.
    /// - `usize` - Exclusive 0-based end line index.
    ///
    /// # Returns
    ///
    /// - `Vec<(usize, Vec<CodeSpan>)>` - Highlighted `(line_index, spans)` pairs for the requested window.
    #[must_use]
    pub fn tokenize_window(
        &self,
        start_line: usize,
        end_line: usize,
    ) -> Vec<(usize, Vec<CodeSpan>)> {
        let end_clamped: usize = end_line.min(self.line_count());
        if start_line >= end_clamped {
            return Vec::new();
        }
        let Self { lang, .. } = self;
        let mut st: CodeTokenizerState = self.state_at_line(start_line);
        let mut out: Vec<(usize, Vec<CodeSpan>)> = Vec::with_capacity(end_clamped - start_line);
        for row_i in start_line..end_clamped {
            let spans: Vec<CodeSpan> =
                tokenize_code_line_stateful(self.line_text(row_i), *lang, &mut st);
            out.push((row_i, spans));
        }
        out
    }

    /// Computes the overscanned visible 0-based line range `[start..end)` for a given scroll offset and viewport height.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Index reference.
    /// - `f32` - Current vertical scroll offset in logical pixels.
    /// - `f32` - Visible scroll viewport height in logical pixels.
    /// - `f32` - Uniform row stride (`line_height + row_gap`) in logical pixels.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Half-open `[start, end)` line range to materialize.
    #[must_use]
    pub fn visible_range(&self, scroll_y: f32, viewport_h: f32, row_stride: f32) -> (usize, usize) {
        let total: usize = self.line_count();
        if total == 0 {
            return (0, 0);
        }
        let safe_stride: f32 = row_stride.max(1.0);
        let first_vis: usize = (scroll_y.max(0.0) / safe_stride).floor() as usize;
        let vis_count: usize = if viewport_h > 1.0 {
            (viewport_h / safe_stride).ceil() as usize
        } else {
            CODE_VIRTUAL_DEFAULT_VISIBLE_LINES
        };
        let start: usize = first_vis.saturating_sub(CODE_VIRTUAL_OVERSCAN_LINES);
        let end: usize = (first_vis + vis_count + CODE_VIRTUAL_OVERSCAN_LINES).min(total);
        (start.min(end), end)
    }
}

/// Fluent builder helpers for `EuvCodeBlock`.
impl EuvCodeBlock {
    /// Builds a standalone `CodeBlockVirtualIndex` for this code block's source and resolved language.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code block reference.
    ///
    /// # Returns
    ///
    /// - `CodeBlockVirtualIndex` - Indexed virtual line table with 64-line tokenizer checkpoints.
    #[must_use]
    pub fn build_virtual_index(&self) -> CodeBlockVirtualIndex {
        let Self { code, language, .. } = self;
        let code_lang: CodeLang = if language.is_auto() {
            CodeLang::from_name(infer_code_language(code))
        } else {
            language.to_code_lang()
        };
        CodeBlockVirtualIndex::new(Rc::from(code.as_str()), code_lang)
    }
    /// Sets the syntax-highlighting language using `EuvCodeLanguage` (e.g. `EuvCodeLanguage::Rust`, `EuvCodeLanguage::Custom("my-dsl".into())`, or any string convertible via `Into<EuvCodeLanguage>`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `LangValue` - Language value convertible into `EuvCodeLanguage`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn language<LangValue>(mut self, lang: LangValue) -> Self
    where
        LangValue: Into<EuvCodeLanguage>,
    {
        self.set_language(lang.into());
        self
    }

    /// Sets the filename used for automatic preview detection. Display it in the surrounding section when needed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `TextValue` - Display filename convertible into `String`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn filename<TextValue>(mut self, name: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_filename(Some(name.into()));
        self
    }

    /// Enables or disables the left line-number gutter.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - Whether line numbers are visible.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.set_show_line_numbers(show);
        self
    }

    /// Marks specific 1-based line numbers with VS Code Eva active-line highlight tint.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `Vec<usize>` - 1-based line indices to highlight.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn highlight_lines(mut self, lines: Vec<usize>) -> Self {
        self.set_highlight_lines(lines);
        self
    }

    /// Sets the maximum inline viewport height before vertical scrolling activates in `Fixed` and `AutoExpandWidth` modes.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `f32` - Maximum viewport height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn max_height(mut self, height: f32) -> Self {
        self.set_max_height(height);
        self
    }

    /// Sets the inline width and height sizing mode (`EuvCodeBlockSizeMode::AutoExpand` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `EuvCodeBlockSizeMode` - Sizing mode controlling automatic width/height expansion vs constrained scrolling.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn size_mode(mut self, mode: EuvCodeBlockSizeMode) -> Self {
        self.set_size_mode(mode);
        self
    }

    /// Configures whether the code block stretches to fill `100%` of its parent container height even when code has few lines.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to fill parent container height (ideal inside modals and split panes).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn fill_height(mut self, enabled: bool) -> Self {
        self.set_fill_height(enabled);
        self
    }

    /// Configures whether the code block starts collapsed to its single-line header bar until toggled (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to mount collapsed with the code body hidden, `false` to mount expanded.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn collapsed_by_default(mut self, collapsed: bool) -> Self {
        self.set_collapsed_by_default(collapsed);
        self
    }

    /// Controls whether the icon-only expand/collapse toggle button is shown in the top-right header (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to render the icon-only expand/collapse button, `false` to hide it.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn show_collapse_button(mut self, enabled: bool) -> Self {
        self.set_show_collapse_button(enabled);
        self
    }

    /// Controls whether the built-in fullscreen action button is shown in the top-right header (`true` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to render the built-in fullscreen button, `false` to omit it.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn show_fullscreen_button(mut self, enabled: bool) -> Self {
        self.set_show_fullscreen_button(Some(enabled));
        self
    }

    /// Replaces the custom top-right header action button list rendered after built-in toolbar actions.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `Vec<EuvCodeBlockAction>` - Ordered list of custom header actions.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn header_actions(mut self, actions: Vec<EuvCodeBlockAction>) -> Self {
        self.set_header_actions(actions);
        self
    }

    /// Appends one custom top-right header action button after built-in toolbar actions.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `EuvCodeBlockAction` - Custom header action descriptor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn header_action(mut self, action: EuvCodeBlockAction) -> Self {
        self.get_mut_header_actions().push(action);
        self
    }

    /// Configures whether previewable Markdown or HTML code blocks start in live Preview mode instead of Code mode (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to open directly in live Preview mode for Markdown/HTML blocks.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn default_preview(mut self, enabled: bool) -> Self {
        self.set_default_preview(enabled);
        self
    }

    /// Controls whether the header `Preview` / `Code` toggle is enabled for Markdown and HTML blocks (`true` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to show the live preview toggle for Markdown/HTML, `false` to disable previewing.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn allow_preview(mut self, allow: bool) -> Self {
        self.set_preview_disabled(!allow);
        self
    }

    /// Resolves whether this code block supports live native preview (`Markdown` or `Html`) from its language or filename.
    ///
    /// # Arguments
    ///
    /// - `&EuvCodeLanguage` - Explicit or `Auto` language configuration.
    /// - `Option<&str>` - Optional filename used when `language` is `Auto`.
    ///
    /// # Returns
    ///
    /// - `Option<CodePreviewKind>` - Matching preview mode, or `None` for non-previewable languages.
    #[must_use]
    pub(crate) fn resolve_preview_kind(
        language: &EuvCodeLanguage,
        filename: Option<&str>,
    ) -> Option<CodePreviewKind> {
        let effective: EuvCodeLanguage = if language.is_auto() {
            filename
                .map(EuvCodeLanguage::from_filename)
                .unwrap_or(EuvCodeLanguage::Auto)
        } else {
            language.clone()
        };
        match effective {
            EuvCodeLanguage::Markdown => Some(CodePreviewKind::Markdown),
            EuvCodeLanguage::Html => Some(CodePreviewKind::Html),
            _ => None,
        }
    }

    /// Sets the interactive text selection and copy mode for code lines (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `TextSelectMode` - Selection mode applied to code lines (header and line numbers remain non-selectable).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether the code lines inside the block are selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `bool` - `true` to enable native text selection, `false` to disable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a callback invoked when the user clicks the Copy button.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source code block.
    /// - `CallbackFn` - Copy handler receiving the raw code string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated code block.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_copy(Some(Rc::new(handler)));
        self
    }
    /// Mounts the fullscreen modal card for `EuvCodeBlock` when the user opens the fullscreen overlay.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active build context.
    /// - `ThemeTokens` - Base theme tokens.
    /// - `&Rc<str>` - Shared raw code string.
    /// - `CodeBlockFullscreenMeta` - Modal metadata `(code_lang, show_nums, fs_open, (inline_copy_btn, inline_copy_icon), select_mode)`.
    /// - `CodeBlockFullscreenExtra<'_>` - Highlight lines, shared copied flag, shared copy reset timer slot, active modal copy node handles, and optional copy callback.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted modal card node handle.
    fn mount_fullscreen_modal_card(
        ctx: &Context,
        tokens: ThemeTokens,
        modal_code_rc: &Rc<str>,
        meta: CodeBlockFullscreenMeta,
        extra: CodeBlockFullscreenExtra<'_>,
    ) -> NodeId {
        let (
            code_lang,
            show_nums,
            fs_open,
            (inline_copy_btn, inline_copy_txt),
            select_mode,
        ): CodeBlockFullscreenMeta = meta;
        let (
            _,
            copied_cell,
            copy_timer_slot,
            modal_copy_slot,
            modal_on_copy,
            inline_virtual_index,
        ): CodeBlockFullscreenExtra<'_> = extra;
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let live_palette: ThemePalette = live_tok.get_palette();
        let live_eva: CodeThemePalette = CodeThemePalette::resolve(live_tok.get_mode());
        let header_surface: SurfaceColors = resolve_toolbar_header_surface(live_palette);
        let action_surface: SurfaceColors =
            resolve_toolbar_action_surface(live_palette, false, false);
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let init_vp: Size = vp_sig.get_untracked();
        let init_fs: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(init_vp, safe_sig.get_untracked());
        let mut modal_scroll_st: Style = Style::default();
        modal_scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_align_items(AlignItems::Start);
        let init_extra_bottom: f32 = SPACE_MD + init_fs.get_body_padding().get_bottom();
        let scroll_secondary_style: Style = style! {
            modal_scroll_st
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(
                0.0,
                init_fs.get_body_padding().get_right(),
                0.0,
                init_fs.get_body_padding().get_left()
            ))
            Interact::StopScroll(Toggle::On)
        };
        let modal_find_sig: Signal<CodeFindState> = Signal::new(CodeFindState::default());
        let modal_line_est: usize = inline_virtual_index
            .map(|idx: &Rc<CodeBlockVirtualIndex>| idx.line_count())
            .unwrap_or_else(|| modal_code_rc.bytes().filter(|b: &u8| *b == b'\n').count() + 1);
        let modal_is_virtual: bool = modal_line_est > CODE_VIRTUAL_THRESHOLD_LINES;
        let (body_scroll_node, modal_h_scroll, modal_code_col, modal_gutter_col): (
            NodeId,
            NodeId,
            NodeId,
            Option<NodeId>,
        ) = if modal_is_virtual {
            let v_idx: Rc<CodeBlockVirtualIndex> =
                inline_virtual_index.map(Rc::clone).unwrap_or_else(|| {
                    Rc::new(CodeBlockVirtualIndex::new(
                        Rc::clone(modal_code_rc),
                        code_lang,
                    ))
                });
            let g_w: f32 = if show_nums {
                compute_code_gutter_width(v_idx.line_count(), CODE_MODAL_FONT_SIZE)
            } else {
                0.0
            };
            let est_vp_h: f32 = if init_vp.get_height() > 64.0 {
                (init_vp.get_height() - 48.0).max(240.0)
            } else {
                CODE_DEFAULT_MAX_HEIGHT * 2.0
            };
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let sv: NodeId = tree.create_scroll_view(scroll_secondary_style);
                    let (body_row, h_scroll_id, code_col_id): (NodeId, NodeId, NodeId) =
                        mount_code_virtual_body_with_find_in_tree(
                            tree,
                            ctx,
                            sv,
                            v_idx,
                            live_eva,
                            (
                                g_w,
                                show_nums,
                                select_mode,
                                true,
                                CODE_MODAL_FONT_SIZE,
                                est_vp_h,
                            ),
                            Some((modal_find_sig, tokens)),
                        );
                    let gutter_col_opt: Option<NodeId> = tree
                        .children_iter(body_row)
                        .next()
                        .filter(|first_id: &NodeId| *first_id != h_scroll_id);
                    if let Some(code_node) = tree.get_node_mut(code_col_id) {
                        let _: &mut LayoutStyle = code_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(Edges::new(0.0, 0.0, init_extra_bottom, 0.0));
                    }
                    if let Some(g_id) = gutter_col_opt
                        && let Some(gutter_node) = tree.get_node_mut(g_id)
                    {
                        let _: &mut LayoutStyle = gutter_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(Edges::new(
                                CODE_BODY_PAD_Y,
                                0.0,
                                CODE_BODY_PAD_Y + init_extra_bottom,
                                0.0,
                            ));
                    }
                    tree.append_child(sv, body_row);
                    (sv, h_scroll_id, code_col_id, gutter_col_opt)
                },
                (
                    NodeId::default(),
                    NodeId::default(),
                    NodeId::default(),
                    None,
                ),
            )
        } else {
            let (modal_body_row, code_col_id): (NodeId, NodeId) = mount_code_split_body(
                modal_code_rc,
                code_lang,
                live_eva,
                (show_nums, CODE_MODAL_FONT_SIZE, select_mode),
            );
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let node_sv: NodeId = tree.create_scroll_view(scroll_secondary_style);
                    tree.append_child(node_sv, modal_body_row);
                    let h_scroll_id: NodeId = tree
                        .get_node(code_col_id)
                        .and_then(SceneNode::parent_id)
                        .unwrap_or(node_sv);
                    let gutter_col_opt: Option<NodeId> = tree
                        .children_iter(modal_body_row)
                        .next()
                        .filter(|first_id: &NodeId| *first_id != h_scroll_id);
                    if let Some(code_node) = tree.get_node_mut(code_col_id) {
                        let _: &mut LayoutStyle = code_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(Edges::new(0.0, 0.0, init_extra_bottom, 0.0));
                    }
                    if let Some(g_id) = gutter_col_opt
                        && let Some(gutter_node) = tree.get_node_mut(g_id)
                    {
                        let _: &mut LayoutStyle = gutter_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(Edges::new(
                                CODE_BODY_PAD_Y,
                                0.0,
                                CODE_BODY_PAD_Y + init_extra_bottom,
                                0.0,
                            ));
                    }
                    (node_sv, h_scroll_id, code_col_id, gutter_col_opt)
                },
                (
                    NodeId::default(),
                    NodeId::default(),
                    NodeId::default(),
                    None,
                ),
            )
        };
        let modal_search_code: Rc<str> = Rc::clone(modal_code_rc);
        let modal_run_search: CodeFindSearchCallback = Rc::new(
            move |query: &str, opts: CodeFindOptions| -> CodeFindResult {
                CodeFindState::search_code(modal_search_code.as_ref(), query, opts)
            },
        );
        let modal_reveal_scene: SceneHandle = ctx.get_scene().clone();
        let modal_reveal_code: Rc<str> = Rc::clone(modal_code_rc);
        let modal_on_reveal: CodeFindRevealCallback = Rc::new(move |m: CodeFindMatch| {
            scroll_code_match_into_view(
                &modal_reveal_scene,
                body_scroll_node,
                modal_h_scroll,
                modal_reveal_code.as_ref(),
                CODE_MODAL_FONT_SIZE,
                m,
            );
        });
        let m_copy_str: Rc<str> = Rc::clone(modal_code_rc);
        let m_copy_cb: Option<MarkdownStrCallback> = modal_on_copy.cloned();
        let m_ctx: Context = ctx.clone();
        let m_copied: Rc<Cell<bool>> = Rc::clone(copied_cell);
        let m_copied_paint: Rc<Cell<bool>> = Rc::clone(copied_cell);
        let modal_timer_slot: Rc<Cell<u64>> = Rc::clone(copy_timer_slot);
        let modal_copy_slot_ref: Rc<Cell<(NodeId, NodeId)>> = Rc::clone(modal_copy_slot);
        let init_i18n: UiI18nStrings = UiI18nStrings::current();
        let init_copy_label: String = if copied_cell.get() {
            init_i18n.get_copied().to_string()
        } else {
            init_i18n.get_copy().to_string()
        };
        let modal_copy_btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let modal_copy_btn_cb: Rc<Cell<NodeId>> = Rc::clone(&modal_copy_btn_cell);
        let modal_copy_icon_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let modal_copy_icon_cb: Rc<Cell<NodeId>> = Rc::clone(&modal_copy_icon_cell);
        let modal_code_col_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let modal_code_col_cb: Rc<Cell<NodeId>> = Rc::clone(&modal_code_col_cell);
        let on_modal_copy = move |_: &Event| {
            let selected_opt: Option<String> = m_ctx
                .get_scene()
                .get_selected_text_within(modal_code_col_cb.get());
            let payload: String = selected_opt.unwrap_or_else(|| m_copy_str.to_string());
            let _: bool = m_ctx.copy_to_clipboard(payload.as_str());
            m_copied.set(true);
            let copied_lbl: String = UiI18nStrings::current().get_copied().to_string();
            let m_btn: NodeId = modal_copy_btn_cb.get();
            let m_icon: NodeId = modal_copy_icon_cb.get();
            m_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(inline_node) = tree.get_node_mut(inline_copy_btn) {
                        *inline_node.get_mut_a11y() =
                            Some(A11yProps::new(A11yRole::Button, copied_lbl.clone()));
                    }
                    if let Some(item_count) = tree.get_node_mut(m_btn) {
                        *item_count.get_mut_a11y() =
                            Some(A11yProps::new(A11yRole::Button, copied_lbl.clone()));
                    }
                    tree.mark_dirty(inline_copy_txt, DIRTY_PAINT);
                    tree.mark_dirty(m_icon, DIRTY_PAINT);
                },
                (),
            );
            let reset_scene: SceneHandle = m_ctx.get_scene().clone();
            let reset_copied: Rc<Cell<bool>> = Rc::clone(&m_copied);
            let reset_modal_slot: Rc<Cell<(NodeId, NodeId)>> = Rc::clone(&modal_copy_slot_ref);
            schedule_copy_feedback_reset(&m_ctx, &modal_timer_slot, move || {
                reset_copied.set(false);
                let copy_lbl: String = UiI18nStrings::current().get_copy().to_string();
                let (active_modal_btn, active_modal_icon): (NodeId, NodeId) =
                    reset_modal_slot.get();
                reset_scene.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(inline_node) = tree.get_node_mut(inline_copy_btn) {
                            *inline_node.get_mut_a11y() =
                                Some(A11yProps::new(A11yRole::Button, copy_lbl.clone()));
                        }
                        if active_modal_btn != NodeId::default()
                            && let Some(modal_node) = tree.get_node_mut(active_modal_btn)
                        {
                            *modal_node.get_mut_a11y() =
                                Some(A11yProps::new(A11yRole::Button, copy_lbl.clone()));
                        }
                        tree.mark_dirty(inline_copy_txt, DIRTY_PAINT);
                        if active_modal_icon != NodeId::default() {
                            tree.mark_dirty(active_modal_icon, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            if let Some(callback_fn) = m_copy_cb.as_ref() {
                callback_fn(payload.as_str());
            }
        };
        let paint_modal_copy_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let cur_tok: ThemeTokens = live_tokens_untracked(tokens);
            let cur_palette: ThemePalette = cur_tok.get_palette();
            if m_copied_paint.get() {
                draw_euv_icon(
                    EuvIconName::Check,
                    bounds,
                    display_list,
                    resolve_toolbar_success_icon_color(cur_palette),
                );
            } else {
                let icon_fg: Color =
                    resolve_toolbar_action_surface(cur_palette, false, false).get_fg();
                draw_euv_icon(EuvIconName::Copy, bounds, display_list, icon_fg);
            }
        };
        let (modal_copy_btn, modal_copy_icon): (NodeId, NodeId) =
            EuvFullscreenButton::mount_toolbar_icon_button(
                tokens,
                init_copy_label.as_str(),
                on_modal_copy,
                paint_modal_copy_icon,
            );
        let on_close_btn = move |_: &Event| {
            let _: bool = fs_open.set_if_changed(false);
        };
        let close_fs_btn: NodeId = EuvFullscreenButton::exit(tokens)
            .a11y_label(init_i18n.get_close().as_ref())
            .on_click(on_close_btn)
            .mount();
        let mut top_bar_node: NodeId = NodeId::default();
        let mut modal_dot_red: NodeId = NodeId::default();
        let mut modal_dot_yellow: NodeId = NodeId::default();
        let mut modal_dot_green: NodeId = NodeId::default();
        let mut modal_lang_badge: NodeId = NodeId::default();
        let mut modal_lang_txt: NodeId = NodeId::default();
        let mut modal_line_badge: NodeId = NodeId::default();
        let mut modal_line_txt: NodeId = NodeId::default();
        let mut modal_esc_badge: NodeId = NodeId::default();
        let mut modal_esc_txt: NodeId = NodeId::default();
        let mut modal_div_node: NodeId = NodeId::default();
        let lang_badge_label: String = match code_lang {
            CodeLang::Rust => EuvCodeLanguage::Rust.display_name().to_uppercase(),
            CodeLang::Diff => EuvCodeLanguage::Diff.display_name().to_uppercase(),
            CodeLang::Json => EuvCodeLanguage::Json.display_name().to_uppercase(),
            CodeLang::Toml => EuvCodeLanguage::Toml.display_name().to_uppercase(),
            CodeLang::Yaml => EuvCodeLanguage::Yaml.display_name().to_uppercase(),
            CodeLang::Generic => EuvCodeLanguage::PlainText.display_name().to_uppercase(),
        };
        let line_badge_label: String = format!("{modal_line_est} L");
        let column_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Space::Padding(Edges::all(0.0))
            Space::Margin(Edges::all(0.0))
            Paint::Background(live_eva.get_background())
            Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
            Paint::Radius(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::SelectMode(TextSelectMode::None)
            Interact::StopEvent(Toggle::On)
        };
        let badge_pill_style: Style = EuvFullscreenButton::toolbar_action_badge_style(live_tok);
        let badge_text_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Family(FontFamily::Monospace)
            Text::Color(action_surface.get_fg())
            Text::Overflow(TextOverflow::Clip)
            Text::SelectMode(TextSelectMode::None)
        };
        let row_eighth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Flex::Wrap(FlexWrap::NoWrap)
            Space::Padding(init_fs.get_header_padding())
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(header_surface.get_bg())
            Layout::Overflow(Overflow::Hidden)
            Text::SelectMode(TextSelectMode::None)
        };
        let row_tenth_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Wrap(FlexWrap::NoWrap)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
            Layout::Overflow(Overflow::Hidden)
        };
        let dots_group_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let view_quaternary_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(live_palette.get_destructive())
        };
        let view_fifth_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(live_palette.get_warning())
        };
        let view_sixth_style: Style = style! {
            Width::Size(Length::Number(9.0))
            Height::Size(Length::Number(9.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(live_palette.get_success())
        };
        let row_eleventh_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::Wrap(FlexWrap::NoWrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let view_seventh_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(live_palette.get_border())
        };
        let card: NodeId = view! {
            column {
                style: column_sixth_style
                row {
                    node_ref: top_bar_node
                    style: row_eighth_style
                    row {
                        style: row_tenth_style
                        row {
                            style: dots_group_style
                            view {
                                node_ref: modal_dot_red
                                style: view_quaternary_style
                            }
                            view {
                                node_ref: modal_dot_yellow
                                style: view_fifth_style
                            }
                            view {
                                node_ref: modal_dot_green
                                style: view_sixth_style
                            }
                        }
                        row {
                            node_ref: modal_lang_badge
                            style: badge_pill_style
                            text {
                                node_ref: modal_lang_txt
                                style: badge_text_style
                                { lang_badge_label }
                            }
                        }
                        row {
                            node_ref: modal_line_badge
                            style: badge_pill_style
                            text {
                                node_ref: modal_line_txt
                                style: badge_text_style
                                { line_badge_label }
                            }
                        }
                    }
                    row {
                        style: row_eleventh_style
                        row {
                            node_ref: modal_esc_badge
                            style: badge_pill_style
                            text {
                                node_ref: modal_esc_txt
                                style: badge_text_style
                                { FULLSCREEN_ESC_HINT }
                            }
                        }
                        { modal_copy_btn }
                        { close_fs_btn }
                    }
                }
                view {
                    node_ref: modal_div_node
                    style: view_seventh_style
                }
                { body_scroll_node }
            }
        };
        let handle_safe: SceneHandle = ctx.get_scene().clone();
        let handle_modal_theme: SceneHandle = handle_safe.clone();
        let modal_theme_first_run: Cell<bool> = Cell::new(true);
        let modal_hl_scene: SceneHandle = ctx.get_scene().clone();
        let modal_hl_code: Rc<str> = Rc::clone(modal_code_rc);
        let modal_hl_prev: RefCell<Vec<usize>> = RefCell::new(Vec::new());
        let modal_hl_first: Cell<bool> = Cell::new(true);
        let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            if !modal_is_virtual {
                let _: Effect = Effect::new(move || {
                    let st: CodeFindState = modal_find_sig.get();
                    let next_tok: ThemeTokens = use_live_tokens(tokens);
                    if modal_hl_first.replace(false) && !st.get_open() {
                        return;
                    }
                    let next_eva: CodeThemePalette = CodeThemePalette::resolve(next_tok.get_mode());
                    let next_ft: CodeFindTheme = CodeFindTheme::resolve(next_tok);
                    modal_hl_scene.with_write(
                        |tree: &mut SceneTree| {
                            if let Ok(mut prev) = modal_hl_prev.try_borrow_mut() {
                                refresh_eager_code_find_highlights_in_tree(
                                    tree,
                                    modal_code_col,
                                    (modal_hl_code.as_ref(), code_lang, CODE_MODAL_FONT_SIZE),
                                    (next_eva, next_ft),
                                    &st,
                                    &mut prev,
                                );
                            }
                        },
                        (),
                    );
                });
            }
            let _: Effect = Effect::new(move || {
                let next_tok: ThemeTokens = use_live_tokens(tokens);
                if modal_theme_first_run.replace(false) {
                    return;
                }
                let next_eva: CodeThemePalette = CodeThemePalette::resolve(next_tok.get_mode());
                let next_pal: ThemePalette = next_tok.get_palette();
                let next_hdr: SurfaceColors = resolve_toolbar_header_surface(next_pal);
                handle_modal_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(card) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_eva.get_background()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(top_bar_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_hdr.get_bg()));
                            tree.mark_dirty(top_bar_node, DIRTY_PAINT);
                        }
                        if let Some(node) = tree.get_node_mut(modal_div_node) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_pal.get_border()));
                            tree.mark_dirty(modal_div_node, DIRTY_PAINT);
                        }
                        sync_toolbar_header_theme(
                            tree,
                            next_tok,
                            (top_bar_node, NodeId::default(), modal_div_node),
                            &[
                                (modal_lang_badge, modal_lang_txt),
                                (modal_line_badge, modal_line_txt),
                                (modal_esc_badge, modal_esc_txt),
                            ],
                        );
                        for (dot_id, dot_c) in [
                            (modal_dot_red, next_pal.get_destructive()),
                            (modal_dot_yellow, next_pal.get_warning()),
                            (modal_dot_green, next_pal.get_success()),
                        ] {
                            if let Some(node) = tree.get_node_mut(dot_id) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_c));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            });
            let safe_first_run: Cell<bool> = Cell::new(true);
            Effect::new(move || {
                let fs_lay: FullscreenSafeLayout =
                    resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
                if safe_first_run.replace(false) {
                    return;
                }
                let next_hdr_pad: Edges = fs_lay.get_header_padding();
                let fs_body: Edges = fs_lay.get_body_padding();
                let next_extra_bottom: f32 = SPACE_MD + fs_body.get_bottom();
                let next_body_pad: Edges =
                    Edges::new(0.0, fs_body.get_right(), 0.0, fs_body.get_left());
                let next_code_pad: Edges = Edges::new(0.0, 0.0, next_extra_bottom, 0.0);
                let next_gutter_pad: Edges = Edges::new(
                    CODE_BODY_PAD_Y,
                    0.0,
                    CODE_BODY_PAD_Y + next_extra_bottom,
                    0.0,
                );
                let scroll_refresh_handler: Option<EventHandler> = handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(node_entry) = tree.get_node_mut(top_bar_node) {
                            let layout: &mut LayoutStyle =
                                node_entry.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_hdr_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_hdr_pad);
                                tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(normal_vec) = tree.get_node_mut(body_scroll_node) {
                            let layout: &mut LayoutStyle =
                                normal_vec.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_body_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_body_pad);
                                tree.mark_dirty(body_scroll_node, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(code_node) = tree.get_node_mut(modal_code_col) {
                            let layout: &mut LayoutStyle =
                                code_node.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_code_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_code_pad);
                                tree.mark_dirty(modal_code_col, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(g_id) = modal_gutter_col
                            && let Some(gutter_node) = tree.get_node_mut(g_id)
                        {
                            let layout: &mut LayoutStyle =
                                gutter_node.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_gutter_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_gutter_pad);
                                tree.mark_dirty(g_id, dirty_l | DIRTY_PAINT);
                            }
                        }
                        tree.get_node(body_scroll_node).and_then(|sn: &SceneNode| {
                            sn.get_handlers()
                                .handler_for(&EventKind::Scroll(Point::default()))
                        })
                    },
                    None,
                );
                if let Some(handler) = scroll_refresh_handler
                    && let Ok(mut guard) = handler.try_borrow_mut()
                {
                    let refresh_ev: Event =
                        Event::new(body_scroll_node, EventKind::Scroll(Point::default()));
                    (guard)(&refresh_ev);
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(
                    tree,
                    &[
                        top_bar_node,
                        modal_div_node,
                        modal_lang_badge,
                        modal_lang_txt,
                        modal_line_badge,
                        modal_line_txt,
                        modal_esc_badge,
                        modal_esc_txt,
                    ],
                );
                attach_code_find_shortcut_in_tree(
                    tree,
                    (card, modal_code_col, body_scroll_node),
                    (ctx.get_scene().clone(), tokens),
                    modal_find_sig,
                    modal_run_search,
                    modal_on_reveal,
                    (None, Some(fs_open)),
                );
                tree.attach_scope(card, safe_scope);
            },
            (),
        );
        modal_copy_btn_cell.set(modal_copy_btn);
        modal_copy_icon_cell.set(modal_copy_icon);
        modal_copy_slot.set((modal_copy_btn, modal_copy_icon));
        modal_code_col_cell.set(modal_code_col);
        card
    }

    /// Mounts the complete `EuvCodeBlock` subtree directly into an already-borrowed `SceneTree` with zero eager signals or effects.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code block reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&Context` - Active build context captured by interactive click handlers.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted code block container handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree, ctx: &Context) -> NodeId {
        self.mount_in_tree_with_preview(tree, ctx, None)
    }

    /// Mounts the code block into `tree` with an optional pre-mounted Markdown preview subtree when `default_preview` is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code block reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&Context` - Active build context captured by interactive click handlers.
    /// - `Option<NodeId>` - Optional pre-mounted initial preview content node.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted code block container handle.
    fn mount_in_tree_with_preview(
        &self,
        tree: &mut SceneTree,
        ctx: &Context,
        initial_preview: Option<NodeId>,
    ) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let header_surface: SurfaceColors = resolve_toolbar_header_surface(palette);
        let action_surface: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Self {
            code,
            language,
            filename,
            show_line_numbers,
            highlight_lines,
            max_height,
            size_mode,
            fill_height,
            collapsed_by_default,
            show_collapse_button,
            show_fullscreen_button,
            header_actions,
            default_preview,
            preview_disabled,
            text_select,
            on_copy,
            ..
        } = self;
        let fill_parent_height: bool = *fill_height;
        let show_collapse_toggle: bool = *show_collapse_button;
        let show_fullscreen_btn: bool = show_fullscreen_button.unwrap_or(true);
        let init_collapsed: bool = *collapsed_by_default;
        let preview_kind: Option<CodePreviewKind> = if *preview_disabled {
            None
        } else {
            Self::resolve_preview_kind(language, filename.as_deref())
        };
        let init_preview: bool = preview_kind.is_some() && *default_preview;
        let collapsed_sig: Signal<bool> = Signal::new(init_collapsed);
        let preview_sig: Signal<bool> = Signal::new(init_preview);
        let select_mode: TextSelectMode = text_select.unwrap_or(TextSelectMode::None);
        let active_size_mode: EuvCodeBlockSizeMode = *size_mode;
        let custom_size_opt: Option<CustomCodeBlockSize> = match active_size_mode {
            EuvCodeBlockSizeMode::Custom(custom) => Some(custom),
            _ => None,
        };
        let constrain_height: bool = matches!(
            active_size_mode,
            EuvCodeBlockSizeMode::AutoExpandWidth | EuvCodeBlockSizeMode::Fixed
        ) || custom_size_opt
            .and_then(|spec: CustomCodeBlockSize| spec.get_max_height())
            .is_some();
        let expand_width_unbounded: bool =
            matches!(active_size_mode, EuvCodeBlockSizeMode::AutoExpandWidth);
        let inline_max_h: f32 = if let Some(custom_h) =
            custom_size_opt.and_then(|spec: CustomCodeBlockSize| spec.get_max_height())
        {
            custom_h.max(48.0)
        } else if *max_height > 0.0 {
            *max_height
        } else {
            CODE_DEFAULT_MAX_HEIGHT
        };
        let code_lang: CodeLang = if language.is_auto() {
            CodeLang::from_name(infer_code_language(code))
        } else {
            language.to_code_lang()
        };
        let code_rc: Rc<str> = Rc::from(code.as_str());
        let show_nums: bool = *show_line_numbers || code.lines().nth(1).is_some();
        let quick_line_est: usize = code
            .bytes()
            .filter(|byte_val: &u8| *byte_val == b'\n')
            .count()
            + 1;
        let use_virtualized: bool = quick_line_est > CODE_VIRTUAL_THRESHOLD_LINES
            && (fill_parent_height || constrain_height);
        let natural_w: f32;
        let gutter_w: f32;
        let mut virtual_index_opt: Option<Rc<CodeBlockVirtualIndex>> = None;
        let mut eager_rows_opt: Option<(Vec<NodeId>, Vec<NodeId>)> = None;
        if use_virtualized {
            let v_index: CodeBlockVirtualIndex =
                CodeBlockVirtualIndex::new(Rc::clone(&code_rc), code_lang);
            let line_count: usize = v_index.line_count();
            let g_w: f32 = if show_nums {
                compute_code_gutter_width(line_count, CODE_FONT_SIZE)
            } else {
                0.0
            };
            let mono_cell_w: f32 = CODE_FONT_SIZE * MONOSPACE_ADVANCE_RATIO;
            natural_w = g_w
                + (if show_nums { 1.0 } else { 0.0 })
                + (v_index.max_cols() as f32) * mono_cell_w
                + CODE_BODY_PAD_X * 2.0;
            gutter_w = g_w;
            virtual_index_opt = Some(Rc::new(v_index));
        } else {
            let (nat_w, g_w, _, g_nodes, c_nodes): (f32, f32, usize, Vec<NodeId>, Vec<NodeId>) =
                build_code_split_nodes_in_tree(
                    tree,
                    code,
                    code_lang,
                    eva,
                    show_nums,
                    CODE_FONT_SIZE,
                );
            natural_w = nat_w;
            gutter_w = g_w;
            eager_rows_opt = Some((g_nodes, c_nodes));
        }
        let copied_cell: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let copy_timer_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let modal_copy_slot: Rc<Cell<(NodeId, NodeId)>> =
            Rc::new(Cell::new((NodeId::default(), NodeId::default())));
        let border_w: f32 = geometry.get_border_width().max(0.0);
        let outer_radius_px: f32 = geometry.get_radius_md().max(0.0);
        let inner_radius_px: f32 = concentric_radius(outer_radius_px, border_w);
        let radius_md: CornerRadius = CornerRadius::all(outer_radius_px);
        let header_radius_init: CornerRadius = if init_collapsed {
            CornerRadius::all(inner_radius_px)
        } else {
            CornerRadius::new(inner_radius_px, inner_radius_px, 0.0, 0.0)
        };
        let body_display_init: Display = if init_collapsed {
            Display::None
        } else {
            Display::Flex
        };
        let code_body_disp_init: Display = if init_collapsed || init_preview {
            Display::None
        } else {
            Display::Flex
        };
        let preview_disp_init: Display = if init_collapsed || !init_preview {
            Display::None
        } else {
            Display::Flex
        };
        let eva_bg: Color = eva.get_background();
        let card_border: Border = Border::new(border_w, palette.get_border());
        let expanded_w: f32 = (natural_w + border_w * 2.0).max(240.0);
        let mut root_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        if expand_width_unbounded {
            root_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_width(Length::Number(expanded_w))
                .set_min_width(Length::Number(expanded_w))
                .set_flex_shrink(0.0)
                .set_overflow(Overflow::Hidden);
        } else {
            root_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_width(Length::Percent(100.0))
                .set_max_width(Length::Percent(100.0))
                .set_min_width(Length::Number(0.0))
                .set_flex_shrink(0.0)
                .set_overflow(Overflow::Hidden);
            if fill_parent_height && !init_collapsed {
                root_st
                    .get_mut_layout()
                    .set_height(Length::Percent(100.0))
                    .set_flex_grow(1.0)
                    .set_min_height(Length::Number(0.0));
            }
        }
        if let Some(custom_w) =
            custom_size_opt.and_then(|spec: CustomCodeBlockSize| spec.get_max_width())
        {
            let _: &mut LayoutStyle = root_st
                .get_mut_layout()
                .set_max_width(Length::Number(custom_w.max(48.0)));
        }
        let parts: &EuvPartStyles = self.get_parts();
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        root_st
            .get_mut_paint()
            .set_background(Some(eva_bg))
            .set_border(card_border)
            .set_radius(radius_md);
        root_st = parts.apply_root(root_st, self.get_style());
        let root: NodeId = tree.create_view(root_st);
        let mut header_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        header_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_wrap(FlexWrap::NoWrap)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            .set_justify_content(JustifyContent::SpaceBetween)
            .set_align_items(AlignItems::Center)
            .set_row_gap(0.0)
            .set_column_gap(SPACE_SM)
            .set_overflow(Overflow::Hidden);
        header_st
            .get_mut_paint()
            .set_radius(header_radius_init)
            .set_background(Some(header_surface.get_bg()));
        header_st = header_st.with_overrides(header_ov);
        let header_row: NodeId = tree.create_view(header_st);
        let mut left_st: Style = Style::default();
        left_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_wrap(FlexWrap::NoWrap)
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Center)
            .set_column_gap(SPACE_XS);
        let left_row: NodeId = tree.create_view(left_st);
        let make_dot: fn(&mut SceneTree, Color) -> NodeId =
            |tree_ref: &mut SceneTree, color: Color| -> NodeId {
                let mut dot_st: Style = Style::default();
                dot_st
                    .get_mut_layout()
                    .set_width(Length::Number(9.0))
                    .set_height(Length::Number(9.0))
                    .set_flex_shrink(0.0);
                dot_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(RADIUS_PILL))
                    .set_background(Some(color));
                tree_ref.create_view(dot_st)
            };
        let dot_red: NodeId = make_dot(tree, palette.get_destructive());
        let dot_yellow: NodeId = make_dot(tree, palette.get_warning());
        let dot_green: NodeId = make_dot(tree, palette.get_success());
        tree.append_children(left_row, &[dot_red, dot_yellow, dot_green]);
        let mut right_st: Style = Style::default();
        right_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_wrap(FlexWrap::NoWrap)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_align_items(AlignItems::Center)
            .set_column_gap(SPACE_XS)
            .set_overflow(Overflow::Hidden);
        let right_st: Style = parts.apply(
            EuvUiPart::Toolbar,
            parts.apply(EuvUiPart::Actions, right_st),
        );
        let right_row: NodeId = tree.create_view(right_st);
        let i18n_code: UiI18nStrings = UiI18nStrings::current();
        let toggle_btn_pair: Option<(NodeId, NodeId)> = if show_collapse_toggle {
            let init_toggle_label: &str = if init_collapsed {
                i18n_code.get_expand().as_ref()
            } else {
                i18n_code.get_collapse().as_ref()
            };
            let on_toggle_btn: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                let next: bool = !collapsed_sig.get_untracked();
                let _: bool = collapsed_sig.set_if_changed(next);
            }));
            let paint_toggle_icon = move |bounds: Rect, draw_commands: &mut DisplayList| {
                let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                let icon_fg: Color =
                    resolve_toolbar_action_surface(cur_tok.get_palette(), false, false).get_fg();
                let icon_name: EuvIconName = if collapsed_sig.get_untracked() {
                    EuvIconName::ChevronDown
                } else {
                    EuvIconName::ChevronUp
                };
                draw_euv_icon(icon_name, bounds, draw_commands, icon_fg);
            };
            Some(EuvFullscreenButton::mount_toolbar_icon_button_in_tree(
                tree,
                ctx.get_scene().clone(),
                base_tokens,
                init_toggle_label,
                on_toggle_btn,
                paint_toggle_icon,
            ))
        } else {
            None
        };
        let mut custom_action_nodes: Vec<NodeId> = Vec::with_capacity(header_actions.len());
        let mut custom_pill_entries: Vec<(NodeId, Option<NodeId>, Option<NodeId>)> = Vec::new();
        for action in header_actions.iter() {
            let cb_opt: Option<CodeBlockActionCallback> = action.on_click.clone();
            let on_action_click: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
                if let Some(cb) = cb_opt.as_ref() {
                    cb(ev);
                }
            }));
            let action_label: String = action.get_label().clone();
            if let Some(icon_name) = action.get_icon()
                && !action.get_show_label()
            {
                let paint_custom_icon = move |bounds: Rect, draw_commands: &mut DisplayList| {
                    let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                    let icon_fg: Color =
                        resolve_toolbar_action_surface(cur_tok.get_palette(), false, false)
                            .get_fg();
                    draw_euv_icon(icon_name, bounds, draw_commands, icon_fg);
                };
                let (btn_id, _): (NodeId, NodeId) =
                    EuvFullscreenButton::mount_toolbar_icon_button_in_tree(
                        tree,
                        ctx.get_scene().clone(),
                        base_tokens,
                        action_label,
                        on_action_click,
                        paint_custom_icon,
                    );
                custom_action_nodes.push(btn_id);
            } else {
                let mut act_btn_st: Style =
                    toolbar_action_button_style(tokens, false, false, false);
                act_btn_st.get_mut_layout().set_column_gap(SPACE_XS);
                let act_hover_paint: PaintStyle =
                    toolbar_action_button_style(tokens, false, true, false).get_paint();
                let act_btn: NodeId = tree.create_view(act_btn_st);
                let icon_node_opt: Option<NodeId> =
                    action.get_icon().map(|icon_name: EuvIconName| {
                        let icon_st: Style = style! {
                            Width::Size(Length::Number(13.0))
                            Height::Size(Length::Number(13.0))
                            Flex::Shrink(FlexFactor::None)
                        };
                        let paint_act_icon: CanvasDrawCallback = Rc::new(RefCell::new(
                            move |bounds: Rect, draw_commands: &mut DisplayList| {
                                let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                                let icon_fg: Color = resolve_toolbar_action_surface(
                                    cur_tok.get_palette(),
                                    false,
                                    false,
                                )
                                .get_fg();
                                draw_euv_icon(icon_name, bounds, draw_commands, icon_fg);
                            },
                        ));
                        let c_node: NodeId = tree.create_canvas_with_caching(
                            icon_st,
                            CanvasCaching::RetainedStatic,
                            paint_act_icon,
                        );
                        tree.append_child(act_btn, c_node);
                        c_node
                    });
                let lbl_node_opt: Option<NodeId> =
                    if action.get_show_label() || icon_node_opt.is_none() {
                        let mut act_lbl_st: Style = Style::default();
                        act_lbl_st
                            .get_mut_text()
                            .set_font_size(11.0)
                            .set_weight(FontWeight::SemiBold)
                            .set_color(action_surface.get_fg())
                            .set_overflow(TextOverflow::Clip);
                        let lbl_id: NodeId = tree.create_text(action_label.clone(), act_lbl_st);
                        tree.append_child(act_btn, lbl_id);
                        Some(lbl_id)
                    } else {
                        None
                    };
                if let Some(a_node) = tree.get_node_mut(act_btn) {
                    a_node
                        .get_mut_handlers()
                        .set_on_click(Some(on_action_click));
                    a_node.get_mut_interaction().set_focusable(true);
                    let _: &mut SceneNode = a_node.set_hover_style(Some(act_hover_paint));
                    *a_node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Button, action_label));
                }
                custom_action_nodes.push(act_btn);
                custom_pill_entries.push((act_btn, icon_node_opt, lbl_node_opt));
            }
        }
        let preview_btn_pair: Option<(NodeId, NodeId)> = preview_kind.map(|_: CodePreviewKind| {
            let p_btn_st: Style = toolbar_action_button_style(tokens, false, false, false);
            let p_hover_paint: PaintStyle =
                toolbar_action_button_style(tokens, false, true, false).get_paint();
            let init_preview_label: &str = if init_preview {
                i18n_code.get_code().as_ref()
            } else {
                i18n_code.get_preview().as_ref()
            };
            let p_btn: NodeId = tree.create_view(p_btn_st);
            let mut p_lbl_st: Style = Style::default();
            p_lbl_st
                .get_mut_text()
                .set_font_size(11.0)
                .set_weight(FontWeight::SemiBold)
                .set_color(action_surface.get_fg())
                .set_overflow(TextOverflow::Clip);
            let p_lbl: NodeId = tree.create_text(init_preview_label.to_string(), p_lbl_st);
            tree.append_child(p_btn, p_lbl);
            let on_preview_click: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                let next_preview: bool = !preview_sig.get_untracked();
                if next_preview && collapsed_sig.get_untracked() {
                    let _: bool = collapsed_sig.set_if_changed(false);
                }
                let _: bool = preview_sig.set_if_changed(next_preview);
            }));
            if let Some(p_node) = tree.get_node_mut(p_btn) {
                p_node
                    .get_mut_handlers()
                    .set_on_click(Some(on_preview_click));
                p_node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = p_node.set_hover_style(Some(p_hover_paint));
                *p_node.get_mut_a11y() = Some(A11yProps::new(
                    A11yRole::Button,
                    init_preview_label.to_string(),
                ));
            }
            (p_btn, p_lbl)
        });
        tree.append_children(header_row, &[left_row, right_row]);
        let mut div_st: Style = Style::default();
        div_st
            .get_mut_layout()
            .set_display(body_display_init)
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(1.0))
            .set_flex_shrink(0.0);
        div_st
            .get_mut_paint()
            .set_background(Some(palette.get_border()));
        div_st = parts.apply(EuvUiPart::Divider, div_st);
        let div_node: NodeId = tree.create_view(div_st);
        let mut scroll_st: Style = Style::default();
        scroll_st
            .get_mut_layout()
            .set_display(code_body_disp_init)
            .set_flex_direction(FlexDirection::Column)
            .set_align_items(AlignItems::Stretch)
            .set_width(Length::Percent(100.0))
            .set_padding(Edges::all(0.0));
        scroll_st.get_mut_paint().set_radius(CornerRadius::new(
            0.0,
            0.0,
            inner_radius_px,
            inner_radius_px,
        ));
        scroll_st = parts.apply(EuvUiPart::Body, parts.apply(EuvUiPart::Content, scroll_st));
        let scroll_node: NodeId = if fill_parent_height {
            scroll_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_flex_basis(Length::Number(0.0))
                .set_min_height(Length::Number(0.0))
                .set_height(Length::Auto);
            tree.create_scroll_view(scroll_st)
        } else if constrain_height {
            scroll_st
                .get_mut_layout()
                .set_max_height(Length::Number(inline_max_h));
            tree.create_scroll_view(scroll_st)
        } else {
            scroll_st.get_mut_layout().set_overflow(Overflow::Hidden);
            tree.create_view(scroll_st)
        };
        let inline_find_sig: Signal<CodeFindState> = Signal::new(CodeFindState::default());
        let modal_virtual_index: Option<Rc<CodeBlockVirtualIndex>> = virtual_index_opt.clone();
        let (body_row, code_h_scroll, code_col): (NodeId, NodeId, NodeId) =
            if let Some(v_index) = virtual_index_opt {
                let est_vp_h: f32 = if constrain_height {
                    inline_max_h
                } else {
                    CODE_DEFAULT_MAX_HEIGHT * 2.0
                };
                mount_code_virtual_body_with_find_in_tree(
                    tree,
                    ctx,
                    scroll_node,
                    v_index,
                    eva,
                    (
                        gutter_w,
                        show_nums,
                        select_mode,
                        fill_parent_height,
                        CODE_FONT_SIZE,
                        est_vp_h,
                    ),
                    Some((inline_find_sig, base_tokens)),
                )
            } else {
                let (gutter_nodes, code_nodes): (Vec<NodeId>, Vec<NodeId>) =
                    eager_rows_opt.unwrap_or_default();
                mount_code_split_body_in_tree(
                    tree,
                    ctx.get_scene().downgrade(),
                    eva,
                    (gutter_w, show_nums, select_mode, fill_parent_height),
                    (gutter_nodes, code_nodes),
                )
            };
        let inline_search_code: Rc<str> = Rc::clone(&code_rc);
        let inline_run_search: CodeFindSearchCallback = Rc::new(
            move |query: &str, opts: CodeFindOptions| -> CodeFindResult {
                CodeFindState::search_code(inline_search_code.as_ref(), query, opts)
            },
        );
        let inline_reveal_scene: SceneHandle = ctx.get_scene().clone();
        let inline_reveal_code: Rc<str> = Rc::clone(&code_rc);
        let inline_on_reveal: CodeFindRevealCallback = Rc::new(move |m: CodeFindMatch| {
            scroll_code_match_into_view(
                &inline_reveal_scene,
                scroll_node,
                code_h_scroll,
                inline_reveal_code.as_ref(),
                CODE_FONT_SIZE,
                m,
            );
        });
        if !use_virtualized {
            let hl_scene: SceneHandle = ctx.get_scene().clone();
            let hl_code: Rc<str> = Rc::clone(&code_rc);
            let hl_prev: RefCell<Vec<usize>> = RefCell::new(Vec::new());
            let hl_first: Cell<bool> = Cell::new(true);
            let (eager_find_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let st: CodeFindState = inline_find_sig.get();
                    let next_tok: ThemeTokens = use_live_tokens(base_tokens);
                    if hl_first.replace(false) && !st.get_open() {
                        return;
                    }
                    let next_eva: CodeThemePalette = CodeThemePalette::resolve(next_tok.get_mode());
                    let next_ft: CodeFindTheme = CodeFindTheme::resolve(next_tok);
                    hl_scene.with_write(
                        |sc_tree: &mut SceneTree| {
                            if let Ok(mut prev) = hl_prev.try_borrow_mut() {
                                refresh_eager_code_find_highlights_in_tree(
                                    sc_tree,
                                    code_col,
                                    (hl_code.as_ref(), code_lang, CODE_FONT_SIZE),
                                    (next_eva, next_ft),
                                    &st,
                                    &mut prev,
                                );
                            }
                        },
                        (),
                    );
                })
            });
            tree.attach_scope(code_col, eager_find_scope);
        }
        if let Some(h_scroll_node) = tree.get_node_mut(code_h_scroll) {
            let _: &mut LayoutStyle = h_scroll_node
                .get_mut_style()
                .get_mut_layout()
                .set_display(code_body_disp_init);
        }
        EuvPartStyles::apply_override_to_tree_node(tree, code_col, parts.get(EuvUiPart::Code));
        if show_nums
            && let Some(line_num_ov) = parts.get(EuvUiPart::LineNumber)
            && let Some(gutter_id) = tree.children_iter(body_row).next()
        {
            EuvPartStyles::apply_override_to_tree_node(tree, gutter_id, Some(line_num_ov));
        }
        tree.append_child(scroll_node, body_row);
        let preview_mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let preview_host_opt: Option<NodeId> = preview_kind.map(|pk: CodePreviewKind| {
            let mut p_host_st: Style = Style::default();
            p_host_st
                .get_mut_layout()
                .set_display(preview_disp_init)
                .set_flex_direction(FlexDirection::Column)
                .set_align_items(AlignItems::Stretch)
                .set_width(Length::Percent(100.0))
                .set_padding(Edges::all(SPACE_MD));
            p_host_st
                .get_mut_paint()
                .set_background(Some(palette.get_card()))
                .set_radius(CornerRadius::new(
                    0.0,
                    0.0,
                    inner_radius_px,
                    inner_radius_px,
                ));
            let host_id: NodeId = if fill_parent_height {
                p_host_st
                    .get_mut_layout()
                    .set_flex_grow(1.0)
                    .set_min_height(Length::Number(0.0))
                    .set_height(Length::Percent(100.0));
                tree.create_scroll_view(p_host_st)
            } else if constrain_height {
                p_host_st
                    .get_mut_layout()
                    .set_max_height(Length::Number(inline_max_h));
                tree.create_scroll_view(p_host_st)
            } else {
                p_host_st.get_mut_layout().set_overflow(Overflow::Hidden);
                tree.create_view(p_host_st)
            };
            if init_preview {
                match pk {
                    CodePreviewKind::Html => {
                        let html_node: NodeId =
                            render_html_preview_in_tree(tree, code.as_str(), base_tokens);
                        tree.append_child(host_id, html_node);
                        preview_mounted.set(true);
                    }
                    CodePreviewKind::Markdown => {
                        if let Some(md_node) = initial_preview {
                            tree.append_child(host_id, md_node);
                            preview_mounted.set(true);
                        }
                    }
                }
            }
            host_id
        });
        let fs_portal: NodeId =
            create_hidden_fullscreen_portal(tree, eva_bg, Z_INDEX_FULLSCREEN, false, None);
        if let Some(node) = tree.get_node_mut(fs_portal) {
            node.get_mut_interaction().set_focusable(true);
        }
        let inline_copy_slot: Rc<Cell<(NodeId, NodeId)>> =
            Rc::new(Cell::new((NodeId::default(), NodeId::default())));
        let inline_copy_slot_cb: Rc<Cell<(NodeId, NodeId)>> = Rc::clone(&inline_copy_slot);
        let ctx_copy: Context = ctx.clone();
        let on_copy_inline: Option<MarkdownStrCallback> = on_copy.clone();
        let code_for_copy: Rc<str> = Rc::clone(&code_rc);
        let copied_for_copy: Rc<Cell<bool>> = Rc::clone(&copied_cell);
        let timer_for_copy: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let modal_slot_for_copy: Rc<Cell<(NodeId, NodeId)>> = Rc::clone(&modal_copy_slot);
        let on_copy_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let selected_opt: Option<String> =
                ctx_copy.get_scene().get_selected_text_within(code_col);
            let payload: String = selected_opt.unwrap_or_else(|| code_for_copy.to_string());
            let _: bool = ctx_copy.copy_to_clipboard(payload.as_str());
            copied_for_copy.set(true);
            let copied_lbl: String = UiI18nStrings::current().get_copied().to_string();
            let (inline_btn, inline_icon): (NodeId, NodeId) = inline_copy_slot_cb.get();
            let (active_modal_btn, active_modal_icon): (NodeId, NodeId) = modal_slot_for_copy.get();
            ctx_copy.get_scene().with_write(
                |scene_tree: &mut SceneTree| {
                    if let Some(item_count) = scene_tree.get_node_mut(inline_btn) {
                        *item_count.get_mut_a11y() =
                            Some(A11yProps::new(A11yRole::Button, copied_lbl.clone()));
                    }
                    if active_modal_btn != NodeId::default()
                        && let Some(modal_node) = scene_tree.get_node_mut(active_modal_btn)
                    {
                        *modal_node.get_mut_a11y() =
                            Some(A11yProps::new(A11yRole::Button, copied_lbl.clone()));
                    }
                    scene_tree.mark_dirty(inline_icon, DIRTY_PAINT);
                    if active_modal_icon != NodeId::default() {
                        scene_tree.mark_dirty(active_modal_icon, DIRTY_PAINT);
                    }
                },
                (),
            );
            let reset_scene: SceneHandle = ctx_copy.get_scene().clone();
            let reset_copied: Rc<Cell<bool>> = Rc::clone(&copied_for_copy);
            let reset_modal_slot: Rc<Cell<(NodeId, NodeId)>> = Rc::clone(&modal_slot_for_copy);
            let reset_inline_slot: Rc<Cell<(NodeId, NodeId)>> = Rc::clone(&inline_copy_slot_cb);
            schedule_copy_feedback_reset(&ctx_copy, &timer_for_copy, move || {
                reset_copied.set(false);
                let copy_lbl: String = UiI18nStrings::current().get_copy().to_string();
                let (reset_btn, reset_icon): (NodeId, NodeId) = reset_inline_slot.get();
                let (modal_btn, modal_icon): (NodeId, NodeId) = reset_modal_slot.get();
                reset_scene.with_write(
                    |scene_tree: &mut SceneTree| {
                        if let Some(item_count) = scene_tree.get_node_mut(reset_btn) {
                            *item_count.get_mut_a11y() =
                                Some(A11yProps::new(A11yRole::Button, copy_lbl.clone()));
                        }
                        if modal_btn != NodeId::default()
                            && let Some(modal_node) = scene_tree.get_node_mut(modal_btn)
                        {
                            *modal_node.get_mut_a11y() =
                                Some(A11yProps::new(A11yRole::Button, copy_lbl.clone()));
                        }
                        scene_tree.mark_dirty(reset_icon, DIRTY_PAINT);
                        if modal_icon != NodeId::default() {
                            scene_tree.mark_dirty(modal_icon, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            if let Some(callback_fn) = on_copy_inline.as_ref() {
                callback_fn(payload.as_str());
            }
        }));
        let copied_for_icon: Rc<Cell<bool>> = Rc::clone(&copied_cell);
        let paint_copy_icon = move |bounds: Rect, draw_commands: &mut DisplayList| {
            let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_palette: ThemePalette = cur_tok.get_palette();
            if copied_for_icon.get() {
                draw_euv_icon(
                    EuvIconName::Check,
                    bounds,
                    draw_commands,
                    resolve_toolbar_success_icon_color(cur_palette),
                );
            } else {
                let icon_fg: Color =
                    resolve_toolbar_action_surface(cur_palette, false, false).get_fg();
                draw_euv_icon(EuvIconName::Copy, bounds, draw_commands, icon_fg);
            }
        };
        let (copy_btn, copy_txt_node): (NodeId, NodeId) =
            EuvFullscreenButton::mount_toolbar_icon_button_in_tree(
                tree,
                ctx.get_scene().clone(),
                base_tokens,
                i18n_code.get_copy().as_ref(),
                on_copy_handler,
                paint_copy_icon,
            );
        inline_copy_slot.set((copy_btn, copy_txt_node));
        let header_scene: SceneHandle = ctx.get_scene().clone();
        let header_first_run: Cell<bool> = Cell::new(true);
        let custom_pills_for_theme: Vec<(NodeId, Option<NodeId>, Option<NodeId>)> =
            custom_pill_entries.clone();
        let (header_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                if header_first_run.replace(false) {
                    return;
                }
                header_scene.with_write(
                    |scene_tree: &mut SceneTree| {
                        let live_pal: ThemePalette = live_tok.get_palette();
                        let live_hdr: SurfaceColors = resolve_toolbar_header_surface(live_pal);
                        let live_act: SurfaceColors =
                            resolve_toolbar_action_surface(live_pal, false, false);
                        let live_geom: ThemeGeometry = live_tok.get_geometry();
                        if let Some(h_node) = scene_tree.get_node_mut(header_row) {
                            let _: &mut PaintStyle = h_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_hdr.get_bg()));
                            scene_tree.mark_dirty(header_row, DIRTY_PAINT);
                        }
                        if let Some(d_node) = scene_tree.get_node_mut(div_node) {
                            let _: &mut PaintStyle = d_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_pal.get_border()));
                            scene_tree.mark_dirty(div_node, DIRTY_PAINT);
                        }
                        for (dot_id, dot_c) in [
                            (dot_red, live_pal.get_destructive()),
                            (dot_yellow, live_pal.get_warning()),
                            (dot_green, live_pal.get_success()),
                        ] {
                            if let Some(dn) = scene_tree.get_node_mut(dot_id) {
                                let _: &mut PaintStyle = dn
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_c));
                                scene_tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                        }
                        let next_hover: PaintStyle =
                            toolbar_action_button_style(live_tok, false, true, false).get_paint();
                        for (act_btn, icon_opt, lbl_opt) in custom_pills_for_theme.iter() {
                            if let Some(ab_node) = scene_tree.get_node_mut(*act_btn) {
                                let _: &mut PaintStyle = ab_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_act.get_bg()))
                                    .set_border(Border::new(
                                        live_geom.get_border_width(),
                                        live_act.get_border(),
                                    ))
                                    .set_radius(CornerRadius::all(live_geom.get_radius_sm()));
                                let _: &mut SceneNode = ab_node.set_hover_style(Some(next_hover));
                                scene_tree.mark_dirty(*act_btn, DIRTY_PAINT);
                            }
                            if let Some(icon_id) = icon_opt {
                                scene_tree.mark_dirty(*icon_id, DIRTY_PAINT);
                            }
                            if let Some(lbl_id) = lbl_opt
                                && let Some(al_node) = scene_tree.get_node_mut(*lbl_id)
                            {
                                let _: &mut TextStyle = al_node
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(live_act.get_fg());
                                scene_tree.mark_dirty(*lbl_id, DIRTY_PAINT);
                            }
                        }
                        if let Some((p_btn, p_lbl)) = preview_btn_pair {
                            if let Some(pb_node) = scene_tree.get_node_mut(p_btn) {
                                let _: &mut PaintStyle = pb_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_act.get_bg()))
                                    .set_border(Border::new(
                                        live_geom.get_border_width(),
                                        live_act.get_border(),
                                    ))
                                    .set_radius(CornerRadius::all(live_geom.get_radius_sm()));
                                let _: &mut SceneNode = pb_node.set_hover_style(Some(next_hover));
                                scene_tree.mark_dirty(p_btn, DIRTY_PAINT);
                            }
                            if let Some(pl_node) = scene_tree.get_node_mut(p_lbl) {
                                let _: &mut TextStyle = pl_node
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(live_act.get_fg());
                                scene_tree.mark_dirty(p_lbl, DIRTY_PAINT);
                            }
                        }
                        if let Some(p_host) = preview_host_opt
                            && let Some(host_n) = scene_tree.get_node_mut(p_host)
                        {
                            let _: &mut PaintStyle = host_n
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_pal.get_card()));
                            scene_tree.mark_dirty(p_host, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        mark_theme_owned(
            tree,
            &[header_row, dot_red, dot_yellow, dot_green, div_node],
        );
        for (act_btn, icon_opt, lbl_opt) in custom_pill_entries.into_iter() {
            mark_theme_owned(tree, &[act_btn]);
            if let Some(icon_id) = icon_opt {
                mark_theme_owned(tree, &[icon_id]);
            }
            if let Some(lbl_id) = lbl_opt {
                mark_theme_owned(tree, &[lbl_id]);
            }
        }
        if let Some((p_btn, p_lbl)) = preview_btn_pair {
            mark_theme_owned(tree, &[p_btn, p_lbl]);
        }
        if let Some(p_host) = preview_host_opt {
            mark_theme_owned(tree, &[p_host]);
        }
        tree.attach_scope(header_row, header_scope);
        let modal_hl: Vec<usize> = if highlight_lines.is_empty() {
            Vec::new()
        } else {
            highlight_lines.clone()
        };
        let modal_code_rc: Rc<str> = Rc::clone(&code_rc);
        let modal_on_copy: Option<MarkdownStrCallback> = on_copy.clone();
        let ctx_fs: Context = ctx.clone();
        let on_open_fs_handler: EventHandler = build_markdown_fullscreen_open_handler(
            ctx_fs,
            (root, fs_portal),
            CODE_FULLSCREEN_OVERLAY_NAME,
            move || {
                CodeThemePalette::resolve(live_tokens_untracked(base_tokens).get_mode())
                    .get_background()
            },
            move |ctx_build: &Context, fs_open: Signal<bool>| {
                Self::mount_fullscreen_modal_card(
                    ctx_build,
                    base_tokens,
                    &modal_code_rc,
                    (
                        code_lang,
                        show_nums,
                        fs_open,
                        (copy_btn, copy_txt_node),
                        select_mode,
                    ),
                    (
                        &modal_hl,
                        &copied_cell,
                        &copy_timer_slot,
                        &modal_copy_slot,
                        modal_on_copy.as_ref(),
                        modal_virtual_index.as_ref(),
                    ),
                )
            },
        );
        let handle_collapse: SceneHandle = ctx.get_scene().clone();
        let ctx_preview: Context = ctx.clone();
        let code_for_preview: Rc<str> = code_rc;
        let prev_view_state: Rc<Cell<(bool, bool)>> =
            Rc::new(Cell::new((init_collapsed, init_preview)));
        let (collapse_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_collapsed: bool = collapsed_sig.get();
                let is_preview: bool = preview_sig.get();
                if (is_collapsed, is_preview) == prev_view_state.replace((is_collapsed, is_preview))
                {
                    return;
                }
                let mut newly_mounted_preview: Option<NodeId> = None;
                if !is_collapsed
                    && is_preview
                    && !preview_mounted.get()
                    && let Some(pk) = preview_kind
                {
                    let mounted_node: NodeId = Context::with(ctx_preview.clone(), || match pk {
                        CodePreviewKind::Markdown => {
                            EuvMarkdown::new(code_for_preview.to_string(), base_tokens)
                                .allow_code_preview(false)
                                .text_select(select_mode)
                                .mount()
                        }
                        CodePreviewKind::Html => render_html_preview(
                            &ctx_preview,
                            code_for_preview.as_ref(),
                            base_tokens,
                        ),
                    });
                    newly_mounted_preview = Some(mounted_node);
                    preview_mounted.set(true);
                }
                let div_disp: Display = if is_collapsed {
                    Display::None
                } else {
                    Display::Flex
                };
                let code_disp: Display = if is_collapsed || is_preview {
                    Display::None
                } else {
                    Display::Flex
                };
                let preview_disp: Display = if is_collapsed || !is_preview {
                    Display::None
                } else {
                    Display::Flex
                };
                let next_hdr_radius: CornerRadius = if is_collapsed {
                    CornerRadius::all(inner_radius_px)
                } else {
                    CornerRadius::new(inner_radius_px, inner_radius_px, 0.0, 0.0)
                };
                let cur_i18n: UiI18nStrings = UiI18nStrings::use_global().get();
                let next_toggle_lbl: String = if is_collapsed {
                    cur_i18n.get_expand().to_string()
                } else {
                    cur_i18n.get_collapse().to_string()
                };
                let next_preview_lbl: String = if is_preview {
                    cur_i18n.get_code().to_string()
                } else {
                    cur_i18n.get_preview().to_string()
                };
                handle_collapse.with_write(
                    |scene_tree: &mut SceneTree| {
                        let dirty_layout_sub: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let dirty_all: u16 = dirty_layout_sub | DIRTY_PAINT;
                        if let Some(div_n) = scene_tree.get_node_mut(div_node) {
                            let _: &mut LayoutStyle =
                                div_n.get_mut_style().get_mut_layout().set_display(div_disp);
                            scene_tree.mark_dirty(div_node, dirty_all);
                        }
                        if let Some(sc_n) = scene_tree.get_node_mut(scroll_node) {
                            let _: &mut LayoutStyle =
                                sc_n.get_mut_style().get_mut_layout().set_display(code_disp);
                            scene_tree.mark_dirty(scroll_node, dirty_all);
                        }
                        if let Some(h_sc_n) = scene_tree.get_node_mut(code_h_scroll) {
                            let _: &mut LayoutStyle = h_sc_n
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(code_disp);
                            scene_tree.mark_dirty(code_h_scroll, dirty_all);
                        }
                        if let Some(p_host) = preview_host_opt {
                            if let Some(preview_child) = newly_mounted_preview {
                                scene_tree.append_child(p_host, preview_child);
                            }
                            if let Some(ph_n) = scene_tree.get_node_mut(p_host) {
                                let _: &mut LayoutStyle = ph_n
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(preview_disp);
                                scene_tree.mark_dirty(p_host, dirty_all);
                            }
                        }
                        if let Some(hdr_n) = scene_tree.get_node_mut(header_row) {
                            let paint: &mut PaintStyle = hdr_n.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint.set_radius(next_hdr_radius);
                            EuvPartStyles::reapply_paint_overrides(paint, header_ov);
                            scene_tree.mark_dirty(header_row, DIRTY_PAINT);
                        }
                        if let Some((toggle_btn, toggle_icon)) = toggle_btn_pair {
                            if let Some(t_btn) = scene_tree.get_node_mut(toggle_btn) {
                                *t_btn.get_mut_a11y() = Some(A11yProps::new(
                                    A11yRole::Button,
                                    next_toggle_lbl.to_string(),
                                ));
                            }
                            scene_tree.mark_dirty(toggle_icon, DIRTY_PAINT);
                        }
                        if let Some((p_btn, p_lbl)) = preview_btn_pair {
                            if let Some(pb_n) = scene_tree.get_node_mut(p_btn) {
                                *pb_n.get_mut_a11y() = Some(A11yProps::new(
                                    A11yRole::Button,
                                    next_preview_lbl.to_string(),
                                ));
                            }
                            if let Some(pl_n) = scene_tree.get_node_mut(p_lbl) {
                                let _: &mut SceneNode =
                                    pl_n.set_kind(NodeKind::Text(next_preview_lbl.to_string()));
                                let dirty_text_layout: u16 = DIRTY_TEXT | DIRTY_LAYOUT;
                                scene_tree.mark_dirty(p_lbl, dirty_text_layout | DIRTY_PAINT);
                            }
                        }
                        if fill_parent_height
                            && !expand_width_unbounded
                            && let Some(root_n) = scene_tree.get_node_mut(root)
                        {
                            let lay: &mut LayoutStyle = root_n.get_mut_style().get_mut_layout();
                            if is_collapsed {
                                let _: &mut LayoutStyle = lay
                                    .set_height(Length::Auto)
                                    .set_flex_grow(0.0)
                                    .set_min_height(Length::Auto);
                            } else {
                                let _: &mut LayoutStyle = lay
                                    .set_height(Length::Percent(100.0))
                                    .set_flex_grow(1.0)
                                    .set_min_height(Length::Number(0.0));
                            }
                        }
                        scene_tree.mark_dirty(root, dirty_all);
                    },
                    (),
                );
                Context::notify_frame_needed();
            })
        });
        tree.attach_scope(root, collapse_scope);
        let mut right_children: Vec<NodeId> = Vec::with_capacity(4 + custom_action_nodes.len());
        if let Some((p_btn, _)) = preview_btn_pair {
            right_children.push(p_btn);
        }
        if let Some((t_btn, _)) = toggle_btn_pair {
            right_children.push(t_btn);
        }
        right_children.push(copy_btn);
        if show_fullscreen_btn {
            let fs_btn: NodeId = EuvFullscreenButton::enter(base_tokens)
                .a11y_label(i18n_code.get_fullscreen().as_ref())
                .on_click_handler(on_open_fs_handler)
                .mount_in_tree(tree, ctx.get_scene().clone());
            right_children.push(fs_btn);
        }
        right_children.extend(custom_action_nodes);
        tree.append_children(right_row, &right_children);
        attach_code_find_shortcut_in_tree(
            tree,
            (root, code_col, scroll_node),
            (ctx.get_scene().clone(), base_tokens),
            inline_find_sig,
            inline_run_search,
            inline_on_reveal,
            (Some((collapsed_sig, preview_sig)), None),
        );
        if let Some(p_host) = preview_host_opt {
            tree.append_children(
                root,
                &[header_row, div_node, scroll_node, p_host, fs_portal],
            );
        } else {
            tree.append_children(root, &[header_row, div_node, scroll_node, fs_portal]);
        }
        root
    }
}

/// Component rendering implementation for [`EuvCodeBlock`].
impl EuvCodeBlock {
    /// Renders the syntax-highlighted Eva-themed code block with true H+V scrolling, header chrome, optional Markdown/HTML live preview toggle, gutter, interactive Copy pill, and Fullscreen modal portal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Code block reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted code block container handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let Self {
            code,
            language,
            filename,
            default_preview,
            preview_disabled,
            text_select,
            ..
        } = self;
        let preview_kind: Option<CodePreviewKind> = if *preview_disabled {
            None
        } else {
            Self::resolve_preview_kind(language, filename.as_deref())
        };
        let initial_preview: Option<NodeId> =
            if *default_preview && preview_kind == Some(CodePreviewKind::Markdown) {
                let select_mode: TextSelectMode = text_select.unwrap_or(TextSelectMode::None);
                Some(
                    EuvMarkdown::new(code.clone(), self.get_tokens())
                        .allow_code_preview(false)
                        .text_select(select_mode)
                        .mount(),
                )
            } else {
                None
            };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree_with_preview(tree, &ctx, initial_preview),
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownHeading`.
impl EuvMarkdownHeading {
    /// Sets the interactive text selection and copy mode for the heading (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source heading.
    /// - `TextSelectMode` - Selection mode applied to the heading text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated heading.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether the heading text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source heading.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated heading.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }
    /// Mounts a Markdown heading (`H1`–`H6`) directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Heading component reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted heading node handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let lvl: u8 = self.get_level().clamp(1, 6);
        let size: f32 = match lvl {
            1 => 24.0,
            2 => 19.5,
            3 => 16.5,
            4 => 15.0,
            5 => 13.5,
            _ => 12.5,
        };
        let Self {
            text, text_select, ..
        } = self;
        let show_rule: bool = lvl <= 2;
        let heading_str: String = if text.contains(':') {
            expand_emoji_shortcodes(text.as_str())
        } else {
            text.clone()
        };
        let a11y_heading_title: String = if has_inline_markdown_trigger(text.as_str()) {
            let expanded_inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(text.as_str());
            let mut plain_buf: String = String::with_capacity(text.len());
            for seg in expanded_inlines.into_iter() {
                match seg {
                    EuvMarkdownInline::Text(source_val)
                    | EuvMarkdownInline::Bold(source_val)
                    | EuvMarkdownInline::Italic(source_val)
                    | EuvMarkdownInline::BoldItalic(source_val)
                    | EuvMarkdownInline::Code(source_val)
                    | EuvMarkdownInline::Strike(source_val)
                    | EuvMarkdownInline::Highlight(source_val)
                    | EuvMarkdownInline::Superscript(source_val)
                    | EuvMarkdownInline::Subscript(source_val)
                    | EuvMarkdownInline::Math(source_val)
                    | EuvMarkdownInline::Kbd(source_val) => plain_buf.push_str(&source_val),
                    EuvMarkdownInline::Link { label, .. } => plain_buf.push_str(&label),
                    EuvMarkdownInline::Image { alt, .. }
                    | EuvMarkdownInline::LinkedImage { alt, .. } => plain_buf.push_str(&alt),
                    EuvMarkdownInline::FootnoteRef(id) => plain_buf.push_str(&format!("[{id}]")),
                    EuvMarkdownInline::HardBreak => plain_buf.push(' '),
                }
            }
            plain_buf.trim().to_string()
        } else {
            heading_str.trim().to_string()
        };
        let mut col_st: Style = Style::default();
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_row_gap(SPACE_XS)
            .set_column_gap(SPACE_XS)
            .set_padding(Edges::new(
                if lvl == 1 {
                    0.0
                } else if lvl == 2 {
                    SPACE_SM
                } else {
                    SPACE_XS
                },
                0.0,
                0.0,
                0.0,
            ));
        let parts: &EuvPartStyles = self.get_parts();
        col_st = parts.apply_root(col_st, self.get_style());
        let root: NodeId = tree.create_view(col_st);
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_align_items(if lvl == 1 {
                AlignItems::Stretch
            } else {
                AlignItems::Center
            })
            .set_row_gap(SPACE_SM)
            .set_column_gap(SPACE_SM);
        row_st = parts.apply(EuvUiPart::Header, parts.apply(EuvUiPart::Title, row_st));
        let row_id: NodeId = tree.create_view(row_st);
        let heading_fg: Color = if lvl == 6 {
            palette.get_muted_foreground()
        } else {
            palette.get_foreground()
        };
        let heading_content_id: NodeId = if has_inline_markdown_trigger(text.as_str()) {
            let inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(text.as_str());
            let has_rich: bool = inlines
                .iter()
                .any(|seg: &EuvMarkdownInline| !matches!(seg, EuvMarkdownInline::Text(_)));
            if !has_rich {
                let mut txt_st: Style = Style::default();
                if let Some(mode) = *text_select {
                    txt_st = txt_st.text_select(mode);
                }
                txt_st
                    .get_mut_layout()
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_min_width(Length::Number(0.0));
                txt_st
                    .get_mut_text()
                    .set_font_size(size)
                    .set_weight(FontWeight::Bold)
                    .set_color(heading_fg);
                let plain: String = inlines
                    .into_iter()
                    .map(|seg: EuvMarkdownInline| match seg {
                        EuvMarkdownInline::Text(scale_val) => scale_val,
                        _ => String::new(),
                    })
                    .collect();
                tree.create_text(plain, txt_st)
            } else {
                let geometry: ThemeGeometry = tokens.get_geometry();
                let mut wrap_st: Style = Style::default();
                if let Some(mode) = *text_select {
                    wrap_st = wrap_st.text_select(mode);
                }
                wrap_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_min_width(Length::Number(0.0))
                    .set_flex_wrap(FlexWrap::Wrap)
                    .set_align_items(AlignItems::Center)
                    .set_row_gap(4.0)
                    .set_column_gap(0.0);
                let wrap_id: NodeId = tree.create_view(wrap_st);
                let expanded_inlines: Vec<EuvMarkdownInline> =
                    expand_inline_words_for_wrap(&inlines);
                let mut kids: Vec<NodeId> = Vec::with_capacity(expanded_inlines.len());
                for seg in expanded_inlines.into_iter() {
                    let kid: NodeId = match seg {
                        EuvMarkdownInline::Code(code) => {
                            let mut chip_st: Style = Style::default();
                            chip_st
                                .get_mut_layout()
                                .set_flex_direction(FlexDirection::Row)
                                .set_flex_shrink(0.0)
                                .set_align_items(AlignItems::Center)
                                .set_max_width(Length::Percent(100.0))
                                .set_padding(Edges::symmetric(1.0, 6.0))
                                .set_margin(Edges::symmetric(0.0, 3.0))
                                .set_overflow(Overflow::Hidden);
                            chip_st
                                .get_mut_paint()
                                .set_background(Some(eva.get_inline_code_bg()))
                                .set_border(Border::new(1.0, eva.get_border()))
                                .set_radius(CornerRadius::all(geometry.get_radius_sm()));
                            let mut code_txt_st: Style = Style::default();
                            if let Some(mode) = *text_select {
                                code_txt_st = code_txt_st.text_select(mode);
                            }
                            code_txt_st
                                .get_mut_text()
                                .set_font_size((size * 0.86).max(12.0))
                                .set_family(FontFamily::Monospace)
                                .set_weight(FontWeight::Bold)
                                .set_color(eva.get_inline_code_fg());
                            let chip_id: NodeId = tree.create_view(chip_st);
                            let ctxt_id: NodeId = tree.create_text(code, code_txt_st);
                            tree.append_child(chip_id, ctxt_id);
                            chip_id
                        }
                        EuvMarkdownInline::Italic(blend_factor)
                        | EuvMarkdownInline::BoldItalic(blend_factor) => {
                            let mut computed_style: Style = Style::default();
                            if let Some(mode) = *text_select {
                                computed_style = computed_style.text_select(mode);
                            }
                            computed_style
                                .get_mut_layout()
                                .set_flex_shrink(0.0)
                                .set_max_width(Length::Percent(100.0));
                            computed_style
                                .get_mut_text()
                                .set_font_size(size)
                                .set_line_height(1.3)
                                .set_weight(FontWeight::Bold)
                                .set_italic(true)
                                .set_overflow(inline_word_overflow(blend_factor.as_str()))
                                .set_color(heading_fg);
                            tree.create_text(blend_factor, computed_style)
                        }
                        EuvMarkdownInline::Strike(time_step) => {
                            let mut element_style: Style = Style::default();
                            if let Some(mode) = *text_select {
                                element_style = element_style.text_select(mode);
                            }
                            element_style
                                .get_mut_layout()
                                .set_flex_shrink(0.0)
                                .set_max_width(Length::Percent(100.0));
                            element_style
                                .get_mut_text()
                                .set_font_size(size)
                                .set_line_height(1.3)
                                .set_weight(FontWeight::Bold)
                                .set_strikethrough(true)
                                .set_overflow(inline_word_overflow(time_step.as_str()))
                                .set_color(palette.get_muted_foreground());
                            tree.create_text(time_step, element_style)
                        }
                        EuvMarkdownInline::Link { label, .. } => {
                            let clean_lbl: String = if has_inline_markdown_trigger(label.as_str()) {
                                parse_markdown_inlines(label.as_str())
                                    .into_iter()
                                    .map(|sub: EuvMarkdownInline| match sub {
                                        EuvMarkdownInline::Text(series_item)
                                        | EuvMarkdownInline::Bold(series_item)
                                        | EuvMarkdownInline::Italic(series_item)
                                        | EuvMarkdownInline::BoldItalic(series_item)
                                        | EuvMarkdownInline::Code(series_item) => series_item,
                                        _ => String::new(),
                                    })
                                    .collect()
                            } else {
                                label
                            };
                            let pieces: Vec<String> = split_inline_wrap_pieces(clean_lbl.as_str());
                            if pieces.len() <= 1 {
                                let piece: String = pieces.into_iter().next().unwrap_or(clean_lbl);
                                let mut resolved_style: Style = Style::default();
                                if let Some(mode) = *text_select {
                                    resolved_style = resolved_style.text_select(mode);
                                }
                                resolved_style
                                    .get_mut_layout()
                                    .set_flex_shrink(0.0)
                                    .set_max_width(Length::Percent(100.0));
                                resolved_style
                                    .get_mut_text()
                                    .set_font_size(size)
                                    .set_line_height(1.3)
                                    .set_weight(FontWeight::Bold)
                                    .set_underline(true)
                                    .set_overflow(inline_word_overflow(piece.as_str()))
                                    .set_color(eva.get_link());
                                tree.create_text(piece, resolved_style)
                            } else {
                                let mut last_id: NodeId = NodeId::default();
                                let last_idx: usize = pieces.len() - 1;
                                for (p_idx, piece) in pieces.into_iter().enumerate() {
                                    let mut resolved_style: Style = Style::default();
                                    if let Some(mode) = *text_select {
                                        resolved_style = resolved_style.text_select(mode);
                                    }
                                    resolved_style
                                        .get_mut_layout()
                                        .set_flex_shrink(0.0)
                                        .set_max_width(Length::Percent(100.0));
                                    resolved_style
                                        .get_mut_text()
                                        .set_font_size(size)
                                        .set_line_height(1.3)
                                        .set_weight(FontWeight::Bold)
                                        .set_underline(true)
                                        .set_overflow(inline_word_overflow(piece.as_str()))
                                        .set_color(eva.get_link());
                                    let nid: NodeId = tree.create_text(piece, resolved_style);
                                    if p_idx == last_idx {
                                        last_id = nid;
                                    } else {
                                        kids.push(nid);
                                    }
                                }
                                last_id
                            }
                        }
                        EuvMarkdownInline::Text(token_val)
                        | EuvMarkdownInline::Bold(token_val)
                        | EuvMarkdownInline::Highlight(token_val)
                        | EuvMarkdownInline::Superscript(token_val)
                        | EuvMarkdownInline::Subscript(token_val)
                        | EuvMarkdownInline::Math(token_val)
                        | EuvMarkdownInline::Kbd(token_val) => {
                            let mut node_style: Style = Style::default();
                            if let Some(mode) = *text_select {
                                node_style = node_style.text_select(mode);
                            }
                            node_style
                                .get_mut_layout()
                                .set_flex_shrink(0.0)
                                .set_max_width(Length::Percent(100.0));
                            node_style
                                .get_mut_text()
                                .set_font_size(size)
                                .set_line_height(1.3)
                                .set_weight(FontWeight::Bold)
                                .set_overflow(inline_word_overflow(token_val.as_str()))
                                .set_color(heading_fg);
                            tree.create_text(token_val, node_style)
                        }
                        EuvMarkdownInline::FootnoteRef(id) => {
                            let fn_color: Color = palette.readable_foreground_with(
                                palette.get_primary(),
                                palette.get_background(),
                            );
                            let mut active_style: Style = Style::default();
                            active_style.get_mut_layout().set_flex_shrink(0.0);
                            active_style
                                .get_mut_text()
                                .set_font_size((size * 0.65).max(10.0))
                                .set_weight(FontWeight::Bold)
                                .set_color(fn_color);
                            tree.create_text(format!("[{id}]"), active_style)
                        }
                        EuvMarkdownInline::Image { alt, .. }
                        | EuvMarkdownInline::LinkedImage { alt, .. } => {
                            let mut state_val: Style = Style::default();
                            state_val.get_mut_layout().set_flex_shrink(0.0);
                            state_val
                                .get_mut_text()
                                .set_font_size(size)
                                .set_line_height(1.3)
                                .set_weight(FontWeight::Bold)
                                .set_color(heading_fg);
                            tree.create_text(alt, state_val)
                        }
                        EuvMarkdownInline::HardBreak => {
                            let mut computed_style_primary: Style = Style::default();
                            computed_style_primary
                                .get_mut_layout()
                                .set_width(Length::Number(0.0))
                                .set_height(Length::Number(0.0));
                            tree.create_view(computed_style_primary)
                        }
                    };
                    kids.push(kid);
                }
                if !kids.is_empty() {
                    tree.append_children(wrap_id, &kids);
                }
                wrap_id
            }
        } else {
            let mut txt_st: Style = Style::default();
            if let Some(mode) = *text_select {
                txt_st = txt_st.text_select(mode);
            }
            txt_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_min_width(Length::Number(0.0));
            txt_st
                .get_mut_text()
                .set_font_size(size)
                .set_weight(FontWeight::Bold)
                .set_color(heading_fg);
            tree.create_text(heading_str, txt_st)
        };
        if lvl == 1 {
            let mut bar_st: Style = Style::default();
            bar_st
                .get_mut_layout()
                .set_width(Length::Number(4.0))
                .set_min_height(Length::Number(22.0))
                .set_align_self(AlignSelf::Stretch)
                .set_flex_shrink(0.0);
            bar_st
                .get_mut_paint()
                .set_radius(CornerRadius::all(RADIUS_PILL))
                .set_background(Some(eva.get_keyword()));
            let bar_id: NodeId = tree.create_view(bar_st);
            tree.append_children(row_id, &[bar_id, heading_content_id]);
        } else {
            tree.append_child(row_id, heading_content_id);
        }
        if let Some(root_node) = tree.get_node_mut(root) {
            *root_node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Heading, a11y_heading_title));
        }
        if show_rule {
            let mut rule_st: Style = Style::default();
            rule_st
                .get_mut_layout()
                .set_width(Length::Percent(100.0))
                .set_height(Length::Number(1.0));
            rule_st
                .get_mut_paint()
                .set_background(Some(palette.get_border()));
            let rule_id: NodeId = tree.create_view(rule_st);
            tree.append_children(root, &[row_id, rule_id]);
        } else {
            tree.append_child(root, row_id);
        }
        root
    }
}

/// Component rendering implementation for [`EuvMarkdownHeading`].
impl EuvMarkdownHeading {
    /// Renders a Markdown heading (`H1`–`H6`) with crisp scale and subtle bottom rule for `H1`/`H2`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Heading component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted heading node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree(tree),
            NodeId::default(),
        )
    }
}

/// Direct tree mounting helper for `EuvMarkdownInlineCode`.
impl EuvMarkdownInlineCode {
    /// Mounts an inline monospace code pill directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Inline code snippet slice.
    /// - `ThemeTokens` - Active theme tokens.
    /// - `CodeThemePalette` - Resolved Eva palette.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted inline code pill handle.
    pub(crate) fn mount_in_tree(
        tree: &mut SceneTree,
        snippet: &str,
        tokens: ThemeTokens,
        eva: CodeThemePalette,
    ) -> NodeId {
        let geometry: ThemeGeometry = tokens.get_geometry();
        let mut row_st: Style = Style::default();
        row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_shrink(0.0)
            .set_width(Length::FitContent)
            .set_max_width(Length::Percent(100.0))
            .set_padding(Edges::symmetric(1.0, SPACE_XS))
            .set_margin(Edges::symmetric(0.0, 3.0))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_overflow(Overflow::Hidden);
        row_st
            .get_mut_paint()
            .set_radius(CornerRadius::all(geometry.get_radius_sm()))
            .set_background(Some(eva.get_inline_code_bg()))
            .set_border(Border::new(1.0, eva.get_border()));
        let mut txt_st: Style = Style::default();
        txt_st
            .get_mut_layout()
            .set_max_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0));
        txt_st
            .get_mut_text()
            .set_overflow(TextOverflow::Wrap)
            .set_align(TextAlign::Left)
            .set_font_size(12.0)
            .set_family(FontFamily::Monospace)
            .set_weight(FontWeight::Normal)
            .set_color(eva.get_inline_code_fg());
        let root: NodeId = tree.create_view(row_st);
        let txt_id: NodeId = tree.create_text(snippet.to_string(), txt_st);
        tree.append_child(root, txt_id);
        root
    }
}

/// Component rendering implementation for [`EuvMarkdownInlineCode`].
impl EuvMarkdownInlineCode {
    /// Renders an inline monospace code pill styled with exact VS Code Eva inline-code colors.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inline code component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted inline code pill handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let snippet: &str = self.get_code().as_str();
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Code),
            parts.root_override(self.get_style()),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let node_id: NodeId = Self::mount_in_tree(tree, snippet, tokens, eva);
                EuvPartStyles::apply_override_to_tree_node(tree, node_id, root_ov);
                if let Some(txt_id) = tree.children_iter(node_id).next() {
                    EuvPartStyles::apply_override_to_tree_node(tree, txt_id, text_ov);
                }
                node_id
            },
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownMath`.
impl EuvMarkdownMath {
    /// Sets the interactive text selection and copy mode for the math block (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source math block.
    /// - `TextSelectMode` - Selection mode applied to the formula text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated math block.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether the math expression text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source math block.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated math block.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }
}

/// Component rendering implementation for [`EuvMarkdownMath`].
impl EuvMarkdownMath {
    /// Renders a display LaTeX/math formula card formatted with crisp Unicode mathematical typography.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Math block component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted display math card handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Self {
            expression,
            text_select,
            ..
        } = self;
        let math_select: Option<TextSelectMode> = *text_select;
        let formatted_lines: Vec<String> = expression
            .lines()
            .map(format_latex_math)
            .filter(|text_value: &String| !text_value.is_empty())
            .collect();
        let display_lines: Vec<String> = if formatted_lines.is_empty() {
            vec![format_latex_math(expression)]
        } else {
            formatted_lines
        };
        let parts: &EuvPartStyles = self.get_parts();
        let mut line_base_st: Style = parts.apply(
            EuvUiPart::Code,
            parts.apply(
                EuvUiPart::Text,
                style! {
                    Text::Size(Length::Number(16.0))
                    Text::Family(FontFamily::Monospace)
                    Text::Weight(FontWeight::Medium)
                    Text::Color(palette.get_foreground())
                    Text::Align(TextAlign::Center)
                    Text::Overflow(TextOverflow::Clip)
                    Flex::Shrink(FlexFactor::None)
                },
            ),
        );
        if let Some(mode) = math_select {
            line_base_st = line_base_st.text_select(mode);
        }
        let line_nodes: Vec<NodeId> = display_lines
            .into_iter()
            .map(|line_str: String| {
                view! {
                    text {
                        style: line_base_st
                        { line_str }
                    }
                }
            })
            .collect();
        let column_fifth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_MD, SPACE_MD))
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(eva.get_header_bg())
                Paint::Border(Border::new(1.0, eva.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let math_scroll_style: Style = parts.apply(
            EuvUiPart::Body,
            parts.apply(
                EuvUiPart::Content,
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Flex::AlignItems(AlignItems::Start)
                    Space::Padding(Edges::new(0.0, 0.0, SPACE_XS, 0.0))
                },
            ),
        );
        let math_inner_style: Style = style! {
            Width::Min(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        };
        let row_sixth_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::End)
                Text::SelectMode(TextSelectMode::None)
            },
        );
        let row_seventh_style: Style = parts.apply(
            EuvUiPart::Badge,
            style! {
                Flex::Shrink(FlexFactor::None)
                Space::Padding(Edges::symmetric(2.0, 6.0))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Paint::Background(eva.get_background())
                Paint::Border(Border::new(1.0, eva.get_border()))
            },
        );
        let text_quaternary_style: Style = style! {
            Text::Size(Length::Number(9.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(eva.get_keyword())
            Text::Overflow(TextOverflow::Clip)
        };
        view! {
            column {
                style: column_fifth_style
                row {
                    style: row_sixth_style
                    row {
                        style: row_seventh_style
                        text {
                            style: text_quaternary_style
                            { MD_MATH_BADGE }
                        }
                    }
                }
                scroll {
                    style: math_scroll_style
                    column {
                        style: math_inner_style
                        ..line_nodes
                    }
                }
            }
        }
    }
}

/// Fluent builder helpers for `EuvMarkdownParagraph`.
impl EuvMarkdownParagraph {
    /// Sets the interactive text selection and copy mode for the paragraph (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source paragraph.
    /// - `TextSelectMode` - Selection mode applied to the paragraph text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated paragraph.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether paragraph text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source paragraph.
    /// - `bool` - Whether text selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated paragraph.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a hyperlink click handler.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source paragraph.
    /// - `CallbackFn` - Callback invoked with clicked link URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated paragraph.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }

    /// Sets the optional relative asset base prefix used when resolving local inline image URLs.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source paragraph.
    /// - `TextValue` - Relative asset base prefix (for example `"./"` or `"../"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated paragraph.
    #[must_use]
    pub fn asset_base<TextValue>(mut self, base: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_asset_base(base.into());
        self
    }

    /// Computes proportional display dimensions for a decoded image constrained to `(max_w, max_h)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Decoded image width in pixels.
    /// - `u32` - Decoded image height in pixels.
    /// - `f32` - Maximum logical display width.
    /// - `f32` - Maximum logical display height.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Aspect-preserving logical `(width, height)`.
    #[must_use]
    pub(crate) fn fit_image_dims(img_w: u32, img_h: u32, max_w: f32, max_h: f32) -> (f32, f32) {
        let width_val: f32 = (img_w.max(1)) as f32;
        let height_val: f32 = (img_h.max(1)) as f32;
        let scale_w: f32 = if width_val > max_w {
            max_w / width_val
        } else {
            1.0
        };
        let scale_h: f32 = if height_val > max_h {
            max_h / height_val
        } else {
            1.0
        };
        let scale: f32 = scale_w.min(scale_h);
        ((width_val * scale).max(1.0), (height_val * scale).max(1.0))
    }

    /// Returns `true` when `url` points to a known badge image host or badge SVG endpoint.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw or resolved Markdown image URL.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the URL matches a badge provider pattern.
    #[must_use]
    pub(crate) fn is_badge_image_url(url: &str) -> bool {
        let lower: String = url.to_ascii_lowercase();
        MD_BADGE_HOST_PATTERNS
            .iter()
            .any(|pat: &&str| lower.contains(pat))
    }

    /// Computes uniform fixed-height (`MD_BADGE_HEIGHT`) aspect-preserving dimensions for inline badges, or standard constrained inline dimensions for non-badge inline images.
    ///
    /// # Arguments
    ///
    /// - `u32` - Decoded image natural width in pixels.
    /// - `u32` - Decoded image natural height in pixels.
    /// - `&str` - Resolved image URL.
    /// - `bool` - Whether the surrounding inline context explicitly marks this image as a badge.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Logical `(width, height)` preserving badge height parity.
    #[must_use]
    pub(crate) fn fit_inline_image_dims(
        img_w: u32,
        img_h: u32,
        url: &str,
        force_badge: bool,
    ) -> (f32, f32) {
        let is_badge: bool = force_badge
            || Self::is_badge_image_url(url)
            || (img_h <= MD_BADGE_MAX_NATURAL_HEIGHT && img_w >= img_h);
        if is_badge {
            let nat_w: f32 = img_w.max(1) as f32;
            let nat_h: f32 = img_h.max(1) as f32;
            let width: f32 =
                (MD_BADGE_HEIGHT * (nat_w / nat_h)).clamp(MD_BADGE_MIN_WIDTH, MD_BADGE_MAX_WIDTH);
            return (width, MD_BADGE_HEIGHT);
        }
        Self::fit_image_dims(
            img_w,
            img_h,
            MD_IMAGE_MAX_DISPLAY_WIDTH,
            MD_IMAGE_INLINE_MAX_HEIGHT,
        )
    }

    /// Mounts a decoded or asynchronously loaded inline image node into `tree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Accessible alt caption.
    /// - `&str` - Raw Markdown image URI.
    /// - `&str` - Relative asset base prefix.
    /// - `(ThemeTokens, CodeThemePalette)` - Active theme tokens and Eva palette.
    /// - `bool` - Whether clicking the rendered image opens the interactive lightbox preview portal.
    /// - `bool` - Whether this inline image belongs to a badge context requiring fixed `MD_BADGE_HEIGHT`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted inline image host container handle.
    fn mount_inline_image_in_tree(
        tree: &mut SceneTree,
        alt: &str,
        raw_url: &str,
        asset_base: &str,
        theme: (ThemeTokens, CodeThemePalette),
        enable_lightbox: bool,
        force_badge: bool,
    ) -> NodeId {
        let (tokens, _): (ThemeTokens, CodeThemePalette) = theme;
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let ctx: Context = Context::current();
        let resolved: String = resolve_markdown_asset_url(raw_url, asset_base);
        let is_badge_hint: bool = force_badge || Self::is_badge_image_url(&resolved);
        let mut host_st: Style = Style::default();
        host_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_shrink(0.0)
            .set_max_width(Length::Percent(100.0))
            .set_align_items(AlignItems::Center)
            .set_overflow(Overflow::Hidden);
        if is_badge_hint {
            host_st
                .get_mut_layout()
                .set_height(Length::Number(MD_BADGE_HEIGHT));
        }
        let host_id: NodeId = tree.create_view(host_st);
        let lb_portal_opt: Option<NodeId> = if enable_lightbox {
            Some(create_image_lightbox_portal(tree))
        } else {
            None
        };
        if let Some(buf) = Context::cached_network_image(&resolved) {
            let (dw, dh): (f32, f32) = Self::fit_inline_image_dims(
                buf.get_width(),
                buf.get_height(),
                &resolved,
                is_badge_hint,
            );
            let img_node: NodeId = mount_markdown_image_node(
                tree,
                ctx,
                buf,
                (dw, dh, geometry.get_radius_sm()),
                (alt, tokens, false, lb_portal_opt),
            );
            if let Some(lb_portal) = lb_portal_opt {
                tree.append_children(host_id, &[img_node, lb_portal]);
            } else {
                tree.append_child(host_id, img_node);
            }
            return host_id;
        }
        let alt_trimmed: &str = alt.trim();
        let mut skel_st: Style = Style::default();
        skel_st
            .get_mut_layout()
            .set_width(Length::Number(MD_BADGE_MIN_WIDTH))
            .set_height(Length::Number(if is_badge_hint {
                MD_BADGE_HEIGHT
            } else {
                18.0
            }))
            .set_flex_shrink(0.0)
            .set_overflow(Overflow::Hidden);
        skel_st
            .get_mut_paint()
            .set_radius(CornerRadius::all(geometry.get_radius_sm()))
            .set_background(Some(palette.get_muted().with_alpha(64)))
            .set_pointer_events(PointerEvents::None);
        let placeholder_node: NodeId = tree.create_view(skel_st);
        if !alt_trimmed.is_empty()
            && let Some(node) = tree.get_node_mut(placeholder_node)
        {
            *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Image, alt_trimmed.to_string()));
        }
        if let Some(lb_portal) = lb_portal_opt {
            tree.append_children(host_id, &[placeholder_node, lb_portal]);
        } else {
            tree.append_child(host_id, placeholder_node);
        }
        let scene: SceneHandle = ctx.get_scene().clone();
        let alt_owned: String = alt.to_string();
        let resolved_cb: String = resolved.clone();
        let radius_sm: f32 = geometry.get_radius_sm();
        let ctx_cb: Context = ctx;
        Context::request_network_image(
            &resolved,
            Rc::new(move |loaded: Option<ImageBuffer>| {
                if let Some(buf) = loaded {
                    let (dw, dh): (f32, f32) = Self::fit_inline_image_dims(
                        buf.get_width(),
                        buf.get_height(),
                        &resolved_cb,
                        is_badge_hint,
                    );
                    let alt_c: String = alt_owned.clone();
                    let ctx_inner: Context = ctx_cb.clone();
                    scene.with_write(
                        |scene_tree: &mut SceneTree| {
                            if scene_tree.get_node(host_id).is_none() {
                                return;
                            }
                            let active_lb: Option<NodeId> = lb_portal_opt
                                .filter(|&id: &NodeId| scene_tree.get_node(id).is_some());
                            let img_node: NodeId = mount_markdown_image_node(
                                scene_tree,
                                ctx_inner,
                                buf,
                                (dw, dh, radius_sm),
                                (&alt_c, tokens, false, active_lb),
                            );
                            if let Some(lb_portal) = active_lb {
                                scene_tree.replace_children(host_id, &[img_node, lb_portal]);
                            } else {
                                scene_tree.replace_children(host_id, &[img_node]);
                            }
                            Context::notify_frame_needed();
                        },
                        (),
                    );
                }
            }),
        );
        host_id
    }

    /// Mounts a plain body text paragraph node directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Plain body text slice.
    /// - `ThemePalette` - Resolved active theme palette.
    /// - `Option<TextSelectMode>` - Optional explicit text selection mode.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted body text node handle.
    #[inline(always)]
    pub(crate) fn mount_plain_in_tree(
        tree: &mut SceneTree,
        text: &str,
        palette: ThemePalette,
        text_select: Option<TextSelectMode>,
    ) -> NodeId {
        let mut computed_style: Style = Style::default();
        if let Some(mode) = text_select {
            computed_style = computed_style.text_select(mode);
        }
        computed_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        computed_style
            .get_mut_text()
            .set_font_size(14.0)
            .set_line_height(1.45)
            .set_color(palette.get_foreground());
        tree.create_text(text.to_string(), computed_style)
    }

    /// Mounts a plain body text paragraph node directly without allocating an inline AST.
    ///
    /// # Arguments
    ///
    /// - `&str` - Plain body text slice.
    /// - `ThemePalette` - Resolved active theme palette.
    /// - `Option<TextSelectMode>` - Optional explicit text selection mode.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted body text node handle.
    #[inline(always)]
    pub(crate) fn mount_plain_text(
        text: &str,
        palette: ThemePalette,
        text_select: Option<TextSelectMode>,
    ) -> NodeId {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| Self::mount_plain_in_tree(tree, text, palette, text_select),
            NodeId::default(),
        )
    }

    /// Mounts a single parsed `EuvMarkdownInline` segment directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&EuvMarkdownInline` - Borrowed inline segment.
    /// - `(ThemeTokens, CodeThemePalette, (Color, Color))` - Active theme tokens, Eva palette, and highlight `(bg, fg)` colors.
    /// - `Option<TextSelectMode>` - Optional explicit text selection mode.
    /// - `&str` - Relative asset base prefix for resolving local image URIs.
    /// - `Option<&MarkdownStrCallback>` - Optional link-click handler.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted inline node handle.
    fn render_inline_in_tree(
        tree: &mut SceneTree,
        seg: &EuvMarkdownInline,
        theme: (ThemeTokens, CodeThemePalette, (Color, Color)),
        text_select: Option<TextSelectMode>,
        asset_base: &str,
        on_link: Option<&MarkdownStrCallback>,
    ) -> NodeId {
        let (tokens, eva, hl_colors): (ThemeTokens, CodeThemePalette, (Color, Color)) = theme;
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let (hl_bg, hl_fg): (Color, Color) = hl_colors;
        let base_sel_st: Style = match text_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        match seg {
            EuvMarkdownInline::Text(blend_factor) => {
                let mut computed_style: Style = base_sel_st;
                computed_style
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                computed_style
                    .get_mut_text()
                    .set_font_size(14.0)
                    .set_line_height(1.45)
                    .set_overflow(inline_word_overflow(blend_factor.as_str()))
                    .set_color(palette.get_foreground());
                tree.create_text(blend_factor.clone(), computed_style)
            }
            EuvMarkdownInline::Bold(time_step) => {
                let mut element_style: Style = base_sel_st;
                element_style
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                element_style
                    .get_mut_text()
                    .set_font_size(14.0)
                    .set_line_height(1.45)
                    .set_weight(FontWeight::Bold)
                    .set_overflow(inline_word_overflow(time_step.as_str()))
                    .set_color(palette.get_foreground());
                tree.create_text(time_step.clone(), element_style)
            }
            EuvMarkdownInline::Italic(token_val) => {
                let mut resolved_style: Style = base_sel_st;
                resolved_style
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                resolved_style
                    .get_mut_text()
                    .set_font_size(14.0)
                    .set_line_height(1.45)
                    .set_italic(true)
                    .set_overflow(inline_word_overflow(token_val.as_str()))
                    .set_color(palette.get_foreground());
                tree.create_text(token_val.clone(), resolved_style)
            }
            EuvMarkdownInline::BoldItalic(target_val) => {
                let mut node_style: Style = base_sel_st;
                node_style
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                node_style
                    .get_mut_text()
                    .set_font_size(14.0)
                    .set_line_height(1.45)
                    .set_weight(FontWeight::Bold)
                    .set_italic(true)
                    .set_overflow(inline_word_overflow(target_val.as_str()))
                    .set_color(palette.get_foreground());
                tree.create_text(target_val.clone(), node_style)
            }
            EuvMarkdownInline::Strike(blend_factor_primary) => {
                let mut active_style: Style = base_sel_st;
                active_style
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                active_style
                    .get_mut_text()
                    .set_font_size(14.0)
                    .set_line_height(1.45)
                    .set_overflow(inline_word_overflow(blend_factor_primary.as_str()))
                    .set_color(palette.get_muted_foreground())
                    .set_strikethrough(true);
                tree.create_text(blend_factor_primary.clone(), active_style)
            }
            EuvMarkdownInline::Highlight(blend_factor_secondary) => {
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_width(Length::FitContent)
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_max_width(Length::Percent(100.0))
                    .set_padding(Edges::symmetric(1.0, SPACE_XS))
                    .set_margin(Edges::symmetric(0.0, 3.0))
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()))
                    .set_background(Some(hl_bg));
                let mut txt_st: Style = base_sel_st;
                txt_st
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                txt_st
                    .get_mut_text()
                    .set_font_size(13.5)
                    .set_line_height(1.45)
                    .set_weight(FontWeight::Medium)
                    .set_align(TextAlign::Center)
                    .set_overflow(inline_word_overflow(blend_factor_secondary.as_str()))
                    .set_color(hl_fg);
                let row_id: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(blend_factor_secondary.clone(), txt_st);
                tree.append_child(row_id, txt_id);
                row_id
            }
            EuvMarkdownInline::Superscript(blend_factor_next) => {
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_padding(Edges::new(0.0, 1.0, 6.0, 1.0));
                let mut txt_st: Style = base_sel_st;
                txt_st
                    .get_mut_text()
                    .set_font_size(10.5)
                    .set_weight(FontWeight::SemiBold)
                    .set_color(palette.get_foreground());
                let row_id: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(blend_factor_next.clone(), txt_st);
                tree.append_child(row_id, txt_id);
                row_id
            }
            EuvMarkdownInline::Subscript(blend_factor_alt) => {
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_padding(Edges::new(6.0, 1.0, 0.0, 1.0));
                let mut txt_st: Style = base_sel_st;
                txt_st
                    .get_mut_text()
                    .set_font_size(10.5)
                    .set_weight(FontWeight::SemiBold)
                    .set_color(palette.get_foreground());
                let row_id: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(blend_factor_alt.clone(), txt_st);
                tree.append_child(row_id, txt_id);
                row_id
            }
            EuvMarkdownInline::Code(code) => {
                EuvMarkdownInlineCode::mount_in_tree(tree, code.as_str(), tokens, eva)
            }
            EuvMarkdownInline::Math(expr) => {
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_width(Length::FitContent)
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_max_width(Length::Percent(100.0))
                    .set_padding(Edges::symmetric(1.0, SPACE_XS))
                    .set_margin(Edges::symmetric(0.0, 3.0))
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()))
                    .set_background(Some(eva.get_inline_code_bg()))
                    .set_border(Border::new(1.0, eva.get_border()));
                let mut txt_st: Style = base_sel_st;
                txt_st
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                txt_st
                    .get_mut_text()
                    .set_font_size(13.0)
                    .set_family(FontFamily::Monospace)
                    .set_align(TextAlign::Center)
                    .set_overflow(inline_word_overflow(expr.as_str()))
                    .set_color(eva.get_keyword());
                let row_id: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(expr.clone(), txt_st);
                tree.append_child(row_id, txt_id);
                row_id
            }
            EuvMarkdownInline::FootnoteRef(id) => {
                let fn_bg: Color = palette.get_primary().with_alpha(28);
                let fn_fg: Color = palette.readable_foreground_with(
                    palette.get_primary(),
                    blend_over(fn_bg, palette.get_background()),
                );
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_align_self(AlignSelf::Start)
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_padding(Edges::symmetric(1.0, SPACE_XS))
                    .set_margin(Edges::new(0.0, 2.0, SPACE_XS, 2.0))
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()))
                    .set_background(Some(fn_bg));
                let mut txt_st: Style = Style::default();
                txt_st
                    .get_mut_text()
                    .set_font_size(10.0)
                    .set_weight(FontWeight::Bold)
                    .set_align(TextAlign::Center)
                    .set_overflow(TextOverflow::Clip)
                    .set_color(fn_fg);
                let row_id: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(format!("[{id}]"), txt_st);
                tree.append_child(row_id, txt_id);
                row_id
            }
            EuvMarkdownInline::Image { alt, url } => Self::mount_inline_image_in_tree(
                tree,
                alt.as_str(),
                url.as_str(),
                asset_base,
                (tokens, eva),
                true,
                false,
            ),
            EuvMarkdownInline::LinkedImage {
                alt,
                image_url,
                link_url,
            } => {
                let cb_opt: Option<MarkdownStrCallback> = on_link.cloned();
                let url_owned: String = link_url.clone();
                let click_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                    if let Some(callback_fn) = cb_opt.as_ref() {
                        callback_fn(&url_owned);
                    } else {
                        let _: bool = SystemCapabilities::open_external_url(&url_owned);
                    }
                }));
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0))
                    .set_padding(Edges::all(SPACE_XS))
                    .set_align_items(AlignItems::Center)
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()))
                    .set_cursor(CursorIcon::Pointer);
                let row_id: NodeId = tree.create_view(row_st);
                if let Some(node) = tree.get_node_mut(row_id) {
                    node.get_mut_handlers().set_on_click(Some(click_handler));
                    node.get_mut_interaction().set_focusable(true);
                    if !alt.is_empty() {
                        *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Link, alt.clone()));
                    }
                }
                let img_host: NodeId = Self::mount_inline_image_in_tree(
                    tree,
                    alt.as_str(),
                    image_url.as_str(),
                    asset_base,
                    (tokens, eva),
                    false,
                    true,
                );
                tree.append_child(row_id, img_host);
                row_id
            }
            EuvMarkdownInline::Kbd(key) => {
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_width(Length::FitContent)
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_padding(Edges::symmetric(2.0, 6.0))
                    .set_margin(Edges::symmetric(0.0, 3.0))
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_background(Some(palette.get_muted()))
                    .set_border(Border::new(
                        geometry.get_border_width().max(0.0),
                        palette.get_border(),
                    ))
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()));
                let mut txt_st: Style = Style::default();
                txt_st
                    .get_mut_text()
                    .set_family(FontFamily::Monospace)
                    .set_font_size(11.0)
                    .set_color(palette.get_foreground())
                    .set_align(TextAlign::Center)
                    .set_overflow(TextOverflow::Clip);
                let row_id: NodeId = tree.create_view(row_st);
                let txt_id: NodeId = tree.create_text(key.clone(), txt_st);
                tree.append_child(row_id, txt_id);
                row_id
            }
            EuvMarkdownInline::Link { label, url } => {
                let cb_opt: Option<MarkdownStrCallback> = on_link.cloned();
                let url_owned: String = url.clone();
                let click_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                    if let Some(handler_cb) = cb_opt.as_ref() {
                        handler_cb(&url_owned);
                    } else {
                        let _: bool = SystemCapabilities::open_external_url(&url_owned);
                    }
                }));
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_shrink(0.0)
                    .set_width(Length::FitContent)
                    .set_flex_wrap(FlexWrap::Wrap)
                    .set_align_items(AlignItems::Center)
                    .set_max_width(Length::Percent(100.0))
                    .set_padding(Edges::symmetric(2.0, SPACE_XS))
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()))
                    .set_cursor(CursorIcon::Pointer);
                let mut hover_paint: PaintStyle = row_st.get_paint();
                let _: &mut PaintStyle = hover_paint
                    .set_background(Some(eva.get_link().with_alpha(MD_LINK_HOVER_ALPHA)));
                let mut link_st: Style = base_sel_st;
                link_st
                    .get_mut_layout()
                    .set_flex_shrink(0.0)
                    .set_max_width(Length::Percent(100.0));
                link_st
                    .get_mut_text()
                    .set_font_size(14.0)
                    .set_line_height(1.45)
                    .set_weight(FontWeight::SemiBold)
                    .set_overflow(inline_word_overflow(label.as_str()))
                    .set_color(eva.get_link())
                    .set_underline(true);
                let row_id: NodeId = tree.create_view(row_st);
                if let Some(node) = tree.get_node_mut(row_id) {
                    node.get_mut_handlers().set_on_click(Some(click_handler));
                    node.get_mut_interaction().set_focusable(true);
                    let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                    let link_a11y_label: String = if label.trim().is_empty() {
                        url.clone()
                    } else {
                        label.clone()
                    };
                    *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Link, link_a11y_label));
                }
                if has_inline_markdown_trigger(label.as_str()) {
                    let raw_subs: Vec<EuvMarkdownInline> = parse_markdown_inlines(label.as_str());
                    let sub_spans: Vec<EuvMarkdownInline> = expand_inline_words_for_wrap(&raw_subs);
                    let mut kids: Vec<NodeId> = Vec::with_capacity(sub_spans.len());
                    for sub in sub_spans.into_iter() {
                        let kid: NodeId = match sub {
                            EuvMarkdownInline::Code(code) => {
                                let mut chip_st: Style = Style::default();
                                chip_st
                                    .get_mut_layout()
                                    .set_flex_direction(FlexDirection::Row)
                                    .set_align_items(AlignItems::Center)
                                    .set_max_width(Length::Percent(100.0))
                                    .set_padding(Edges::symmetric(1.0, 5.0))
                                    .set_overflow(Overflow::Hidden);
                                chip_st
                                    .get_mut_paint()
                                    .set_background(Some(eva.get_inline_code_bg()))
                                    .set_border(Border::new(1.0, eva.get_border()))
                                    .set_radius(CornerRadius::all(geometry.get_radius_sm()));
                                let mut c_st: Style = base_sel_st;
                                c_st.get_mut_text()
                                    .set_font_size(12.5)
                                    .set_family(FontFamily::Monospace)
                                    .set_weight(FontWeight::SemiBold)
                                    .set_color(eva.get_link())
                                    .set_underline(true);
                                let chip_id: NodeId = tree.create_view(chip_st);
                                let c_id: NodeId = tree.create_text(code, c_st);
                                tree.append_child(chip_id, c_id);
                                chip_id
                            }
                            EuvMarkdownInline::Bold(source_val) => {
                                let mut b_st: Style = link_st;
                                b_st.get_mut_text()
                                    .set_weight(FontWeight::Bold)
                                    .set_overflow(inline_word_overflow(source_val.as_str()));
                                tree.create_text(source_val, b_st)
                            }
                            EuvMarkdownInline::Italic(scale_val) => {
                                let mut i_st: Style = link_st;
                                i_st.get_mut_text()
                                    .set_italic(true)
                                    .set_overflow(inline_word_overflow(scale_val.as_str()));
                                tree.create_text(scale_val, i_st)
                            }
                            EuvMarkdownInline::BoldItalic(series_item) => {
                                let mut bi_st: Style = link_st;
                                bi_st
                                    .get_mut_text()
                                    .set_weight(FontWeight::Bold)
                                    .set_italic(true)
                                    .set_overflow(inline_word_overflow(series_item.as_str()));
                                tree.create_text(series_item, bi_st)
                            }
                            EuvMarkdownInline::Strike(text_slice) => {
                                let mut s_st: Style = link_st;
                                s_st.get_mut_text()
                                    .set_strikethrough(true)
                                    .set_overflow(inline_word_overflow(text_slice.as_str()));
                                tree.create_text(text_slice, s_st)
                            }
                            EuvMarkdownInline::Text(source_val_primary)
                            | EuvMarkdownInline::Highlight(source_val_primary)
                            | EuvMarkdownInline::Superscript(source_val_primary)
                            | EuvMarkdownInline::Subscript(source_val_primary)
                            | EuvMarkdownInline::Math(source_val_primary)
                            | EuvMarkdownInline::Kbd(source_val_primary) => {
                                let mut t_st: Style = link_st;
                                t_st.get_mut_text().set_overflow(inline_word_overflow(
                                    source_val_primary.as_str(),
                                ));
                                tree.create_text(source_val_primary, t_st)
                            }
                            EuvMarkdownInline::Image { alt, url: img_u } => {
                                Self::mount_inline_image_in_tree(
                                    tree,
                                    alt.as_str(),
                                    img_u.as_str(),
                                    asset_base,
                                    (tokens, eva),
                                    false,
                                    true,
                                )
                            }
                            _ => continue,
                        };
                        kids.push(kid);
                    }
                    if kids.is_empty() {
                        let txt_id: NodeId = tree.create_text(label.clone(), link_st);
                        tree.append_child(row_id, txt_id);
                    } else {
                        tree.append_children(row_id, &kids);
                    }
                } else {
                    let txt_id: NodeId = tree.create_text(label.clone(), link_st);
                    tree.append_child(row_id, txt_id);
                }
                row_id
            }
            EuvMarkdownInline::HardBreak => {
                let mut state_val: Style = Style::default();
                state_val
                    .get_mut_layout()
                    .set_width(Length::Number(0.0))
                    .set_height(Length::Number(0.0));
                tree.create_view(state_val)
            }
        }
    }

    /// Mounts a plain-text Markdown hyperlink as one or more wrap-friendly segments sharing a unified whole-link hover state, flush interior joins, and outer-only padding and corner radii.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Full link display label.
    /// - `&str` - Link destination URL.
    /// - `(ThemeTokens, CodeThemePalette)` - Active theme and Eva syntax palette.
    /// - `Option<TextSelectMode>` - Optional inherited text selection mode.
    /// - `Option<&MarkdownStrCallback>` - Optional link activation callback.
    /// - `&mut Vec<NodeId>` - Output vector receiving all mounted segment nodes.
    fn mount_plain_link_segments_in_tree(
        tree: &mut SceneTree,
        label: &str,
        url: &str,
        style_ctx: (ThemeTokens, CodeThemePalette),
        text_select: Option<TextSelectMode>,
        on_link: Option<&MarkdownStrCallback>,
        out: &mut Vec<NodeId>,
    ) {
        let (tokens, eva): (ThemeTokens, CodeThemePalette) = style_ctx;
        let geometry: ThemeGeometry = tokens.get_geometry();
        let radius_px: f32 = geometry.get_radius_sm();
        let mut pieces: Vec<String> = split_inline_wrap_pieces(label);
        if pieces.is_empty() {
            pieces.push(label.to_string());
        }
        let cb_opt: Option<MarkdownStrCallback> = on_link.cloned();
        let url_owned: String = url.to_string();
        let click_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            if let Some(handler_cb) = cb_opt.as_ref() {
                handler_cb(&url_owned);
            } else {
                let _: bool = SystemCapabilities::open_external_url(&url_owned);
            }
        }));
        let base_sel_st: Style = match text_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        let link_a11y_label: String = if label.trim().is_empty() {
            url.to_string()
        } else {
            label.to_string()
        };
        let hover_bg: Color = eva.get_link().with_alpha(MD_LINK_HOVER_ALPHA);
        let piece_count: usize = pieces.len();
        let mut group_ids: Vec<NodeId> = Vec::with_capacity(piece_count);
        for (idx, piece) in pieces.into_iter().enumerate() {
            let is_first: bool = idx == 0;
            let is_last: bool = idx + 1 == piece_count;
            let pad_left: f32 = if is_first { SPACE_XS } else { 0.0 };
            let pad_right: f32 = if is_last { SPACE_XS } else { 0.0 };
            let seg_radius: CornerRadius = match (is_first, is_last) {
                (true, true) => CornerRadius::all(radius_px),
                (true, false) => CornerRadius::new(radius_px, 0.0, 0.0, radius_px),
                (false, true) => CornerRadius::new(0.0, radius_px, radius_px, 0.0),
                (false, false) => CornerRadius::all(0.0),
            };
            let mut row_st: Style = Style::default();
            row_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_flex_shrink(0.0)
                .set_align_self(AlignSelf::Start)
                .set_align_items(AlignItems::Center)
                .set_max_width(Length::Percent(100.0))
                .set_padding(Edges::new(2.0, pad_right, 2.0, pad_left))
                .set_overflow(Overflow::Hidden);
            row_st
                .get_mut_paint()
                .set_radius(seg_radius)
                .set_cursor(CursorIcon::Pointer);
            let mut hover_paint: PaintStyle = row_st.get_paint();
            let _: &mut PaintStyle = hover_paint.set_background(Some(hover_bg));
            let mut link_st: Style = base_sel_st;
            link_st
                .get_mut_layout()
                .set_flex_shrink(0.0)
                .set_max_width(Length::Percent(100.0));
            link_st
                .get_mut_text()
                .set_font_size(14.0)
                .set_line_height(1.45)
                .set_weight(FontWeight::SemiBold)
                .set_overflow(inline_word_overflow(piece.as_str()))
                .set_color(eva.get_link())
                .set_underline(true);
            let seg_id: NodeId = tree.create_view(row_st);
            if let Some(node) = tree.get_node_mut(seg_id) {
                node.get_mut_handlers()
                    .set_on_click(Some(Rc::clone(&click_handler)));
                node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                *node.get_mut_a11y() =
                    Some(A11yProps::new(A11yRole::Link, link_a11y_label.clone()));
            }
            let txt_id: NodeId = tree.create_text(piece, link_st);
            tree.append_child(seg_id, txt_id);
            group_ids.push(seg_id);
        }
        if group_ids.len() > 1 {
            let scene_handle: SceneHandle = Context::current().get_scene().clone();
            let shared_ids: Rc<Vec<NodeId>> = Rc::new(group_ids.clone());
            let hover_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
            for &seg_id in shared_ids.iter() {
                let ids_enter: Rc<Vec<NodeId>> = Rc::clone(&shared_ids);
                let cnt_enter: Rc<Cell<u32>> = Rc::clone(&hover_count);
                let scene_enter: SceneHandle = scene_handle.clone();
                let enter_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                    let next_cnt: u32 = cnt_enter.get().saturating_add(1);
                    cnt_enter.set(next_cnt);
                    let live_tok: ThemeTokens = live_tokens_untracked(tokens);
                    let live_eva: CodeThemePalette = CodeThemePalette::resolve(live_tok.get_mode());
                    let live_bg: Color = live_eva.get_link().with_alpha(MD_LINK_HOVER_ALPHA);
                    scene_enter.with_write(
                        |scene_tree: &mut SceneTree| {
                            for &member_id in ids_enter.iter() {
                                if let Some(member) = scene_tree.get_node_mut(member_id) {
                                    let _: &mut PaintStyle = member
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(live_bg));
                                    let mut next_hover_p: PaintStyle =
                                        member.style_ref().get_paint();
                                    let _: &mut PaintStyle =
                                        next_hover_p.set_background(Some(live_bg));
                                    let _: &mut SceneNode =
                                        member.set_hover_style(Some(next_hover_p));
                                    scene_tree.mark_dirty(member_id, DIRTY_PAINT);
                                }
                            }
                        },
                        (),
                    );
                }));
                let ids_leave: Rc<Vec<NodeId>> = Rc::clone(&shared_ids);
                let cnt_leave: Rc<Cell<u32>> = Rc::clone(&hover_count);
                let scene_leave: SceneHandle = scene_handle.clone();
                let leave_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                    let next_cnt: u32 = cnt_leave.get().saturating_sub(1);
                    cnt_leave.set(next_cnt);
                    if next_cnt == 0 {
                        scene_leave.with_write(
                            |scene_tree: &mut SceneTree| {
                                for &member_id in ids_leave.iter() {
                                    if let Some(member) = scene_tree.get_node_mut(member_id) {
                                        let _: &mut PaintStyle = member
                                            .get_mut_style()
                                            .get_mut_paint()
                                            .set_background(None);
                                        scene_tree.mark_dirty(member_id, DIRTY_PAINT);
                                    }
                                }
                            },
                            (),
                        );
                    }
                }));
                if let Some(node) = tree.get_node_mut(seg_id) {
                    node.get_mut_handlers()
                        .set_on_pointer_enter(Some(enter_handler))
                        .set_on_pointer_leave(Some(leave_handler));
                }
            }
        }
        out.extend(group_ids);
    }

    /// Mounts a long Markdown inline highlight (`> MD_HIGHLIGHT_SINGLE_SPAN_MAX_CHARS`) as flush continuous wrap segments so wrapped lines never leave an empty trailing rectangle.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Highlighted text slice.
    /// - `(ThemeTokens, (Color, Color))` - Active theme tokens and resolved `(bg, fg)` highlight colors.
    /// - `Option<TextSelectMode>` - Optional inherited text selection mode.
    /// - `&mut Vec<NodeId>` - Output vector receiving mounted highlight segment nodes.
    fn mount_long_highlight_segments_in_tree(
        tree: &mut SceneTree,
        text_val: &str,
        style_ctx: (ThemeTokens, (Color, Color)),
        text_select: Option<TextSelectMode>,
        out: &mut Vec<NodeId>,
    ) {
        let (tokens, (hl_bg, hl_fg)): (ThemeTokens, (Color, Color)) = style_ctx;
        let radius_px: f32 = tokens.get_geometry().get_radius_sm();
        let mut pieces: Vec<String> = split_inline_wrap_pieces(text_val);
        if pieces.is_empty() {
            pieces.push(text_val.to_string());
        }
        let base_sel_st: Style = match text_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        let piece_count: usize = pieces.len();
        for (idx, piece) in pieces.into_iter().enumerate() {
            let is_first: bool = idx == 0;
            let is_last: bool = idx + 1 == piece_count;
            let pad_left: f32 = if is_first { SPACE_XS } else { 0.0 };
            let pad_right: f32 = if is_last { SPACE_XS } else { 0.0 };
            let seg_radius: CornerRadius = match (is_first, is_last) {
                (true, true) => CornerRadius::all(radius_px),
                (true, false) => CornerRadius::new(radius_px, 0.0, 0.0, radius_px),
                (false, true) => CornerRadius::new(0.0, radius_px, radius_px, 0.0),
                (false, false) => CornerRadius::all(0.0),
            };
            let mut row_st: Style = Style::default();
            row_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_flex_shrink(0.0)
                .set_align_self(AlignSelf::Start)
                .set_align_items(AlignItems::Center)
                .set_max_width(Length::Percent(100.0))
                .set_padding(Edges::new(1.0, pad_right, 1.0, pad_left))
                .set_overflow(Overflow::Hidden);
            row_st
                .get_mut_paint()
                .set_radius(seg_radius)
                .set_background(Some(hl_bg));
            let mut txt_st: Style = base_sel_st;
            txt_st
                .get_mut_layout()
                .set_flex_shrink(0.0)
                .set_max_width(Length::Percent(100.0));
            txt_st
                .get_mut_text()
                .set_font_size(13.5)
                .set_line_height(1.45)
                .set_weight(FontWeight::Medium)
                .set_overflow(inline_word_overflow(piece.as_str()))
                .set_color(hl_fg);
            let seg_id: NodeId = tree.create_view(row_st);
            let txt_id: NodeId = tree.create_text(piece, txt_st);
            tree.append_child(seg_id, txt_id);
            out.push(seg_id);
        }
    }

    /// Mounts one inline Markdown segment (or unified multi-segment link/highlight group) directly into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&EuvMarkdownInline` - Parsed inline segment.
    /// - `(ThemeTokens, CodeThemePalette, (Color, Color))` - Active theme, Eva palette, and highlight `(bg, fg)`.
    /// - `Option<TextSelectMode>` - Optional inherited text selection mode.
    /// - `&str` - Asset base path for inline images.
    /// - `Option<&MarkdownStrCallback>` - Optional link activation callback.
    /// - `&mut Vec<NodeId>` - Output vector receiving mounted scene node handles.
    fn push_inline_nodes_in_tree(
        tree: &mut SceneTree,
        seg: &EuvMarkdownInline,
        style_ctx: (ThemeTokens, CodeThemePalette, (Color, Color)),
        text_select: Option<TextSelectMode>,
        asset_base: &str,
        on_link: Option<&MarkdownStrCallback>,
        out: &mut Vec<NodeId>,
    ) {
        let (tokens, eva, hl_colors): (ThemeTokens, CodeThemePalette, (Color, Color)) = style_ctx;
        match seg {
            EuvMarkdownInline::Link { label, url }
                if !has_inline_markdown_trigger(label.as_str()) =>
            {
                Self::mount_plain_link_segments_in_tree(
                    tree,
                    label.as_str(),
                    url.as_str(),
                    (tokens, eva),
                    text_select,
                    on_link,
                    out,
                );
            }
            EuvMarkdownInline::Highlight(text_val)
                if text_val.chars().count() > MD_HIGHLIGHT_SINGLE_SPAN_MAX_CHARS =>
            {
                Self::mount_long_highlight_segments_in_tree(
                    tree,
                    text_val.as_str(),
                    (tokens, hl_colors),
                    text_select,
                    out,
                );
            }
            other => {
                out.push(Self::render_inline_in_tree(
                    tree,
                    other,
                    style_ctx,
                    text_select,
                    asset_base,
                    on_link,
                ));
            }
        }
    }

    /// Mounts this paragraph directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paragraph component reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted paragraph handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Self {
            inlines,
            text_select,
            asset_base,
            on_link,
            ..
        } = self;
        let para_select: Option<TextSelectMode> = *text_select;
        let para_asset_base: &str = asset_base.as_str();
        let parts: &EuvPartStyles = self.get_parts();
        let para_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.root_override(self.get_style()),
        );
        if inlines.len() == 1
            && let EuvMarkdownInline::Text(plain) = &inlines[0]
        {
            let node_id: NodeId =
                Self::mount_plain_in_tree(tree, plain.as_str(), palette, para_select);
            EuvPartStyles::apply_override_to_tree_node(tree, node_id, para_ov);
            return node_id;
        }
        let has_rich: bool = inlines
            .iter()
            .any(|seg: &EuvMarkdownInline| !matches!(seg, EuvMarkdownInline::Text(_)));
        if !has_rich {
            let total_len: usize = inlines
                .iter()
                .map(|seg: &EuvMarkdownInline| match seg {
                    EuvMarkdownInline::Text(source_val) => source_val.len(),
                    _ => 0,
                })
                .sum();
            let mut plain: String = String::with_capacity(total_len);
            for seg in inlines {
                if let EuvMarkdownInline::Text(scale_val) = seg {
                    plain.push_str(scale_val);
                }
            }
            let node_id: NodeId = Self::mount_plain_in_tree(tree, &plain, palette, para_select);
            EuvPartStyles::apply_override_to_tree_node(tree, node_id, para_ov);
            return node_id;
        }
        let highlight_surface: SurfaceColors = palette.surface(SurfaceRole::Warning);
        let hl_colors: (Color, Color) = (highlight_surface.get_bg(), highlight_surface.get_fg());
        let on_link_ref: Option<&MarkdownStrCallback> = on_link.as_ref();
        let is_badge_row: bool = inlines.iter().any(|seg: &EuvMarkdownInline| {
            matches!(
                seg,
                EuvMarkdownInline::LinkedImage { .. } | EuvMarkdownInline::Image { .. }
            )
        }) && inlines.iter().all(|seg: &EuvMarkdownInline| match seg {
            EuvMarkdownInline::LinkedImage { .. }
            | EuvMarkdownInline::Image { .. }
            | EuvMarkdownInline::HardBreak => true,
            EuvMarkdownInline::Text(series_item) => series_item.trim().is_empty(),
            _ => false,
        });
        let mut wrap_row_st: Style = match para_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        wrap_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_flex_wrap(FlexWrap::Wrap)
            .set_align_items(AlignItems::Center)
            .set_overflow(Overflow::Hidden)
            .set_row_gap(if is_badge_row { MD_BADGE_ROW_GAP } else { 4.0 })
            .set_column_gap(if is_badge_row { MD_BADGE_ROW_GAP } else { 0.0 });
        let has_hard_break: bool = inlines
            .iter()
            .any(|seg: &EuvMarkdownInline| matches!(seg, EuvMarkdownInline::HardBreak));
        if !has_hard_break {
            let expanded_buf: Vec<EuvMarkdownInline>;
            let iter_slice: &[EuvMarkdownInline] = if is_badge_row {
                inlines.as_slice()
            } else {
                expanded_buf = expand_inline_words_for_wrap(inlines);
                expanded_buf.as_slice()
            };
            let mut nodes: Vec<NodeId> = Vec::with_capacity(iter_slice.len());
            for seg in iter_slice {
                Self::push_inline_nodes_in_tree(
                    tree,
                    seg,
                    (tokens, eva, hl_colors),
                    para_select,
                    para_asset_base,
                    on_link_ref,
                    &mut nodes,
                );
            }
            let row_id: NodeId = tree.create_view(wrap_row_st.with_overrides(para_ov));
            if !nodes.is_empty() {
                tree.append_children(row_id, &nodes);
            }
            return row_id;
        }
        let mut line_rows: Vec<NodeId> = Vec::new();
        let mut line_nodes: Vec<NodeId> = Vec::new();
        for line_segs in
            inlines.split(|seg: &EuvMarkdownInline| matches!(seg, EuvMarkdownInline::HardBreak))
        {
            let expanded_line: Vec<EuvMarkdownInline>;
            let seg_slice: &[EuvMarkdownInline] = if is_badge_row {
                line_segs
            } else {
                expanded_line = expand_inline_words_for_wrap(line_segs);
                expanded_line.as_slice()
            };
            line_nodes.clear();
            line_nodes.reserve(seg_slice.len());
            for seg in seg_slice {
                Self::push_inline_nodes_in_tree(
                    tree,
                    seg,
                    (tokens, eva, hl_colors),
                    para_select,
                    para_asset_base,
                    on_link_ref,
                    &mut line_nodes,
                );
            }
            let row_id: NodeId = tree.create_view(wrap_row_st);
            if !line_nodes.is_empty() {
                tree.append_children(row_id, &line_nodes);
            }
            line_rows.push(row_id);
        }
        if line_rows.len() == 1 {
            let single_row: NodeId = line_rows.remove(0);
            EuvPartStyles::apply_override_to_tree_node(tree, single_row, para_ov);
            return single_row;
        }
        let mut col_st: Style = match para_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_row_gap(4.0)
            .set_column_gap(4.0);
        col_st = col_st.with_overrides(para_ov);
        let col_id: NodeId = tree.create_view(col_st);
        if !line_rows.is_empty() {
            tree.append_children(col_id, &line_rows);
        }
        col_id
    }
}

/// Component rendering implementation for [`EuvMarkdownParagraph`].
impl EuvMarkdownParagraph {
    /// Renders rich inline Markdown spans (bold, italic, bold-italic, strike, highlight, sup/sub, inline code, math, footnotes, images, links, hard breaks, `<kbd>`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paragraph component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted paragraph container handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree(tree),
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownQuote`.
impl EuvMarkdownQuote {
    /// Sets the interactive text selection and copy mode for the quote (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source quote.
    /// - `TextSelectMode` - Selection mode applied to the quote subtree.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated quote.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether quote text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source quote.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated quote.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a link-click handler for hyperlinks inside the quote.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source quote.
    /// - `CallbackFn` - Callback invoked with clicked link URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated quote.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }
    /// Mounts this quote or GitHub Alert callout directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quote component reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted callout node handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let kind: EuvMarkdownAlertKind = self.get_kind();
        let Self {
            lines,
            text_select,
            on_link,
            ..
        } = self;
        let quote_select: Option<TextSelectMode> = *text_select;
        let (accent, badge_opt): (Color, Option<&str>) = match kind {
            EuvMarkdownAlertKind::Quote => (eva.get_quote_border(), None),
            EuvMarkdownAlertKind::Note => (eva.get_link(), Some(MD_ALERT_LABEL_NOTE)),
            EuvMarkdownAlertKind::Tip => (eva.get_diff_add(), Some(MD_ALERT_LABEL_TIP)),
            EuvMarkdownAlertKind::Important => (eva.get_keyword(), Some(MD_ALERT_LABEL_IMPORTANT)),
            EuvMarkdownAlertKind::Warning => (palette.get_warning(), Some(MD_ALERT_LABEL_WARNING)),
            EuvMarkdownAlertKind::Caution => (eva.get_diff_del(), Some(MD_ALERT_LABEL_CAUTION)),
            EuvMarkdownAlertKind::Custom(colors) => (colors.get_border(), None),
        };
        let bg: Color = match kind {
            EuvMarkdownAlertKind::Quote => eva.get_quote_bg(),
            EuvMarkdownAlertKind::Custom(colors) => colors.get_bg(),
            _ => accent.with_alpha(26),
        };
        let badge_fg: Color = match kind {
            EuvMarkdownAlertKind::Custom(colors) => colors.get_fg(),
            _ => palette.readable_foreground_with(accent, blend_over(bg, palette.get_background())),
        };
        let mut body_nodes: Vec<NodeId> = Vec::with_capacity(lines.len() + 1);
        if let Some(tag) = badge_opt {
            let mut tag_row_st: Style = Style::default();
            tag_row_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_align_items(AlignItems::Center)
                .set_row_gap(SPACE_SM)
                .set_column_gap(SPACE_SM);
            let mut dot_st: Style = Style::default();
            dot_st
                .get_mut_layout()
                .set_width(Length::Number(7.0))
                .set_height(Length::Number(7.0))
                .set_flex_shrink(0.0);
            dot_st
                .get_mut_paint()
                .set_radius(CornerRadius::all(RADIUS_PILL))
                .set_background(Some(accent));
            let mut tag_txt_st: Style = Style::default();
            tag_txt_st
                .get_mut_text()
                .set_font_size(11.5)
                .set_weight(FontWeight::Bold)
                .set_color(badge_fg);
            let tag_row: NodeId = tree.create_view(tag_row_st);
            let dot_id: NodeId = tree.create_view(dot_st);
            let tag_txt: NodeId = tree.create_text(tag.to_string(), tag_txt_st);
            tree.append_children(tag_row, &[dot_id, tag_txt]);
            body_nodes.push(tag_row);
        }
        let mut nested_buf: Vec<String> = Vec::new();
        for line in lines {
            if let Some(after_gt) = line.trim_start().strip_prefix('>') {
                nested_buf.push(after_gt.trim_start().to_string());
            } else {
                if !nested_buf.is_empty() {
                    let inner_lines: Vec<String> = take(&mut nested_buf);
                    let (inner_kind, clean_inner): (EuvMarkdownAlertKind, Vec<String>) =
                        classify_quote_alert(inner_lines);
                    let mut nested: EuvMarkdownQuote =
                        EuvMarkdownQuote::new(inner_kind, clean_inner, tokens);
                    if let Some(mode) = quote_select {
                        nested = nested.text_select(mode);
                    }
                    if let Some(callback_fn) = on_link.clone() {
                        nested.set_on_link(Some(callback_fn));
                    }
                    body_nodes.push(nested.mount_in_tree(tree));
                }
                if !line.trim().is_empty() {
                    if !has_inline_markdown_trigger(line) {
                        body_nodes.push(EuvMarkdownParagraph::mount_plain_in_tree(
                            tree,
                            line,
                            palette,
                            quote_select,
                        ));
                    } else {
                        let mut para: EuvMarkdownParagraph =
                            EuvMarkdownParagraph::new(parse_markdown_inlines(line), tokens)
                                .asset_base(self.get_asset_base().as_str());
                        if let Some(mode) = quote_select {
                            para = para.text_select(mode);
                        }
                        if let Some(handler_cb) = on_link.clone() {
                            para.set_on_link(Some(handler_cb));
                        }
                        body_nodes.push(para.mount_in_tree(tree));
                    }
                }
            }
        }
        if !nested_buf.is_empty() {
            let inner_lines: Vec<String> = take(&mut nested_buf);
            let (inner_kind, clean_inner): (EuvMarkdownAlertKind, Vec<String>) =
                classify_quote_alert(inner_lines);
            let mut nested: EuvMarkdownQuote =
                EuvMarkdownQuote::new(inner_kind, clean_inner, tokens);
            if let Some(mode) = quote_select {
                nested = nested.text_select(mode);
            }
            if let Some(callback_fn_primary) = on_link.clone() {
                nested.set_on_link(Some(callback_fn_primary));
            }
            body_nodes.push(nested.mount_in_tree(tree));
        }
        let card_radius: f32 = geometry.get_radius_md().max(0.0);
        let bar_inset_v: f32 = (card_radius - 1.0).max(SPACE_XS);
        let mut root_st: Style = match quote_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        root_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_overflow(Overflow::Hidden);
        root_st
            .get_mut_paint()
            .set_background(Some(bg))
            .set_border(Border::new(1.0, accent.with_alpha(96)))
            .set_radius(CornerRadius::all(card_radius));
        let parts: &EuvPartStyles = self.get_parts();
        root_st = parts.apply_root(parts.apply(EuvUiPart::Quote, root_st), self.get_style());
        let mut bar_st: Style = Style::default();
        bar_st
            .get_mut_layout()
            .set_width(Length::Number(4.0))
            .set_flex_shrink(0.0)
            .set_margin(Edges::new(bar_inset_v, 0.0, bar_inset_v, SPACE_XS));
        bar_st
            .get_mut_paint()
            .set_background(Some(accent))
            .set_radius(CornerRadius::all(RADIUS_PILL));
        bar_st = parts.apply(EuvUiPart::Indicator, bar_st);
        let mut col_st: Style = Style::default();
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_SM))
            .set_row_gap(SPACE_SM)
            .set_column_gap(SPACE_SM)
            .set_overflow(Overflow::Hidden);
        col_st = parts.apply(EuvUiPart::Body, parts.apply(EuvUiPart::Content, col_st));
        let root: NodeId = tree.create_view(root_st);
        let bar_id: NodeId = tree.create_view(bar_st);
        let col_id: NodeId = tree.create_view(col_st);
        if !body_nodes.is_empty() {
            tree.append_children(col_id, &body_nodes);
        }
        tree.append_children(root, &[bar_id, col_id]);
        root
    }
}

/// Component rendering implementation for [`EuvMarkdownQuote`].
impl EuvMarkdownQuote {
    /// Renders a Markdown blockquote (including nested `> >` quotes) or GitHub/container Alert callout card with full recursive child block support (`EuvCodeBlock`, lists, tables, images, and nested callouts).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quote component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted callout node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let kind: EuvMarkdownAlertKind = self.get_kind();
        let Self {
            title,
            lines,
            children,
            code_block_size_mode,
            code_blocks_collapsed_by_default,
            code_preview_disabled,
            text_select,
            asset_base,
            on_link,
            on_copy,
            on_toggle_task,
            ..
        } = self;
        let resolved_children: Vec<EuvMarkdownBlock> = if !children.is_empty() {
            children.clone()
        } else if lines.iter().any(|text_value: &String| {
            let lt: &str = text_value.trim_start();
            lt.starts_with("```")
                || lt.starts_with("~~~")
                || lt.starts_with(MD_CALLOUT_FENCE)
                || lt.starts_with(MD_DETAILS_OPEN_TAG)
                || lt.starts_with("![")
        }) {
            parse_markdown_blocks(&lines.join("\n"))
        } else {
            Vec::new()
        };
        if resolved_children.is_empty() && title.is_none() {
            return ctx.get_scene().with_write(
                |tree: &mut SceneTree| self.mount_in_tree(tree),
                NodeId::default(),
            );
        }
        let quote_select: Option<TextSelectMode> = *text_select;
        let mounted_children: Vec<NodeId> = EuvMarkdown::mount_block_list(
            resolved_children,
            tokens,
            (
                quote_select,
                quote_select,
                *code_block_size_mode,
                *code_blocks_collapsed_by_default,
                !*code_preview_disabled,
                asset_base.as_str(),
            ),
            (on_link.as_ref(), on_copy.as_ref(), on_toggle_task.as_ref()),
        );
        let (accent, default_tag): (Color, Option<&str>) = match kind {
            EuvMarkdownAlertKind::Quote => (eva.get_quote_border(), None),
            EuvMarkdownAlertKind::Note => (eva.get_link(), Some(MD_ALERT_LABEL_NOTE)),
            EuvMarkdownAlertKind::Tip => (eva.get_diff_add(), Some(MD_ALERT_LABEL_TIP)),
            EuvMarkdownAlertKind::Important => (eva.get_keyword(), Some(MD_ALERT_LABEL_IMPORTANT)),
            EuvMarkdownAlertKind::Warning => (palette.get_warning(), Some(MD_ALERT_LABEL_WARNING)),
            EuvMarkdownAlertKind::Caution => (eva.get_diff_del(), Some(MD_ALERT_LABEL_CAUTION)),
            EuvMarkdownAlertKind::Custom(colors) => (colors.get_border(), None),
        };
        let bg: Color = match kind {
            EuvMarkdownAlertKind::Quote => eva.get_quote_bg(),
            EuvMarkdownAlertKind::Custom(colors) => colors.get_bg(),
            _ => accent.with_alpha(26),
        };
        let badge_fg: Color = match kind {
            EuvMarkdownAlertKind::Custom(colors) => colors.get_fg(),
            _ => palette.readable_foreground_with(accent, blend_over(bg, palette.get_background())),
        };
        let custom_title_opt: Option<&str> = title.as_deref();
        let asset_base_str: &str = asset_base.as_str();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut body_nodes: Vec<NodeId> = Vec::with_capacity(mounted_children.len() + 1);
                if let Some(hdr_title) = custom_title_opt.or(default_tag) {
                    let mut tag_row_st: Style = Style::default();
                    tag_row_st
                        .get_mut_layout()
                        .set_flex_direction(FlexDirection::Row)
                        .set_align_items(AlignItems::Center)
                        .set_width(Length::Percent(100.0))
                        .set_row_gap(SPACE_SM)
                        .set_column_gap(SPACE_SM);
                    let mut dot_st: Style = Style::default();
                    dot_st
                        .get_mut_layout()
                        .set_width(Length::Number(7.0))
                        .set_height(Length::Number(7.0))
                        .set_flex_shrink(0.0);
                    dot_st
                        .get_mut_paint()
                        .set_radius(CornerRadius::all(RADIUS_PILL))
                        .set_background(Some(accent));
                    let tag_row: NodeId = tree.create_view(tag_row_st);
                    let dot_id: NodeId = tree.create_view(dot_st);
                    let hdr_node: NodeId = if has_inline_markdown_trigger(hdr_title) {
                        let mut title_para: EuvMarkdownParagraph =
                            EuvMarkdownParagraph::new(parse_markdown_inlines(hdr_title), tokens)
                                .asset_base(asset_base_str);
                        if let Some(mode) = quote_select {
                            title_para = title_para.text_select(mode);
                        }
                        if let Some(callback_fn) = on_link.clone() {
                            title_para.set_on_link(Some(callback_fn));
                        }
                        title_para.mount_in_tree(tree)
                    } else {
                        let mut tag_txt_st: Style = Style::default();
                        tag_txt_st
                            .get_mut_text()
                            .set_font_size(if custom_title_opt.is_some() {
                                13.0
                            } else {
                                11.5
                            })
                            .set_weight(FontWeight::Bold)
                            .set_color(badge_fg);
                        tree.create_text(hdr_title.to_string(), tag_txt_st)
                    };
                    tree.append_children(tag_row, &[dot_id, hdr_node]);
                    body_nodes.push(tag_row);
                }
                body_nodes.extend(mounted_children.iter().copied());
                let card_radius: f32 = geometry.get_radius_md().max(0.0);
                let bar_inset_v: f32 = (card_radius - 1.0).max(SPACE_XS);
                let mut root_st: Style = match quote_select {
                    Some(mode) => style! {
                        Text::SelectMode(mode)
                    },
                    None => Style::default(),
                };
                root_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Percent(100.0))
                    .set_overflow(Overflow::Hidden);
                root_st
                    .get_mut_paint()
                    .set_background(Some(bg))
                    .set_border(Border::new(1.0, accent.with_alpha(96)))
                    .set_radius(CornerRadius::all(card_radius));
                let mut bar_st: Style = Style::default();
                bar_st
                    .get_mut_layout()
                    .set_width(Length::Number(4.0))
                    .set_flex_shrink(0.0)
                    .set_margin(Edges::new(bar_inset_v, 0.0, bar_inset_v, SPACE_XS));
                bar_st
                    .get_mut_paint()
                    .set_background(Some(accent))
                    .set_radius(CornerRadius::all(RADIUS_PILL));
                let mut col_st: Style = Style::default();
                col_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_min_width(Length::Number(0.0))
                    .set_padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_SM))
                    .set_row_gap(SPACE_SM)
                    .set_column_gap(SPACE_SM)
                    .set_overflow(Overflow::Hidden);
                let root: NodeId = tree.create_view(root_st);
                let bar_id: NodeId = tree.create_view(bar_st);
                let col_id: NodeId = tree.create_view(col_st);
                if !body_nodes.is_empty() {
                    tree.append_children(col_id, &body_nodes);
                }
                tree.append_children(root, &[bar_id, col_id]);
                root
            },
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownList`.
impl EuvMarkdownList {
    /// Sets the starting ordinal index for ordered lists.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source list.
    /// - `usize` - Starting number (defaults to `1` when `0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated list.
    #[must_use]
    pub fn start(mut self, start: usize) -> Self {
        self.set_start(start);
        self
    }

    /// Sets the interactive text selection and copy mode for list items (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source list.
    /// - `TextSelectMode` - Selection mode applied to list item text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated list.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether list item text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source list.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated list.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a link-click handler for hyperlinks inside list items.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source list.
    /// - `CallbackFn` - Callback invoked with clicked URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated list.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }

    /// Registers an interactive task-checkbox toggle handler.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source list.
    /// - `CallbackFn` - Callback receiving `(item_index, next_checked)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated list.
    #[must_use]
    pub fn on_toggle_task<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, bool) + 'static,
    {
        self.set_on_toggle_task(Some(Rc::new(handler)));
        self
    }
    /// Mounts this list directly into an already-borrowed `SceneTree` with zero per-checkbox signals or effects.
    ///
    /// # Arguments
    ///
    /// - `&Self` - List component reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&SceneHandle` - Shared scene handle captured by task-checkbox toggle handlers.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted list column handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree, scene: &SceneHandle) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let ordered: bool = self.get_ordered();
        let start_num: usize = self.get_start().max(1);
        let Self {
            items,
            text_select,
            asset_base,
            on_link,
            on_toggle_task,
            ..
        } = self;
        let list_select: Option<TextSelectMode> = *text_select;
        let list_asset_base: &str = asset_base.as_str();
        let mut para_col_st: Style = Style::default();
        para_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_overflow(Overflow::Hidden);
        let mut chk_box_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        chk_box_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_shrink(0.0)
            .set_width(Length::Number(28.0))
            .set_height(Length::Number(22.0))
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_overflow(Overflow::Hidden);
        chk_box_st
            .get_mut_paint()
            .set_radius(CornerRadius::all(geometry.get_radius_sm()))
            .set_background(Some(eva.get_inline_code_bg()))
            .set_border(Border::new(1.0, eva.get_border()));
        let mut chk_txt_st: Style = Style::default();
        chk_txt_st
            .get_mut_text()
            .set_font_size(11.0)
            .set_family(FontFamily::Monospace)
            .set_weight(FontWeight::Bold)
            .set_color(eva.get_keyword())
            .set_align(TextAlign::Center)
            .set_overflow(TextOverflow::Clip);
        let mut marker_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        marker_st.get_mut_layout().set_flex_shrink(0.0);
        marker_st
            .get_mut_text()
            .set_font_size(14.0)
            .set_line_height(1.45)
            .set_weight(FontWeight::Bold)
            .set_color(eva.get_keyword());
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let indent: f32 = (item.get_depth() as f32) * 18.0;
            let text_ref: &str = item.get_text().as_str();
            let para_node: NodeId = if !has_inline_markdown_trigger(text_ref) {
                EuvMarkdownParagraph::mount_plain_in_tree(tree, text_ref, palette, list_select)
            } else {
                let mut para: EuvMarkdownParagraph =
                    EuvMarkdownParagraph::new(parse_markdown_inlines(text_ref), tokens)
                        .asset_base(list_asset_base);
                if let Some(mode) = list_select {
                    para = para.text_select(mode);
                }
                if let Some(callback_fn) = on_link.clone() {
                    para.set_on_link(Some(callback_fn));
                }
                para.mount_in_tree(tree)
            };
            let para_col: NodeId = tree.create_view(para_col_st);
            tree.append_child(para_col, para_node);
            if let Some(initial_checked) = item.checked_state() {
                let chk_text: NodeId = tree.create_text(
                    if initial_checked {
                        MD_CHECKBOX_ON.to_string()
                    } else {
                        MD_CHECKBOX_OFF.to_string()
                    },
                    chk_txt_st,
                );
                let chk_box: NodeId = tree.create_view(chk_box_st);
                tree.append_child(chk_box, chk_text);
                let mut item_row_st: Style = Style::default();
                item_row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Percent(100.0))
                    .set_padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, SPACE_SM + indent))
                    .set_align_items(AlignItems::Center)
                    .set_row_gap(SPACE_SM)
                    .set_column_gap(SPACE_SM);
                item_row_st
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(geometry.get_radius_sm()))
                    .set_cursor(CursorIcon::Pointer);
                let item_row: NodeId = tree.create_view(item_row_st);
                let chk_cell: Rc<Cell<bool>> = Rc::new(Cell::new(initial_checked));
                let cb_opt: Option<Rc<dyn Fn(usize, bool)>> = on_toggle_task.clone();
                let scene_toggle: SceneHandle = scene.clone();
                let toggle_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                    let next: bool = !chk_cell.get();
                    chk_cell.set(next);
                    let next_label: &'static str = if next {
                        MD_CHECKBOX_ON
                    } else {
                        MD_CHECKBOX_OFF
                    };
                    scene_toggle.with_write(
                        |scene_tree: &mut SceneTree| {
                            scene_tree.set_text(chk_text, next_label.to_string());
                        },
                        (),
                    );
                    if let Some(handler_cb) = cb_opt.as_ref() {
                        handler_cb(idx, next);
                    }
                }));
                if let Some(node) = tree.get_node_mut(item_row) {
                    node.get_mut_handlers().set_on_click(Some(toggle_handler));
                    node.get_mut_interaction().set_focusable(true);
                }
                tree.append_children(item_row, &[chk_box, para_col]);
                row_nodes.push(item_row);
            } else {
                let marker_txt: String = if ordered {
                    format!("{}.", start_num + idx)
                } else if item.get_depth() % 2 == 1 {
                    "◦".to_string()
                } else {
                    "•".to_string()
                };
                let marker_node: NodeId = tree.create_text(marker_txt, marker_st);
                let mut item_row_st: Style = Style::default();
                item_row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Percent(100.0))
                    .set_padding(Edges::new(SPACE_XS, 0.0, SPACE_XS, indent))
                    .set_align_items(AlignItems::Start)
                    .set_row_gap(SPACE_SM)
                    .set_column_gap(SPACE_SM);
                let item_row: NodeId = tree.create_view(item_row_st);
                tree.append_children(item_row, &[marker_node, para_col]);
                row_nodes.push(item_row);
            }
        }
        let parts: &EuvPartStyles = self.get_parts();
        let mut col_st: Style = Style::default();
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_row_gap(SPACE_XS)
            .set_column_gap(SPACE_XS);
        col_st = parts.apply_root(parts.apply(EuvUiPart::List, col_st), self.get_style());
        let root: NodeId = tree.create_view(col_st);
        if !row_nodes.is_empty() {
            if let Some(item_ov) = parts.get(EuvUiPart::Item) {
                for &row_id in row_nodes.iter() {
                    EuvPartStyles::apply_override_to_tree_node(tree, row_id, Some(item_ov));
                }
            }
            tree.append_children(root, &row_nodes);
        }
        root
    }
}

/// Component rendering implementation for [`EuvMarkdownList`].
impl EuvMarkdownList {
    /// Renders unordered, ordered, nested, or interactive task-checklist Markdown items, including recursively nested child blocks (`EuvCodeBlock`, nested callouts, etc.).
    ///
    /// # Arguments
    ///
    /// - `&Self` - List component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted list column handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let scene: SceneHandle = ctx.get_scene().clone();
        let has_children: bool = self
            .get_items()
            .iter()
            .any(|it: &EuvMarkdownListItem| !it.get_children().is_empty());
        if !has_children {
            return scene.with_write(
                |tree: &mut SceneTree| self.mount_in_tree(tree, &scene),
                NodeId::default(),
            );
        }
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let Self {
            items,
            code_block_size_mode,
            code_blocks_collapsed_by_default,
            code_preview_disabled,
            text_select,
            asset_base,
            on_link,
            on_copy,
            on_toggle_task,
            ..
        } = self;
        let mut mounted_per_item: Vec<Vec<NodeId>> = Vec::with_capacity(items.len());
        for item in items.iter() {
            if item.get_children().is_empty() {
                mounted_per_item.push(Vec::new());
            } else {
                mounted_per_item.push(EuvMarkdown::mount_block_list(
                    item.get_children().clone(),
                    tokens,
                    (
                        *text_select,
                        *text_select,
                        *code_block_size_mode,
                        *code_blocks_collapsed_by_default,
                        !*code_preview_disabled,
                        asset_base.as_str(),
                    ),
                    (on_link.as_ref(), on_copy.as_ref(), on_toggle_task.as_ref()),
                ));
            }
        }
        scene.with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = self.mount_in_tree(tree, &scene);
                let row_ids: Vec<NodeId> = tree.children_iter(root).collect();
                for (row_id, extra_nodes) in row_ids.into_iter().zip(mounted_per_item) {
                    if extra_nodes.is_empty() {
                        continue;
                    }
                    let row_kids: Vec<NodeId> = tree.children_iter(row_id).collect();
                    if let Some(&para_col) = row_kids.get(1) {
                        tree.append_children(para_col, &extra_nodes);
                    }
                }
                root
            },
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownTable`.
impl EuvMarkdownTable {
    /// Sets the interactive text selection and copy mode for table cells (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table.
    /// - `TextSelectMode` - Selection mode applied to table cells.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether table cell text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a link-click handler for hyperlinks inside table cells.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source table.
    /// - `CallbackFn` - Callback invoked with clicked URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated table.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }

    /// Maps a column index to its resolved `(TextAlign, JustifyContent)` pair without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&[EuvMarkdownAlign]` - Parsed column alignments.
    /// - `usize` - Zero-based column index.
    ///
    /// # Returns
    ///
    /// - `(TextAlign, JustifyContent)` - Text alignment and flex justification pair.
    #[inline(always)]
    fn align_pair(alignments: &[EuvMarkdownAlign], col_idx: usize) -> (TextAlign, JustifyContent) {
        match alignments.get(col_idx).copied().unwrap_or_default() {
            EuvMarkdownAlign::Left => (TextAlign::Left, JustifyContent::Start),
            EuvMarkdownAlign::Center => (TextAlign::Center, JustifyContent::Center),
            EuvMarkdownAlign::Right => (TextAlign::Right, JustifyContent::End),
        }
    }
    /// Builds the dynamically sized unclipped Markdown table grid directly inside `tree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `(&[String], &[EuvMarkdownAlign], &[Vec<String>])` - Tuple of `(headers, alignments, rows)`.
    /// - `(&[f32], f32)` - Tuple of `(col_widths, total_w)` in logical pixels.
    /// - `ThemeTokens` - Active design tokens.
    /// - `Option<TextSelectMode>` - Optional explicit text selection mode for table cells.
    /// - `Option<&MarkdownStrCallback>` - Optional link click callback for cell links.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted inner table column node handle.
    fn mount_table_grid_in_tree(
        tree: &mut SceneTree,
        table_data: (&[String], &[EuvMarkdownAlign], &[Vec<String>]),
        layout_spec: (&[f32], f32),
        tokens: ThemeTokens,
        text_select: Option<TextSelectMode>,
        on_link: Option<&MarkdownStrCallback>,
    ) -> NodeId {
        let (headers, alignments, rows): (&[String], &[EuvMarkdownAlign], &[Vec<String>]) =
            table_data;
        let (col_widths, total_w): (&[f32], f32) = layout_spec;
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let col_count: usize = col_widths.len();
        let safe_total_w: f32 = total_w.max(1.0);
        let mut cell_styles: Vec<Style> = Vec::with_capacity(col_count);
        for &cw in col_widths.iter() {
            let pct: f32 = (cw / safe_total_w) * 100.0;
            let mut computed_style: Style = Style::default();
            computed_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(pct))
                .set_min_width(Length::Number(cw))
                .set_flex_shrink(0.0)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            cell_styles.push(computed_style);
        }
        let base_sel_st: Style = match text_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        let mut base_cell_txt_st: Style = base_sel_st;
        base_cell_txt_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        base_cell_txt_st
            .get_mut_text()
            .set_font_size(MD_TABLE_BODY_FONT_SIZE)
            .set_color(palette.get_foreground())
            .set_overflow(TextOverflow::Wrap);
        let mut row_wrap_col_st: Style = Style::default();
        row_wrap_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0);
        let mut row_div_st: Style = Style::default();
        row_div_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(1.0))
            .set_flex_shrink(0.0);
        row_div_st
            .get_mut_paint()
            .set_background(Some(palette.get_border()));
        let mut base_data_row_st: Style = Style::default();
        base_data_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch);
        let even_bg: Color = palette.get_card();
        let odd_bg: Color = palette.get_muted().with_alpha(96);
        let mut inner_col_st: Style = base_sel_st;
        inner_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_min_width(Length::Number(safe_total_w))
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0);
        let inner_col: NodeId = tree.create_view(inner_col_st);
        let mut head_row_st: Style = Style::default();
        head_row_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Stretch);
        head_row_st
            .get_mut_paint()
            .set_background(Some(eva.get_header_bg()));
        let head_row: NodeId = tree.create_view(head_row_st);
        let mut base_hdr_txt_st: Style = base_sel_st;
        base_hdr_txt_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        base_hdr_txt_st
            .get_mut_text()
            .set_font_size(MD_TABLE_HEADER_FONT_SIZE)
            .set_weight(FontWeight::Bold)
            .set_color(palette.get_foreground())
            .set_overflow(TextOverflow::Wrap);
        let mut cell_buf: Vec<NodeId> = Vec::with_capacity(col_count);
        for (ci, &cell_style) in cell_styles.iter().enumerate() {
            let header: &str = headers.get(ci).map(String::as_str).unwrap_or("");
            let (hdr_align, hdr_justify): (TextAlign, JustifyContent) =
                Self::align_pair(alignments, ci);
            let mut h_cell_st: Style = cell_style;
            h_cell_st.get_mut_layout().set_justify_content(hdr_justify);
            let h_cell: NodeId = tree.create_view(h_cell_st);
            if !has_inline_markdown_trigger(header) {
                let mut hdr_txt_st: Style = base_hdr_txt_st;
                hdr_txt_st.get_mut_text().set_align(hdr_align);
                let h_txt: NodeId = tree.create_text(header.to_string(), hdr_txt_st);
                tree.append_child(h_cell, h_txt);
            } else {
                let h_inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(header);
                let mut para: EuvMarkdownParagraph = EuvMarkdownParagraph::new(h_inlines, tokens);
                if let Some(mode) = text_select {
                    para = para.text_select(mode);
                }
                if let Some(callback_fn) = on_link {
                    para.set_on_link(Some(Rc::clone(callback_fn)));
                }
                let h_node: NodeId = para.mount_in_tree(tree);
                tree.append_child(h_cell, h_node);
            }
            cell_buf.push(h_cell);
        }
        if !cell_buf.is_empty() {
            tree.append_children(head_row, &cell_buf);
        }
        let mut table_children: Vec<NodeId> = Vec::with_capacity(rows.len() + 1);
        table_children.push(head_row);
        for (ri, red_val) in rows.iter().enumerate() {
            cell_buf.clear();
            for (ci, &cell_style) in cell_styles.iter().enumerate() {
                let cell_val: &str = red_val.get(ci).map(String::as_str).unwrap_or("");
                let (cell_align, cell_justify): (TextAlign, JustifyContent) =
                    Self::align_pair(alignments, ci);
                let mut c_st: Style = cell_style;
                c_st.get_mut_layout().set_justify_content(cell_justify);
                let cell_id: NodeId = tree.create_view(c_st);
                if !has_inline_markdown_trigger(cell_val) {
                    let mut t_st: Style = base_cell_txt_st;
                    t_st.get_mut_text().set_align(cell_align);
                    let t_id: NodeId = tree.create_text(cell_val.to_string(), t_st);
                    tree.append_child(cell_id, t_id);
                } else {
                    let inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(cell_val);
                    let is_plain: bool = inlines
                        .iter()
                        .all(|seg: &EuvMarkdownInline| matches!(seg, EuvMarkdownInline::Text(_)));
                    if is_plain {
                        let plain_val: String = if inlines.len() == 1
                            && let EuvMarkdownInline::Text(source_val) = &inlines[0]
                        {
                            source_val.clone()
                        } else {
                            inlines
                                .into_iter()
                                .map(|seg: EuvMarkdownInline| match seg {
                                    EuvMarkdownInline::Text(scale_val) => scale_val,
                                    _ => String::new(),
                                })
                                .collect()
                        };
                        let mut t_st: Style = base_cell_txt_st;
                        t_st.get_mut_text().set_align(cell_align);
                        let t_id: NodeId = tree.create_text(plain_val, t_st);
                        tree.append_child(cell_id, t_id);
                    } else {
                        let mut para: EuvMarkdownParagraph =
                            EuvMarkdownParagraph::new(inlines, tokens);
                        if let Some(mode) = text_select {
                            para = para.text_select(mode);
                        }
                        if let Some(handler_cb) = on_link {
                            para.set_on_link(Some(Rc::clone(handler_cb)));
                        }
                        let cell_node: NodeId = para.mount_in_tree(tree);
                        tree.append_child(cell_id, cell_node);
                    }
                }
                cell_buf.push(cell_id);
            }
            let wrap_col: NodeId = tree.create_view(row_wrap_col_st);
            let div_id: NodeId = tree.create_view(row_div_st);
            let mut d_row_st: Style = base_data_row_st;
            d_row_st
                .get_mut_paint()
                .set_background(Some(if ri % 2 == 1 { odd_bg } else { even_bg }));
            let d_row: NodeId = tree.create_view(d_row_st);
            if !cell_buf.is_empty() {
                tree.append_children(d_row, &cell_buf);
            }
            tree.append_children(wrap_col, &[div_id, d_row]);
            table_children.push(wrap_col);
        }
        tree.append_children(inner_col, &table_children);
        inner_col
    }

    /// Mounts the full-viewport 2D scrollable fullscreen modal card for `EuvMarkdownTable` on demand.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active build context.
    /// - `ThemeTokens` - Fallback design tokens resolved against live ambient theme.
    /// - `(&[String], &[EuvMarkdownAlign], &[Vec<String>])` - Tuple of `(headers, alignments, rows)`.
    /// - `(&[f32], f32)` - Tuple of `(col_widths, total_w)` in logical pixels.
    /// - `(Option<TextSelectMode>, Signal<bool>)` - Tuple of `(text_select, fs_open)`.
    /// - `Option<&MarkdownStrCallback>` - Optional link click callback.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted fullscreen modal card root handle.
    fn mount_fullscreen_modal_card(
        ctx: &Context,
        tokens: ThemeTokens,
        table_data: (&[String], &[EuvMarkdownAlign], &[Vec<String>]),
        layout_spec: (&[f32], f32),
        opts: (Option<TextSelectMode>, Signal<bool>),
        on_link: Option<&MarkdownStrCallback>,
    ) -> NodeId {
        let (_, _, rows): (&[String], &[EuvMarkdownAlign], &[Vec<String>]) = table_data;
        let (col_widths, _): (&[f32], f32) = layout_spec;
        let (text_select, fs_open): (Option<TextSelectMode>, Signal<bool>) = opts;
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let header_surface: SurfaceColors = resolve_toolbar_header_surface(live_p);
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let init_fs: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(vp_sig.get_untracked(), safe_sig.get_untracked());
        let init_body: Edges = init_fs.get_body_padding();
        let summary_text: String = format!(
            "{MD_TABLE_HEADER_TITLE} · {} cols × {} rows",
            col_widths.len(),
            rows.len()
        );
        let grid_node: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                Self::mount_table_grid_in_tree(
                    tree,
                    table_data,
                    layout_spec,
                    live_tok,
                    text_select,
                    on_link,
                )
            },
            NodeId::default(),
        );
        let on_close_click = move |_: &Event| {
            let _: bool = fs_open.set_if_changed(false);
        };
        let close_fs_btn: NodeId = EuvFullscreenButton::exit(tokens)
            .a11y_label(UiI18nStrings::current().get_close().as_ref())
            .on_click(on_close_click)
            .mount();
        let mut top_bar_node: NodeId = NodeId::default();
        let mut body_scroll_node: NodeId = NodeId::default();
        let column_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Margin(Edges::all(0.0))
            Space::Padding(Edges::all(0.0))
            Paint::Background(live_p.get_card())
            Paint::Radius(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        let row_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Space::Padding(init_fs.get_header_padding())
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(header_surface.get_bg())
            Layout::Overflow(Overflow::Hidden)
            Text::SelectMode(TextSelectMode::None)
        };
        let text_tertiary_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(header_surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let view_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(live_p.get_border())
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Start)
            Space::Padding(Edges::new(
                SPACE_MD,
                SPACE_MD + init_body.get_right(),
                SPACE_MD + init_body.get_bottom(),
                SPACE_MD + init_body.get_left()
            ))
            Interact::StopScroll(Toggle::On)
        };
        let card: NodeId = view! {
            column {
                style: column_quaternary_style
                row {
                    node_ref: top_bar_node
                    style: row_quaternary_style
                    text {
                        style: text_tertiary_style
                        { summary_text }
                    }
                    { close_fs_btn }
                }
                view {
                    style: view_tertiary_style
                }
                scroll {
                    node_ref: body_scroll_node
                    style: scroll_style
                    { grid_node }
                }
            }
        };
        let handle_safe: SceneHandle = ctx.get_scene().clone();
        let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let safe_first_run: Cell<bool> = Cell::new(true);
            Effect::new(move || {
                let fs_lay: FullscreenSafeLayout =
                    resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
                if safe_first_run.replace(false) {
                    return;
                }
                let next_hdr_pad: Edges = fs_lay.get_header_padding();
                let fs_body: Edges = fs_lay.get_body_padding();
                let next_body_pad: Edges = Edges::new(
                    SPACE_MD,
                    SPACE_MD + fs_body.get_right(),
                    SPACE_MD + fs_body.get_bottom(),
                    SPACE_MD + fs_body.get_left(),
                );
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(item_count) = tree.get_node_mut(top_bar_node) {
                            let layout: &mut LayoutStyle =
                                item_count.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_hdr_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_hdr_pad);
                                tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(node_entry) = tree.get_node_mut(body_scroll_node) {
                            let layout: &mut LayoutStyle =
                                node_entry.get_mut_style().get_mut_layout();
                            if layout.get_padding() != next_body_pad {
                                let _: &mut LayoutStyle = layout.set_padding(next_body_pad);
                                tree.mark_dirty(body_scroll_node, dirty_l | DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(card, safe_scope);
            },
            (),
        );
        card
    }

    /// Mounts the complete GFM aligned table with dynamic unclipped columns, 2D scrolling, and a lazy fullscreen modal directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Table component reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&Context` - Active build context for fullscreen modal mounting.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted table container handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree, ctx: &Context) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let header_surface: SurfaceColors = resolve_toolbar_header_surface(palette);
        let Self {
            headers,
            alignments,
            rows,
            text_select,
            on_link,
            ..
        } = self;
        let table_select: Option<TextSelectMode> = *text_select;
        let (col_widths, total_w): (Vec<f32>, f32) =
            compute_markdown_table_column_widths(headers, rows);
        let summary_text: String = format!(
            "{MD_TABLE_HEADER_TITLE} · {} cols × {} rows",
            col_widths.len(),
            rows.len()
        );
        let parts: &EuvPartStyles = self.get_parts();
        let radius_md: CornerRadius = CornerRadius::all(geometry.get_radius_md().max(0.0));
        let mut root_st: Style = Style::default();
        root_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_overflow(Overflow::Hidden);
        root_st
            .get_mut_paint()
            .set_background(Some(palette.get_card()))
            .set_border(Border::new(1.0, palette.get_border()))
            .set_radius(radius_md);
        root_st = parts.apply_root(root_st, self.get_style());
        let root: NodeId = tree.create_view(root_st);
        let mut toolbar_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        toolbar_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            .set_justify_content(JustifyContent::SpaceBetween)
            .set_align_items(AlignItems::Center)
            .set_row_gap(SPACE_SM)
            .set_column_gap(SPACE_SM)
            .set_overflow(Overflow::Hidden);
        toolbar_st
            .get_mut_paint()
            .set_background(Some(header_surface.get_bg()));
        toolbar_st = parts.apply(
            EuvUiPart::Header,
            parts.apply(EuvUiPart::Toolbar, toolbar_st),
        );
        let toolbar_row: NodeId = tree.create_view(toolbar_st);
        let mut title_st: Style = Style::default();
        title_st
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0));
        title_st
            .get_mut_text()
            .set_font_size(11.5)
            .set_weight(FontWeight::SemiBold)
            .set_color(palette.get_muted_foreground())
            .set_overflow(TextOverflow::Ellipsis);
        title_st = parts.apply(EuvUiPart::Title, title_st);
        let title_node: NodeId = tree.create_text(summary_text, title_st);
        let mut div_st: Style = Style::default();
        div_st
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(1.0));
        div_st
            .get_mut_paint()
            .set_background(Some(palette.get_border()));
        div_st = parts.apply(EuvUiPart::Divider, div_st);
        let div_node: NodeId = tree.create_view(div_st);
        let mut table_scroll_st: Style = Style::default();
        table_scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_align_items(AlignItems::Start)
            .set_width(Length::Percent(100.0))
            .set_padding(Edges::new(0.0, 0.0, SPACE_XS, 0.0));
        table_scroll_st = parts.apply(
            EuvUiPart::Body,
            parts.apply(EuvUiPart::Content, table_scroll_st),
        );
        let scroll_id: NodeId = tree.create_scroll_view(table_scroll_st);
        let inner_col: NodeId = Self::mount_table_grid_in_tree(
            tree,
            (headers, alignments, rows),
            (&col_widths, total_w),
            tokens,
            table_select,
            on_link.as_ref(),
        );
        tree.append_child(scroll_id, inner_col);
        let fs_portal: NodeId = create_hidden_fullscreen_portal(
            tree,
            palette.get_card(),
            Z_INDEX_FULLSCREEN,
            false,
            None,
        );
        let headers_rc: Rc<[String]> = Rc::from(headers.as_slice());
        let aligns_rc: Rc<[EuvMarkdownAlign]> = Rc::from(alignments.as_slice());
        let rows_rc: Rc<[Vec<String>]> = Rc::from(rows.as_slice());
        let widths_rc: Rc<[f32]> = Rc::from(col_widths.as_slice());
        let on_link_rc: Option<MarkdownStrCallback> = on_link.clone();
        let ctx_fs: Context = ctx.clone();
        let on_open_fs: EventHandler = build_markdown_fullscreen_open_handler(
            ctx_fs,
            (root, fs_portal),
            MD_TABLE_FULLSCREEN_OVERLAY_NAME,
            move || live_tokens_untracked(base_tokens).get_palette().get_card(),
            move |ctx_build: &Context, fs_open: Signal<bool>| {
                Self::mount_fullscreen_modal_card(
                    ctx_build,
                    base_tokens,
                    (&headers_rc, &aligns_rc, &rows_rc),
                    (&widths_rc, total_w),
                    (table_select, fs_open),
                    on_link_rc.as_ref(),
                )
            },
        );
        let fs_btn: NodeId = EuvFullscreenButton::enter(base_tokens)
            .a11y_label(UiI18nStrings::current().get_fullscreen().as_ref())
            .on_click_handler(on_open_fs)
            .mount_in_tree(tree, ctx.get_scene().clone());
        tree.append_children(toolbar_row, &[title_node, fs_btn]);
        tree.append_children(root, &[toolbar_row, div_node, scroll_id, fs_portal]);
        root
    }
}

/// Component rendering implementation for [`EuvMarkdownTable`].
impl EuvMarkdownTable {
    /// Renders a GFM aligned Markdown table with crisp hairline borders, rich cell inlines, dynamic unclipped column widths, 2D scrolling, fullscreen modal, and zebra row tint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Table component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted table container handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree(tree, &ctx),
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownDefList`.
impl EuvMarkdownDefList {
    /// Sets the interactive text selection and copy mode for the definition list (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source definition list.
    /// - `TextSelectMode` - Selection mode applied to term and definition text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated definition list.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether definition list text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source definition list.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated definition list.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a link-click handler for hyperlinks inside definitions.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source definition list.
    /// - `CallbackFn` - Callback invoked with clicked URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated definition list.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }
}

/// Component rendering implementation for [`EuvMarkdownDefList`].
impl EuvMarkdownDefList {
    /// Renders an extended Markdown definition list with bold term headers and indented descriptions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Definition list component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted definition list column handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Self {
            items,
            text_select,
            on_link,
            ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let def_select: Option<TextSelectMode> = *text_select;
        let mut term_base_st: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(palette.get_foreground())
            },
        );
        if let Some(mode) = def_select {
            term_base_st = term_base_st.text_select(mode);
        }
        let entry_nodes: Vec<NodeId> = items
            .iter()
            .map(|entry: &EuvMarkdownDefItem| {
                let term: &str = entry.get_term().as_str();
                let term_node: NodeId = if !has_inline_markdown_trigger(term) {
                    view! {
                        text {
                            style: term_base_st
                            { term }
                        }
                    }
                } else {
                    let mut term_para: EuvMarkdownParagraph =
                        EuvMarkdownParagraph::new(parse_markdown_inlines(term), tokens);
                    if let Some(mode) = def_select {
                        term_para = term_para.text_select(mode);
                    }
                    if let Some(callback_fn) = on_link.clone() {
                        term_para.set_on_link(Some(callback_fn));
                    }
                    term_para.mount()
                };
                let def_nodes: Vec<NodeId> = entry
                    .get_definitions()
                    .iter()
                    .map(|desc: &String| {
                        let desc_str: &str = desc.as_str();
                        if !has_inline_markdown_trigger(desc_str) {
                            return EuvMarkdownParagraph::mount_plain_text(
                                desc_str, palette, def_select,
                            );
                        }
                        let mut para: EuvMarkdownParagraph =
                            EuvMarkdownParagraph::new(parse_markdown_inlines(desc_str), tokens);
                        if let Some(mode) = def_select {
                            para = para.text_select(mode);
                        }
                        if let Some(handler_cb) = on_link.clone() {
                            para.set_on_link(Some(handler_cb));
                        }
                        para.mount()
                    })
                    .collect();
                let column_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let row_tertiary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::new(0.0, 0.0, 0.0, SPACE_SM))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let view_secondary_style: Style = style! {
                    Width::Size(Length::Number(2.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Background(eva.get_border())
                };
                let column_tertiary_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                view! {
                    column {
                        style: column_secondary_style
                        { term_node }
                        row {
                            style: row_tertiary_style
                            view {
                                style: view_secondary_style
                            }
                            column {
                                style: column_tertiary_style
                                ..def_nodes
                            }
                        }
                    }
                }
            })
            .collect();
        let mut root_st: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::List,
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_MD))
                },
            ),
            self.get_style(),
        );
        if let Some(mode) = def_select {
            root_st = root_st.text_select(mode);
        }
        view! {
            column {
                style: root_st
                ..entry_nodes
            }
        }
    }
}

/// Fluent builder helpers for `EuvMarkdownFootnotes`.
impl EuvMarkdownFootnotes {
    /// Sets the interactive text selection and copy mode for footnotes (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source footnotes section.
    /// - `TextSelectMode` - Selection mode applied to footnote text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated footnotes section.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether footnote text is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source footnotes section.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated footnotes section.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a link-click handler for hyperlinks inside footnotes.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source footnotes section.
    /// - `CallbackFn` - Callback invoked with clicked URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated footnotes section.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }
}

/// Component rendering implementation for [`EuvMarkdownFootnotes`].
impl EuvMarkdownFootnotes {
    /// Renders the bottom Markdown footnotes list separated by a subtle hairline rule.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Footnotes component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted footnotes section handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let fn_badge_bg: Color = palette.get_primary().with_alpha(24);
        let fn_badge_fg: Color = palette.readable_foreground_with(
            palette.get_primary(),
            blend_over(fn_badge_bg, palette.get_background()),
        );
        let Self {
            footnotes,
            text_select,
            on_link,
            ..
        } = self;
        let fn_select: Option<TextSelectMode> = *text_select;
        let rows: Vec<NodeId> = footnotes
            .iter()
            .map(|entry: &EuvMarkdownFootnote| {
                let id_lbl: String = format!("[{}]", entry.get_id());
                let content_str: &str = entry.get_content().as_str();
                let para_node: NodeId = if !has_inline_markdown_trigger(content_str) {
                    EuvMarkdownParagraph::mount_plain_text(content_str, palette, fn_select)
                } else {
                    let mut para: EuvMarkdownParagraph =
                        EuvMarkdownParagraph::new(parse_markdown_inlines(content_str), tokens);
                    if let Some(mode) = fn_select {
                        para = para.text_select(mode);
                    }
                    if let Some(callback_fn) = on_link.clone() {
                        para.set_on_link(Some(callback_fn));
                    }
                    para.mount()
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::AlignItems(AlignItems::Start)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let row_secondary_style: Style = style! {
                    Flex::JustifyContent(JustifyContent::Center)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(2.0, SPACE_XS))
                    Paint::Radius(Length::Number(geometry.get_radius_sm()))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(fn_badge_bg)
                    Flex::Shrink(FlexFactor::None)
                };
                let text_secondary_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Family(FontFamily::Monospace)
                    Text::Weight(FontWeight::Bold)
                    Text::Align(TextAlign::Center)
                    Text::Overflow(TextOverflow::Clip)
                    Text::Color(fn_badge_fg)
                };
                let column_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Layout::Overflow(Overflow::Hidden)
                };
                view! {
                    row {
                        style: row_style
                        row {
                            style: row_secondary_style
                            text {
                                style: text_secondary_style
                                { id_lbl }
                            }
                        }
                        column {
                            style: column_style
                            { para_node }
                        }
                    }
                }
            })
            .collect();
        let parts: &EuvPartStyles = self.get_parts();
        let mut root_st: Style = parts.apply_root(
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
                Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
            },
            self.get_style(),
        );
        if let Some(mode) = fn_select {
            root_st = root_st.text_select(mode);
        }
        let view_style: Style = parts.apply(
            EuvUiPart::Divider,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Paint::Background(palette.get_border())
            },
        );
        let text_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(palette.get_muted_foreground())
            },
        );
        view! {
            column {
                style: root_st
                view {
                    style: view_style
                }
                text {
                    style: text_style
                    { MD_FOOTNOTES_TITLE }
                }
                ..rows
            }
        }
    }
}

/// Direct tree mounting helper for `EuvMarkdownDivider`.
impl EuvMarkdownDivider {
    /// Mounts a full-width thematic break directly into an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Divider component reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted divider handle.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree) -> NodeId {
        let palette: ThemePalette = live_tokens_untracked(self.get_tokens()).get_palette();
        let mut computed_style: Style = Style::default();
        computed_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(1.0))
            .set_margin(Edges::symmetric(SPACE_XS, 0.0));
        computed_style
            .get_mut_paint()
            .set_background(Some(palette.get_border()));
        let parts: &EuvPartStyles = self.get_parts();
        computed_style = parts.apply_root(
            parts.apply(
                EuvUiPart::Divider,
                parts.apply(EuvUiPart::Separator, computed_style),
            ),
            self.get_style(),
        );
        tree.create_view(computed_style)
    }
}

/// Component rendering implementation for [`EuvMarkdownDivider`].
impl EuvMarkdownDivider {
    /// Renders a subtle thematic break across the full container width.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Divider component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted divider handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree(tree),
            NodeId::default(),
        )
    }
}

/// Fluent builder helpers for `EuvMarkdownImage`.
impl EuvMarkdownImage {
    /// Sets the relative asset base prefix used when resolving local Markdown image paths.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source image figure component.
    /// - `TextValue` - Relative asset base prefix (for example `"./"` or `"../"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated image figure component.
    #[must_use]
    pub fn asset_base<TextValue>(mut self, base: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_asset_base(base.into());
        self
    }

    /// Mounts a decoded `NodeKind::Image` wired for click-to-preview lightbox plus optional accessible alt caption inside `tree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `Context` - Live application context captured during render.
    /// - `ImageBuffer` - Decoded RGBA8 image buffer.
    /// - `&str` - Accessible alt caption (omitted when empty).
    /// - `ThemeTokens` - Active theme tokens.
    /// - `NodeId` - Associated hidden lightbox portal handle.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted image, optional caption, and lightbox portal child nodes.
    fn build_loaded_figure_children(
        tree: &mut SceneTree,
        ctx: Context,
        buf: ImageBuffer,
        alt: &str,
        tokens: ThemeTokens,
        lb_portal: NodeId,
    ) -> Vec<NodeId> {
        let geometry: ThemeGeometry = tokens.get_geometry();
        let (dw, dh): (f32, f32) = EuvMarkdownParagraph::fit_image_dims(
            buf.get_width(),
            buf.get_height(),
            MD_IMAGE_MAX_DISPLAY_WIDTH,
            MD_IMAGE_MAX_DISPLAY_HEIGHT,
        );
        let img_node: NodeId = mount_markdown_image_node(
            tree,
            ctx,
            buf,
            (dw, dh, geometry.get_radius_md()),
            (alt, tokens, true, Some(lb_portal)),
        );
        vec![img_node, lb_portal]
    }
    /// Applies a completed asynchronous image load result to a mounted Markdown image container, replacing the placeholder with the decoded figure or collapsing the container when unavailable.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active scene tree containing the mounted Markdown image nodes.
    /// - `Context` - Reactive UI context for lightbox trigger binding.
    /// - `(NodeId, NodeId)` - Pair of `(root_container, lightbox_portal)` node identifiers.
    /// - `&str` - Accessible alternate image caption.
    /// - `ThemeTokens` - Active design tokens.
    /// - `Option<ImageBuffer>` - Decoded RGBA8 image buffer, or `None` when loading failed.
    pub fn apply_loaded_image_result(
        tree: &mut SceneTree,
        ctx: Context,
        nodes: (NodeId, NodeId),
        alt: &str,
        tokens: ThemeTokens,
        loaded: Option<ImageBuffer>,
    ) {
        let (root, lb_portal): (NodeId, NodeId) = nodes;
        if tree.get_node(lb_portal).is_none() {
            return;
        }
        let Some(rnode) = tree.get_node_mut(root) else {
            return;
        };
        let next_display: Display = if loaded.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        let _: &mut LayoutStyle = rnode
            .get_mut_style()
            .get_mut_layout()
            .set_display(next_display);
        let kids: Vec<NodeId> = match loaded {
            Some(buf) => Self::build_loaded_figure_children(tree, ctx, buf, alt, tokens, lb_portal),
            None => vec![lb_portal],
        };
        tree.replace_children(root, &kids);
        let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
        tree.mark_dirty(root, dirty_mask);
        Context::notify_frame_needed();
    }
}

/// Component rendering implementation for [`EuvMarkdownImage`].
impl EuvMarkdownImage {
    /// Loads and renders a Markdown image figure natively as decoded RGBA8 pixels with aspect-ratio scaling, click-to-preview lightbox, and optional alt caption.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Image figure component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted image figure container handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let alt: String = self.get_alt().clone();
        let resolved: String =
            resolve_markdown_asset_url(self.get_url().as_str(), self.get_asset_base().as_str());
        let mut fig_st: Style = Style::default();
        fig_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_align_items(AlignItems::Start)
            .set_row_gap(SPACE_XS)
            .set_column_gap(SPACE_XS)
            .set_overflow(Overflow::Hidden);
        fig_st = self.get_parts().apply_root(fig_st, self.get_style());
        let scene: SceneHandle = ctx.get_scene().clone();
        if let Some(buf) = Context::cached_network_image(&resolved) {
            let ctx_cached: Context = ctx;
            return scene.with_write(
                |tree: &mut SceneTree| {
                    let root: NodeId = tree.create_view(fig_st);
                    let lb_portal: NodeId = create_image_lightbox_portal(tree);
                    let kids: Vec<NodeId> = Self::build_loaded_figure_children(
                        tree,
                        ctx_cached,
                        buf,
                        alt.as_str(),
                        tokens,
                        lb_portal,
                    );
                    tree.append_children(root, &kids);
                    root
                },
                NodeId::default(),
            );
        }
        let alt_trimmed: String = alt.trim().to_string();
        let (root, lb_portal): (NodeId, NodeId) = scene.with_write(
            |tree: &mut SceneTree| {
                let root_id: NodeId = tree.create_view(fig_st);
                let portal_id: NodeId = create_image_lightbox_portal(tree);
                let mut ph_st: Style = Style::default();
                ph_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Percent(100.0))
                    .set_max_width(Length::Number(MD_IMAGE_MAX_DISPLAY_WIDTH))
                    .set_height(Length::Number(MD_IMAGE_LOADING_PLACEHOLDER_HEIGHT))
                    .set_flex_shrink(0.0)
                    .set_overflow(Overflow::Hidden);
                ph_st
                    .get_mut_paint()
                    .set_background(Some(palette.get_muted().with_alpha(44)))
                    .set_radius(CornerRadius::all(geometry.get_radius_md()))
                    .set_pointer_events(PointerEvents::None);
                let ph_id: NodeId = tree.create_view(ph_st);
                if !alt_trimmed.is_empty()
                    && let Some(node) = tree.get_node_mut(ph_id)
                {
                    *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Image, alt_trimmed));
                }
                tree.append_children(root_id, &[ph_id, portal_id]);
                (root_id, portal_id)
            },
            (NodeId::default(), NodeId::default()),
        );
        let alt_cb: String = alt;
        let scene_cb: SceneHandle = scene;
        let ctx_cb: Context = ctx;
        let on_loaded = move |loaded: Option<ImageBuffer>| {
            let alt_inner: String = alt_cb.clone();
            let ctx_inner: Context = ctx_cb.clone();
            let apply_cb = move |tree: &mut SceneTree| {
                Self::apply_loaded_image_result(
                    tree,
                    ctx_inner,
                    (root, lb_portal),
                    alt_inner.as_str(),
                    tokens,
                    loaded,
                );
            };
            scene_cb.with_write(apply_cb, ());
        };
        Context::request_network_image(&resolved, Rc::new(on_loaded));
        root
    }
}

/// Fluent builder helpers for `EuvMarkdownDetails`.
impl EuvMarkdownDetails {
    /// Sets the default inline sizing mode forwarded to fenced `EuvCodeBlock` blocks inside expanded details (`EuvCodeBlockSizeMode::AutoExpand` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `EuvCodeBlockSizeMode` - Code block sizing mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn code_block_size_mode(mut self, mode: EuvCodeBlockSizeMode) -> Self {
        self.set_code_block_size_mode(mode);
        self
    }

    /// Configures whether fenced `EuvCodeBlock` blocks inside expanded details start collapsed (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `bool` - `true` to collapse nested code blocks by default.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn code_blocks_collapsed_by_default(mut self, collapsed: bool) -> Self {
        self.set_code_blocks_collapsed_by_default(collapsed);
        self
    }

    /// Controls whether fenced Markdown/HTML `EuvCodeBlock` blocks inside this document show the live `Preview` / `Code` toggle (`true` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `bool` - `true` to allow live preview toggles on fenced Markdown/HTML blocks, `false` to disable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn allow_code_preview(mut self, allow: bool) -> Self {
        self.set_code_preview_disabled(!allow);
        self
    }

    /// Sets the interactive text selection and copy mode for `<details>` content (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `TextSelectMode` - Selection mode applied to nested Markdown content.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether content inside `<details>` is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `bool` - Whether selection is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Registers a link-click handler for hyperlinks inside expanded details.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `CallbackFn` - Callback invoked with clicked URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }

    /// Registers a copy handler for code blocks inside expanded details.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `CallbackFn` - Callback invoked with copied code text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_copy(Some(Rc::new(handler)));
        self
    }

    /// Registers a task-toggle handler for checklists inside expanded details.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source disclosure block.
    /// - `CallbackFn` - Callback invoked with `(index, checked)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated disclosure block.
    #[must_use]
    pub fn on_toggle_task<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, bool) + 'static,
    {
        self.set_on_toggle_task(Some(Rc::new(handler)));
        self
    }
}

/// Component rendering implementation for [`EuvMarkdownDetails`].
impl EuvMarkdownDetails {
    /// Renders an interactive collapsible `<details><summary>` disclosure block supporting rich nested Markdown.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Disclosure component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted disclosure container handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let open: Signal<bool> = self.get_open();
        let Self {
            summary,
            body,
            text_select,
            asset_base,
            code_block_size_mode,
            code_blocks_collapsed_by_default,
            code_preview_disabled,
            on_link,
            on_copy,
            on_toggle_task,
            ..
        } = self;
        let active_cb_mode: EuvCodeBlockSizeMode = *code_block_size_mode;
        let cb_collapsed: bool = *code_blocks_collapsed_by_default;
        let allow_cb_preview: bool = !*code_preview_disabled;
        let nested_src: String = body.join("\n");
        let mut inner_md: EuvMarkdown = EuvMarkdown::new(nested_src, tokens)
            .code_block_size_mode(active_cb_mode)
            .code_blocks_collapsed_by_default(cb_collapsed)
            .allow_code_preview(allow_cb_preview)
            .asset_base(asset_base.as_str());
        if let Some(mode) = *text_select {
            inner_md = inner_md.text_select(mode);
        }
        if let Some(callback_fn) = on_link.clone() {
            inner_md.set_on_link(Some(callback_fn));
        }
        if let Some(handler_cb) = on_copy.clone() {
            inner_md.set_on_copy(Some(handler_cb));
        }
        if let Some(callback_fn_primary) = on_toggle_task.clone() {
            inner_md.set_on_toggle_task(Some(callback_fn_primary));
        }
        let body_node: NodeId = inner_md.mount();
        let summary_title: String = summary.clone();
        EuvCollapsible::new(open, summary_title, body_node, tokens)
            .style(self.get_style())
            .parts(self.get_parts().clone())
            .mount()
    }
}

/// Fluent builders, rendering, recursive block mounting, and static API methods for [`EuvMarkdown`].
impl EuvMarkdown {
    /// Applies a unified container/text `Style` override (including `text_select` via `style! { text_select: ... }`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `TextValue` - Style value convertible into `Option<Style>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn style<TextValue>(mut self, style: TextValue) -> Self
    where
        TextValue: Into<Option<Style>>,
    {
        self.set_style(style.into());
        self
    }

    /// Sets the relative asset base prefix used when resolving local Markdown image URLs (for example `"./"` or `"../"`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `TextValue` - Relative asset base prefix.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn asset_base<TextValue>(mut self, base: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_asset_base(base.into());
        self
    }

    /// Sets the default inline sizing mode forwarded to fenced `EuvCodeBlock` blocks (`EuvCodeBlockSizeMode::AutoExpand` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `EuvCodeBlockSizeMode` - Code block sizing mode applied to all fenced code blocks in the document.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn code_block_size_mode(mut self, mode: EuvCodeBlockSizeMode) -> Self {
        self.set_code_block_size_mode(mode);
        self
    }

    /// Configures whether fenced `EuvCodeBlock` blocks in this Markdown document start collapsed by default (`false` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `bool` - `true` to collapse all fenced code blocks by default until expanded.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn code_blocks_collapsed_by_default(mut self, collapsed: bool) -> Self {
        self.set_code_blocks_collapsed_by_default(collapsed);
        self
    }

    /// Controls whether fenced Markdown/HTML `EuvCodeBlock` blocks inside this document show the live `Preview` / `Code` toggle (`true` by default).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `bool` - `true` to allow live preview toggles on fenced Markdown/HTML blocks, `false` to disable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn allow_code_preview(mut self, allow: bool) -> Self {
        self.set_code_preview_disabled(!allow);
        self
    }

    /// Sets the interactive text selection and copy mode for the Markdown document (`TextSelectMode::None` by default; fenced code blocks default to `TextSelectMode::SelectAndCopy` unless overridden here).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `TextSelectMode` - Selection mode applied across document blocks.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_text_select(Some(mode));
        self
    }

    /// Controls whether text inside the rendered Markdown document is selectable.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `bool` - `true` to enable native text selection across blocks, `false` to disable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.text_select(mode)
    }

    /// Sets the text selection mode applied exclusively to fenced `EuvCodeBlock` blocks inside this Markdown document.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `TextSelectMode` - Selection mode for fenced code blocks.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn code_text_select(mut self, mode: TextSelectMode) -> Self {
        self.set_code_text_select(Some(mode));
        self
    }

    /// Controls whether fenced `EuvCodeBlock` blocks inside this Markdown document are selectable without enabling selection on surrounding prose.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `bool` - `true` to enable code block selection, `false` to disable it.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn code_selectable(self, enabled: bool) -> Self {
        let mode: TextSelectMode = if enabled {
            TextSelectMode::SelectAndCopy
        } else {
            TextSelectMode::None
        };
        self.code_text_select(mode)
    }

    /// Attaches a link-click handler for hyperlinks inside the Markdown document.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `CallbackFn` - Callback invoked with clicked link URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn on_link<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_link(Some(Rc::new(handler)));
        self
    }

    /// Attaches a copy handler invoked when any fenced `EuvCodeBlock` or `EuvMermaid` diagram is copied.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `CallbackFn` - Callback invoked with copied code text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_copy(Some(Rc::new(handler)));
        self
    }

    /// Attaches a checkbox toggle handler for GFM task checklists inside the document.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Markdown renderer.
    /// - `CallbackFn` - Callback invoked with `(item_index, checked)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Markdown renderer.
    #[must_use]
    pub fn on_toggle_task<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, bool) + 'static,
    {
        self.set_on_toggle_task(Some(Rc::new(handler)));
        self
    }

    /// Parses and mounts a full GitHub-Flavored & Extended Markdown document natively using `view!`, including native vector Mermaid diagrams and Unicode LaTeX math.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Markdown document component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted Markdown document column handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let Self {
            source,
            style: custom_style,
            text_select,
            code_text_select,
            asset_base,
            code_block_size_mode,
            code_blocks_collapsed_by_default,
            code_preview_disabled,
            on_link,
            on_copy,
            on_toggle_task,
            ..
        } = self;
        let md_select: Option<TextSelectMode> = text_select.or_else(|| {
            custom_style
                .as_ref()
                .map(|computed_style: &Style| computed_style.get_text().get_text_select())
                .filter(|matrix_elems: &TextSelectMode| *matrix_elems != TextSelectMode::None)
        });
        let code_select: Option<TextSelectMode> = code_text_select.or(md_select);
        let md_asset_base: &str = asset_base.as_str();
        let active_cb_mode: EuvCodeBlockSizeMode = *code_block_size_mode;
        let cb_collapsed: bool = *code_blocks_collapsed_by_default;
        let allow_cb_preview: bool = !*code_preview_disabled;
        let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(source);
        let all_pure: bool = blocks.iter().all(|blk: &EuvMarkdownBlock| match blk {
            EuvMarkdownBlock::Heading { .. }
            | EuvMarkdownBlock::Paragraph(_)
            | EuvMarkdownBlock::CodeBlock { .. }
            | EuvMarkdownBlock::Table { .. }
            | EuvMarkdownBlock::Divider => true,
            EuvMarkdownBlock::Quote {
                title,
                children,
                lines,
                ..
            } => {
                title.is_none()
                    && children.is_empty()
                    && !lines.iter().any(|text_value: &String| {
                        let lt: &str = text_value.trim_start();
                        lt.starts_with("```")
                            || lt.starts_with("~~~")
                            || lt.starts_with(MD_CALLOUT_FENCE)
                    })
            }
            EuvMarkdownBlock::List { items, .. } => items
                .iter()
                .all(|it: &EuvMarkdownListItem| it.get_children().is_empty()),
            _ => false,
        });
        let mut col_st: Style = match md_select {
            Some(mode) => style! {
                Text::SelectMode(mode)
            },
            None => Style::default(),
        };
        col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_row_gap(SPACE_MD)
            .set_column_gap(SPACE_MD);
        col_st = self.get_parts().apply_root(col_st, *custom_style);
        if all_pure {
            let scene: SceneHandle = ctx.get_scene().clone();
            return scene.with_write(
                |tree: &mut SceneTree| {
                    let mut children: Vec<NodeId> = Vec::with_capacity(blocks.len());
                    for blk in blocks.into_iter() {
                        let node_id: NodeId = match blk {
                            EuvMarkdownBlock::Heading { level, text } => {
                                let mut heading: EuvMarkdownHeading =
                                    EuvMarkdownHeading::new(level, text, tokens);
                                if let Some(mode) = md_select {
                                    heading = heading.text_select(mode);
                                }
                                heading.mount_in_tree(tree)
                            }
                            EuvMarkdownBlock::Paragraph(inlines) => {
                                let mut para: EuvMarkdownParagraph =
                                    EuvMarkdownParagraph::new(inlines, tokens)
                                        .asset_base(md_asset_base);
                                if let Some(mode) = md_select {
                                    para = para.text_select(mode);
                                }
                                if let Some(callback_fn) = on_link.clone() {
                                    para.set_on_link(Some(callback_fn));
                                }
                                para.mount_in_tree(tree)
                            }
                            EuvMarkdownBlock::CodeBlock {
                                language,
                                title,
                                highlight_lines,
                                code,
                            } => {
                                let mut cb_block: EuvCodeBlock = EuvCodeBlock::new(code, tokens)
                                    .language(language)
                                    .line_numbers(true)
                                    .size_mode(active_cb_mode)
                                    .collapsed_by_default(cb_collapsed)
                                    .show_collapse_button(cb_collapsed)
                                    .allow_preview(allow_cb_preview);
                                if let Some(mode) = code_select {
                                    cb_block = cb_block.text_select(mode);
                                }
                                if let Some(fname) = title {
                                    cb_block = cb_block.filename(fname);
                                }
                                if !highlight_lines.is_empty() {
                                    cb_block = cb_block.highlight_lines(highlight_lines);
                                }
                                if let Some(handler_cb) = on_copy.clone() {
                                    cb_block.set_on_copy(Some(handler_cb));
                                }
                                cb_block.mount_in_tree(tree, &ctx)
                            }
                            EuvMarkdownBlock::Quote { kind, lines, .. } => {
                                let mut quote: EuvMarkdownQuote =
                                    EuvMarkdownQuote::new(kind, lines, tokens);
                                quote.set_asset_base(md_asset_base.to_string());
                                if let Some(mode) = md_select {
                                    quote = quote.text_select(mode);
                                }
                                if let Some(callback_fn_primary) = on_link.clone() {
                                    quote.set_on_link(Some(callback_fn_primary));
                                }
                                quote.mount_in_tree(tree)
                            }
                            EuvMarkdownBlock::List {
                                ordered,
                                start,
                                items,
                            } => {
                                let mut list: EuvMarkdownList =
                                    EuvMarkdownList::new(ordered, items, tokens).start(start);
                                list.set_asset_base(md_asset_base.to_string());
                                if let Some(mode) = md_select {
                                    list = list.text_select(mode);
                                }
                                if let Some(callback_fn_secondary) = on_link.clone() {
                                    list.set_on_link(Some(callback_fn_secondary));
                                }
                                if let Some(callback_fn_next) = on_toggle_task.clone() {
                                    list.set_on_toggle_task(Some(callback_fn_next));
                                }
                                list.mount_in_tree(tree, &scene)
                            }
                            EuvMarkdownBlock::Table {
                                headers,
                                alignments,
                                rows,
                            } => {
                                let mut tbl: EuvMarkdownTable =
                                    EuvMarkdownTable::new(headers, alignments, rows, tokens);
                                if let Some(mode) = md_select {
                                    tbl = tbl.text_select(mode);
                                }
                                if let Some(callback_fn_alt) = on_link.clone() {
                                    tbl.set_on_link(Some(callback_fn_alt));
                                }
                                tbl.mount_in_tree(tree, &ctx)
                            }
                            EuvMarkdownBlock::Divider => {
                                EuvMarkdownDivider::new(tokens).mount_in_tree(tree)
                            }
                            _ => continue,
                        };
                        children.push(node_id);
                    }
                    let root: NodeId = tree.create_view(col_st);
                    if !children.is_empty() {
                        tree.append_children(root, &children);
                    }
                    root
                },
                NodeId::default(),
            );
        }
        let children: Vec<NodeId> = Self::mount_block_list(
            blocks,
            tokens,
            (
                md_select,
                code_select,
                active_cb_mode,
                cb_collapsed,
                allow_cb_preview,
                md_asset_base,
            ),
            (on_link.as_ref(), on_copy.as_ref(), on_toggle_task.as_ref()),
        );
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(col_st);
                if !children.is_empty() {
                    tree.append_children(root, &children);
                }
                root
            },
            NodeId::default(),
        )
    }

    /// Mounts a list of parsed `EuvMarkdownBlock` nodes into native `euv-ui` component handles.
    ///
    /// # Arguments
    ///
    /// - `Vec<EuvMarkdownBlock>` - Ordered block-level Markdown AST nodes.
    /// - `ThemeTokens` - Active design tokens.
    /// - `MarkdownBlockOptions<'_>` - Tuple of `(text_select, code_block_size_mode, code_blocks_collapsed_by_default, allow_code_preview, asset_base)`.
    /// - `MarkdownBlockCallbacks<'_>` - Optional `(on_link, on_copy, on_toggle_task)` callbacks.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted scene node handles in block order.
    pub(crate) fn mount_block_list(
        blocks: Vec<EuvMarkdownBlock>,
        tokens: ThemeTokens,
        opts: MarkdownBlockOptions<'_>,
        callbacks: MarkdownBlockCallbacks<'_>,
    ) -> Vec<NodeId> {
        let (md_select, code_select, active_cb_mode, cb_collapsed, allow_cb_preview, md_asset_base): MarkdownBlockOptions<'_> =
            opts;
        let (on_link, on_copy, on_toggle_task): MarkdownBlockCallbacks<'_> = callbacks;
        blocks
            .into_iter()
            .map(|blk: EuvMarkdownBlock| match blk {
                EuvMarkdownBlock::Heading { level, text } => {
                    let mut heading: EuvMarkdownHeading =
                        EuvMarkdownHeading::new(level, text, tokens);
                    if let Some(mode) = md_select {
                        heading = heading.text_select(mode);
                    }
                    heading.mount()
                }
                EuvMarkdownBlock::Paragraph(inlines) => {
                    let mut para: EuvMarkdownParagraph =
                        EuvMarkdownParagraph::new(inlines, tokens).asset_base(md_asset_base);
                    if let Some(mode) = md_select {
                        para = para.text_select(mode);
                    }
                    if let Some(callback_fn) = on_link {
                        para.set_on_link(Some(Rc::clone(callback_fn)));
                    }
                    para.mount()
                }
                EuvMarkdownBlock::CodeBlock {
                    language,
                    title,
                    highlight_lines,
                    code,
                } => {
                    let mut cb_block: EuvCodeBlock = EuvCodeBlock::new(code, tokens)
                        .language(language)
                        .line_numbers(true)
                        .size_mode(active_cb_mode)
                        .collapsed_by_default(cb_collapsed)
                        .show_collapse_button(cb_collapsed)
                        .allow_preview(allow_cb_preview);
                    if let Some(mode) = code_select {
                        cb_block = cb_block.text_select(mode);
                    }
                    if let Some(fname) = title {
                        cb_block = cb_block.filename(fname);
                    }
                    if !highlight_lines.is_empty() {
                        cb_block = cb_block.highlight_lines(highlight_lines);
                    }
                    if let Some(handler_cb) = on_copy {
                        cb_block.set_on_copy(Some(Rc::clone(handler_cb)));
                    }
                    cb_block.mount()
                }
                EuvMarkdownBlock::Mermaid { source: diag_src } => {
                    let mut diagram: EuvMermaid = EuvMermaid::new(diag_src, tokens);
                    if let Some(callback_fn_primary) = on_copy {
                        diagram.set_on_copy(Some(Rc::clone(callback_fn_primary)));
                    }
                    diagram.mount()
                }
                EuvMarkdownBlock::EChart { source: chart_src } => {
                    let opt: EuvChartOption = parse_markdown_echart_option(&chart_src);
                    EuvEChart::new(opt, tokens)
                        .style(style! {
                            Height::Size(Length::Number(MD_ECHART_HEIGHT))
                        })
                        .mount()
                }
                EuvMarkdownBlock::MathBlock(expr) => {
                    let mut math: EuvMarkdownMath = EuvMarkdownMath::new(expr, tokens);
                    if let Some(mode) = md_select {
                        math = math.text_select(mode);
                    }
                    math.mount()
                }
                EuvMarkdownBlock::Quote {
                    kind,
                    title,
                    lines,
                    children,
                    ..
                } => {
                    let mut quote: EuvMarkdownQuote = EuvMarkdownQuote::new(kind, lines, tokens);
                    quote.set_title(title);
                    quote.set_children(children);
                    quote.set_code_block_size_mode(active_cb_mode);
                    quote.set_code_blocks_collapsed_by_default(cb_collapsed);
                    quote.set_code_preview_disabled(!allow_cb_preview);
                    quote.set_asset_base(md_asset_base.to_string());
                    if let Some(mode) = md_select {
                        quote = quote.text_select(mode);
                    }
                    if let Some(callback_fn_secondary) = on_link {
                        quote.set_on_link(Some(Rc::clone(callback_fn_secondary)));
                    }
                    if let Some(callback_fn_next) = on_copy {
                        quote.set_on_copy(Some(Rc::clone(callback_fn_next)));
                    }
                    if let Some(callback_fn_alt) = on_toggle_task {
                        quote.set_on_toggle_task(Some(Rc::clone(callback_fn_alt)));
                    }
                    quote.mount()
                }
                EuvMarkdownBlock::List {
                    ordered,
                    start,
                    items,
                } => {
                    let mut list: EuvMarkdownList =
                        EuvMarkdownList::new(ordered, items, tokens).start(start);
                    list.set_code_block_size_mode(active_cb_mode);
                    list.set_code_blocks_collapsed_by_default(cb_collapsed);
                    list.set_code_preview_disabled(!allow_cb_preview);
                    list.set_asset_base(md_asset_base.to_string());
                    if let Some(mode) = md_select {
                        list = list.text_select(mode);
                    }
                    if let Some(callback_fn_inner) = on_link {
                        list.set_on_link(Some(Rc::clone(callback_fn_inner)));
                    }
                    if let Some(callback_fn_local) = on_copy {
                        list.set_on_copy(Some(Rc::clone(callback_fn_local)));
                    }
                    if let Some(callback_fn_cur) = on_toggle_task {
                        list.set_on_toggle_task(Some(Rc::clone(callback_fn_cur)));
                    }
                    list.mount()
                }
                EuvMarkdownBlock::Table {
                    headers,
                    alignments,
                    rows,
                } => {
                    let mut tbl: EuvMarkdownTable =
                        EuvMarkdownTable::new(headers, alignments, rows, tokens);
                    if let Some(mode) = md_select {
                        tbl = tbl.text_select(mode);
                    }
                    if let Some(callback_fn_slot) = on_link {
                        tbl.set_on_link(Some(Rc::clone(callback_fn_slot)));
                    }
                    tbl.mount()
                }
                EuvMarkdownBlock::DefinitionList(items) => {
                    let mut def_list: EuvMarkdownDefList = EuvMarkdownDefList::new(items, tokens);
                    if let Some(mode) = md_select {
                        def_list = def_list.text_select(mode);
                    }
                    if let Some(callback_fn_2) = on_link {
                        def_list.set_on_link(Some(Rc::clone(callback_fn_2)));
                    }
                    def_list.mount()
                }
                EuvMarkdownBlock::Footnotes(entries) => {
                    let mut fn_sec: EuvMarkdownFootnotes =
                        EuvMarkdownFootnotes::new(entries, tokens);
                    if let Some(mode) = md_select {
                        fn_sec = fn_sec.text_select(mode);
                    }
                    if let Some(callback_fn_3) = on_link {
                        fn_sec.set_on_link(Some(Rc::clone(callback_fn_3)));
                    }
                    fn_sec.mount()
                }
                EuvMarkdownBlock::Divider => view! {
                    EuvMarkdownDivider {
                        tokens: tokens
                    }
                },
                EuvMarkdownBlock::Image { alt, url } => EuvMarkdownImage::new(alt, url, tokens)
                    .asset_base(md_asset_base)
                    .mount(),
                EuvMarkdownBlock::Details {
                    summary,
                    open,
                    body,
                    ..
                } => {
                    let open_sig: Signal<bool> = Signal::new(open);
                    let mut details: EuvMarkdownDetails =
                        EuvMarkdownDetails::new(summary, body, open_sig, tokens)
                            .code_block_size_mode(active_cb_mode)
                            .code_blocks_collapsed_by_default(cb_collapsed);
                    details.set_code_preview_disabled(!allow_cb_preview);
                    details.set_asset_base(md_asset_base.to_string());
                    if let Some(mode) = md_select {
                        details = details.text_select(mode);
                    }
                    if let Some(callback_fn_4) = on_link {
                        details.set_on_link(Some(Rc::clone(callback_fn_4)));
                    }
                    if let Some(callback_fn_5) = on_copy {
                        details.set_on_copy(Some(Rc::clone(callback_fn_5)));
                    }
                    if let Some(callback_fn_6) = on_toggle_task {
                        details.set_on_toggle_task(Some(Rc::clone(callback_fn_6)));
                    }
                    details.mount()
                }
            })
            .collect()
    }

    /// Tokenizes a single source-code line using caller-supplied cross-line `CodeTokenizerState` for multi-line block comments and independent per-bracket-type colorization.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source line to tokenize.
    /// - `&EuvCodeLanguage` - Source language identifier.
    /// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
    ///
    /// # Returns
    ///
    /// - `Vec<CodeSpan>` - Contiguous coalesced syntax-classified spans covering the full line.
    #[must_use]
    pub fn tokenize_code_line_stateful(
        line: &str,
        lang: &EuvCodeLanguage,
        state: &mut CodeTokenizerState,
    ) -> Vec<CodeSpan> {
        tokenize_code_line_stateful(line, lang.to_code_lang(), state)
    }

    /// Tokenizes a single source-code line into coalesced syntax-highlighted `CodeSpan` runs using an `EuvCodeLanguage`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source line to tokenize.
    /// - `&EuvCodeLanguage` - Source language identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<CodeSpan>` - Contiguous coalesced syntax-classified spans covering the full line.
    #[must_use]
    pub fn tokenize_code_line_with_lang(line: &str, lang: &EuvCodeLanguage) -> Vec<CodeSpan> {
        tokenize_code_line_with_lang(line, lang.to_code_lang())
    }

    /// Tokenizes a single source-code line into syntax-highlighted `CodeSpan` runs for VS Code Eva theming.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source line to tokenize.
    /// - `&str` - Language hint (`"rust"`, `"ts"`, `"json"`, `"toml"`, `"bash"`, `"diff"`, etc.).
    ///
    /// # Returns
    ///
    /// - `Vec<CodeSpan>` - Contiguous syntax-classified spans covering the full line.
    #[must_use]
    pub fn tokenize_code_line(line: &str, language: &str) -> Vec<CodeSpan> {
        tokenize_code_line(line, language)
    }

    /// Resolves an emoji shortcode (without surrounding `:`) into its Unicode emoji glyph.
    ///
    /// # Arguments
    ///
    /// - `&str` - Shortcode identifier (e.g. `"rocket"`, `"sparkles"`).
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Matching emoji glyph when recognized.
    #[must_use]
    pub fn resolve_emoji_shortcode(code: &str) -> Option<&'static str> {
        resolve_emoji_shortcode(code)
    }

    /// Formats a LaTeX math expression into rich Unicode mathematical typography.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw LaTeX expression (without surrounding `$` or `$$`).
    ///
    /// # Returns
    ///
    /// - `String` - Formatted Unicode mathematical string.
    #[must_use]
    pub fn format_latex_math(raw: &str) -> String {
        format_latex_math(raw)
    }

    /// Resolves a Markdown image or static asset URL against `asset_base` while leaving absolute remote/data/blob URLs untouched.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw Markdown image or asset URI (for example `"/img/wechatpay.webp"`, `"markdown-images/image.png"`, or `"https://..."`).
    /// - `&str` - Optional site root relative prefix (`"./"` for root locale, `"../"` for `/en/`, `""` for unchanged).
    ///
    /// # Returns
    ///
    /// - `String` - Resolved fetchable asset URL working under both root (`/`) and subpath (`/pages/docs/`) deployments.
    #[must_use]
    pub fn resolve_asset_url(raw_url: &str, asset_base: &str) -> String {
        resolve_markdown_asset_url(raw_url, asset_base)
    }

    /// Parses rich inline Markdown formatting (`**bold**`, `*italic*`, `***bold italic***`, `~~strike~~`, `==highlight==`, `^sup^`, `~sub~`, `` `code` ``, `$math$`, `[^fn]`, `[links](url)`, `<url>`, `![img](url)`, `<kbd>Key</kbd>`, and `:emoji:` shortcodes).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw single-line or paragraph Markdown string.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvMarkdownInline>` - Ordered inline spans.
    #[must_use]
    pub fn parse_inlines(text: &str) -> Vec<EuvMarkdownInline> {
        parse_markdown_inlines(text)
    }

    /// Parses a fenced code info string into language, optional title/filename, and sorted 1-based highlighted line numbers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed code fence info string (e.g. `rust title="src/main.rs" {1,3-5}`).
    ///
    /// # Returns
    ///
    /// - `(String, Option<String>, Vec<usize>)` - Resolved language tag, optional title/filename, and sorted highlight lines.
    #[must_use]
    pub fn parse_code_fence_info(info: &str) -> (String, Option<String>, Vec<usize>) {
        parse_code_fence_info(info)
    }

    /// Converts a Markdown heading title into a lowercase Unicode-safe URL anchor slug.
    ///
    /// # Arguments
    ///
    /// - `&str` - Heading title text.
    ///
    /// # Returns
    ///
    /// - `String` - Hyphenated URL anchor slug.
    #[must_use]
    pub fn heading_slug(text: &str) -> String {
        markdown_heading_slug(text)
    }

    /// Parses an embedded Markdown `` ```echart `` / `` ```echarts `` JSON or key-value spec into an `EuvChartOption`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw Markdown chart fence source text.
    ///
    /// # Returns
    ///
    /// - `EuvChartOption` - Ready-to-render native vector chart option.
    #[must_use]
    pub fn parse_echart_option(source: &str) -> EuvChartOption {
        parse_markdown_echart_option(source)
    }

    /// Parses a complete GitHub-Flavored & Extended Markdown document into structured `EuvMarkdownBlock` nodes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw Markdown source text.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvMarkdownBlock>` - Ordered block-level Markdown AST.
    #[must_use]
    pub fn parse_blocks(source: &str) -> Vec<EuvMarkdownBlock> {
        parse_markdown_blocks(source)
    }
}
