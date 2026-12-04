/// Active top-level tab on the `/blender` showcase route.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlenderStudioTab {
    /// Tab 1: Pure-Rust `.blend`/`.glb`/`.euv3d` v2 interactive PBR viewport and Studio inspector.
    #[default]
    Studio,
    /// Tab 2: 1,024-texture + 256-mesh `.euvpak` live streaming stress lab and telemetry HUD.
    StreamingStressLab,
}

/// Interactive scene preset available in Tab 1 (`Blender 3D Studio`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlenderStudioPreset {
    /// Rigged & morphed mech unit loaded from embedded `.glb` + `.blend` pure-Rust inspection.
    #[default]
    RiggedMech,
    /// Principled BSDF multi-material gallery roundtripped through `.euv3d` v2 quantization.
    PrincipledShowcase,
    /// Multi-camera architectural atrium scene with collections and directional lighting.
    ArchitecturalMultiCam,
}

/// Configurable VRAM ceiling tier exercised in Tab 2 (`Massive-Asset Streaming Stress Lab`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlenderVramBudgetMode {
    /// Strict `64 MiB` mobile VRAM cap aggressively demoting cold textures to `MipTail`.
    StrictMobile64Mb,
    /// Balanced `256 MiB` standard VRAM cap.
    #[default]
    Standard256Mb,
    /// Generous `512 MiB` desktop VRAM cap.
    Desktop512Mb,
}
