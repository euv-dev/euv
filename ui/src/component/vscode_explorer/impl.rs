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
            let opaque_bg: Color = Color::rgb(bg.get_red(), bg.get_green(), bg.get_blue());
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
        }
    }

    /// Re-keys the Explorer sidebar, section header, hover wash, and selection highlight onto `surface_bg`
    /// so the Explorer blends seamlessly with an application's primary panel surface instead of a grey strip.
    ///
    /// # Arguments
    ///
    /// - `Color` - Target opaque panel background color (e.g. `palette.get_background()`).
    /// - `ThemeMode` - Active light or dark theme polarity.
    ///
    /// # Returns
    ///
    /// - `Self` - Harmonized Explorer palette retaining all Eva Git decoration colors.
    #[must_use]
    pub fn with_surface_bg(mut self, surface_bg: Color, mode: ThemeMode) -> Self {
        let base_bg: Color = Color::rgb(
            surface_bg.get_red(),
            surface_bg.get_green(),
            surface_bg.get_blue(),
        );
        let (hover_raw, sel_raw, border_raw): (Color, Color, Color) = match mode {
            ThemeMode::Light => (
                vscode_rgb_alpha(VSCODE_EVA_LIGHT_HOVER_RGB, 0x22),
                Color::rgba(0x0F, 0x17, 0x2A, 0x10),
                Color::rgba(0x0F, 0x17, 0x2A, 0x1A),
            ),
            ThemeMode::Dark => (
                vscode_rgb_alpha(VSCODE_EVA_DARK_HOVER_RGB, 0x42),
                Color::rgba(0xFF, 0xFF, 0xFF, 0x14),
                Color::rgba(0xFF, 0xFF, 0xFF, 0x1A),
            ),
        };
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
}

/// Parsing helpers for a single tier of a VS Code icon theme manifest.
impl VscodeIconManifestTier {
    /// Parses one JSON object tier (either root dark tier or `light` override tier).
    ///
    /// # Arguments
    ///
    /// - `&Map<String, Value>` - JSON object containing VS Code icon mapping keys.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed mapping tier with lowercased lookup tables.
    pub(crate) fn from_json_object(obj: &Map<String, Value>) -> Self {
        Self {
            file: read_json_string(obj, VSCODE_KEY_FILE),
            folder: read_json_string(obj, VSCODE_KEY_FOLDER),
            folder_expanded: read_json_string(obj, VSCODE_KEY_FOLDER_EXPANDED),
            root_folder: read_json_string(obj, VSCODE_KEY_ROOT_FOLDER),
            root_folder_expanded: read_json_string(obj, VSCODE_KEY_ROOT_FOLDER_EXPANDED),
            folder_names: read_json_string_map(obj, VSCODE_KEY_FOLDER_NAMES),
            folder_names_expanded: read_json_string_map(obj, VSCODE_KEY_FOLDER_NAMES_EXPANDED),
            file_extensions: read_json_string_map(obj, VSCODE_KEY_FILE_EXTENSIONS),
            file_names: read_json_string_map(obj, VSCODE_KEY_FILE_NAMES),
            language_ids: read_json_string_map(obj, VSCODE_KEY_LANGUAGE_IDS),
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
        let cleaned: String = strip_jsonc(raw_json);
        let parsed: Value = match from_str(&cleaned) {
            Ok(val) => val,
            Err(_) => return theme,
        };
        let Some(root_obj): Option<&Map<String, Value>> = parsed.as_object() else {
            return theme;
        };
        if let Some(defs) = root_obj
            .get(VSCODE_KEY_ICON_DEFS)
            .and_then(Value::as_object)
        {
            for (def_id, def_val) in defs {
                if let Some(rel_path) = def_val.get(VSCODE_KEY_ICON_PATH).and_then(Value::as_str)
                    && !rel_path.trim().is_empty()
                {
                    let resolved: PathBuf = normalize_rel_path(manifest_dir, rel_path);
                    let _: Option<PathBuf> = theme
                        .get_mut_icon_definitions()
                        .insert(def_id.clone(), resolved);
                }
            }
        }
        let dark_tier: VscodeIconManifestTier = VscodeIconManifestTier::from_json_object(root_obj);
        let _: &mut Self = theme.set_dark(dark_tier);
        let light_tier: Option<VscodeIconManifestTier> = root_obj
            .get(VSCODE_KEY_LIGHT)
            .and_then(Value::as_object)
            .map(VscodeIconManifestTier::from_json_object);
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
        }
    }

    /// Scans a VS Code extensions directory and ingests `contributes.languages` into lookup tables.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Directory containing VS Code extension subdirectories with `package.json`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_language_contributions_from_dir(&mut self, extensions_dir: &Path) {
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

    /// Parses `contributes.languages` from a single VS Code extension `package.json` string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `package.json` text.
    pub fn ingest_package_languages_json(&mut self, raw_pkg_json: &str) {
        let parsed: Value = match from_str(raw_pkg_json) {
            Ok(val) => val,
            Err(_) => return,
        };
        let Some(langs): Option<&Vec<Value>> = parsed
            .get(VSCODE_KEY_CONTRIBUTES)
            .and_then(|val: &Value| val.get(VSCODE_KEY_LANGUAGES))
            .and_then(Value::as_array)
        else {
            return;
        };
        for lang_val in langs {
            let Some(lang_id): Option<&str> = lang_val.get(VSCODE_KEY_ID).and_then(Value::as_str)
            else {
                continue;
            };
            let lang_lower: String = lang_id.to_ascii_lowercase();
            if let Some(exts) = lang_val
                .get(VSCODE_KEY_EXTENSIONS)
                .and_then(Value::as_array)
            {
                for ext_val in exts {
                    if let Some(ext_raw) = ext_val.as_str() {
                        let trimmed: &str = ext_raw.trim_start_matches('.');
                        if !trimmed.is_empty() {
                            let _: Option<String> = self
                                .get_mut_ext_to_language_id()
                                .insert(trimmed.to_ascii_lowercase(), lang_lower.clone());
                        }
                    }
                }
            }
            if let Some(fnames) = lang_val.get(VSCODE_KEY_FILENAMES).and_then(Value::as_array) {
                for name_val in fnames {
                    if let Some(name_raw) = name_val.as_str()
                        && !name_raw.is_empty()
                    {
                        let _: Option<String> = self
                            .get_mut_filename_to_language_id()
                            .insert(name_raw.to_ascii_lowercase(), lang_lower.clone());
                    }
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
        let lang_id: Option<&str> = self
            .get_filename_to_language_id()
            .get(&lower)
            .map(String::as_str)
            .or_else(|| {
                dot_suffixes.iter().find_map(|suffix: &&str| {
                    self.get_ext_to_language_id()
                        .get(*suffix)
                        .map(String::as_str)
                })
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
