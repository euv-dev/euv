use super::*;

/// Native OS-consistent permission rationale card with status badge, native manifest key pill, and single-row Allow/Decline actions.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvPermissionPrompt {
    /// Target OS permission category being requested.
    #[get(type(copy))]
    pub(crate) permission: SystemPermission,
    /// User-facing privacy rationale explaining why this permission is requested.
    pub(crate) rationale: String,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional custom heading (defaults to a human-readable title derived from `permission`).
    #[new(skip)]
    pub(crate) title: String,
    /// Active platform whose native manifest/Info.plist key is displayed.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Current OS authorization status reflected in the semantic status badge.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) status: PermissionStatus,
    /// Primary confirmation button label (defaults to `"Allow"`).
    #[new(skip)]
    pub(crate) allow_label: String,
    /// Secondary decline button label (defaults to `"Not Now"`).
    #[new(skip)]
    pub(crate) deny_label: String,
    /// Optional style overrides merged onto the root prompt card.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional click handler invoked when the user clicks Allow.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_allow: Option<EventHandler>,
    /// Optional click handler invoked when the user clicks Not Now / Deny.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_deny: Option<EventHandler>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
