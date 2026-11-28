use super::*;

/// Schema anchor for built-in `view!` element `image` — Bitmap RGBA8 image leaf node.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ImageElement;
