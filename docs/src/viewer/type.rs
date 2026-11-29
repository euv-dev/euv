use super::*;

/// Shared callback invoked with `(heading_slug, heading_title)` when a TOC entry is activated.
pub(crate) type DocTocPickCallback = Rc<dyn Fn(&str, &str)>;
