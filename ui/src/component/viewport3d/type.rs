use super::*;

/// Custom canvas painter callback receiving logical viewport bounds, live camera state, and target `DisplayList`.
pub type Viewport3DPainter = Rc<dyn Fn(Rect, EuvViewport3DCameraState, &mut DisplayList)>;

/// Keyboard input hook invoked whenever the focused `EuvViewport3D` receives a key press.
pub type Viewport3DKeyCallback = Rc<dyn Fn(KeyCode, Modifiers)>;

/// Scene inspector callback invoked when the user selects a hierarchy node by index.
pub type Viewport3DNodeCallback = Rc<dyn Fn(u32)>;

/// Raycast picking callback invoked whenever clicking or tapping the 3D viewport canvas intersects or misses scene geometry.
pub type Viewport3DPickCallback = Rc<dyn Fn(Option<ScenePickHit3D>)>;

/// Camera switcher callback invoked when selecting a scene camera (`Some(index)`) or returning to free studio orbit (`None`).
pub type Viewport3DCameraSwitchCallback = Rc<dyn Fn(Option<usize>)>;

/// Collection visibility callback invoked when toggling a Blender Collection (`(name, visible)`).
pub type Viewport3DCollectionCallback = Rc<dyn Fn(String, bool)>;

/// Animation, skinning, and morph control callback invoked when NLA playback, timeline, LBS/DQS, or Shape Key weight changes.
pub type Viewport3DAnimCallback = Rc<dyn Fn(EuvViewport3DAnimState)>;

/// Debug shading mode callback invoked when switching between `LitPbr`, `Meshlets`, `LodHeatmap`, and `MipResidency`.
pub type Viewport3DDebugViewCallback = Rc<dyn Fn(EuvViewport3DDebugView)>;

/// Material inspector callback invoked when a Principled BSDF material item is modified.
pub type Viewport3DMaterialCallback = Rc<dyn Fn(usize, EuvViewport3DMaterialItem)>;

/// Live-Link inspector callback invoked when the user toggles Live-Link connectivity (`true` = connect, `false` = disconnect).
pub type Viewport3DLiveLinkCallback = Rc<dyn Fn(bool)>;

/// Live-Link inspector callback invoked when the user triggers an immediate SSE reload request.
pub type Viewport3DLiveLinkReloadCallback = Rc<dyn Fn()>;
