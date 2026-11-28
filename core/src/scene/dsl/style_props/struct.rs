use super::*;

/// Zero-cost IDE Go-to-Definition schema namespace for `style!` and `view!` `style: { ... }` property keys.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct StyleProps;
