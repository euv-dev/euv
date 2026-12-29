/// Active top-level tab on the `/blender` showcase route.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlenderStudioTab {
    /// Tab 1: Single-object sculpted PBR studio viewport and Principled BSDF inspector.
    #[default]
    Studio,
    /// Tab 2: 1,024-texture + 256-mesh `.euvpak` live streaming stress lab and telemetry HUD.
    StreamingStressLab,
}

/// Interactive single-object model preset available in Tab 1 (`Object Modeling Studio`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlenderStudioPreset {
    /// Sculpted glazed ceramic coffee mug with hollow interior, swept C-handle, and espresso surface.
    #[default]
    CeramicMug,
    /// Minimalist studio desk lamp with stepped base, curved brass stem, spun dome shade, and warm bulb.
    StudioLamp,
    /// Sculpted lathe-turned fluted porcelain studio vase with clearcoat glaze.
    CeramicVase,
}

/// Studio camera framing preset for single-object inspection on `/blender`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BlenderStudioCameraPreset {
    /// Classic studio 3/4 product hero view.
    #[default]
    HeroThreeQuarter,
    /// Macro close-up framing rim curvature and handle/shade joinery.
    CloseUp,
    /// Clean side silhouette elevation view.
    SideProfile,
    /// Elevated top-down studio overview.
    TopDown,
}

/// Configurable VRAM ceiling tier exercised in Tab 2 (`Streaming Stress Lab`).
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
