/// Target GPU shader language backend selected for hardware 3D rendering.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum GpuShaderLanguage3D {
    /// WebGPU Shading Language (Web & cross-platform WGPU).
    #[default]
    Wgsl,
    /// Apple Metal Shading Language (macOS, iOS, iPadOS).
    Msl,
    /// OpenGL ES 3.0 / WebGL 2 shading language (WebGL2, Android, HarmonyOS).
    GlslEs3,
    /// DirectX High-Level Shading Language SM 6.0 (Windows D3D12).
    Hlsl,
}

/// Canonical pass category inside UE5-style `RenderGraph3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum RenderPassKind3D {
    /// GPU/CPU compute shape-key morphing and skeletal skinning pre-pass.
    ComputeMorphSkin,
    /// Virtual Shadow Map 4-cascade Practical-Split directional shadow rasterization.
    VirtualShadowMap,
    /// Same-frame conservative reverse-Z Hi-Z occluder pre-pass.
    HiZPrePass,
    /// Nanite cluster DAG culling, projection, and tile binning.
    NaniteVisibility,
    /// Deferred G-Buffer rasterization and Principled BSDF PBR shading.
    #[default]
    DeferredGBufferPbr,
    /// Clustered 3D froxel point, spot, and area light evaluation.
    ClusteredLighting,
    /// Lumen world-space radiance cache and coherent ray-traced probes.
    LumenGlobalIllumination,
    /// Refractive transmission and back-to-front alpha-blended surface pass.
    TransmissionAlphaBlend,
    /// Niagara 3D depth-tested particle rasterization.
    NiagaraParticles,
    /// Temporal Super Resolution (TSR) motion-vector upscaling and RCAS sharpening.
    TsrUpscale,
    /// Separable HDR Bloom and morphological/temporal post-processing.
    PostProcessBloom,
    /// Zero-readback HUD + 3D final swapchain presentation.
    HudCompositePresent,
}
