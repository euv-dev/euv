use super::*;

pub(crate) const THEMES_TITLE: &str = "Design System";
pub(crate) const THEMES_SUBTITLE: &str =
    "17 color schemes x Light / Dark on one canonical geometry, type and spacing scale.";
pub(crate) const THEMES_CARD_TITLE: &str = "Scheme Selector";
pub(crate) const THEMES_CARD_SUB: &str =
    "Schemes only swap colors; radius, control height and spacing never change.";
pub(crate) const THEMES_PALETTE_TITLE: &str = "Semantic Palette";
pub(crate) const THEMES_PALETTE_SUB: &str =
    "Every surface is shown with its paired foreground so contrast is always readable.";
pub(crate) const THEMES_RADIUS_TITLE: &str = "Corner Radius Scale";
pub(crate) const THEMES_RADIUS_SUB: &str = "Shared by all 17 schemes: sm, md, lg, xl and pill.";
pub(crate) const THEMES_CONTROL_TITLE: &str = "Control Heights";
pub(crate) const THEMES_CONTROL_SUB: &str = "Small, medium and large interactive control lines.";
pub(crate) const THEMES_TYPE_TITLE: &str = "Typography Scale";
pub(crate) const THEMES_TYPE_SUB: &str = "Body, heading and title sizes resolved from tokens.";
pub(crate) const THEMES_SPACE_TITLE: &str = "Spacing Scale";
pub(crate) const THEMES_SPACE_SUB: &str = "Uniform rhythm used for every gap and padding.";
pub(crate) const THEMES_PREVIEW_TITLE: &str = "Live Preview";
pub(crate) const THEMES_PREVIEW_SUB: &str = "Components re-tint instantly with the active scheme.";
pub(crate) const THEMES_PREVIEW_INPUT: &str = "Search components...";
pub(crate) const THEMES_PREVIEW_SWITCH: &str = "Notifications";
pub(crate) const THEMES_PREVIEW_PRIMARY: &str = "Primary";
pub(crate) const THEMES_PREVIEW_SECONDARY: &str = "Secondary";
pub(crate) const THEMES_PREVIEW_OUTLINE: &str = "Outline";
pub(crate) const THEMES_BADGE_STABLE: &str = "Stable";
pub(crate) const THEMES_BADGE_BETA: &str = "Beta";
pub(crate) const THEMES_BADGE_NEW: &str = "New";
pub(crate) const THEMES_TYPE_SAMPLE: &str = "The quick brown fox";
pub(crate) const BTN_NEXT_SCHEME: &str = "Cycle Design Scheme";
pub(crate) const BTN_TOGGLE_MODE: &str = "Toggle Light / Dark";
pub(crate) const PREFIX_ACTIVE_SCHEME: &str = "Active Scheme: ";
pub(crate) const THEMES_ROLE_LABELS: [&str; 9] = [
    "Background",
    "Card",
    "Primary",
    "Secondary",
    "Muted",
    "Accent",
    "Destructive",
    "Success",
    "Warning",
];
pub(crate) const THEMES_RADIUS_LABELS: [&str; 5] = ["sm", "md", "lg", "xl", "pill"];
pub(crate) const THEMES_CONTROL_LABELS: [&str; 3] = ["control_sm", "control_md", "control_lg"];
pub(crate) const THEMES_TYPE_LABELS: [&str; 3] = ["Body", "Heading", "Title"];
pub(crate) const THEMES_SPACE_LABELS: [&str; 6] = ["XS", "SM", "MD", "LG", "XL", "2XL"];
pub(crate) const THEMES_SPACE_VALUES: [f32; 6] =
    [SPACE_XS, SPACE_SM, SPACE_MD, SPACE_LG, SPACE_XL, SPACE_2XL];
pub(crate) const THEMES_SWATCH_HEIGHT: f32 = 88.0;
pub(crate) const THEMES_RADIUS_TILE: f32 = 56.0;
pub(crate) const THEMES_PILL_RADIUS: f32 = 999.0;
