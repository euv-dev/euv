use super::*;

/// Schema anchor for built-in `view!` element `grid` — Uniform CSS Grid container (configure `columns:` inside `style: { ... }`).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GridElement;
