/// Visual mode of the unified icon-only `EuvFullscreenButton`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvFullscreenButtonMode {
    /// Outward diagonal expand arrows for entering fullscreen mode.
    #[default]
    Enter,
    /// Inward diagonal collapse arrows for exiting fullscreen mode.
    Exit,
}
