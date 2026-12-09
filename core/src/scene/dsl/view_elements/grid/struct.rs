use super::*;

/// Schema anchor for built-in `view!` element `grid` — Uniform CSS Grid container (configure `Layout::GridColumns(...)` inside a named `style!` function).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GridElement;
