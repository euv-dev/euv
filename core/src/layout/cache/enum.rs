/// Execution mode separating measure-only sizing probes from full layout placement.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(crate) enum LayoutRunMode {
    /// Sizing-only probe pass that resolves and caches border-box `Size` without committing scene geometry.
    ComputeSize,
    /// Full layout placement pass that commits `LayoutBox`, clears layout dirty flags, and populates `final_slot`.
    #[default]
    PerformLayout,
}
