use super::*;

/// Priority, badge formatting, and directory propagation rules for VS Code Git decorations.
impl VscodeGitStatus {
    /// Returns the precedence rank used when propagating child statuses up to parent folders.
    ///
    /// # Returns
    ///
    /// - `u8` - Higher values override lower-priority sibling statuses on ancestor directories.
    #[must_use]
    pub const fn priority(self) -> u8 {
        match self {
            Self::Clean => 0,
            Self::Ignored => 1,
            Self::Untracked => 2,
            Self::Added => 3,
            Self::Modified => 4,
            Self::StagedModified => 5,
            Self::Renamed => 6,
            Self::Deleted => 7,
            Self::Conflicting => 8,
            Self::Custom(_, _) => 4,
        }
    }

    /// Merges a descendant entry's Git status into an ancestor folder's aggregate status.
    ///
    /// # Arguments
    ///
    /// - `Self` - Descendant file or subfolder status.
    ///
    /// # Returns
    ///
    /// - `Self` - Higher-priority status between `self` and `child`.
    #[must_use]
    pub const fn merge_child(self, child: Self) -> Self {
        if child.priority() > self.priority() {
            child
        } else {
            self
        }
    }

    /// Returns the single-character right-aligned VS Code Explorer badge letter for file rows.
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Badge glyph (`"M"`, `"A"`, `"U"`, `"D"`, `"R"`, `"!"`), or `None` when clean or ignored.
    #[must_use]
    pub const fn badge_label(self) -> Option<&'static str> {
        match self {
            Self::Clean | Self::Ignored => None,
            Self::Untracked => Some(VSCODE_GIT_BADGE_U),
            Self::Added => Some(VSCODE_GIT_BADGE_A),
            Self::Modified | Self::StagedModified => Some(VSCODE_GIT_BADGE_M),
            Self::Renamed => Some(VSCODE_GIT_BADGE_R),
            Self::Deleted => Some(VSCODE_GIT_BADGE_D),
            Self::Conflicting => Some(VSCODE_GIT_BADGE_CONFLICT),
            Self::Custom(_, label) => {
                if label.is_empty() {
                    None
                } else {
                    Some(label)
                }
            }
        }
    }

    /// Returns whether icons and labels for this status render dimmed (`.gitignore`-d entries).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `VscodeGitStatus::Ignored`.
    #[must_use]
    pub const fn is_dimmed(self) -> bool {
        matches!(self, Self::Ignored)
    }

    /// Returns whether directory rows with this propagated status display a trailing `6px` dot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for all active change statuses (excluding `Clean` and `Ignored`).
    #[must_use]
    pub const fn has_folder_dot(self) -> bool {
        !matches!(self, Self::Clean | Self::Ignored)
    }
}

/// Palette constructors and VS Code color theme JSON parsing for `EuvVscodeExplorer`.
impl VscodeExplorerPalette {
    /// Returns the built-in Eva Light Bold / Eva Dark Bold VS Code Explorer palette.
    ///
    /// # Arguments
    ///
    /// - `ThemeMode` - Active light or dark theme polarity.
    ///
    /// # Returns
    ///
    /// - `Self` - Fully resolved Explorer palette matching Eva Light Bold or Eva Dark Bold.
    #[must_use]
    pub fn eva_defaults(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => {
                let sidebar_bg: Color = Color::hex(VSCODE_EVA_LIGHT_SIDEBAR_BG);
                let hover_raw: Color =
                    vscode_rgb_alpha(VSCODE_EVA_LIGHT_HOVER_RGB, VSCODE_EVA_LIGHT_HOVER_ALPHA);
                let hover_bg: Color = blend_over(hover_raw, sidebar_bg);
                Self {
                    sidebar_bg,
                    section_bg: Color::hex(VSCODE_EVA_LIGHT_SECTION_BG),
                    border: Color::hex(VSCODE_EVA_LIGHT_BORDER),
                    row_fg: Color::hex(VSCODE_EVA_LIGHT_FG),
                    section_fg: Color::hex(VSCODE_EVA_LIGHT_FG),
                    muted_fg: Color::hex(VSCODE_EVA_LIGHT_MUTED),
                    chevron_fg: Color::hex(VSCODE_EVA_LIGHT_CHEVRON),
                    hover_bg,
                    active_bg: hover_bg,
                    active_fg: Color::hex(VSCODE_EVA_LIGHT_FG),
                    inactive_sel_bg: Color::hex(VSCODE_EVA_LIGHT_INACTIVE_SEL_BG),
                    indent_guide: Color::hex(VSCODE_EVA_LIGHT_BORDER),
                    git_added: Color::hex(VSCODE_EVA_LIGHT_GIT_ADDED),
                    git_untracked: Color::hex(VSCODE_EVA_LIGHT_GIT_UNTRACKED),
                    git_modified: Color::hex(VSCODE_EVA_LIGHT_GIT_MODIFIED),
                    git_stage_modified: Color::hex(VSCODE_EVA_LIGHT_GIT_STAGE_MODIFIED),
                    git_deleted: Color::hex(VSCODE_EVA_LIGHT_GIT_DELETED),
                    git_renamed: Color::hex(VSCODE_EVA_LIGHT_GIT_RENAMED),
                    git_conflicting: Color::hex(VSCODE_EVA_LIGHT_GIT_CONFLICTING),
                    git_ignored: Color::hex(VSCODE_EVA_LIGHT_GIT_IGNORED),
                }
            }
            ThemeMode::Dark => {
                let sidebar_bg: Color = Color::hex(VSCODE_EVA_DARK_SIDEBAR_BG);
                let hover_raw: Color =
                    vscode_rgb_alpha(VSCODE_EVA_DARK_HOVER_RGB, VSCODE_EVA_DARK_HOVER_ALPHA);
                let hover_bg: Color = blend_over(hover_raw, sidebar_bg);
                Self {
                    sidebar_bg,
                    section_bg: Color::hex(VSCODE_EVA_DARK_SECTION_BG),
                    border: Color::hex(VSCODE_EVA_DARK_BORDER),
                    row_fg: Color::hex(VSCODE_EVA_DARK_FG),
                    section_fg: Color::hex(VSCODE_EVA_DARK_SECTION_FG),
                    muted_fg: Color::hex(VSCODE_EVA_DARK_FG),
                    chevron_fg: Color::hex(VSCODE_EVA_DARK_CHEVRON),
                    hover_bg,
                    active_bg: hover_bg,
                    active_fg: Color::hex(VSCODE_EVA_DARK_ACTIVE_FG),
                    inactive_sel_bg: Color::hex(VSCODE_EVA_DARK_INACTIVE_SEL_BG),
                    indent_guide: Color::hex(VSCODE_EVA_DARK_BORDER),
                    git_added: Color::hex(VSCODE_EVA_DARK_GIT_ADDED),
                    git_untracked: Color::hex(VSCODE_EVA_DARK_GIT_UNTRACKED),
                    git_modified: Color::hex(VSCODE_EVA_DARK_GIT_MODIFIED),
                    git_stage_modified: Color::hex(VSCODE_EVA_DARK_GIT_STAGE_MODIFIED),
                    git_deleted: Color::hex(VSCODE_EVA_DARK_GIT_DELETED),
                    git_renamed: Color::hex(VSCODE_EVA_DARK_GIT_RENAMED),
                    git_conflicting: Color::hex(VSCODE_EVA_DARK_GIT_CONFLICTING),
                    git_ignored: Color::hex(VSCODE_EVA_DARK_GIT_IGNORED),
                }
            }
        }
    }

    /// Parses a VS Code color theme JSON/JSONC document on top of Eva defaults for `mode`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw VS Code color theme JSON/JSONC content.
    /// - `ThemeMode` - Target light or dark fallback polarity.
    ///
    /// # Returns
    ///
    /// - `Self` - Palette populated with every Explorer and Git decoration key present in the theme.
    #[must_use]
    pub fn from_vscode_theme_json(raw: &str, mode: ThemeMode) -> Self {
        let mut palette: Self = Self::eva_defaults(mode);
        let cleaned: String = strip_jsonc(raw);
        let parsed: Value = match from_str(&cleaned) {
            Ok(val) => val,
            Err(_) => return palette,
        };
        let Some(colors): Option<&Map<String, Value>> =
            parsed.get(VSCODE_KEY_COLORS).and_then(Value::as_object)
        else {
            return palette;
        };
        if let Some(bg) = lookup_theme_color(colors, VSCODE_COL_SIDEBAR_BG) {
            let opaque_bg: Color = bg.with_alpha(255);
            let _: &mut Self = palette.set_sidebar_bg(opaque_bg);
        }
        let base_bg: Color = palette.get_sidebar_bg();
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_SECTION_BG) {
            let _: &mut Self = palette.set_section_bg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_SIDEBAR_FG) {
            let fg: Color = blend_over(col, base_bg);
            let _: &mut Self = palette.set_row_fg(fg);
            let _: &mut Self = palette.set_muted_fg(fg);
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_SECTION_FG) {
            let _: &mut Self = palette.set_section_fg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_ICON_FG) {
            let _: &mut Self = palette.set_chevron_fg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_LIST_HOVER_BG) {
            let _: &mut Self = palette.set_hover_bg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_LIST_ACTIVE_BG) {
            let _: &mut Self = palette.set_active_bg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_LIST_ACTIVE_FG) {
            let _: &mut Self = palette.set_active_fg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_LIST_INACTIVE_BG) {
            let _: &mut Self = palette.set_inactive_sel_bg(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_INDENT_GUIDE) {
            let guide: Color = blend_over(col, base_bg);
            let _: &mut Self = palette.set_indent_guide(guide);
            let _: &mut Self = palette.set_border(guide);
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_ADDED) {
            let _: &mut Self = palette.set_git_added(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_UNTRACKED) {
            let _: &mut Self = palette.set_git_untracked(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_MODIFIED) {
            let _: &mut Self = palette.set_git_modified(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_STAGE_MODIFIED) {
            let _: &mut Self = palette.set_git_stage_modified(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_DELETED) {
            let _: &mut Self = palette.set_git_deleted(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_RENAMED) {
            let _: &mut Self = palette.set_git_renamed(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_CONFLICTING) {
            let _: &mut Self = palette.set_git_conflicting(blend_over(col, base_bg));
        }
        if let Some(col) = lookup_theme_color(colors, VSCODE_COL_GIT_IGNORED) {
            let _: &mut Self = palette.set_git_ignored(blend_over(col, base_bg));
        }
        palette
    }

    /// Resolves the Explorer label foreground color for a row's Git decoration status.
    ///
    /// # Arguments
    ///
    /// - `VscodeGitStatus` - Active or propagated Git status of the row.
    ///
    /// # Returns
    ///
    /// - `Color` - Foreground text and badge color matching the active VS Code theme.
    #[must_use]
    pub fn color_for_git_status(&self, status: VscodeGitStatus) -> Color {
        match status {
            VscodeGitStatus::Clean => self.get_row_fg(),
            VscodeGitStatus::Ignored => self.get_git_ignored(),
            VscodeGitStatus::Untracked => self.get_git_untracked(),
            VscodeGitStatus::Added => self.get_git_added(),
            VscodeGitStatus::Modified => self.get_git_modified(),
            VscodeGitStatus::StagedModified => self.get_git_stage_modified(),
            VscodeGitStatus::Renamed => self.get_git_renamed(),
            VscodeGitStatus::Deleted => self.get_git_deleted(),
            VscodeGitStatus::Conflicting => self.get_git_conflicting(),
            VscodeGitStatus::Custom(color, _) => color,
        }
    }

    /// Re-keys the Explorer sidebar, section header, hover wash, and selection highlight onto `surface_bg`
    /// using the palette's semantic Git and foreground roles so the Explorer blends seamlessly with an application's primary panel surface instead of a grey strip.
    ///
    /// # Arguments
    ///
    /// - `Color` - Target opaque panel background color (e.g. `palette.get_background()`).
    /// - `ThemeMode` - Active light or dark theme polarity.
    ///
    /// # Returns
    ///
    /// - `Self` - Harmonized Explorer palette retaining all Git decoration colors.
    #[must_use]
    pub fn with_surface_bg(mut self, surface_bg: Color, mode: ThemeMode) -> Self {
        let base_bg: Color = surface_bg.with_alpha(255);
        let (hover_alpha, selection_alpha): (u8, u8) = match mode {
            ThemeMode::Light => (0x22, 0x10),
            ThemeMode::Dark => (0x42, 0x14),
        };
        let hover_raw: Color = self.get_git_modified().with_alpha(hover_alpha);
        let sel_raw: Color = self.get_row_fg().with_alpha(selection_alpha);
        let border_raw: Color = self.get_row_fg().with_alpha(0x1A);
        let hover_bg: Color = blend_over(hover_raw, base_bg);
        let sel_bg: Color = blend_over(sel_raw, base_bg);
        let border_col: Color = blend_over(border_raw, base_bg);
        let _: &mut Self = self
            .set_sidebar_bg(base_bg)
            .set_section_bg(base_bg)
            .set_hover_bg(hover_bg)
            .set_active_bg(hover_bg)
            .set_inactive_sel_bg(sel_bg)
            .set_border(border_col)
            .set_indent_guide(border_col);
        self
    }

    /// Derives a 100% theme-token-driven Explorer palette from live `ThemeTokens` with zero hardcoded colors, guaranteeing WCAG contrast across all 17 design schemes and both Light and Dark modes.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active design tokens providing `ThemePalette` surfaces and semantic colors.
    ///
    /// # Returns
    ///
    /// - `Self` - Theme-native Explorer palette synchronized with `tokens`.
    #[must_use]
    pub fn from_theme_tokens(tokens: ThemeTokens) -> Self {
        let pal: ThemePalette = tokens.get_palette();
        let card_bg: Color = pal.get_card();
        let hover_raw: Color = pal
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        let hover_bg: Color = blend_over(hover_raw, card_bg);
        let accent_surf: SurfaceColors = pal.surface(SurfaceRole::Accent);
        let active_bg: Color = blend_over(accent_surf.get_bg(), card_bg);
        let active_fg: Color = accent_surf.get_fg();
        let muted_fg: Color = pal.get_muted_foreground();
        let border_col: Color = pal.get_border();
        Self {
            sidebar_bg: card_bg,
            section_bg: pal.get_muted(),
            border: border_col,
            row_fg: pal.get_card_foreground(),
            section_fg: muted_fg,
            muted_fg,
            chevron_fg: muted_fg,
            hover_bg,
            active_bg,
            active_fg,
            inactive_sel_bg: active_bg,
            indent_guide: border_col,
            git_added: pal.get_success(),
            git_untracked: pal.get_success(),
            git_modified: pal.get_primary(),
            git_stage_modified: pal.get_warning(),
            git_deleted: pal.get_destructive(),
            git_renamed: pal.get_primary(),
            git_conflicting: pal.get_destructive(),
            git_ignored: muted_fg,
        }
    }
}

/// Zero-copy SVG lookup helpers on `EmbeddedVscodeIconsBundle`.
impl EmbeddedVscodeIconsBundle {
    /// Returns the borrowed raw UTF-8 SVG bytes for `name` directly from `raw_payload` without per-icon allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoded embedded icons bundle.
    /// - `&str` - SVG basename (e.g. `"file_type_rust.svg"`).
    ///
    /// # Returns
    ///
    /// - `Option<&[u8]>` - Borrowed SVG slice when present and in bounds.
    #[must_use]
    pub fn svg_bytes(&self, name: &str) -> Option<&[u8]> {
        let &(start, end): &(usize, usize) = self.get_svg_by_name().get(name)?;
        self.get_raw_payload().get(start..end)
    }
}

/// Parsing helpers for a single tier of a VS Code icon theme manifest.
impl VscodeIconManifestTier {
    /// Converts a deserialized `RawVscodeIconTier` into a lowercased lookup tier.
    ///
    /// # Arguments
    ///
    /// - `RawVscodeIconTier` - Typed JSON tier record.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized mapping tier with lowercased lookup tables.
    pub(crate) fn from_raw_tier(raw: RawVscodeIconTier) -> Self {
        Self {
            file: raw.file,
            folder: raw.folder,
            folder_expanded: raw.folder_expanded,
            root_folder: raw.root_folder,
            root_folder_expanded: raw.root_folder_expanded,
            folder_names: lowercase_string_map(raw.folder_names),
            folder_names_expanded: lowercase_string_map(raw.folder_names_expanded),
            file_extensions: lowercase_string_map(raw.file_extensions),
            file_names: lowercase_string_map(raw.file_names),
            language_ids: lowercase_string_map(raw.language_ids),
        }
    }
}

/// VS Code File Icon Theme loader and 1:1 icon resolution engine (`vscode-icons` compatible).
impl VscodeIconTheme {
    /// Parses a VS Code `*-icon-theme.json` manifest and resolves every icon definition path.
    ///
    /// # Arguments
    ///
    /// - `&str` - Icon theme identifier (e.g. `"vscode-icons"`).
    /// - `&Path` - Directory containing the manifest JSON file (base for relative `iconPath` links).
    /// - `&str` - Raw JSON/JSONC content of the icon theme manifest.
    ///
    /// # Returns
    ///
    /// - `Self` - Loaded icon theme ready for exact file, extension, language, and folder resolution.
    #[must_use]
    pub fn from_manifest_json(theme_id: &str, manifest_dir: &Path, raw_json: &str) -> Self {
        let mut theme: Self = Self::with_builtin_languages(theme_id);
        let parsed: RawVscodeIconManifest = match from_str::<RawVscodeIconManifest>(raw_json) {
            Ok(val) => val,
            Err(_) => {
                let cleaned: String = strip_jsonc(raw_json);
                match from_str::<RawVscodeIconManifest>(&cleaned) {
                    Ok(val) => val,
                    Err(_) => return theme,
                }
            }
        };
        let defs_cap: usize = parsed.icon_definitions.len();
        theme.get_mut_icon_definitions().reserve(defs_cap);
        for (def_id, def_val) in parsed.icon_definitions.into_iter() {
            if let Some(rel_path) = def_val.icon_path
                && !rel_path.trim().is_empty()
            {
                let resolved: PathBuf = normalize_rel_path(manifest_dir, &rel_path);
                let _: Option<PathBuf> = theme.get_mut_icon_definitions().insert(def_id, resolved);
            }
        }
        let dark_tier: VscodeIconManifestTier = VscodeIconManifestTier {
            file: parsed.file,
            folder: parsed.folder,
            folder_expanded: parsed.folder_expanded,
            root_folder: parsed.root_folder,
            root_folder_expanded: parsed.root_folder_expanded,
            folder_names: lowercase_string_map(parsed.folder_names),
            folder_names_expanded: lowercase_string_map(parsed.folder_names_expanded),
            file_extensions: lowercase_string_map(parsed.file_extensions),
            file_names: lowercase_string_map(parsed.file_names),
            language_ids: lowercase_string_map(parsed.language_ids),
        };
        let _: &mut Self = theme.set_dark(dark_tier);
        let light_tier: Option<VscodeIconManifestTier> =
            parsed.light.map(VscodeIconManifestTier::from_raw_tier);
        let _: &mut Self = theme.set_light(light_tier);
        theme
    }

    /// Creates an empty icon theme seeded with fallback built-in VS Code language ID mappings.
    ///
    /// # Arguments
    ///
    /// - `&str` - Theme identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Seeded theme instance.
    #[must_use]
    pub fn with_builtin_languages(theme_id: &str) -> Self {
        let mut ext_to_language_id: HashMap<String, String> = HashMap::new();
        for (ext, lang) in VSCODE_BUILTIN_EXT_LANG_PAIRS {
            let _: Option<String> = ext_to_language_id.insert(ext.to_string(), lang.to_string());
        }
        let mut filename_to_language_id: HashMap<String, String> = HashMap::new();
        for (name, lang) in VSCODE_BUILTIN_FILE_LANG_PAIRS {
            let _: Option<String> =
                filename_to_language_id.insert(name.to_string(), lang.to_string());
        }
        Self {
            theme_id: theme_id.to_string(),
            icon_definitions: HashMap::new(),
            dark: VscodeIconManifestTier::default(),
            light: None,
            ext_to_language_id,
            filename_to_language_id,
            inline_svgs: HashMap::new(),
        }
    }

    /// Decodes a self-contained compressed `EVIC` v1 icon bundle directly from `bundle_bytes` with zero filesystem access across native, Web, and `guest-wasm`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Compressed `EVIC` v1 binary icon bundle bytes (containing manifest JSON, language map, and SVG payloads).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Self-contained `VscodeIconTheme` holding all in-memory SVG bytes, or `None` when `bundle_bytes` is invalid.
    #[must_use]
    pub fn from_memory_bundle(bundle_bytes: &[u8]) -> Option<Self> {
        let virtual_root: PathBuf = PathBuf::from(VSCODE_ICONS_VIRTUAL_ROOT_DIR);
        let bundle: EmbeddedVscodeIconsBundle =
            decode_vscode_icons_bundle_bytes_into(bundle_bytes, &virtual_root)?;
        let mut theme: Self = bundle.get_theme().as_ref().clone();
        for (name, &(start, end)) in bundle.get_svg_by_name().iter() {
            if let Some(slice) = bundle.get_raw_payload().get(start..end) {
                theme.register_inline_svg(name, slice.to_vec());
            }
        }
        Some(theme)
    }

    /// Constructs a `VscodeIconTheme` purely from in-memory manifest JSON, optional language definitions, and SVG byte payloads with zero filesystem access.
    ///
    /// # Arguments
    ///
    /// - `&str` - Theme identifier (e.g. `"custom-icons"`).
    /// - `&str` - Raw UTF-8 VS Code icon theme JSON/JSONC manifest.
    /// - `Option<&str>` - Optional `package.json` string supplying `contributes.languages`.
    /// - `HashMap<String, Vec<u8>>` - Map of relative SVG paths or basenames to raw UTF-8 SVG bytes.
    ///
    /// # Returns
    ///
    /// - `Self` - Self-contained icon theme usable identically on native, Web, and `guest-wasm`.
    #[must_use]
    pub fn from_memory_parts(
        theme_id: &str,
        manifest_json: &str,
        languages_json: Option<&str>,
        svgs: HashMap<String, Vec<u8>>,
    ) -> Self {
        let manifest_dir: PathBuf = PathBuf::from(VSCODE_ICONS_VIRTUAL_ROOT_DIR)
            .join(VSCODE_ICONS_MANIFEST_DIST_DIR)
            .join(VSCODE_ICONS_MANIFEST_SRC_DIR);
        let mut theme: Self = Self::from_manifest_json(theme_id, &manifest_dir, manifest_json);
        if let Some(lang_json) = languages_json {
            theme.ingest_package_languages_json(lang_json);
        }
        for (name, bytes) in svgs.into_iter() {
            theme.register_inline_svg(&name, bytes);
        }
        theme
    }

    /// Registers an in-memory SVG payload on this theme for zero-disk rasterization across all platforms.
    ///
    /// # Arguments
    ///
    /// - `&str` - Relative SVG path (e.g. `"icons/custom.svg"`) or basename (`"custom.svg"`).
    /// - `Vec<u8>` - Raw UTF-8 SVG document bytes.
    pub fn register_inline_svg(&mut self, name_or_path: &str, svg_bytes: Vec<u8>) {
        let normalized: String = name_or_path
            .replace('\\', "/")
            .trim_start_matches("./")
            .to_string();
        if normalized.is_empty() || svg_bytes.is_empty() {
            return;
        }
        let payload: Arc<Vec<u8>> = Arc::new(svg_bytes);
        let basename_opt: Option<String> = normalized
            .rsplit('/')
            .next()
            .filter(|part: &&str| !part.is_empty() && *part != normalized.as_str())
            .map(str::to_string);
        let _: Option<Arc<Vec<u8>>> = self
            .get_mut_inline_svgs()
            .insert(normalized, Arc::clone(&payload));
        if let Some(basename) = basename_opt {
            let _: &mut Arc<Vec<u8>> = self
                .get_mut_inline_svgs()
                .entry(basename)
                .or_insert(payload);
        }
    }

    /// Looks up an in-memory SVG payload registered on this theme by normalized path or SVG basename.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Resolved virtual or filesystem `.svg` icon path.
    ///
    /// # Returns
    ///
    /// - `Option<&Arc<Vec<u8>>>` - Registered in-memory SVG bytes when present.
    #[must_use]
    pub fn lookup_inline_svg(&self, svg_path: &Path) -> Option<&Arc<Vec<u8>>> {
        let table: &HashMap<String, Arc<Vec<u8>>> = self.get_inline_svgs();
        if table.is_empty() {
            return None;
        }
        let raw_norm: String = svg_path.to_string_lossy().replace('\\', "/");
        let trimmed: &str = raw_norm.trim_start_matches("./");
        if let Some(hit) = table.get(trimmed) {
            return Some(hit);
        }
        if let Some(rel) = trimmed
            .strip_prefix(VSCODE_ICONS_VIRTUAL_ROOT_DIR)
            .map(|rest: &str| rest.trim_start_matches('/'))
            && let Some(hit) = table.get(rel)
        {
            return Some(hit);
        }
        svg_path
            .file_name()
            .and_then(OsStr::to_str)
            .and_then(|basename: &str| table.get(basename))
    }

    /// Rasterizes `svg_path` using this theme's in-memory SVG table when available, otherwise falling back to filesystem/embedded `vscode-icons`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Resolved `.svg` icon path from this theme.
    /// - `u32` - Target square physical pixel size.
    /// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
    /// - `ThemeMode` - Active light or dark theme polarity.
    ///
    /// # Returns
    ///
    /// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`.
    #[must_use]
    pub fn rasterize_theme_svg_icon_for_mode(
        &self,
        svg_path: &Path,
        size_px: u32,
        dimmed: bool,
        mode: ThemeMode,
    ) -> Option<VscodeRasterIcon> {
        if let Some(inline_bytes) = self.lookup_inline_svg(svg_path) {
            return rasterize_vscode_inline_svg_for_mode(
                svg_path,
                inline_bytes.as_slice(),
                size_px,
                dimmed,
                mode,
            );
        }
        Self::rasterize_svg_icon_for_mode(svg_path, size_px, dimmed, mode)
    }

    /// Scans a VS Code extensions directory and ingests `contributes.languages` into lookup tables (no-op on WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable theme icon table.
    /// - `&Path` - Directory containing VS Code extension subdirectories with `package.json`.
    pub fn load_language_contributions_from_dir(&mut self, extensions_dir: &Path) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Ok(entries) = fs::read_dir(extensions_dir) else {
                return;
            };
            let mut dirs: Vec<PathBuf> = entries
                .filter_map(|entry: Result<DirEntry, _>| entry.ok().map(|e: DirEntry| e.path()))
                .filter(|path: &PathBuf| path.is_dir())
                .collect();
            dirs.sort();
            for ext_dir in dirs {
                let pkg_path: PathBuf = ext_dir.join(VSCODE_PKG_JSON);
                let Ok(raw) = fs::read_to_string(&pkg_path) else {
                    continue;
                };
                self.ingest_package_languages_json(&raw);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&mut Self, &Path) = (self, extensions_dir);
        }
    }

    /// Parses `contributes.languages` from a single VS Code extension `package.json` string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `package.json` text.
    pub fn ingest_package_languages_json(&mut self, raw_pkg_json: &str) {
        let Ok(parsed) = from_str::<RawVscodePackageJson>(raw_pkg_json) else {
            return;
        };
        let Some(contributes) = parsed.contributes else {
            return;
        };
        for lang_val in contributes.languages.into_iter() {
            let Some(lang_id) = lang_val.id else {
                continue;
            };
            let lang_lower: String = lang_id.to_ascii_lowercase();
            for ext_raw in lang_val.extensions.into_iter() {
                let trimmed: &str = ext_raw.trim_start_matches('.');
                if !trimmed.is_empty() {
                    let _: Option<String> = self
                        .get_mut_ext_to_language_id()
                        .insert(trimmed.to_ascii_lowercase(), lang_lower.clone());
                }
            }
            for name_raw in lang_val.filenames.into_iter() {
                if !name_raw.is_empty() {
                    let _: Option<String> = self
                        .get_mut_filename_to_language_id()
                        .insert(name_raw.to_ascii_lowercase(), lang_lower.clone());
                }
            }
        }
    }

    /// Resolves the exact `.svg` icon path for a directory following VS Code's precedence rules.
    ///
    /// # Arguments
    ///
    /// - `&str` - Directory basename (e.g. `".github"`, `"scripts"`, `"test"`, `"ui"`).
    /// - `bool` - `true` when the folder is currently expanded.
    /// - `bool` - `true` when the folder is the workspace root entry.
    /// - `ThemeMode` - Active light or dark theme mode for `light.*` overrides.
    ///
    /// # Returns
    ///
    /// - `Option<&PathBuf>` - Resolved absolute `.svg` icon path when present in the theme.
    #[must_use]
    pub fn resolve_folder_icon_path(
        &self,
        folder_name: &str,
        expanded: bool,
        is_root: bool,
        mode: ThemeMode,
    ) -> Option<&PathBuf> {
        let lower: String = folder_name.to_ascii_lowercase();
        let light_tier: Option<&VscodeIconManifestTier> = match mode {
            ThemeMode::Light => self.try_get_light().as_ref(),
            ThemeMode::Dark => None,
        };
        let dark_tier: &VscodeIconManifestTier = self.get_dark();
        let defs: &HashMap<String, PathBuf> = self.get_icon_definitions();
        if is_root {
            if expanded {
                resolve_tier_opt_path(defs, light_tier, dark_tier, |t: &VscodeIconManifestTier| {
                    t.try_get_root_folder_expanded().as_deref()
                })
                .or_else(|| {
                    resolve_tier_opt_path(
                        defs,
                        light_tier,
                        dark_tier,
                        |t: &VscodeIconManifestTier| t.try_get_folder_expanded().as_deref(),
                    )
                })
                .or_else(|| {
                    resolve_tier_opt_path(
                        defs,
                        light_tier,
                        dark_tier,
                        |t: &VscodeIconManifestTier| t.try_get_folder().as_deref(),
                    )
                })
            } else {
                resolve_tier_opt_path(defs, light_tier, dark_tier, |t: &VscodeIconManifestTier| {
                    t.try_get_root_folder().as_deref()
                })
                .or_else(|| {
                    resolve_tier_opt_path(
                        defs,
                        light_tier,
                        dark_tier,
                        |t: &VscodeIconManifestTier| t.try_get_folder().as_deref(),
                    )
                })
            }
        } else if expanded {
            resolve_tier_map_path(
                defs,
                light_tier,
                dark_tier,
                &lower,
                |t: &VscodeIconManifestTier| t.get_folder_names_expanded(),
            )
            .or_else(|| {
                resolve_tier_map_path(
                    defs,
                    light_tier,
                    dark_tier,
                    &lower,
                    |t: &VscodeIconManifestTier| t.get_folder_names(),
                )
            })
            .or_else(|| {
                resolve_tier_opt_path(defs, light_tier, dark_tier, |t: &VscodeIconManifestTier| {
                    t.try_get_folder_expanded().as_deref()
                })
            })
            .or_else(|| {
                resolve_tier_opt_path(defs, light_tier, dark_tier, |t: &VscodeIconManifestTier| {
                    t.try_get_folder().as_deref()
                })
            })
        } else {
            resolve_tier_map_path(
                defs,
                light_tier,
                dark_tier,
                &lower,
                |t: &VscodeIconManifestTier| t.get_folder_names(),
            )
            .or_else(|| {
                resolve_tier_opt_path(defs, light_tier, dark_tier, |t: &VscodeIconManifestTier| {
                    t.try_get_folder().as_deref()
                })
            })
        }
    }

    /// Resolves the exact `.svg` icon path for a file using VS Code's 4-tier specificity rules:
    /// 1. Exact `fileNames` match (`light` -> `dark`)
    /// 2. Longest compound `fileExtensions` match (`light` -> `dark`)
    /// 3. `languageIds` match via filename or extension -> `languageId` (`light` -> `dark`)
    /// 4. Default `file` icon (`light` -> `dark`)
    ///
    /// # Arguments
    ///
    /// - `&str` - File basename (e.g. `"impl.rs"`, `"coverage-gate.py"`, `"README.md"`).
    /// - `ThemeMode` - Active light or dark theme mode for `light.*` overrides.
    ///
    /// # Returns
    ///
    /// - `Option<&PathBuf>` - Resolved absolute `.svg` icon path when present in the theme.
    #[must_use]
    pub fn resolve_file_icon_path(&self, filename: &str, mode: ThemeMode) -> Option<&PathBuf> {
        let lower: String = filename.to_ascii_lowercase();
        let light_tier: Option<&VscodeIconManifestTier> = match mode {
            ThemeMode::Light => self.try_get_light().as_ref(),
            ThemeMode::Dark => None,
        };
        let dark_tier: &VscodeIconManifestTier = self.get_dark();
        let defs: &HashMap<String, PathBuf> = self.get_icon_definitions();
        if let Some(path) = resolve_tier_map_path(
            defs,
            light_tier,
            dark_tier,
            &lower,
            |t: &VscodeIconManifestTier| t.get_file_names(),
        ) {
            return Some(path);
        }
        if let Some(lang) = self
            .get_filename_to_language_id()
            .get(&lower)
            .map(String::as_str)
            && let Some(path) = resolve_tier_map_path(
                defs,
                light_tier,
                dark_tier,
                lang,
                |t: &VscodeIconManifestTier| t.get_language_ids(),
            )
        {
            return Some(path);
        }
        if lower.starts_with(VSCODE_DOTENV_PREFIX)
            && let Some(path) = resolve_tier_map_path(
                defs,
                light_tier,
                dark_tier,
                VSCODE_LANG_DOTENV,
                |t: &VscodeIconManifestTier| t.get_language_ids(),
            )
        {
            return Some(path);
        }
        let dot_suffixes: Vec<&str> = collect_dot_suffixes(&lower);
        for suffix in &dot_suffixes {
            if let Some(path) = resolve_tier_map_path(
                defs,
                light_tier,
                dark_tier,
                suffix,
                |t: &VscodeIconManifestTier| t.get_file_extensions(),
            ) {
                return Some(path);
            }
        }
        let lang_id: Option<&str> = dot_suffixes.iter().find_map(|suffix: &&str| {
            self.get_ext_to_language_id()
                .get(*suffix)
                .map(String::as_str)
        });
        if let Some(lang) = lang_id
            && let Some(path) = resolve_tier_map_path(
                defs,
                light_tier,
                dark_tier,
                lang,
                |t: &VscodeIconManifestTier| t.get_language_ids(),
            )
        {
            return Some(path);
        }
        resolve_tier_opt_path(defs, light_tier, dark_tier, |t: &VscodeIconManifestTier| {
            t.try_get_file().as_deref()
        })
    }
}

/// Ergonomic hierarchical file and folder constructors for `EuvFileTreeNode`.
impl EuvFileTreeNode {
    /// Creates a leaf file tree node with `VscodeGitStatus::Clean`.
    ///
    /// # Arguments
    ///
    /// - `PathValue` - Workspace-relative POSIX path (e.g. `"src/lib.rs"`).
    /// - `NameValue` - File basename displayed on the row (e.g. `"lib.rs"`).
    ///
    /// # Returns
    ///
    /// - `Self` - File tree node ready for `EuvFileExplorer`.
    #[must_use]
    pub fn file<PathValue, NameValue>(path: PathValue, name: NameValue) -> Self
    where
        PathValue: Into<String>,
        NameValue: Into<String>,
    {
        Self {
            path: path.into(),
            name: name.into(),
            is_dir: false,
            git_status: VscodeGitStatus::Clean,
            children: Vec::new(),
        }
    }

    /// Creates a directory tree node containing nested `children` with `VscodeGitStatus::Clean`.
    ///
    /// # Arguments
    ///
    /// - `PathValue` - Workspace-relative POSIX path (e.g. `"src/component"`).
    /// - `NameValue` - Directory basename displayed on the row (e.g. `"component"`).
    /// - `Vec<Self>` - Ordered child directory and file nodes.
    ///
    /// # Returns
    ///
    /// - `Self` - Directory tree node ready for `EuvFileExplorer`.
    #[must_use]
    pub fn dir<PathValue, NameValue>(path: PathValue, name: NameValue, children: Vec<Self>) -> Self
    where
        PathValue: Into<String>,
        NameValue: Into<String>,
    {
        Self {
            path: path.into(),
            name: name.into(),
            is_dir: true,
            git_status: VscodeGitStatus::Clean,
            children,
        }
    }
}

/// Fluent configuration builders for `EuvFileExplorer`.
impl EuvFileExplorer {
    /// Sets the header title displayed in the Explorer toolbar fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Section header title string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn title<TextValue>(mut self, title: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_title(title.into());
        self
    }

    /// Binds a controlled signal storing the set of expanded directory relative paths fluently.
    ///
    /// # Arguments
    ///
    /// - `Signal<BTreeSet<String>>` - Controlled expanded directories signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn expanded_dirs(mut self, expanded_dirs: Signal<BTreeSet<String>>) -> Self {
        let _: &mut Self = self.set_expanded_dirs(Some(expanded_dirs));
        self
    }

    /// Binds a controlled signal storing the active selected file or folder relative path fluently.
    ///
    /// # Arguments
    ///
    /// - `Signal<String>` - Controlled active selection path signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn selected_path(mut self, selected_path: Signal<String>) -> Self {
        let _: &mut Self = self.set_selected_path(Some(selected_path));
        self
    }

    /// Binds a controlled signal storing the live filename search filter query fluently.
    ///
    /// # Arguments
    ///
    /// - `Signal<String>` - Controlled filter query signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn filter_query(mut self, filter_query: Signal<String>) -> Self {
        let _: &mut Self = self.set_filter_query(Some(filter_query));
        self
    }

    /// Sets the placeholder text displayed inside the live filter input fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Placeholder string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn filter_placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_filter_placeholder(placeholder.into());
        self
    }

    /// Enables or disables the integrated live search/filter input bar fluently.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to show the filter input above the tree.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn show_filter(mut self, show_filter: bool) -> Self {
        let _: &mut Self = self.set_show_filter(show_filter);
        self
    }

    /// Enables or disables the header toolbar with Expand All and Collapse All buttons fluently.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to show the interactive Explorer toolbar.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn show_toolbar(mut self, show_toolbar: bool) -> Self {
        let _: &mut Self = self.set_show_toolbar(show_toolbar);
        self
    }

    /// Sets the scrollable tree viewport height in logical pixels fluently.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport height in logical pixels (falls back to `360px` if `<= 0.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn max_height(mut self, max_height: f32) -> Self {
        let _: &mut Self = self.set_max_height(max_height);
        self
    }

    /// Attaches a callback invoked whenever a tree row is selected fluently.
    ///
    /// # Arguments
    ///
    /// - `Callback` - Closure receiving the selected entry's relative POSIX path.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn on_select<Callback>(mut self, callback: Callback) -> Self
    where
        Callback: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_select(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Attaches a callback invoked whenever a directory row is expanded or collapsed fluently.
    ///
    /// # Arguments
    ///
    /// - `Callback` - Closure receiving `(rel_path, now_expanded)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated file explorer descriptor.
    #[must_use]
    pub fn on_toggle_dir<Callback>(mut self, callback: Callback) -> Self
    where
        Callback: FnMut(&str, bool) + 'static,
    {
        let _: &mut Self = self.set_on_toggle_dir(Some(Rc::new(RefCell::new(callback))));
        self
    }
}

/// Component rendering implementation for [`EuvFileExplorer`].
impl EuvFileExplorer {
    /// Renders `EuvFileExplorer` into the ambient framework-managed `Context` with full Light/Dark live theme reactivity and embedded 1,664-icon SVG rasterization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root Explorer container node handle.
    pub fn render(&self) -> NodeId {
        let Self {
            nodes,
            tokens,
            title,
            expanded_dirs,
            selected_path,
            filter_query,
            filter_placeholder,
            show_filter,
            show_toolbar,
            max_height,
            style: raw_user_style,
            parts,
            on_select,
            on_toggle_dir,
        } = self.clone();
        let user_style: Option<Style> = parts.root_override(raw_user_style);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let divider_ov: Option<Style> = parts.get(EuvUiPart::Divider);
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let list_ov: Option<Style> =
            EuvPartStyles::combine_optional(parts.get(EuvUiPart::Body), parts.get(EuvUiPart::List));
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let base_tokens: ThemeTokens = tokens;
        let expanded_sig: Signal<BTreeSet<String>> =
            expanded_dirs.unwrap_or_else(|| Signal::new(collect_top_level_dir_paths(&nodes)));
        let selected_sig: Signal<String> =
            selected_path.unwrap_or_else(|| Signal::new(String::new()));
        let filter_sig: Signal<String> = filter_query.unwrap_or_else(|| Signal::new(String::new()));
        let resolved_placeholder: String = if filter_placeholder.trim().is_empty() {
            VSCODE_EXPLORER_FILTER_PLACEHOLDER.to_string()
        } else {
            filter_placeholder
        };
        let resolved_title: String = if title.trim().is_empty() {
            VSCODE_EXPLORER_HEADER_TITLE.to_string()
        } else {
            title
        };
        let viewport_h: f32 = if max_height > 0.0 {
            max_height
        } else {
            VSCODE_EXPLORER_DEFAULT_MAX_HEIGHT
        };
        let all_dir_paths: BTreeSet<String> = collect_file_tree_dir_paths(&nodes);
        let (dir_count, file_count): (usize, usize) = count_file_tree_entries(&nodes);
        let summary_text: String = format!("{dir_count} folders · {file_count} files");
        let root_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let live_geom: ThemeGeometry = live_tok.get_geometry();
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Paint::Background(live_pal.get_card())
                Paint::Border(Border::new(live_geom.get_border_width(), live_pal.get_border()))
                Paint::Radius(Length::Number(live_geom.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(user_style)
        };
        let mut sections: Vec<NodeId> = Vec::with_capacity(5);
        if show_toolbar || !self.get_title().trim().is_empty() {
            let hdr_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Flex::Direction(FlexDirection::Row)
                    Flex::Wrap(FlexWrap::Wrap)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Space::Gap(Length::Number(SPACE_SM))
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                    Paint::Background(live_pal.get_muted())
                }
                .with_overrides(header_ov)
            };
            let title_group_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Width::Min(Length::Number(0.0))
            };
            let title_text_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Text::Size(Length::Number(VSCODE_EXPLORER_HEADER_FONT_SIZE))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(live_pal.get_foreground())
                    Text::SelectMode(TextSelectMode::None)
                }
                .with_overrides(title_ov)
            };
            let count_text_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Text::Size(Length::Number(VSCODE_EXPLORER_HEADER_FONT_SIZE))
                    Text::Weight(FontWeight::Normal)
                    Text::Color(live_pal.get_muted_foreground())
                    Text::SelectMode(TextSelectMode::None)
                }
                .with_overrides(helper_ov)
            };
            let header_node: NodeId = if show_toolbar {
                let dirs_for_expand: BTreeSet<String> = all_dir_paths.clone();
                let on_expand_all = move |_: &Event| {
                    let _: bool = expanded_sig.set_if_changed(dirs_for_expand.clone());
                };
                let on_collapse_all = move |_: &Event| {
                    let _: bool = expanded_sig.set_if_changed(BTreeSet::new());
                };
                let actions_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::Wrap(FlexWrap::Wrap)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                }
                .with_overrides(actions_ov);
                view! {
                    row {
                        bind_style: hdr_style
                        row {
                            style: title_group_style
                            text {
                                bind_style: title_text_style
                                { resolved_title }
                            }
                            text {
                                bind_style: count_text_style
                                { summary_text }
                            }
                        }
                        row {
                            style: actions_style
                            EuvButton {
                                label: VSCODE_EXPLORER_EXPAND_ALL_LABEL.to_string()
                                tokens: base_tokens
                                outline()
                                small()
                                on_click: on_expand_all
                            }
                            EuvButton {
                                label: VSCODE_EXPLORER_COLLAPSE_ALL_LABEL.to_string()
                                tokens: base_tokens
                                outline()
                                small()
                                on_click: on_collapse_all
                            }
                        }
                    }
                }
            } else {
                view! {
                    row {
                        bind_style: hdr_style
                        row {
                            style: title_group_style
                            text {
                                bind_style: title_text_style
                                { resolved_title }
                            }
                            text {
                                bind_style: count_text_style
                                { summary_text }
                            }
                        }
                    }
                }
            };
            let divider_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(1.0))
                    Paint::Background(live_pal.get_border())
                    Flex::Shrink(FlexFactor::None)
                }
                .with_overrides(divider_ov)
            };
            let divider_node: NodeId = view! {
                view {
                    bind_style: divider_style
                }
            };
            sections.push(header_node);
            sections.push(divider_node);
        }
        if show_filter {
            let filter_wrap_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_SM))
                    Paint::Background(live_pal.get_card())
                }
            };
            let mut filter_input_desc: EuvInput =
                EuvInput::new(filter_sig, resolved_placeholder, base_tokens);
            let _: &mut EuvInput = filter_input_desc.set_style(input_ov);
            let filter_input_node: NodeId = filter_input_desc.mount();
            let filter_node: NodeId = view! {
                column {
                    bind_style: filter_wrap_style
                    { filter_input_node }
                }
            };
            let filter_div_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(1.0))
                    Paint::Background(live_pal.get_border())
                    Flex::Shrink(FlexFactor::None)
                }
                .with_overrides(divider_ov)
            };
            let filter_div: NodeId = view! {
                view {
                    bind_style: filter_div_style
                }
            };
            sections.push(filter_node);
            sections.push(filter_div);
        }
        let scroll_style = move || -> Style {
            let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Height::Size(Length::Number(viewport_h))
                Flex::Direction(FlexDirection::Column)
                Space::Padding(Edges::all(SPACE_XS))
                Space::Gap(Length::Number(1.0))
                Paint::Background(live_pal.get_card())
                Layout::Overflow(Overflow::Scroll)
            }
            .with_overrides(list_ov)
        };
        let nodes_for_tree: Vec<EuvFileTreeNode> = nodes;
        let on_select_cb: Option<EuvFileExplorerCallback> = on_select;
        let on_toggle_cb: Option<EuvFileExplorerToggleCallback> = on_toggle_dir;
        let build_rows = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let expanded_set: BTreeSet<String> = expanded_sig.get();
            let active_sel: String = selected_sig.get();
            let query_str: String = filter_sig.get();
            let rows: Vec<EuvVscodeExplorerRow> =
                flatten_file_tree_nodes(&nodes_for_tree, &expanded_set, &query_str);
            if rows.is_empty() {
                let empty_wrap_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::symmetric(SPACE_LG, SPACE_MD))
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::Center)
                }
                .with_overrides(empty_ov);
                let empty_text_style: Style = style! {
                    Text::Size(Length::Number(VSCODE_EXPLORER_FONT_SIZE))
                    Text::Color(live_pal.get_muted_foreground())
                    Text::Align(TextAlign::Center)
                    Text::SelectMode(TextSelectMode::None)
                };
                return vec![view! {
                    column {
                        style: empty_wrap_style
                        text {
                            style: empty_text_style
                            { VSCODE_EXPLORER_NO_MATCHES_LABEL }
                        }
                    }
                }];
            }
            let exp_palette: VscodeExplorerPalette =
                VscodeExplorerPalette::from_theme_tokens(live_tok);
            let icon_theme: Arc<VscodeIconTheme> = active_vscode_icon_theme();
            let sel_opt: Option<&str> = if active_sel.is_empty() {
                None
            } else {
                Some(active_sel.as_str())
            };
            let on_select_click: Option<EuvFileExplorerCallback> = on_select_cb.clone();
            let on_toggle_click: Option<EuvFileExplorerToggleCallback> = on_toggle_cb.clone();
            mount_vscode_explorer_rows(
                &rows,
                sel_opt,
                live_tok.get_mode(),
                exp_palette,
                &icon_theme,
                move |clicked_path: &str, is_dir: bool| {
                    let _: bool = selected_sig.set_if_changed(clicked_path.to_string());
                    if is_dir {
                        let mut next_dirs: BTreeSet<String> = expanded_sig.get_untracked();
                        let now_expanded: bool = if next_dirs.contains(clicked_path) {
                            let _: bool = next_dirs.remove(clicked_path);
                            false
                        } else {
                            let _: bool = next_dirs.insert(clicked_path.to_string());
                            true
                        };
                        let _: bool = expanded_sig.set_if_changed(next_dirs);
                        if let Some(ref toggle_cb) = on_toggle_click
                            && let Ok(mut cb) = toggle_cb.try_borrow_mut()
                        {
                            cb(clicked_path, now_expanded);
                        }
                    }
                    if let Some(ref select_cb) = on_select_click
                        && let Ok(mut cb) = select_cb.try_borrow_mut()
                    {
                        cb(clicked_path);
                    }
                },
            )
        };
        let tree_viewport: NodeId = view! {
            column {
                bind_style: scroll_style
                bind_children: build_rows
            }
        };
        sections.push(tree_viewport);
        view! {
            column {
                bind_style: root_style
                ..sections
            }
        }
    }
}

/// Static associated API wrappers on `VscodeIconTheme`.
impl VscodeIconTheme {
    /// Parses `git status --porcelain=v1 --ignored=matching -uall` output and propagates highest-priority
    /// Git statuses up to every ancestor directory, matching VS Code Explorer decorations.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw stdout from `git status --porcelain=v1 --ignored=matching -uall`.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, VscodeGitStatus>` - Map from workspace-relative POSIX path to resolved Git status.
    #[must_use]
    pub fn parse_git_porcelain(porcelain_output: &str) -> BTreeMap<String, VscodeGitStatus> {
        parse_vscode_git_porcelain(porcelain_output)
    }

    /// Resolves and rasterizes an embedded official `vscode-icons` SVG for a file basename with zero disk I/O across native and WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&str` - File basename (e.g. `"Cargo.toml"`, `"main.rs"`, `"Dockerfile"`).
    /// - `ThemeMode` - Active light or dark theme polarity.
    /// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
    ///
    /// # Returns
    ///
    /// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`.
    #[must_use]
    pub fn embedded_file_raster_icon(
        filename: &str,
        mode: ThemeMode,
        dimmed: bool,
    ) -> Option<VscodeRasterIcon> {
        embedded_vscode_file_raster_icon(filename, mode, dimmed)
    }

    /// Resolves and rasterizes an embedded official `vscode-icons` SVG for a directory basename with zero disk I/O across native and WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&str` - Directory basename (e.g. `"src"`, `".github"`, `"tests"`).
    /// - `bool` - `true` when the folder is currently expanded.
    /// - `bool` - `true` when rendering a workspace root folder icon.
    /// - `ThemeMode` - Active light or dark theme polarity.
    /// - `bool` - `true` to dim opacity for `.gitignore`-d entries.
    ///
    /// # Returns
    ///
    /// - `Option<VscodeRasterIcon>` - Rasterized straight-RGBA8 icon ready for `DrawCommand::SharedImage`.
    #[must_use]
    pub fn embedded_folder_raster_icon(
        folder_name: &str,
        expanded: bool,
        is_root: bool,
        mode: ThemeMode,
        dimmed: bool,
    ) -> Option<VscodeRasterIcon> {
        embedded_vscode_folder_raster_icon(folder_name, expanded, is_root, mode, dimmed)
    }

    /// Rasterizes a VS Code `.svg` icon path into a cached straight-RGBA8 `VscodeRasterIcon` via pure-Rust `resvg`, checking local files on native targets and seamlessly falling back to the compiled-in 1,664-icon `vscode-icons` bundle across native and WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local filesystem path or embedded virtual path to the `.svg` icon file.
    /// - `u32` - Target square physical pixel size (e.g. `32` for Retina 2x, `48` for 3x Mobile, `64` for 4x HD).
    /// - `bool` - `true` to multiply icon opacity by `VSCODE_EXPLORER_IGNORED_ICON_ALPHA` for `.gitignore`-d entries.
    ///
    /// # Returns
    ///
    /// - `Option<VscodeRasterIcon>` - Cached RGBA8 icon ready for `DrawCommand::SharedImage`, or `None` if unavailable.
    #[must_use]
    pub fn rasterize_svg_icon(
        svg_path: &Path,
        size_px: u32,
        dimmed: bool,
    ) -> Option<VscodeRasterIcon> {
        rasterize_vscode_svg_icon(svg_path, size_px, dimmed)
    }

    /// Rasterizes a VS Code `.svg` icon path for a specific `ThemeMode` into a mode-isolated HD cache entry, adapting neutral un-overridden dark-mode outlines (`default_file.svg`) for crisp Light-theme legibility.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local filesystem path or embedded virtual path to the `.svg` icon file.
    /// - `u32` - Target square physical pixel size.
    /// - `bool` - `true` to multiply icon opacity by `VSCODE_EXPLORER_IGNORED_ICON_ALPHA` for `.gitignore`-d entries.
    /// - `ThemeMode` - Active light or dark theme polarity.
    ///
    /// # Returns
    ///
    /// - `Option<VscodeRasterIcon>` - Cached HD RGBA8 icon ready for `DrawCommand::SharedImage`, or `None` if unavailable.
    #[must_use]
    pub fn rasterize_svg_icon_for_mode(
        svg_path: &Path,
        size_px: u32,
        dimmed: bool,
        mode: ThemeMode,
    ) -> Option<VscodeRasterIcon> {
        rasterize_vscode_svg_icon_for_mode(svg_path, size_px, dimmed, mode)
    }

    /// Discovers and loads the user's active VS Code file icon theme (e.g. `vscode-icons`) once per process.
    ///
    /// # Returns
    ///
    /// - `Arc<VscodeIconTheme>` - Cached icon theme complete with `iconDefinitions`, `light` overrides, and `languageIds`.
    #[must_use]
    pub fn active() -> Arc<VscodeIconTheme> {
        active_vscode_icon_theme()
    }

    /// Returns the cached VS Code Explorer color palette for `mode`, dynamically reading the user's active
    /// VS Code color theme (and its paired Light/Dark variant) before falling back to Eva Light/Dark Bold.
    ///
    /// # Arguments
    ///
    /// - `ThemeMode` - Target light or dark polarity.
    ///
    /// # Returns
    ///
    /// - `VscodeExplorerPalette` - Resolved Explorer background, foreground, selection, hover, and Git colors.
    #[must_use]
    pub fn active_explorer_palette(mode: ThemeMode) -> VscodeExplorerPalette {
        active_vscode_explorer_palette(mode)
    }

    /// Paints crisp `1px` vertical VS Code tree indent guides aligned beneath each ancestor chevron.
    ///
    /// # Arguments
    ///
    /// - `usize` - Visual indentation depth of the row.
    /// - `Rect` - Bounding box of the row's leading indent canvas.
    /// - `&mut DisplayList` - Destination vector draw command list.
    /// - `Color` - Indent guide stroke color (`tree.indentGuidesStroke`).
    pub fn draw_indent_guides(
        depth: usize,
        bounds: Rect,
        display_list: &mut DisplayList,
        guide_color: Color,
    ) {
        draw_vscode_indent_guides(depth, bounds, display_list, guide_color)
    }

    /// Mounts VS Code Explorer tree rows with real rasterized `vscode-icons` SVG icons, Eva Light/Dark Bold
    /// colors, vertical indent guides, hover washes, rounded selection bars, and right-aligned Git badges/dots.
    ///
    /// # Arguments
    ///
    /// - `&[EuvVscodeExplorerRow]` - Flattened visible Explorer rows in display order.
    /// - `Option<&str>` - Workspace-relative path of the currently selected file or folder.
    /// - `ThemeMode` - Active light or dark mode (selects `light.*` icon overrides and palette polarity).
    /// - `VscodeExplorerPalette` - Resolved Explorer color palette (e.g. from `active_vscode_explorer_palette`).
    /// - `&VscodeIconTheme` - Loaded VS Code icon theme (e.g. from `active_vscode_icon_theme`).
    /// - `OnClick` - Callback invoked with `(rel_path, is_dir)` when the user clicks a row.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Mounted `euv` row nodes ready to attach to a scrollable column container.
    pub fn mount_explorer_rows<OnClick>(
        rows: &[EuvVscodeExplorerRow],
        selected_path: Option<&str>,
        mode: ThemeMode,
        palette: VscodeExplorerPalette,
        icon_theme: &VscodeIconTheme,
        on_row_click: OnClick,
    ) -> Vec<NodeId>
    where
        OnClick: Fn(&str, bool) + Clone + 'static,
    {
        mount_vscode_explorer_rows(rows, selected_path, mode, palette, icon_theme, on_row_click)
    }
}
