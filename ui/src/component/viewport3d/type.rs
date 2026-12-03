use super::*;

/// Custom canvas painter callback receiving logical viewport bounds, live camera state, and target `DisplayList`.
pub type Viewport3DPainter = Rc<dyn Fn(Rect, EuvViewport3DCameraState, &mut DisplayList)>;

/// Keyboard input hook invoked whenever the focused `EuvViewport3D` receives a key press.
pub type Viewport3DKeyCallback = Rc<dyn Fn(KeyCode, Modifiers)>;

/// Scene inspector callback invoked when the user selects a hierarchy node by index.
pub type Viewport3DNodeCallback = Rc<dyn Fn(u32)>;

/// Material inspector callback invoked when a Principled BSDF material item is modified.
pub type Viewport3DMaterialCallback = Rc<dyn Fn(usize, EuvViewport3DMaterialItem)>;

/// Live-Link inspector callback invoked when the user toggles Live-Link connectivity (`true` = connect, `false` = disconnect).
pub type Viewport3DLiveLinkCallback = Rc<dyn Fn(bool)>;
