use super::*;

/// Compact 2-byte theme key helpers resolving directly into `THEME_TOKENS_LUT`.
impl ThemeKey {
    /// Constructs a 2-byte `ThemeKey` from `scheme` and `mode`.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design language.
    /// - `ThemeMode` - Light or Dark appearance.
    ///
    /// # Returns
    ///
    /// - `Self` - Compact 2-byte theme key.
    #[inline(always)]
    #[must_use]
    pub const fn new(scheme: DesignScheme, mode: ThemeMode) -> Self {
        Self { scheme, mode }
    }

    /// Returns the canonical `0..34` index into `THEME_TOKENS_LUT`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Compact 2-byte theme key.
    ///
    /// # Returns
    ///
    /// - `usize` - Lookup table slot index in `0..34`.
    #[inline(always)]
    #[must_use]
    pub const fn lut_index(self) -> usize {
        let Self { scheme, mode } = self;
        (ThemeTokens::scheme_index(scheme) << 1) | ThemeTokens::mode_index(mode)
    }

    /// Reconstructs a `ThemeKey` from its canonical lookup index (supporting both built-in `0..34` and `DesignScheme::Custom`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Lookup table slot index produced by `lut_index`.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching key, or `None` when `index` is out of range.
    #[must_use]
    pub const fn from_lut_index(index: usize) -> Option<Self> {
        let schemes: [DesignScheme; 17] = DesignScheme::all();
        let scheme_idx: usize = index >> 1;
        let mode: ThemeMode = if (index & 1) == 0 {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        if scheme_idx < schemes.len() {
            return Some(schemes[scheme_idx].theme_key(mode));
        }
        let custom_id: usize = scheme_idx - schemes.len();
        if custom_id <= u16::MAX as usize {
            Some(DesignScheme::Custom(custom_id as u16).theme_key(mode))
        } else {
            None
        }
    }

    /// Resolves the matching `ThemeTokens` bundle from `THEME_TOKENS_LUT` or the custom scheme registry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Compact theme key.
    ///
    /// # Returns
    ///
    /// - `ThemeTokens` - Compiled token bundle.
    #[inline(always)]
    #[must_use]
    pub fn resolve(self) -> ThemeTokens {
        ThemeTokens::resolve(self.get_scheme(), self.get_mode())
    }
}

/// Default theme tokens resolving from `DesignScheme::default()` in Light mode.
impl Default for ThemeTokens {
    /// Creates default `ThemeTokens`.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved design tokens.
    #[inline(always)]
    fn default() -> Self {
        Self::resolve(DesignScheme::default(), ThemeMode::Light)
    }
}

/// Complete 17-scheme x 2-mode deterministic token resolver backed by compile-time LUTs.
impl ThemeTokens {
    /// Maps a `DesignScheme` variant to its canonical `0..17` LUT index.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design language.
    ///
    /// # Returns
    ///
    /// - `usize` - Canonical array index in `0..17`.
    #[inline(always)]
    const fn scheme_index(scheme: DesignScheme) -> usize {
        match scheme {
            DesignScheme::Shadcn => 0,
            DesignScheme::Cupertino => 1,
            DesignScheme::Material => 2,
            DesignScheme::Fluent => 3,
            DesignScheme::AntDesign => 4,
            DesignScheme::Bootstrap => 5,
            DesignScheme::DaisyUi => 6,
            DesignScheme::Geist => 7,
            DesignScheme::HeroUi => 8,
            DesignScheme::Linear => 9,
            DesignScheme::Mantine => 10,
            DesignScheme::Monochrome => 11,
            DesignScheme::Notion => 12,
            DesignScheme::Park => 13,
            DesignScheme::Radix => 14,
            DesignScheme::Stripe => 15,
            DesignScheme::Supabase => 16,
            DesignScheme::Custom(id) => 17 + (id as usize),
        }
    }

    /// Maps a `ThemeMode` variant to its binary LUT offset (`0` = Light, `1` = Dark).
    ///
    /// # Arguments
    ///
    /// - `ThemeMode` - Light or Dark appearance.
    ///
    /// # Returns
    ///
    /// - `usize` - Mode bit (`0` or `1`).
    #[inline(always)]
    const fn mode_index(mode: ThemeMode) -> usize {
        match mode {
            ThemeMode::Light => 0,
            ThemeMode::Dark => 1,
        }
    }

    /// Computes a `ThemePalette` at compile time for one `(DesignScheme, ThemeMode)` pair.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design language.
    /// - `ThemeMode` - Light or Dark appearance.
    ///
    /// # Returns
    ///
    /// - `ThemePalette` - Resolved semantic color palette.
    const fn build_palette(scheme: DesignScheme, mode: ThemeMode) -> ThemePalette {
        let (accent_light_hex, accent_dark_hex): (u32, u32) = match scheme {
            DesignScheme::Shadcn => (0x18181B, 0xFAFAFA),
            DesignScheme::Cupertino => (0x0066D6, 0x0A84FF),
            DesignScheme::Material => (0x6750A4, 0xD0BCFF),
            DesignScheme::Fluent => (0x0067C0, 0x60CDFF),
            DesignScheme::AntDesign => (0x1266E3, 0x3C89E8),
            DesignScheme::Bootstrap => (0x0B5ED7, 0x3D8BFD),
            DesignScheme::DaisyUi => (0x570DF8, 0xA78BFA),
            DesignScheme::Geist => (0x000000, 0xFFFFFF),
            DesignScheme::HeroUi => (0x0063D8, 0x338EF7),
            DesignScheme::Linear => (0x4F5BC4, 0x828FFF),
            DesignScheme::Mantine => (0x1971C2, 0x339AF0),
            DesignScheme::Monochrome => (0x111111, 0xF5F5F5),
            DesignScheme::Notion => (0x2F3437, 0xE8E8E8),
            DesignScheme::Park => (0x334155, 0xE2E8F0),
            DesignScheme::Radix => (0x3E63DD, 0x6E8BFF),
            DesignScheme::Stripe => (0x554CE8, 0x8A84FF),
            DesignScheme::Supabase => (0x047857, 0x3ECF8E),
            DesignScheme::Custom(_) => (0x18181B, 0xFAFAFA),
        };
        let is_dark: bool = matches!(mode, ThemeMode::Dark);
        let primary_hex: u32 = if is_dark {
            accent_dark_hex
        } else {
            accent_light_hex
        };
        let primary: Color = Color::hex(primary_hex);
        let primary_foreground: Color = if contrast_ratio_hex(0xFFFFFF, primary_hex)
            >= contrast_ratio_hex(0x09090B, primary_hex)
        {
            Color::hex(0xFFFFFF)
        } else {
            Color::hex(0x09090B)
        };
        let (
            light_bg,
            light_card,
            light_muted,
            light_border,
            dark_bg,
            dark_card,
            dark_muted,
            dark_border,
        ): (Color, Color, Color, Color, Color, Color, Color, Color) = match scheme {
            DesignScheme::Shadcn => (
                Color::hex(0xFAFAFA),
                Color::hex(0xFFFFFF),
                Color::hex(0xF4F4F5),
                Color::hex(0xE4E4E7),
                Color::hex(0x09090B),
                Color::hex(0x111113),
                Color::hex(0x18181B),
                Color::hex(0x27272A),
            ),
            DesignScheme::Cupertino => (
                Color::hex(0xF2F2F7),
                Color::hex(0xFFFFFF),
                Color::hex(0xE5E5EA),
                Color::hex(0xD1D1D6),
                Color::hex(0x000000),
                Color::hex(0x1C1C1E),
                Color::hex(0x2C2C2E),
                Color::hex(0x38383A),
            ),
            DesignScheme::Material => (
                Color::hex(0xFEF7FF),
                Color::hex(0xFFFFFF),
                Color::hex(0xF3EDF7),
                Color::hex(0xCAC4D0),
                Color::hex(0x141218),
                Color::hex(0x1D1B20),
                Color::hex(0x2B2930),
                Color::hex(0x49454F),
            ),
            DesignScheme::Fluent => (
                Color::hex(0xF3F3F3),
                Color::hex(0xFFFFFF),
                Color::hex(0xEAEAEA),
                Color::hex(0xD9D9D9),
                Color::hex(0x202020),
                Color::hex(0x2B2B2B),
                Color::hex(0x323232),
                Color::hex(0x404040),
            ),
            DesignScheme::AntDesign => (
                Color::hex(0xF5F5F5),
                Color::hex(0xFFFFFF),
                Color::hex(0xF0F0F0),
                Color::hex(0xD9D9D9),
                Color::hex(0x0A0A0A),
                Color::hex(0x141414),
                Color::hex(0x1F1F1F),
                Color::hex(0x303030),
            ),
            DesignScheme::Bootstrap => (
                Color::hex(0xF8F9FA),
                Color::hex(0xFFFFFF),
                Color::hex(0xE9ECEF),
                Color::hex(0xDEE2E6),
                Color::hex(0x121417),
                Color::hex(0x1B1F23),
                Color::hex(0x252A30),
                Color::hex(0x343A40),
            ),
            DesignScheme::DaisyUi => (
                Color::hex(0xF7F7FA),
                Color::hex(0xFFFFFF),
                Color::hex(0xEEEDF5),
                Color::hex(0xDCD9E8),
                Color::hex(0x11131A),
                Color::hex(0x191D26),
                Color::hex(0x222736),
                Color::hex(0x32394D),
            ),
            DesignScheme::Geist => (
                Color::hex(0xFAFAFA),
                Color::hex(0xFFFFFF),
                Color::hex(0xF2F2F2),
                Color::hex(0xEAEAEA),
                Color::hex(0x000000),
                Color::hex(0x0A0A0A),
                Color::hex(0x171717),
                Color::hex(0x262626),
            ),
            DesignScheme::HeroUi => (
                Color::hex(0xF8FAFC),
                Color::hex(0xFFFFFF),
                Color::hex(0xF1F5F9),
                Color::hex(0xE2E8F0),
                Color::hex(0x070B14),
                Color::hex(0x0F172A),
                Color::hex(0x1E293B),
                Color::hex(0x334155),
            ),
            DesignScheme::Linear => (
                Color::hex(0xF7F8FA),
                Color::hex(0xFFFFFF),
                Color::hex(0xEEF0F4),
                Color::hex(0xDFE3EA),
                Color::hex(0x0B0C10),
                Color::hex(0x13151C),
                Color::hex(0x1C1F29),
                Color::hex(0x2A2E3D),
            ),
            DesignScheme::Mantine => (
                Color::hex(0xF8F9FA),
                Color::hex(0xFFFFFF),
                Color::hex(0xF1F3F5),
                Color::hex(0xDEE2E6),
                Color::hex(0x141517),
                Color::hex(0x1A1B1E),
                Color::hex(0x25262B),
                Color::hex(0x373A40),
            ),
            DesignScheme::Monochrome => (
                Color::hex(0xF7F7F7),
                Color::hex(0xFFFFFF),
                Color::hex(0xEDEDED),
                Color::hex(0xD4D4D4),
                Color::hex(0x0A0A0A),
                Color::hex(0x141414),
                Color::hex(0x1F1F1F),
                Color::hex(0x333333),
            ),
            DesignScheme::Notion => (
                Color::hex(0xFBFBF9),
                Color::hex(0xFFFFFF),
                Color::hex(0xF1F1EE),
                Color::hex(0xE3E2DF),
                Color::hex(0x191919),
                Color::hex(0x202020),
                Color::hex(0x2A2A2A),
                Color::hex(0x373737),
            ),
            DesignScheme::Park => (
                Color::hex(0xF8FAFC),
                Color::hex(0xFFFFFF),
                Color::hex(0xF1F5F9),
                Color::hex(0xCBD5E1),
                Color::hex(0x0B1120),
                Color::hex(0x111827),
                Color::hex(0x1E293B),
                Color::hex(0x334155),
            ),
            DesignScheme::Radix => (
                Color::hex(0xF9FAFB),
                Color::hex(0xFFFFFF),
                Color::hex(0xF0F2F7),
                Color::hex(0xDCE1EB),
                Color::hex(0x111113),
                Color::hex(0x18191B),
                Color::hex(0x212225),
                Color::hex(0x303238),
            ),
            DesignScheme::Stripe => (
                Color::hex(0xF6F9FC),
                Color::hex(0xFFFFFF),
                Color::hex(0xEBF1F6),
                Color::hex(0xD8E2EC),
                Color::hex(0x0A1628),
                Color::hex(0x10213A),
                Color::hex(0x172D4D),
                Color::hex(0x254066),
            ),
            DesignScheme::Supabase => (
                Color::hex(0xF8FAFC),
                Color::hex(0xFFFFFF),
                Color::hex(0xF1F5F4),
                Color::hex(0xDDE5E2),
                Color::hex(0x121212),
                Color::hex(0x1C1C1C),
                Color::hex(0x262626),
                Color::hex(0x333333),
            ),
            DesignScheme::Custom(_) => (
                Color::hex(0xFAFAFA),
                Color::hex(0xFFFFFF),
                Color::hex(0xF4F4F5),
                Color::hex(0xE4E4E7),
                Color::hex(0x09090B),
                Color::hex(0x111113),
                Color::hex(0x18181B),
                Color::hex(0x27272A),
            ),
        };
        if is_dark {
            ThemePalette {
                background: dark_bg,
                foreground: Color::hex(0xFAFAFA),
                card: dark_card,
                card_foreground: Color::hex(0xFAFAFA),
                primary,
                primary_foreground,
                secondary: dark_muted,
                secondary_foreground: Color::hex(0xFAFAFA),
                muted: dark_muted,
                muted_foreground: Color::hex(0xB4B4BD),
                accent: mix_rgb_const(dark_muted, dark_border, 176),
                destructive: Color::hex(0xDC2626),
                destructive_foreground: Color::hex(0xFAFAFA),
                success: Color::hex(0x22C55E),
                success_foreground: Color::hex(0x052E16),
                warning: Color::hex(0xF59E0B),
                warning_foreground: Color::hex(0x09090B),
                switch_track_off: Color::hex(0x3F3F46),
                switch_thumb: Color::hex(0xFAFAFA),
                media_surface: Color::hex(0x0B1120),
                border: dark_border,
                ring: {
                    let pr: [u8; 4] = primary.to_rgba_bytes();
                    Color::rgba(pr[0], pr[1], pr[2], 192)
                },
                overlay: Color::rgba(0, 0, 0, 184),
            }
        } else {
            ThemePalette {
                background: light_bg,
                foreground: Color::hex(0x09090B),
                card: light_card,
                card_foreground: Color::hex(0x09090B),
                primary,
                primary_foreground,
                secondary: light_muted,
                secondary_foreground: Color::hex(0x18181B),
                muted: light_muted,
                muted_foreground: Color::hex(0x52525B),
                accent: mix_rgb_const(light_muted, light_border, 152),
                destructive: Color::hex(0xDC2626),
                destructive_foreground: Color::hex(0xFFFFFF),
                success: Color::hex(0x15803D),
                success_foreground: Color::hex(0xFFFFFF),
                warning: Color::hex(0xD97706),
                warning_foreground: Color::hex(0x09090B),
                switch_track_off: Color::hex(0x8E8E93),
                switch_thumb: Color::hex(0xFFFFFF),
                media_surface: Color::hex(0x0F172A),
                border: light_border,
                ring: {
                    let pr: [u8; 4] = primary.to_rgba_bytes();
                    Color::rgba(pr[0], pr[1], pr[2], 204)
                },
                overlay: Color::rgba(0, 0, 0, 128),
            }
        }
    }

    /// Precomputes all 34 `(DesignScheme, ThemeMode)` semantic color palettes into a compile-time lookup table.
    ///
    /// # Returns
    ///
    /// - `[ThemePalette; 34]` - Compile-time palette LUT indexed by `(scheme_idx << 1) | dark_idx`.
    pub(crate) const fn build_palette_lut() -> [ThemePalette; 34] {
        let schemes: [DesignScheme; 17] = DesignScheme::all();
        let placeholder: ThemePalette = Self::build_palette(DesignScheme::Shadcn, ThemeMode::Light);
        let mut lut: [ThemePalette; 34] = [placeholder; 34];
        let mut idx: usize = 0;
        while idx < schemes.len() {
            let scheme: DesignScheme = schemes[idx];
            lut[idx << 1] = Self::build_palette(scheme, ThemeMode::Light);
            lut[(idx << 1) | 1] = Self::build_palette(scheme, ThemeMode::Dark);
            idx += 1;
        }
        lut
    }

    /// Builds one complete `ThemeTokens` entry from compile-time palette and geometry LUTs.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design language.
    /// - `ThemeMode` - Light or Dark appearance.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved token bundle.
    fn build_tokens(scheme: DesignScheme, mode: ThemeMode) -> Self {
        let scheme_idx: usize = Self::scheme_index(scheme);
        let dark_idx: usize = Self::mode_index(mode);
        let palette: ThemePalette = THEME_PALETTE_LUT[(scheme_idx << 1) | dark_idx];
        let [
            radius_sm,
            radius_md,
            radius_lg,
            radius_xl,
            control_sm,
            control_md,
            control_lg,
        ]: [f32; 7] = THEME_CANONICAL_GEOMETRY_METRICS;
        let zero_shadow: Shadow = Shadow::new(0.0, 0.0, 0.0, 0.0, Color::rgba(0, 0, 0, 0));
        let (shadow_xs, shadow_sm, shadow_md, shadow_lg): (Shadow, Shadow, Shadow, Shadow) =
            (zero_shadow, zero_shadow, zero_shadow, zero_shadow);
        let geometry: ThemeGeometry = ThemeGeometry {
            radius_sm,
            radius_md,
            radius_lg,
            radius_xl,
            border_width: 1.0,
            ring_width: 2.0,
            control_sm,
            control_md,
            control_lg,
            font_body: 14.0,
            font_heading: 16.0,
            font_title: 24.0,
            shadow_xs,
            shadow_sm,
            shadow_md,
            shadow_lg,
        };
        Self {
            scheme,
            mode,
            palette,
            geometry,
        }
    }

    /// Populates all 34 `(DesignScheme, ThemeMode)` complete `ThemeTokens` entries into the static lookup table.
    ///
    /// # Returns
    ///
    /// - `[Self; 34]` - Static tokens LUT indexed by `(scheme_idx << 1) | dark_idx`.
    pub(crate) fn build_tokens_lut() -> [Self; 34] {
        let schemes: [DesignScheme; 17] = DesignScheme::all();
        let placeholder: Self = Self::build_tokens(DesignScheme::Shadcn, ThemeMode::Light);
        let mut lut: [Self; 34] = [placeholder; 34];
        for (idx, scheme) in schemes.into_iter().enumerate() {
            lut[idx << 1] = Self::build_tokens(scheme, ThemeMode::Light);
            lut[(idx << 1) | 1] = Self::build_tokens(scheme, ThemeMode::Dark);
        }
        lut
    }

    /// Resolves a zero-copy `'static` reference to the `ThemeTokens` entry for `key` in O(1).
    ///
    /// # Arguments
    ///
    /// - `ThemeKey` - Compact 2-byte `(DesignScheme, ThemeMode)` lookup key.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Static reference into `THEME_TOKENS_LUT`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn resolve_static(key: ThemeKey) -> &'static Self {
        let lut: &'static [Self; 34] = THEME_TOKENS_LUT.get_or_init(Self::build_tokens_lut);
        let idx: usize = key.lut_index();
        if idx < lut.len() {
            &lut[idx]
        } else {
            &lut[Self::mode_index(key.get_mode())]
        }
    }

    /// Returns the compact theme key identifying this token bundle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `ThemeKey` - Compact `(scheme, mode)` key.
    #[inline(always)]
    #[must_use]
    pub fn key(&self) -> ThemeKey {
        ThemeKey::new(self.get_scheme(), self.get_mode())
    }

    /// Resolves complete `ThemeTokens` for any `(DesignScheme, ThemeMode)` pair including `DesignScheme::Custom(id)`.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design language.
    /// - `ThemeMode` - Light or Dark appearance.
    ///
    /// # Returns
    ///
    /// - `Self` - Compiled token bundle.
    #[inline(always)]
    #[must_use]
    pub fn resolve(scheme: DesignScheme, mode: ThemeMode) -> Self {
        if let DesignScheme::Custom(id) = scheme {
            if let Some(spec) = DesignScheme::custom_spec(id) {
                let (palette, geometry): (ThemePalette, ThemeGeometry) = match mode {
                    ThemeMode::Light => (spec.get_light_palette(), spec.get_light_geometry()),
                    ThemeMode::Dark => (spec.get_dark_palette(), spec.get_dark_geometry()),
                };
                return Self {
                    scheme,
                    mode,
                    palette,
                    geometry,
                };
            }
            let mut fallback: Self =
                *Self::resolve_static(ThemeKey::new(DesignScheme::Shadcn, mode));
            let _: &mut Self = fallback.set_scheme(scheme);
            return fallback;
        }
        *Self::resolve_static(ThemeKey::new(scheme, mode))
    }

    /// Builds a project-aligned `TouchSelectionToolbarTheme` from these `ThemeTokens`, matching `EuvContextMenu`, `EuvDropdown`, and `EuvPopover` surface, border, shadow, concentric radii, and spacing rules.
    ///
    /// # Returns
    ///
    /// - `TouchSelectionToolbarTheme` - Complete floating selection toolbar theme synchronized to `(scheme, mode)`.
    #[must_use]
    pub fn touch_selection_toolbar_theme(&self) -> TouchSelectionToolbarTheme {
        let palette: ThemePalette = self.get_palette();
        let geometry: ThemeGeometry = self.get_geometry();
        let outer_radius: f32 = geometry.get_radius_lg();
        let inner_radius: f32 = concentric_radius(outer_radius, CONTROL_INSET);
        let mut theme: TouchSelectionToolbarTheme = TouchSelectionToolbarTheme::default();
        let _: &mut TouchSelectionToolbarTheme = theme
            .set_background(palette.get_card())
            .set_foreground(palette.get_card_foreground())
            .set_border(palette.get_border())
            .set_divider(palette.get_border())
            .set_active_bg(palette.get_primary())
            .set_active_fg(palette.get_primary_foreground())
            .set_shadow(geometry.get_shadow_md())
            .set_accent(palette.get_primary())
            .set_handle_core(palette.get_primary_foreground())
            .set_outer_radius(outer_radius)
            .set_inner_radius(inner_radius)
            .set_border_width(geometry.get_border_width())
            .set_inset(CONTROL_INSET)
            .set_button_height(geometry.get_control_sm())
            .set_button_padding_x(SPACE_MD)
            .set_font_size(13.0)
            .set_gap(SPACE_MD)
            .set_margin(SPACE_SM);
        theme
    }

    /// Synchronizes this theme's floating touch-selection toolbar tokens into `scene`.
    ///
    /// # Arguments
    ///
    /// - `&SceneHandle` - Active application scene handle.
    pub fn sync_touch_selection_theme(&self, scene: &SceneHandle) {
        let toolbar_theme: TouchSelectionToolbarTheme = self.touch_selection_toolbar_theme();
        scene.mutate(move |tree: &mut SceneTree| {
            if tree.get_touch_selection_theme() == toolbar_theme {
                return;
            }
            let _: &mut SceneTree = tree.set_touch_selection_theme(toolbar_theme);
            tree.mark_dirty(tree.get_root(), DIRTY_PAINT);
        });
    }

    /// Returns a standard card surface `Style` honoring the active scheme and theme.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Style` - Compiled card box style.
    #[inline(always)]
    #[must_use]
    pub fn card_style(&self) -> Style {
        let theme_palette: ThemePalette = self.get_palette();
        let theme_geometry: ThemeGeometry = self.get_geometry();
        let mut style: Style = Style::default();
        style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_padding(Edges::all(SPACE_MD))
            .set_row_gap(SPACE_MD)
            .set_column_gap(SPACE_MD)
            .set_overflow(Overflow::Hidden);
        style
            .get_mut_paint()
            .set_background(Some(theme_palette.get_card()))
            .set_border(Border::new(
                theme_geometry.get_border_width(),
                theme_palette.get_border(),
            ))
            .set_radius(CornerRadius::all(theme_geometry.get_radius_lg()));
        style
            .get_mut_text()
            .set_color(theme_palette.get_card_foreground())
            .set_font_size(theme_geometry.get_font_body());
        style
    }
}

/// Contrast-safe foreground pairing helpers for `ThemePalette`.
impl ThemePalette {
    /// Returns a foreground guaranteed to reach `>= CONTRAST_MIN_TEXT` against `bg`, preferring palette text colors.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active palette.
    /// - `Color` - Effective (opaque) background color.
    ///
    /// # Returns
    ///
    /// - `Color` - Readable foreground color.
    #[must_use]
    pub fn readable_foreground_on(&self, bg: Color) -> Color {
        self.readable_foreground_with(self.get_foreground(), bg)
    }

    /// Returns `preferred` when it reaches `>= CONTRAST_MIN_TEXT` against `bg`, otherwise the most readable fallback.
    ///
    /// Fallback order: palette `foreground`, palette `background`, then pure black / white (one of which always
    /// exceeds `4.58:1` against any opaque color).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active palette.
    /// - `Color` - Preferred semantic foreground.
    /// - `Color` - Effective (opaque) background color.
    ///
    /// # Returns
    ///
    /// - `Color` - Readable foreground color.
    #[must_use]
    pub fn readable_foreground_with(&self, preferred: Color, bg: Color) -> Color {
        if contrast_ratio(preferred, bg) >= CONTRAST_MIN_TEXT {
            return preferred;
        }
        let candidates: [Color; 2] = [self.get_foreground(), self.get_background()];
        if let Some(found) = candidates
            .into_iter()
            .find(|&candidate: &Color| contrast_ratio(candidate, bg) >= CONTRAST_MIN_TEXT)
        {
            return found;
        }
        if contrast_ratio(COLOR_WHITE, bg) >= contrast_ratio(COLOR_BLACK, bg) {
            COLOR_WHITE
        } else {
            COLOR_BLACK
        }
    }

    /// Resolves a muted secondary foreground color meeting `CONTRAST_MIN_TEXT` against `bg` while staying visually distinct from full `foreground`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active palette.
    /// - `Color` - Effective opaque background color.
    ///
    /// # Returns
    ///
    /// - `Color` - Contrast-safe muted foreground color.
    #[must_use]
    fn readable_muted_foreground(&self, bg: Color) -> Color {
        let base_muted: Color = self.get_muted_foreground();
        let full_fg: Color = self.get_foreground();
        for step in [0_u8, 40_u8, 84_u8, 128_u8, 176_u8] {
            let candidate: Color = if step == 0 {
                base_muted
            } else {
                mix_rgb_const(base_muted, full_fg, step)
            };
            if contrast_ratio(candidate, bg) >= CONTRAST_MIN_TEXT {
                return candidate;
            }
        }
        self.readable_foreground_with(base_muted, bg)
    }

    /// Resolves paired `(bg, fg, border)` colors for `role` with a guaranteed-readable foreground.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active palette.
    /// - `SurfaceRole` - Semantic surface role.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Contrast-safe surface color triple.
    #[must_use]
    pub fn surface(&self, role: SurfaceRole) -> SurfaceColors {
        let (bg, preferred, border): (Color, Color, Color) = match role {
            SurfaceRole::Background => (
                self.get_background(),
                self.get_foreground(),
                self.get_border(),
            ),
            SurfaceRole::Card => (
                self.get_card(),
                self.get_card_foreground(),
                self.get_border(),
            ),
            SurfaceRole::Primary => (
                self.get_primary(),
                self.get_primary_foreground(),
                self.get_primary(),
            ),
            SurfaceRole::Secondary => (
                self.get_secondary(),
                self.get_secondary_foreground(),
                self.get_border(),
            ),
            SurfaceRole::Muted => (self.get_muted(), self.get_foreground(), self.get_border()),
            SurfaceRole::Accent => (self.get_accent(), self.get_foreground(), self.get_border()),
            SurfaceRole::Destructive => (
                self.get_destructive(),
                self.get_destructive_foreground(),
                self.get_destructive(),
            ),
            SurfaceRole::Success => (
                self.get_success(),
                self.get_success_foreground(),
                self.get_success(),
            ),
            SurfaceRole::Warning => (
                self.get_warning(),
                self.get_warning_foreground(),
                self.get_warning(),
            ),
            SurfaceRole::Custom(colors) => return colors,
        };
        let opaque_bg: Color = if bg.get_alpha() == 255 {
            bg
        } else {
            blend_over(bg, self.get_background())
        };
        SurfaceColors::new(
            bg,
            self.readable_foreground_with(preferred, opaque_bg),
            border,
        )
    }

    /// Computes a visibly distinct solid hover or pressed fill from `idle_bg` that preserves `>= CONTRAST_MIN_TEXT` against `fixed_fg`.
    ///
    /// Prefers shifting luminance away from `fixed_fg` so colored primary and destructive buttons deepen or brighten
    /// without reducing text contrast; falls back to shifting toward `fixed_fg` only on near-black or near-white fills
    /// where moving away would produce an imperceptible change.
    ///
    /// # Arguments
    ///
    /// - `Color` - Resting opaque fill color.
    /// - `Color` - Strictly invariant foreground text color.
    /// - `u8` - Target blend opacity (`0..=255`).
    ///
    /// # Returns
    ///
    /// - `Color` - Contrast-safe hover or pressed fill color.
    #[must_use]
    fn solid_interaction_bg(idle_bg: Color, fixed_fg: Color, alpha: u8) -> Color {
        let away_pole: Color = if relative_luminance(fixed_fg) >= relative_luminance(idle_bg) {
            COLOR_BLACK
        } else {
            COLOR_WHITE
        };
        let away_bg: Color = blend_over(away_pole.with_alpha(alpha), idle_bg);
        let idle_bytes: [u8; 4] = idle_bg.to_rgba_bytes();
        let away_bytes: [u8; 4] = away_bg.to_rgba_bytes();
        let max_channel_delta: u8 = idle_bytes[0]
            .abs_diff(away_bytes[0])
            .max(idle_bytes[1].abs_diff(away_bytes[1]))
            .max(idle_bytes[2].abs_diff(away_bytes[2]));
        if max_channel_delta >= 8 && contrast_ratio(fixed_fg, away_bg) >= CONTRAST_MIN_TEXT {
            return away_bg;
        }
        for step_alpha in [
            alpha,
            (alpha as u16 * 3 / 4) as u8,
            alpha / 2,
            (alpha / 4).max(12),
        ] {
            let toward_bg: Color = blend_over(fixed_fg.with_alpha(step_alpha), idle_bg);
            if toward_bg != idle_bg && contrast_ratio(fixed_fg, toward_bg) >= CONTRAST_MIN_TEXT {
                return toward_bg;
            }
        }
        if contrast_ratio(fixed_fg, away_bg) >= CONTRAST_MIN_TEXT {
            away_bg
        } else {
            idle_bg
        }
    }

    /// Computes a hover or pressed background tint for neutral, ghost, link, segmented, navigation, and option surfaces without mutating `fixed_fg`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active theme palette.
    /// - `Color` - Resting surface background (`COLOR_TRANSPARENT` when unfilled at rest).
    /// - `Color` - Opaque parent backdrop color used for contrast compositing.
    /// - `Color` - Strictly invariant resting foreground color.
    /// - `bool` - Whether the control is actively pressed rather than hovered.
    ///
    /// # Returns
    ///
    /// - `Color` - Contrast-safe hover or pressed background fill.
    #[must_use]
    fn surface_interaction_bg(
        &self,
        idle_bg: Color,
        parent_bg: Color,
        fixed_fg: Color,
        pressed: bool,
    ) -> Color {
        let accent_bg: Color = self.get_accent();
        let effective_idle: Color = blend_over(idle_bg, parent_bg);
        let hover_bg: Color = if idle_bg != accent_bg
            && contrast_ratio(fixed_fg, blend_over(accent_bg, parent_bg)) >= CONTRAST_MIN_TEXT
        {
            accent_bg
        } else if idle_bg.get_alpha() == 0 {
            let mut chosen: Color = Self::solid_interaction_bg(effective_idle, fixed_fg, 18);
            for step_alpha in [184_u8, 140_u8, 104_u8, 72_u8, 44_u8] {
                let candidate: Color = accent_bg.with_alpha(step_alpha);
                let composited: Color = blend_over(candidate, parent_bg);
                if composited != effective_idle
                    && contrast_ratio(fixed_fg, composited) >= CONTRAST_MIN_TEXT
                {
                    chosen = candidate;
                    break;
                }
            }
            chosen
        } else {
            Self::solid_interaction_bg(effective_idle, fixed_fg, 20)
        };
        if !pressed {
            return hover_bg;
        }
        let effective_hover: Color = blend_over(hover_bg, parent_bg);
        Self::solid_interaction_bg(effective_hover, fixed_fg, 24)
    }

    /// Resolves unified contrast-safe `(bg, fg, border)` colors for any interactive component state across all 34 themes.
    ///
    /// Guarantees strict hover-invariant text and structural geometry in both Light and Dark modes:
    /// - Hovering or pressing NEVER mutates foreground text color (`fg`) or border color (`border`).
    /// - Only background fill transitions on hover/press, while guaranteeing `>= 4.5:1` WCAG AA contrast.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active theme palette.
    /// - `InteractionRole` - Semantic control interaction family.
    /// - `bool` - Whether the item is currently active / selected / toggled on.
    /// - `bool` - Whether the pointer is hovering the control.
    /// - `bool` - Whether the pointer is actively pressing the control.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors with `>= 4.5:1` contrast and hover-invariant `fg` & `border`.
    #[must_use]
    pub fn interaction_colors(
        &self,
        role: InteractionRole,
        active: bool,
        hovered: bool,
        pressed: bool,
    ) -> SurfaceColors {
        if let InteractionRole::Custom(colors) = role {
            return colors.resolve(active, hovered, pressed);
        }
        let idle_surface: SurfaceColors = match role {
            InteractionRole::SolidPrimary => self.surface(SurfaceRole::Primary),
            InteractionRole::SolidDestructive => self.surface(SurfaceRole::Destructive),
            InteractionRole::SecondarySurface => {
                if active {
                    let accent_surface: SurfaceColors = self.surface(SurfaceRole::Accent);
                    SurfaceColors::new(
                        accent_surface.get_bg(),
                        accent_surface.get_fg(),
                        self.get_border(),
                    )
                } else {
                    self.surface(SurfaceRole::Secondary)
                }
            }
            InteractionRole::OutlineSurface => {
                let card_surface: SurfaceColors = self.surface(SurfaceRole::Card);
                if active {
                    let accent_surface: SurfaceColors = self.surface(SurfaceRole::Accent);
                    SurfaceColors::new(
                        accent_surface.get_bg(),
                        accent_surface.get_fg(),
                        card_surface.get_border(),
                    )
                } else {
                    card_surface
                }
            }
            InteractionRole::GhostSurface => {
                if active {
                    let accent_surface: SurfaceColors = self.surface(SurfaceRole::Accent);
                    SurfaceColors::new(
                        accent_surface.get_bg(),
                        accent_surface.get_fg(),
                        COLOR_TRANSPARENT,
                    )
                } else {
                    let base_surface: SurfaceColors = self.surface(SurfaceRole::Background);
                    SurfaceColors::new(COLOR_TRANSPARENT, base_surface.get_fg(), COLOR_TRANSPARENT)
                }
            }
            InteractionRole::LinkSurface => {
                let accent_surface: SurfaceColors = self.surface(SurfaceRole::Accent);
                if active {
                    let fg_color: Color =
                        self.readable_foreground_with(self.get_primary(), accent_surface.get_bg());
                    SurfaceColors::new(accent_surface.get_bg(), fg_color, COLOR_TRANSPARENT)
                } else {
                    let fg_color: Color =
                        self.readable_foreground_with(self.get_primary(), self.get_background());
                    SurfaceColors::new(COLOR_TRANSPARENT, fg_color, COLOR_TRANSPARENT)
                }
            }
            InteractionRole::SegmentedPill => {
                if active {
                    let card_surface: SurfaceColors = self.surface(SurfaceRole::Card);
                    if relative_luminance(card_surface.get_bg())
                        < relative_luminance(self.get_muted())
                    {
                        let pill_bg: Color =
                            mix_rgb_const(self.get_border(), self.get_foreground(), 18);
                        let pill_border: Color =
                            mix_rgb_const(self.get_border(), self.get_foreground(), 42);
                        let pill_fg: Color =
                            self.readable_foreground_with(self.get_foreground(), pill_bg);
                        SurfaceColors::new(pill_bg, pill_fg, pill_border)
                    } else {
                        card_surface
                    }
                } else {
                    let muted_bg: Color = self.surface(SurfaceRole::Muted).get_bg();
                    let idle_fg: Color = self.readable_muted_foreground(muted_bg);
                    SurfaceColors::new(COLOR_TRANSPARENT, idle_fg, COLOR_TRANSPARENT)
                }
            }
            InteractionRole::NavItem => {
                if active {
                    let row_bg: Color = self.get_primary().with_alpha(24);
                    let opaque_bg: Color = blend_over(row_bg, self.get_card());
                    let fg_color: Color =
                        self.readable_foreground_with(self.get_foreground(), opaque_bg);
                    SurfaceColors::new(row_bg, fg_color, self.get_primary())
                } else {
                    let card_bg: Color = self.surface(SurfaceRole::Card).get_bg();
                    let idle_fg: Color = self.readable_muted_foreground(card_bg);
                    SurfaceColors::new(COLOR_TRANSPARENT, idle_fg, COLOR_TRANSPARENT)
                }
            }
            InteractionRole::OptionItem => {
                if active {
                    self.surface(SurfaceRole::Primary)
                } else {
                    let card_surface: SurfaceColors = self.surface(SurfaceRole::Card);
                    SurfaceColors::new(COLOR_TRANSPARENT, card_surface.get_fg(), COLOR_TRANSPARENT)
                }
            }
            InteractionRole::Custom(colors) => return colors.resolve(active, hovered, pressed),
        };
        if !hovered && !pressed {
            return idle_surface;
        }
        let fixed_fg: Color = idle_surface.get_fg();
        let fixed_border: Color = idle_surface.get_border();
        let next_bg: Color = match role {
            InteractionRole::SolidPrimary | InteractionRole::SolidDestructive => {
                let alpha: u8 = if pressed { 52 } else { 26 };
                Self::solid_interaction_bg(idle_surface.get_bg(), fixed_fg, alpha)
            }
            InteractionRole::OptionItem if active => {
                let alpha: u8 = if pressed { 44 } else { 22 };
                Self::solid_interaction_bg(idle_surface.get_bg(), fixed_fg, alpha)
            }
            InteractionRole::NavItem if active => {
                let tint_alpha: u8 = if pressed { 44 } else { 34 };
                let candidate_bg: Color = self.get_primary().with_alpha(tint_alpha);
                let composited_bg: Color = blend_over(candidate_bg, self.get_card());
                if contrast_ratio(fixed_fg, composited_bg) >= CONTRAST_MIN_TEXT {
                    candidate_bg
                } else {
                    idle_surface.get_bg()
                }
            }
            InteractionRole::SegmentedPill if active => {
                if pressed {
                    Self::solid_interaction_bg(idle_surface.get_bg(), fixed_fg, 18)
                } else {
                    idle_surface.get_bg()
                }
            }
            InteractionRole::SegmentedPill => self.surface_interaction_bg(
                idle_surface.get_bg(),
                self.get_muted(),
                fixed_fg,
                pressed,
            ),
            InteractionRole::NavItem | InteractionRole::OptionItem => self.surface_interaction_bg(
                idle_surface.get_bg(),
                self.get_card(),
                fixed_fg,
                pressed,
            ),
            InteractionRole::SecondarySurface
            | InteractionRole::OutlineSurface
            | InteractionRole::GhostSurface
            | InteractionRole::LinkSurface => self.surface_interaction_bg(
                idle_surface.get_bg(),
                self.get_background(),
                fixed_fg,
                pressed,
            ),
            InteractionRole::Custom(colors) => return colors.resolve(active, hovered, pressed),
        };
        SurfaceColors::new(next_bg, fixed_fg, fixed_border)
    }
}

/// Const constructors for `SurfaceColors`.
impl SurfaceColors {
    /// Constructs a `SurfaceColors` triple in `const` contexts from explicit background, foreground, and border colors.
    ///
    /// # Arguments
    ///
    /// - `Color` - Surface fill color.
    /// - `Color` - Foreground text / icon color.
    /// - `Color` - Border stroke color.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed `SurfaceColors` triple.
    #[must_use]
    pub const fn from_colors(bg: Color, fg: Color, border: Color) -> Self {
        Self { bg, fg, border }
    }
}

/// Constructors and state resolution helpers for `CustomInteractionColors`.
impl CustomInteractionColors {
    /// Creates a `CustomInteractionColors` table applying the same `SurfaceColors` to all 6 states.
    ///
    /// # Arguments
    ///
    /// - `SurfaceColors` - Uniform surface color triple applied to idle, hover, pressed, and active states.
    ///
    /// # Returns
    ///
    /// - `Self` - Uniform 6-state interaction color table.
    #[must_use]
    pub const fn uniform(surface: SurfaceColors) -> Self {
        Self {
            idle: surface,
            hover: surface,
            pressed: surface,
            active_idle: surface,
            active_hover: surface,
            active_pressed: surface,
        }
    }

    /// Creates a `CustomInteractionColors` table from idle, hover, pressed, and active surface colors.
    ///
    /// # Arguments
    ///
    /// - `SurfaceColors` - Resting inactive surface colors.
    /// - `SurfaceColors` - Hovered inactive surface colors.
    /// - `SurfaceColors` - Pressed inactive surface colors.
    /// - `SurfaceColors` - Active / selected surface colors applied across active states.
    ///
    /// # Returns
    ///
    /// - `Self` - Complete 6-state interaction color table.
    #[must_use]
    pub const fn from_states(
        idle: SurfaceColors,
        hover: SurfaceColors,
        pressed: SurfaceColors,
        active: SurfaceColors,
    ) -> Self {
        Self {
            idle,
            hover,
            pressed,
            active_idle: active,
            active_hover: active,
            active_pressed: active,
        }
    }

    /// Resolves the exact `SurfaceColors` matching the `(active, hovered, pressed)` interaction state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Custom 6-state interaction color table.
    /// - `bool` - Whether the control is active / selected.
    /// - `bool` - Whether the pointer is hovering the control.
    /// - `bool` - Whether the pointer is pressing the control.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Exact state-matched surface colors.
    #[must_use]
    pub const fn resolve(&self, active: bool, hovered: bool, pressed: bool) -> SurfaceColors {
        let Self {
            idle,
            hover,
            pressed: pressed_surface,
            active_idle,
            active_hover,
            active_pressed,
        } = *self;
        match (active, pressed, hovered) {
            (true, true, _) => active_pressed,
            (true, false, true) => active_hover,
            (true, false, false) => active_idle,
            (false, true, _) => pressed_surface,
            (false, false, true) => hover,
            (false, false, false) => idle,
        }
    }
}

/// Canonical identifiers, display labels, cycling, and OS resolution helpers for `ThemeModePreference`.
impl ThemeModePreference {
    /// Returns all three appearance mode preferences in canonical order (`System`, `Light`, `Dark`).
    ///
    /// # Returns
    ///
    /// - `[Self; 3]` - Complete ordered preference array.
    #[must_use]
    pub const fn all() -> [Self; 3] {
        [Self::System, Self::Light, Self::Dark]
    }

    /// Returns the canonical lowercase persistence identifier for this mode preference.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mode preference variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"system"`, `"light"`, or `"dark"`.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::System => THEME_MODE_PREF_SYSTEM,
            Self::Light => THEME_MODE_PREF_LIGHT,
            Self::Dark => THEME_MODE_PREF_DARK,
        }
    }

    /// Returns the concise human-readable label for mode switchers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mode preference variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"System"`, `"Light"`, or `"Dark"`.
    #[must_use]
    pub const fn display_label(&self) -> &'static str {
        match *self {
            Self::System => THEME_MODE_LABEL_SYSTEM,
            Self::Light => THEME_MODE_LABEL_LIGHT,
            Self::Dark => THEME_MODE_LABEL_DARK,
        }
    }

    /// Parses a persisted mode preference string (case-insensitive, whitespace-trimmed).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw serialized preference string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed mode preference when recognized; `None` otherwise.
    #[must_use]
    pub fn from_str_id(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            THEME_MODE_PREF_SYSTEM => Some(Self::System),
            THEME_MODE_PREF_LIGHT => Some(Self::Light),
            THEME_MODE_PREF_DARK => Some(Self::Dark),
            _ => None,
        }
    }

    /// Resolves this preference into a concrete `ThemeMode` given the host OS dark-mode flag.
    ///
    /// # Arguments
    ///
    /// - `Self` - Active mode preference.
    /// - `bool` - Whether the host OS currently prefers Dark appearance.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Effective `ThemeMode::Light` or `ThemeMode::Dark`.
    #[must_use]
    pub const fn resolve(self, system_prefers_dark: bool) -> ThemeMode {
        match self {
            Self::System if system_prefers_dark => ThemeMode::Dark,
            Self::System | Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
        }
    }

    /// Advances to the next mode preference in `System -> Light -> Dark -> System` order.
    ///
    /// # Arguments
    ///
    /// - `Self` - Current mode preference.
    ///
    /// # Returns
    ///
    /// - `Self` - Next mode preference in the cycle.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }
}

/// Default persisted preference baseline (`Shadcn`, `ThemeModePreference::System`).
impl Default for UiPersistedPrefs {
    /// Returns the default versioned preference state (`Shadcn` + `System` appearance).
    ///
    /// # Returns
    ///
    /// - `Self` - Default preference payload.
    fn default() -> Self {
        Self {
            version: UI_PREFS_FORMAT_VERSION,
            scheme: DesignScheme::Shadcn,
            mode_preference: ThemeModePreference::System,
            locale: String::new(),
            sidebar_collapsed: false,
            compact_density: false,
        }
    }
}

/// Deterministic versioned serialization and `Context` storage helpers for `UiPersistedPrefs`.
impl UiPersistedPrefs {
    /// Encodes this preference payload into a compact, zero-dependency, line-delimited versioned string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Preference payload reference.
    ///
    /// # Returns
    ///
    /// - `String` - Deterministic UTF-8 serialization safe for all platform KV stores.
    #[must_use]
    pub fn encode(&self) -> String {
        let clean_locale: String = self
            .get_locale()
            .chars()
            .filter(|ch: &char| *ch != '\n' && *ch != '\r')
            .collect();
        let sb_flag: u8 = u8::from(self.get_sidebar_collapsed());
        let cd_flag: u8 = u8::from(self.get_compact_density());
        format!(
            "{}={}\n{}={}\n{}={}\n{}={}\n{}={}\n{}={}",
            UI_PREFS_KEY_VERSION,
            UI_PREFS_FORMAT_VERSION,
            UI_PREFS_KEY_SCHEME,
            self.get_scheme().persisted_id(),
            UI_PREFS_KEY_MODE,
            self.get_mode_preference().as_str(),
            UI_PREFS_KEY_LOCALE,
            clean_locale,
            UI_PREFS_KEY_SIDEBAR_COLLAPSED,
            sb_flag,
            UI_PREFS_KEY_COMPACT_DENSITY,
            cd_flag,
        )
    }

    /// Decodes a persisted payload produced by `UiPersistedPrefs::encode`, tolerating unknown future keys and rejecting corrupt input.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw UTF-8 string read from platform KV storage.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed preferences when valid; `None` when empty or malformed.
    #[must_use]
    pub fn decode(raw: &str) -> Option<Self> {
        let mut prefs: Self = Self::default();
        let mut saw_known_field: bool = false;
        for line in raw.lines() {
            let trimmed: &str = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (key, val): (&str, &str) = trimmed.split_once('=')?;
            let key_clean: &str = key.trim();
            let val_clean: &str = val.trim();
            match key_clean {
                UI_PREFS_KEY_VERSION => {
                    let parsed_v: u32 = val_clean.parse::<u32>().ok()?;
                    if parsed_v == 0 {
                        return None;
                    }
                    let _: &mut Self = prefs.set_version(parsed_v);
                    saw_known_field = true;
                }
                UI_PREFS_KEY_SCHEME => {
                    let scheme: DesignScheme = DesignScheme::from_str_id(val_clean)?;
                    let _: &mut Self = prefs.set_scheme(scheme);
                    saw_known_field = true;
                }
                UI_PREFS_KEY_MODE => {
                    let mode_pref: ThemeModePreference =
                        ThemeModePreference::from_str_id(val_clean)?;
                    let _: &mut Self = prefs.set_mode_preference(mode_pref);
                    saw_known_field = true;
                }
                UI_PREFS_KEY_LOCALE => {
                    let _: &mut Self = prefs.set_locale(val_clean.to_string());
                    saw_known_field = true;
                }
                UI_PREFS_KEY_SIDEBAR_COLLAPSED => {
                    let flag: bool = val_clean == UI_PREFS_BOOL_ONE
                        || val_clean.eq_ignore_ascii_case(UI_PREFS_BOOL_TRUE);
                    let _: &mut Self = prefs.set_sidebar_collapsed(flag);
                    saw_known_field = true;
                }
                UI_PREFS_KEY_COMPACT_DENSITY => {
                    let flag: bool = val_clean == UI_PREFS_BOOL_ONE
                        || val_clean.eq_ignore_ascii_case(UI_PREFS_BOOL_TRUE);
                    let _: &mut Self = prefs.set_compact_density(flag);
                    saw_known_field = true;
                }
                _ => {}
            }
        }
        if saw_known_field { Some(prefs) } else { None }
    }

    /// Loads persisted preferences from `ctx` under `storage_key`, returning `None` when absent or corrupt.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active framework mounting context.
    /// - `&str` - Persistent KV storage key.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded preferences when stored and valid.
    #[must_use]
    pub fn load_from_context(ctx: &Context, storage_key: &str) -> Option<Self> {
        let raw: String = ctx.storage_get(storage_key)?;
        Self::decode(&raw)
    }

    /// Persists this preference payload into `ctx` under `storage_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Preference payload reference.
    /// - `&Context` - Active framework mounting context.
    /// - `&str` - Persistent KV storage key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the backend persisted the payload successfully.
    pub fn save_to_context(&self, ctx: &Context, storage_key: &str) -> bool {
        let encoded: String = self.encode();
        ctx.storage_set(storage_key, &encoded)
    }
}

/// Static associated API wrappers on `ThemeTokens`.
impl ThemeTokens {
    /// Computes the concentric inner corner radius for a child inset `inset` px inside a container of radius `outer`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Outer container corner radius in logical pixels.
    /// - `f32` - Uniform inset between the container edge and the child in logical pixels.
    ///
    /// # Returns
    ///
    /// - `f32` - Inner radius `(outer - inset).max(2.0)` (full pills stay full pills).
    #[must_use]
    pub fn concentric_radius(outer: f32, inset: f32) -> f32 {
        concentric_radius(outer, inset)
    }

    /// Computes the WCAG 2.1 contrast ratio between two opaque 24-bit RGB hex colors in `const` contexts.
    ///
    /// # Arguments
    ///
    /// - `u32` - First `0xRRGGBB` color.
    /// - `u32` - Second `0xRRGGBB` color.
    ///
    /// # Returns
    ///
    /// - `f32` - Contrast ratio in `[1.0, 21.0]`.
    #[must_use]
    pub const fn contrast_ratio_hex(lhs: u32, rhs: u32) -> f32 {
        contrast_ratio_hex(lhs, rhs)
    }

    /// Computes the WCAG 2.1 relative luminance of an opaque color (alpha ignored).
    ///
    /// # Arguments
    ///
    /// - `Color` - Source color.
    ///
    /// # Returns
    ///
    /// - `f32` - Relative luminance in `[0.0, 1.0]`.
    #[must_use]
    pub fn relative_luminance(color: Color) -> f32 {
        relative_luminance(color)
    }

    /// Composites a (possibly translucent) foreground color over an opaque background (source-over).
    ///
    /// # Arguments
    ///
    /// - `Color` - Foreground color with alpha.
    /// - `Color` - Background color (treated as opaque).
    ///
    /// # Returns
    ///
    /// - `Color` - Opaque composited color.
    #[must_use]
    pub fn blend_over(fg: Color, bg: Color) -> Color {
        blend_over(fg, bg)
    }

    /// Linearly mixes two opaque RGB colors in `const` contexts using an 8-bit weight `rhs_weight` in `0..=255`.
    ///
    /// # Arguments
    ///
    /// - `Color` - Base color (`weight = 255 - rhs_weight`).
    /// - `Color` - Target color (`weight = rhs_weight`).
    /// - `u8` - Interpolation factor toward `rhs` (`0` = `lhs`, `255` = `rhs`).
    ///
    /// # Returns
    ///
    /// - `Color` - Opaque interpolated color.
    #[must_use]
    pub const fn mix_rgb_const(lhs: Color, rhs: Color, rhs_weight: u8) -> Color {
        mix_rgb_const(lhs, rhs, rhs_weight)
    }

    /// Computes the WCAG 2.1 contrast ratio between two colors (`1.0` = identical, `21.0` = black on white).
    ///
    /// `fg` is alpha-composited over `bg` first, so translucent text is measured as it is actually perceived.
    ///
    /// # Arguments
    ///
    /// - `Color` - Foreground color.
    /// - `Color` - Background color.
    ///
    /// # Returns
    ///
    /// - `f32` - Contrast ratio in `[1.0, 21.0]`.
    #[must_use]
    pub fn contrast_ratio(fg: Color, bg: Color) -> f32 {
        contrast_ratio(fg, bg)
    }

    /// Returns the global reactive Reduced Motion signal shared by every `euv-ui` transition.
    ///
    /// Setting it to `true` collapses every unified motion duration to `MOTION_REDUCED_SECS`.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Shared reactive Reduced Motion toggle.
    #[must_use]
    pub fn use_reduced_motion() -> Signal<bool> {
        use_reduced_motion()
    }

    /// Returns whether global Reduced Motion is enabled without creating a reactive dependency.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while Reduced Motion is enabled.
    #[must_use]
    pub fn is_reduced_motion() -> bool {
        is_reduced_motion()
    }

    /// Enables or disables global Reduced Motion for every `euv-ui` transition.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to collapse all unified motion durations to `MOTION_REDUCED_SECS`.
    pub fn set_reduced_motion(enabled: bool) {
        set_reduced_motion(enabled)
    }

    /// Returns the global reactive High Contrast signal shared across `euv-ui`.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Shared reactive High Contrast toggle.
    #[must_use]
    pub fn use_high_contrast() -> Signal<bool> {
        use_high_contrast()
    }

    /// Returns whether global High Contrast mode is enabled without creating a reactive dependency.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while High Contrast mode is enabled.
    #[must_use]
    pub fn is_high_contrast() -> bool {
        is_high_contrast()
    }

    /// Enables or disables global High Contrast mode across `euv-ui`.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to enable High Contrast mode.
    pub fn set_high_contrast(enabled: bool) {
        set_high_contrast(enabled)
    }

    /// Synchronizes global `euv-ui` accessibility signals (`reduced_motion` and `high_contrast`) from host OS `A11yPreferences`.
    ///
    /// # Arguments
    ///
    /// - `&A11yPreferences` - Active host accessibility preferences snapshot.
    pub fn apply_a11y_preferences(prefs: &A11yPreferences) {
        set_reduced_motion(prefs.get_reduced_motion());
        set_high_contrast(prefs.get_high_contrast());
    }

    /// Resolves a unified motion duration against the global Reduced Motion preference.
    ///
    /// # Arguments
    ///
    /// - `f32` - Base duration in seconds (`MOTION_MICRO_SECS`, `MOTION_STANDARD_SECS`, or `MOTION_EMPHASIZED_SECS`).
    ///
    /// # Returns
    ///
    /// - `f32` - `MOTION_REDUCED_SECS` while Reduced Motion is enabled, otherwise `base_secs`.
    #[must_use]
    pub fn motion_duration(base_secs: f32) -> f32 {
        motion_duration(base_secs)
    }

    /// Builds the unified smooth theme surface re-tint transition (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`, zero overshoot).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target visible surface or card container node handle.
    ///
    /// # Returns
    ///
    /// - `NodeTransition` - Monotonic paint-only composite fade transition respecting Reduced Motion.
    #[must_use]
    pub fn surface_transition(node: NodeId) -> NodeTransition {
        theme_surface_transition(node)
    }

    /// Builds the unified smooth theme icon or swatch transition (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`, zero overshoot).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target visible icon canvas or color swatch dot node handle.
    ///
    /// # Returns
    ///
    /// - `NodeTransition` - Monotonic fade + micro-scale transition respecting Reduced Motion.
    #[must_use]
    pub fn icon_transition(node: NodeId) -> NodeTransition {
        theme_icon_transition(node)
    }

    /// Builds the unified smooth `EuvSegmented` active pill selection transition (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`, zero overshoot).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Newly active segment tab node handle.
    /// - `f32` - Directional horizontal starting offset in logical pixels clamped to `[-SEGMENTED_PILL_SLIDE_OFFSET_PX, SEGMENTED_PILL_SLIDE_OFFSET_PX]`.
    ///
    /// # Returns
    ///
    /// - `NodeTransition` - Monotonic directional glide + fade + micro-scale transition respecting Reduced Motion.
    #[must_use]
    pub fn segmented_pill_transition(node: NodeId, from_offset_x: f32) -> NodeTransition {
        segmented_pill_transition(node, from_offset_x)
    }

    /// Builds the unified smooth dropdown enter transition shared by theme palette selectors (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target dropdown menu panel node handle.
    ///
    /// # Returns
    ///
    /// - `NodeTransition` - Monotonic downward slide + fade + scale transition respecting Reduced Motion.
    #[must_use]
    pub fn dropdown_enter_transition(node: NodeId) -> NodeTransition {
        theme_dropdown_enter_transition(node)
    }

    /// Starts `theme_surface_transition(node)` on `tree` only when `node` is alive and currently visible.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Target surface container node handle.
    pub fn start_surface_transition(tree: &mut SceneTree, node: NodeId) {
        start_theme_surface_transition(tree, node)
    }

    /// Starts `theme_icon_transition(node)` on `tree` only when `node` is alive and currently visible.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Target icon canvas or swatch node handle.
    pub fn start_icon_transition(tree: &mut SceneTree, node: NodeId) {
        start_theme_icon_transition(tree, node)
    }

    /// Starts `theme_dropdown_enter_transition(node)` on `tree` only when `node` is alive and currently visible.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Target dropdown panel node handle.
    pub fn start_dropdown_enter_transition(tree: &mut SceneTree, node: NodeId) {
        start_theme_dropdown_enter_transition(tree, node)
    }

    /// Cancels any active theme transition on `node` and restores full opacity and identity transform.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Target node handle.
    pub fn cancel_transition(tree: &mut SceneTree, node: NodeId) {
        cancel_theme_transition(tree, node)
    }

    /// Adapts this `ThemeTokens` bundle to host `A11yPreferences` (WCAG AAA high-contrast borders/ink and proportional font scaling).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Base resolved theme tokens.
    /// - `&A11yPreferences` - Active OS or user accessibility preferences.
    ///
    /// # Returns
    ///
    /// - `Self` - Accessibility-adapted theme token bundle.
    #[must_use]
    pub fn with_a11y_preferences(&self, prefs: &A11yPreferences) -> Self {
        let clean: A11yPreferences = prefs.sanitized();
        let mut out: Self = *self;
        let mut geom: ThemeGeometry = out.get_geometry();
        let mut pal: ThemePalette = out.get_palette();
        let scale: f32 = clean.get_font_scale().clamp(0.8, 2.0);
        if (scale - 1.0).abs() > 0.001 {
            let next_body: f32 = (geom.get_font_body() * scale).clamp(11.0, 28.0);
            let next_heading: f32 = (geom.get_font_heading() * scale).clamp(13.0, 36.0);
            let next_title: f32 = (geom.get_font_title() * scale).clamp(16.0, 48.0);
            let _: &mut ThemeGeometry = geom
                .set_font_body(next_body)
                .set_font_heading(next_heading)
                .set_font_title(next_title);
        }
        if clean.get_high_contrast() {
            let next_bw: f32 = geom.get_border_width().max(1.5);
            let next_rw: f32 = geom.get_ring_width().max(2.5);
            let _: &mut ThemeGeometry = geom.set_border_width(next_bw).set_ring_width(next_rw);
            let aaa_fg: fn(Color, Color) -> Color = |preferred: Color, bg: Color| -> Color {
                if contrast_ratio(preferred, bg) >= CONTRAST_MIN_AAA {
                    preferred
                } else if contrast_ratio(COLOR_WHITE, bg) >= contrast_ratio(COLOR_BLACK, bg) {
                    COLOR_WHITE
                } else {
                    COLOR_BLACK
                }
            };
            let (ink, muted, border_col, ring_col): (Color, Color, Color, Color) =
                match out.get_mode() {
                    ThemeMode::Dark => (
                        COLOR_WHITE,
                        Color::rgb(224, 228, 236),
                        Color::rgb(176, 184, 198),
                        COLOR_WHITE,
                    ),
                    ThemeMode::Light => (
                        COLOR_BLACK,
                        Color::rgb(38, 42, 52),
                        Color::rgb(64, 70, 84),
                        COLOR_BLACK,
                    ),
                };
            let bg: Color = pal.get_background();
            let card_bg: Color = pal.get_card();
            let pri_fg: Color = aaa_fg(pal.get_primary_foreground(), pal.get_primary());
            let sec_fg: Color = aaa_fg(pal.get_secondary_foreground(), pal.get_secondary());
            let des_fg: Color = aaa_fg(pal.get_destructive_foreground(), pal.get_destructive());
            let suc_fg: Color = aaa_fg(pal.get_success_foreground(), pal.get_success());
            let wrn_fg: Color = aaa_fg(pal.get_warning_foreground(), pal.get_warning());
            let _: &mut ThemePalette = pal
                .set_foreground(aaa_fg(ink, bg))
                .set_card_foreground(aaa_fg(ink, card_bg))
                .set_muted_foreground(aaa_fg(muted, bg))
                .set_border(border_col)
                .set_ring(ring_col)
                .set_primary_foreground(pri_fg)
                .set_secondary_foreground(sec_fg)
                .set_destructive_foreground(des_fg)
                .set_success_foreground(suc_fg)
                .set_warning_foreground(wrn_fg);
        }
        let _: &mut Self = out.set_geometry(geom).set_palette(pal);
        out
    }
}
