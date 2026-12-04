use super::*;

/// Unified error type returned by cross-platform OS window and rendering operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlatformError {
    /// Referenced window handle does not exist or was closed.
    WindowNotFound(u64),
    /// Native OS API initialization or resource creation failed.
    InitializationFailed(String),
    /// Surface presentation or GPU submission failed.
    SurfaceError(String),
    /// Requested operation is unsupported on the active platform.
    Unsupported(String),
}

/// Hardware GPU offscreen scene render pass rendered into the compositor's resident `external_tex` before UI compositing.
#[derive(Clone, Debug, PartialEq)]
pub enum DirectGpuScenePass {
    /// Photorealistic 8-wave Gerstner ocean, storm sky, PBF wake foam, and 3D origami paper boat pass.
    OceanFluid(Box<GpuOceanScenePass>),
    /// Hardware Z-buffered instanced 3D PBR open-world city and atmospheric sky dome pass.
    World3d(Box<GpuWorld3dScenePass>),
    /// Hardware Z-buffered textured Principled BSDF PBR, GPU-skinned, morph-targeted, and meshlet-culled 3D scene pass.
    PbrScene(Box<GpuPbrScenePass>),
}
