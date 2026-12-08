use super::*;

/// Shared callback invoked with `(heading_slug, heading_title)` when a TOC entry is activated.
pub(crate) type DocTocPickCallback = Rc<dyn Fn(&str, &str)>;
/// Indexed directory child row `(row_node_id, lowercased_search_haystack)` pair.
pub(crate) type DirectoryRowFilterEntry = (NodeId, String);
/// Indexed directory project accordion metadata `(card_node_id, project_key, card_haystack, body_node_id, expanded_sig, child_rows)`.
pub(crate) type DirectoryCardFilterEntry = (
    NodeId,
    String,
    String,
    Option<NodeId>,
    Signal<bool>,
    Vec<DirectoryRowFilterEntry>,
);
