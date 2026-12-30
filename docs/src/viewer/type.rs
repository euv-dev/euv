use super::*;

/// Shared callback invoked with `(heading_slug, heading_title)` when a TOC entry is activated.
pub(crate) type DocTocPickCallback = Rc<dyn Fn(&str, &str)>;
/// Indexed directory child row `(row_node_id, lowercased_search_haystack, is_dir_header)` tuple.
pub(crate) type DirectoryRowFilterEntry = (NodeId, String, bool);
/// Repackable balanced directory grid handles `(grid_root, cell_nodes, row_nodes, hidden_bucket)`.
pub(crate) type DirectoryRepackGridHandle = (NodeId, Vec<NodeId>, Vec<NodeId>, NodeId);
/// Indexed directory project accordion metadata `(card_node_id, project_key, card_haystack, body_node_id, grid_handle, expanded_sig, child_rows, has_own_page)`.
pub(crate) type DirectoryCardFilterEntry = (
    NodeId,
    String,
    String,
    Option<NodeId>,
    Option<DirectoryRepackGridHandle>,
    Signal<bool>,
    Vec<DirectoryRowFilterEntry>,
    bool,
);
/// Coalesced browser pointer-move payload `(pointer_id, is_touch, pos_x, pos_y, pressure)`.
#[cfg(target_arch = "wasm32")]
pub(crate) type WebDocsPendingMove = (u32, bool, f32, f32, f32);
