/// Viewport corner anchor preset for `EuvDevInspectorHud`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvInspectorCorner {
    /// Anchor HUD to the top-left viewport corner.
    TopLeft,
    /// Anchor HUD to the top-right viewport corner.
    #[default]
    TopRight,
    /// Anchor HUD to the bottom-left viewport corner.
    BottomLeft,
    /// Anchor HUD to the bottom-right viewport corner.
    BottomRight,
}
