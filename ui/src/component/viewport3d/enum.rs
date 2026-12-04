/// Operating presentation mode for `EuvViewport3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvViewport3DMode {
    /// Clean unobstructed game viewport with screen/pointer + keyboard controls and ONLY a single fullscreen toggle button.
    #[default]
    Game,
    /// Blender Studio viewport adding an optional collapsible Scene/Animation/Materials/Camera/Live-Link inspector rail.
    Studio,
}

/// Active inspector tab displayed inside the collapsible `EuvViewport3D` Studio rail.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvViewport3DInspectorTab {
    /// Scene hierarchy, raycast pick summary, Blender Collections visibility, and geometry counters.
    #[default]
    Scene,
    /// NLA clips, timeline scrub, Play/Pause, LBS/DQS skinning mode, and Shape Key morph weights.
    Animation,
    /// Principled BSDF material list and live PBR parameter controls.
    Materials,
    /// Camera switcher, orbit/FOV telemetry, debug shading modes, and studio preset angles.
    Camera,
    /// Blender Live-Link HTTP/SSE daemon connection status, toggle, and reload trigger.
    LiveLink,
}

/// Interactive camera navigation gesture mode for `EuvViewport3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvViewport3DNavigationMode {
    /// Drag rotates camera around `target` (`yaw`, `pitch`).
    #[default]
    Orbit,
    /// Drag translates camera and `target` along the view plane.
    Pan,
    /// Keyboard + drag free-fly camera movement.
    Fly,
}

/// Connection lifecycle state reported in the `EuvViewport3D` Live-Link inspector hook.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvViewport3DLiveLinkStatus {
    /// Not connected to a `euv blender live-sync` daemon.
    #[default]
    Disconnected,
    /// Establishing SSE stream to `/blender/events`.
    Connecting,
    /// Connected and listening for `blender.delta` / `blender.asset` events.
    Connected,
    /// Actively applying incoming delta or binary `.glb` asset updates.
    Syncing,
    /// Last Live-Link sync attempt encountered an error.
    Error,
}

/// Hardware `GpuPbrScenePass` debug shading visualization mode (`0..=3`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvViewport3DDebugView {
    /// Standard physically based Principled BSDF lit shading (`0`).
    #[default]
    LitPbr = 0,
    /// Per-meshlet cluster color visualization (`1`).
    Meshlets = 1,
    /// Geometric LOD tier heatmap visualization (`2`).
    LodHeatmap = 2,
    /// Progressive texture mip residency heatmap (`3`).
    MipResidency = 3,
}
