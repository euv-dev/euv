/// Semantic vector icon variants rendered inside the `EuvEChart` top-right toolbox and fullscreen header.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ChartToolboxIcon {
    /// Circular reset arrow restoring zoom, legend, and chart mode defaults.
    Restore,
    /// Bar-and-trend chart glyph cycling between default, line, bar, and stacked modes.
    MagicType,
    /// Tabular data-grid glyph toggling the inline `DataView` table panel.
    DataView,
    /// Outward diagonal expand glyph opening the edge-to-edge fullscreen inspector.
    Fullscreen,
    /// Inward diagonal collapse glyph dismissing the fullscreen inspector.
    ExitFullscreen,
    /// Caller-defined 16x16 SVG path glyph rendered in the toolbox button.
    Custom(&'static str),
}
