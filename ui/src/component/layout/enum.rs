/// Two-mode responsive layout family driving `EuvAppShell` across Desktop / PC (`>= 960px`) and Mobile (`< 960px`) viewports.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EuvShellLayoutMode {
    /// Mobile and compact tablet layout (`viewport_width < 960px`): compact topbar, overlay slide drawer, and mobile-only bottom navigation bar.
    #[default]
    Mobile,
    /// Desktop / PC layout (`viewport_width >= 960px`): full-width topbar, permanently docked left sidebar, and zero bottom navigation bar.
    Desktop,
}
