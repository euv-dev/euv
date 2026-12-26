/// Default initial 3D viewport yaw orbit offset in radians.
pub(crate) const AI_S3D_DEFAULT_YAW: f32 = 0.45;

/// Default initial 3D viewport pitch orbit offset in radians.
pub(crate) const AI_S3D_DEFAULT_PITCH: f32 = 0.35;

/// Default initial 3D viewport zoom factor.
pub(crate) const AI_S3D_DEFAULT_ZOOM: f32 = 1.0;

/// Minimum allowed 3D orbit zoom multiplier.
pub(crate) const AI_S3D_MIN_ZOOM: f32 = 0.35;

/// Maximum allowed 3D orbit zoom multiplier.
pub(crate) const AI_S3D_MAX_ZOOM: f32 = 3.5;

/// Default logical height for `Viewport3d` when omitted.
pub(crate) const AI_S3D_DEFAULT_HEIGHT_PX: f32 = 280.0;

/// Default logical width for `Canvas2d` when omitted.
pub(crate) const AI_C2D_DEFAULT_WIDTH_PX: f32 = 420.0;

/// Default logical height for `Canvas2d` when omitted.
pub(crate) const AI_C2D_DEFAULT_HEIGHT_PX: f32 = 280.0;

/// Label for the pause toggle button on interactive game canvases.
pub(crate) const AI_SCENE_BTN_PAUSE: &str = "Pause";

/// Label for the play toggle button on interactive game canvases.
pub(crate) const AI_SCENE_BTN_PLAY: &str = "Play";

/// Label for the reset button on interactive game canvases and 3D viewports.
pub(crate) const AI_SCENE_BTN_RESET: &str = "Reset";

/// Label for the 3D drag/scroll hint caption.
pub(crate) const AI_S3D_DRAG_HINT: &str = "Drag to orbit · Scroll to zoom · Click mesh to pick";

/// Overlay stack identifier for fullscreen AI-generated 2D game canvases.
pub(crate) const AI_SCENE_OVERLAY_GAME2D: &str = "ai-dynamic-game2d-fullscreen";

/// Overlay stack identifier for fullscreen AI-generated 3D scene viewports.
pub(crate) const AI_SCENE_OVERLAY_VIEWPORT3D: &str = "ai-dynamic-viewport3d-fullscreen";

/// Default 3D viewport heading when title is omitted.
pub(crate) const AI_S3D_DEFAULT_TITLE: &str = "3D Scene";

/// Canonical key name for ArrowUp.
pub(crate) const AI_KEY_ARROW_UP: &str = "ArrowUp";

/// Canonical key name for ArrowDown.
pub(crate) const AI_KEY_ARROW_DOWN: &str = "ArrowDown";

/// Canonical key name for ArrowLeft.
pub(crate) const AI_KEY_ARROW_LEFT: &str = "ArrowLeft";

/// Canonical key name for ArrowRight.
pub(crate) const AI_KEY_ARROW_RIGHT: &str = "ArrowRight";

/// Canonical key name for Space.
pub(crate) const AI_KEY_SPACE: &str = "Space";

/// Canonical key name for Enter.
pub(crate) const AI_KEY_ENTER: &str = "Enter";

/// Canonical key name for Escape.
pub(crate) const AI_KEY_ESCAPE: &str = "Escape";

/// Canonical key name for Backspace.
pub(crate) const AI_KEY_BACKSPACE: &str = "Backspace";

/// Canonical key name for Tab.
pub(crate) const AI_KEY_TAB: &str = "Tab";

/// Touch D-pad glyph for Left.
pub(crate) const AI_DPAD_LEFT: &str = "<";

/// Touch D-pad glyph for Up.
pub(crate) const AI_DPAD_UP: &str = "^";

/// Touch D-pad glyph for Down.
pub(crate) const AI_DPAD_DOWN: &str = "v";

/// Touch D-pad glyph for Right.
pub(crate) const AI_DPAD_RIGHT: &str = ">";

/// Event payload key for frame delta seconds (`dt`).
pub(crate) const AI_EV_DT: &str = "dt";

/// Event payload key for elapsed running time (`time`).
pub(crate) const AI_EV_TIME: &str = "time";

/// Event payload key for monotonic frame index (`frame`).
pub(crate) const AI_EV_FRAME: &str = "frame";

/// Event payload key for active held keys map (`keys`).
pub(crate) const AI_EV_KEYS: &str = "keys";

/// Event payload key for current key name (`key`).
pub(crate) const AI_EV_KEY: &str = "key";

/// Event payload key for key-pressed boolean (`down`).
pub(crate) const AI_EV_DOWN: &str = "down";

/// Event payload key for live pointer state object (`pointer`).
pub(crate) const AI_EV_POINTER: &str = "pointer";

/// Event payload key for logical viewport width (`width`).
pub(crate) const AI_EV_WIDTH: &str = "width";

/// Event payload key for logical viewport height (`height`).
pub(crate) const AI_EV_HEIGHT: &str = "height";

/// Event payload key for picked 3D mesh identifier (`object_id`).
pub(crate) const AI_EV_OBJECT_ID: &str = "object_id";

/// Event payload key for scroll wheel delta X (`delta_x`).
pub(crate) const AI_EV_DELTA_X: &str = "delta_x";

/// Event payload key for scroll wheel delta Y (`delta_y`).
pub(crate) const AI_EV_DELTA_Y: &str = "delta_y";

/// Event payload key for fixed simulation timestep seconds (`fixed_dt`).
pub(crate) const AI_EV_FIXED_DT: &str = "fixed_dt";

/// Event payload key for frame render interpolation factor (`alpha`).
pub(crate) const AI_EV_ALPHA: &str = "alpha";

/// Event payload key for smoothed loop frames per second (`fps`).
pub(crate) const AI_EV_FPS: &str = "fps";

/// Default 3D viewport primary mesh identifier.
pub(crate) const AI_SCENE_PRIMARY_MESH_ID: &str = "primary_mesh";

/// Maximum concurrent local 3D point lights evaluated per frame.
pub(crate) const AI_S3D_MAX_POINT_LIGHTS: usize = 8;

/// Semantic color token name `primary`.
pub(crate) const AI_TOK_PRIMARY: &str = "primary";

/// Semantic color token name `secondary`.
pub(crate) const AI_TOK_SECONDARY: &str = "secondary";

/// Semantic color token name `muted`.
pub(crate) const AI_TOK_MUTED: &str = "muted";

/// Semantic color token name `muted_foreground`.
pub(crate) const AI_TOK_MUTED_FG: &str = "muted_foreground";

/// Semantic color token name `card`.
pub(crate) const AI_TOK_CARD: &str = "card";

/// Semantic color token name `background`.
pub(crate) const AI_TOK_BACKGROUND: &str = "background";

/// Semantic color token name `foreground`.
pub(crate) const AI_TOK_FOREGROUND: &str = "foreground";

/// Semantic color token name `border`.
pub(crate) const AI_TOK_BORDER: &str = "border";

/// Semantic color token name `success`.
pub(crate) const AI_TOK_SUCCESS: &str = "success";

/// Semantic color token name `warning`.
pub(crate) const AI_TOK_WARNING: &str = "warning";

/// Semantic color token name `destructive`.
pub(crate) const AI_TOK_DESTRUCTIVE: &str = "destructive";

/// Semantic color token name `transparent`.
pub(crate) const AI_TOK_TRANSPARENT: &str = "transparent";

/// Sound cue token `laser`.
pub(crate) const AI_CUE_LASER: &str = "laser";

/// Sound cue token `shoot`.
pub(crate) const AI_CUE_SHOOT: &str = "shoot";

/// Sound cue token `explosion`.
pub(crate) const AI_CUE_EXPLOSION: &str = "explosion";

/// Sound cue token `pickup`.
pub(crate) const AI_CUE_PICKUP: &str = "pickup";

/// Sound cue token `coin`.
pub(crate) const AI_CUE_COIN: &str = "coin";

/// Sound cue token `bounce`.
pub(crate) const AI_CUE_BOUNCE: &str = "bounce";

/// Sound cue token `dash`.
pub(crate) const AI_CUE_DASH: &str = "dash";

/// Sound cue token `jump`.
pub(crate) const AI_CUE_JUMP: &str = "jump";

/// Sound cue token `click`.
pub(crate) const AI_CUE_CLICK: &str = "click";

/// Sound cue token `gameover`.
pub(crate) const AI_CUE_GAMEOVER: &str = "gameover";

/// Sound cue token `victory`.
pub(crate) const AI_CUE_VICTORY: &str = "victory";

/// Sound cue token `combo`.
pub(crate) const AI_CUE_COMBO: &str = "combo";

/// Sound cue token `checkpoint`.
pub(crate) const AI_CUE_CHECKPOINT: &str = "checkpoint";

/// Sound cue token `wave_clear`.
pub(crate) const AI_CUE_WAVE_CLEAR: &str = "wave_clear";

/// Sound cue token `splash`.
pub(crate) const AI_CUE_SPLASH: &str = "splash";

/// Flex alignment keyword `start`.
pub(crate) const AI_STYLE_START: &str = "start";

/// Pointer-events keyword `none`.
pub(crate) const AI_STYLE_POINTER_NONE: &str = "none";

/// Pointer-events keyword `auto`.
pub(crate) const AI_STYLE_POINTER_AUTO: &str = "auto";

/// Cross-axis alignment token selecting first-baseline alignment.
pub(crate) const AI_STYLE_BASELINE: &str = "baseline";

/// Positioning token selecting scroll-clamped sticky positioning.
pub(crate) const AI_STYLE_STICKY: &str = "sticky";

/// Spring entrance preset token for gentle damped springs.
pub(crate) const AI_STYLE_SPRING_GENTLE: &str = "gentle";

/// Spring entrance preset token for snappy responsive springs.
pub(crate) const AI_STYLE_SPRING_SNAPPY: &str = "snappy";

/// Spring entrance preset token for expressive overshoot springs.
pub(crate) const AI_STYLE_SPRING_BOUNCY: &str = "bouncy";
