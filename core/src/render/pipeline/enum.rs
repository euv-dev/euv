use super::*;

/// Single active rendering backend owned by `Renderer` eliminating triple-renderer cold-start overhead.
#[derive(Debug)]
pub enum ActiveRenderBackend {
    /// Dedicated CPU analytical-SDF software rasterizer.
    Software(Box<SoftwareRenderer>),
    /// Dedicated hardware GPU instanced batch renderer.
    Hardware(Box<HardwareRenderer>),
    /// Dedicated hybrid CPU dirty-tile rasterizer plus GPU textured quad compositor.
    Hybrid(Box<HybridRenderer>),
}
