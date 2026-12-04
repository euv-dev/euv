/// Error returned when an empty `.blend` byte slice is passed to `parse_blend_bytes`.
pub(crate) const ERR_BLEND_SCENE_EMPTY: &str = "blend: empty input buffer";

/// Default scene name assigned when a `.blend` archive does not expose a named `SC` block.
pub(crate) const DEFAULT_BLEND_SCENE_NAME: &str = "Scene";
