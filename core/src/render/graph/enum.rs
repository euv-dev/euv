use super::*;

/// Explicit ordered GPU pass stages scheduled within one `RenderGraph` frame.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
pub enum RenderGraphPassKind {
    /// Pass 0: GPU Compute Layout (`measure_bottom_up`, `solve_top_down`, `cull_and_emit`, optional `hit_test`).
    ComputeLayout,
    /// Pass 1: Coalesced dirty-range buffer upload and incremental glyph/image atlas sub-rect upload.
    BlitAndAtlasUpload,
    /// Pass 2: External offscreen 3D PBR / Fluid Ocean GPU render target binding hook.
    OffscreenExternalTarget,
    /// Pass 3: Dual-Kawase `blur_down` + `blur_up` half-resolution ping-pong `BackdropBlur` passes.
    DualKawaseBackdropBlur,
    /// Pass 4: Unified 64-byte Uber-UI direct + indirect draw pass.
    #[default]
    UberUiDirectAndIndirect,
}
