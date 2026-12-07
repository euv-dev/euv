use super::*;

/// Shared callback invoked with `(heading_slug, heading_title)` when a TOC entry is activated.
pub(crate) type DocTocPickCallback = Rc<dyn Fn(&str, &str)>;
/// Indexed directory child row `(row_node_id, lowercased_search_haystack)` pair.
pub(crate) type DirectoryRowFilterEntry = (NodeId, String);
/// Indexed directory project card `(card_node_id, card_haystack, child_row_entries)` tuple.
pub(crate) type DirectoryCardFilterEntry = (NodeId, String, Vec<DirectoryRowFilterEntry>);
