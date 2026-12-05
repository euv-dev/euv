/// Parametric curve interpolation family used by `Spline3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SplineKind {
    /// Interpolating Catmull-Rom cubic spline passing smoothly through every control point.
    #[default]
    CatmullRom,
    /// Chained piecewise cubic Bezier spline defined by anchor and handle control points.
    CubicBezier,
}
