use super::*;

/// Complete declarative page shell with stretched heading accent bar, optional eyebrow/badge, header actions, responsive padding, and section spacing.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvPageScaffold {
    /// Primary page title text.
    pub(crate) title: String,
    /// Optional muted subtitle text below the title.
    #[new(skip)]
    pub(crate) subtitle: String,
    /// Optional uppercase eyebrow category caption above the title.
    #[new(skip)]
    pub(crate) eyebrow: String,
    /// Optional badge label rendered beside the title.
    #[new(skip)]
    pub(crate) badge: String,
    /// Optional action nodes aligned to the header trailing slot.
    #[new(skip)]
    pub(crate) header_actions: Vec<NodeId>,
    /// Maximum container width in logical pixels (`<= 0.0` expands to 100% fluid width; defaults to `CONTENT_MAX_WIDTH`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) max_width: Option<f32>,
    /// Vertical gap between page sections in logical pixels (defaults to `SPACE_LG`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) gap: Option<f32>,
    /// Ordered body child nodes rendered below the page header.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root scaffold container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Titled elevated page section with stretched 4px accent bar, optional subtitle, trailing actions, and collapsible disclosure support.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSection {
    /// Section heading text.
    pub(crate) title: String,
    /// Optional muted section description below the heading.
    #[new(skip)]
    pub(crate) subtitle: String,
    /// Optional trailing action nodes aligned beside the section heading.
    #[new(skip)]
    pub(crate) trailing_actions: Vec<NodeId>,
    /// Enables interactive collapse/expand toggling when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) collapsible: bool,
    /// Optional controlled expanded state signal (defaults to expanded when omitted).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) open: Option<Signal<bool>>,
    /// Ordered child nodes rendered inside the section body.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the section container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Standardized responsive setting/control row pairing label metadata with an interactive control node and optional divider.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSettingRow {
    /// Setting title label.
    pub(crate) title: String,
    /// Optional muted helper description displayed beneath the title.
    #[new(skip)]
    pub(crate) description: String,
    /// Mounted interactive control node aligned to the trailing slot.
    #[get(type(copy))]
    pub(crate) control: NodeId,
    /// Renders a bottom hairline divider when `true` (defaults to `true`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) divider: Option<bool>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the setting row root (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Standardized 3D/game/canvas stage container with responsive framing, optional toolbar and telemetry bar, and Escape/portal fullscreen support.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvGameViewportFrame {
    /// Mounted live game, 3D, or canvas viewport node handle.
    #[get(type(copy))]
    pub(crate) viewport: NodeId,
    /// Preferred aspect ratio (`width / height`) guiding inline frame sizing.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = GAME_VIEWPORT_DEFAULT_ASPECT)]
    pub(crate) aspect_ratio: f32,
    /// Minimum inline stage height in logical pixels.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = GAME_VIEWPORT_DEFAULT_MIN_HEIGHT)]
    pub(crate) min_height: f32,
    /// Optional top toolbar node rendered above the stage canvas.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) toolbar: Option<NodeId>,
    /// Optional bottom telemetry strip node rendered beneath the stage canvas.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) telemetry_bar: Option<NodeId>,
    /// Optional controlled fullscreen signal synchronized with `EuvOverlayStack` and Escape dismissal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) fullscreen_sig: Option<Signal<bool>>,
    /// Optional accessible stage title displayed as fullscreen HUD caption and `a11y_label`.
    #[new(skip)]
    pub(crate) title: String,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the outer viewport frame card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
