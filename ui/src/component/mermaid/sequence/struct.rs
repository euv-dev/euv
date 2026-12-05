use super::*;

/// Pre-computed vertical schedule and wrapped text payload for one sequence message or note step.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct SeqRowLayout {
    /// Top Y coordinate of this step's vertical band.
    #[get(type(copy))]
    pub(crate) top_y: f32,
    /// Primary horizontal connector or note center Y coordinate.
    #[get(type(copy))]
    pub(crate) anchor_y: f32,
    /// Bottom Y coordinate of this step's vertical band.
    #[get(type(copy))]
    pub(crate) bottom_y: f32,
    /// Pre-wrapped message or note text lines.
    pub(crate) wrapped: MermaidWrappedText,
    /// Resolved note width (`0.0` for non-note steps).
    #[get(type(copy))]
    pub(crate) note_w: f32,
    /// Resolved note height (`0.0` for non-note steps).
    #[get(type(copy))]
    pub(crate) note_h: f32,
}

/// Resolved vertical band geometry for one sequence control-flow block and its dividers.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct SeqBlockLayout {
    /// Top Y coordinate of the fragment frame.
    #[get(type(copy))]
    pub(crate) top_y: f32,
    /// Bottom Y coordinate of the fragment frame.
    #[get(type(copy))]
    pub(crate) bottom_y: f32,
    /// Resolved Y coordinates of each internal divider line.
    pub(crate) divider_ys: Vec<f32>,
}
