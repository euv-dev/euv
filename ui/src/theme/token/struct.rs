use super::*;

/// Complete semantic color palette resolved for a `(DesignScheme, ThemeMode)` pair.
#[derive(Clone, Copy, Data, Debug, Eq, Hash, PartialEq)]
pub struct ThemePalette {
    /// Application canvas background color.
    #[get(type(copy))]
    pub(crate) background: Color,
    /// Primary foreground ink color.
    #[get(type(copy))]
    pub(crate) foreground: Color,
    /// Elevated card and panel surface color.
    #[get(type(copy))]
    pub(crate) card: Color,
    /// Card foreground ink color.
    #[get(type(copy))]
    pub(crate) card_foreground: Color,
    /// Brand primary interactive fill color.
    #[get(type(copy))]
    pub(crate) primary: Color,
    /// Foreground text color atop `primary`.
    #[get(type(copy))]
    pub(crate) primary_foreground: Color,
    /// Subtle secondary control fill color.
    #[get(type(copy))]
    pub(crate) secondary: Color,
    /// Foreground text color atop `secondary`.
    #[get(type(copy))]
    pub(crate) secondary_foreground: Color,
    /// Muted container background color.
    #[get(type(copy))]
    pub(crate) muted: Color,
    /// Muted label and helper text color.
    #[get(type(copy))]
    pub(crate) muted_foreground: Color,
    /// Accent hover/selection highlight color.
    #[get(type(copy))]
    pub(crate) accent: Color,
    /// Destructive action fill color.
    #[get(type(copy))]
    pub(crate) destructive: Color,
    /// Foreground text color atop `destructive`.
    #[get(type(copy))]
    pub(crate) destructive_foreground: Color,
    /// Positive / success semantic color.
    #[get(type(copy))]
    pub(crate) success: Color,
    /// Foreground text color atop `success`.
    #[get(type(copy))]
    pub(crate) success_foreground: Color,
    /// Warning semantic color.
    #[get(type(copy))]
    pub(crate) warning: Color,
    /// Foreground text color atop `warning`.
    #[get(type(copy))]
    pub(crate) warning_foreground: Color,
    /// Inactive toggle switch track color.
    #[get(type(copy))]
    pub(crate) switch_track_off: Color,
    /// Toggle switch thumb fill color when inactive.
    #[get(type(copy))]
    pub(crate) switch_thumb: Color,
    /// Dark cinema surface color used behind media, video, and canvas frames.
    #[get(type(copy))]
    pub(crate) media_surface: Color,
    /// Standard 1px structural hairline border color.
    #[get(type(copy))]
    pub(crate) border: Color,
    /// Keyboard focus ring outline color.
    #[get(type(copy))]
    pub(crate) ring: Color,
    /// Modal / drawer scrim backdrop overlay color.
    #[get(type(copy))]
    pub(crate) overlay: Color,
}

/// Geometry, radius, control height, shadow ramp, and typography scale owned by a design scheme.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct ThemeGeometry {
    /// Small corner radius (badges, kbd).
    #[get(type(copy))]
    pub(crate) radius_sm: f32,
    /// Medium corner radius (buttons, inputs).
    #[get(type(copy))]
    pub(crate) radius_md: f32,
    /// Large corner radius (cards, popovers).
    #[get(type(copy))]
    pub(crate) radius_lg: f32,
    /// Extra-large corner radius (modals, hero containers).
    #[get(type(copy))]
    pub(crate) radius_xl: f32,
    /// Default structural border width.
    #[get(type(copy))]
    pub(crate) border_width: f32,
    /// Focus ring stroke width.
    #[get(type(copy))]
    pub(crate) ring_width: f32,
    /// Small control height.
    #[get(type(copy))]
    pub(crate) control_sm: f32,
    /// Default control height.
    #[get(type(copy))]
    pub(crate) control_md: f32,
    /// Large control height.
    #[get(type(copy))]
    pub(crate) control_lg: f32,
    /// Body font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_body: f32,
    /// Section heading font size.
    #[get(type(copy))]
    pub(crate) font_heading: f32,
    /// Page title font size.
    #[get(type(copy))]
    pub(crate) font_title: f32,
    /// Subtle control elevation shadow (buttons, switches, active pills).
    #[get(type(copy))]
    pub(crate) shadow_xs: Shadow,
    /// Standard surface elevation shadow (cards, panels).
    #[get(type(copy))]
    pub(crate) shadow_sm: Shadow,
    /// Floating surface elevation shadow (popovers, dropdowns, tooltips, toasts).
    #[get(type(copy))]
    pub(crate) shadow_md: Shadow,
    /// High-elevation overlay shadow (modals, dialogs, drawers, hover cards).
    #[get(type(copy))]
    pub(crate) shadow_lg: Shadow,
}

/// Compact 2-byte theme identifier pairing a `DesignScheme` and `ThemeMode` for zero-copy static LUT lookup.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThemeKey {
    /// Active design scheme (`1` byte).
    #[get(type(copy))]
    pub(crate) scheme: DesignScheme,
    /// Active appearance mode (`1` byte).
    #[get(type(copy))]
    pub(crate) mode: ThemeMode,
}

/// Complete compiled cross-platform design token bundle passed across all UI components.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct ThemeTokens {
    /// Active design scheme.
    #[get(type(copy))]
    pub(crate) scheme: DesignScheme,
    /// Active appearance mode (`Light` / `Dark`).
    #[get(type(copy))]
    pub(crate) mode: ThemeMode,
    /// Resolved semantic color palette.
    #[get(type(copy))]
    pub(crate) palette: ThemePalette,
    /// Resolved control geometry and typography scale.
    #[get(type(copy))]
    pub(crate) geometry: ThemeGeometry,
}

/// Paired `(background, foreground, border)` colors resolved for one `SurfaceRole`.
///
/// Components that change a container background MUST take the paired foreground from the same `SurfaceColors`
/// so text can never become invisible against its surface.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct SurfaceColors {
    /// Surface fill color.
    #[get(type(copy))]
    pub(crate) bg: Color,
    /// Foreground color guaranteed to reach `>= 4.5:1` contrast against `bg`.
    #[get(type(copy))]
    pub(crate) fg: Color,
    /// Border color for the surface.
    #[get(type(copy))]
    pub(crate) border: Color,
}

/// Explicit 6-state interactive color specification for `InteractionRole::Custom` and `EuvButtonVariant::Custom`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct CustomInteractionColors {
    /// Resting inactive surface colors.
    #[get(type(copy))]
    pub(crate) idle: SurfaceColors,
    /// Hovered inactive surface colors.
    #[get(type(copy))]
    pub(crate) hover: SurfaceColors,
    /// Pressed inactive surface colors.
    #[get(type(copy))]
    pub(crate) pressed: SurfaceColors,
    /// Resting active / selected surface colors.
    #[get(type(copy))]
    pub(crate) active_idle: SurfaceColors,
    /// Hovered active / selected surface colors.
    #[get(type(copy))]
    pub(crate) active_hover: SurfaceColors,
    /// Pressed active / selected surface colors.
    #[get(type(copy))]
    pub(crate) active_pressed: SurfaceColors,
}

/// Versioned cross-platform persistent UI theme and workspace preference payload stored via `Context` KV storage.
#[derive(Clone, Data, Debug, Eq, PartialEq)]
pub struct UiPersistedPrefs {
    /// Serialization schema version (`1`).
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Persisted design language scheme.
    #[get(type(copy))]
    pub(crate) scheme: DesignScheme,
    /// Persisted Light, Dark, or Follow-System appearance preference.
    #[get(type(copy))]
    pub(crate) mode_preference: ThemeModePreference,
    /// Optional persisted locale code (empty when using app default).
    pub(crate) locale: String,
    /// Persisted sidebar collapsed state.
    #[get(type(copy))]
    pub(crate) sidebar_collapsed: bool,
    /// Persisted compact UI density flag.
    #[get(type(copy))]
    pub(crate) compact_density: bool,
}
