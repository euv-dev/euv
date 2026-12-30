use super::*;

/// Builds command palette display labels, route targets, and built-in theme action indices for all readable pages.
///
/// # Arguments
///
/// - `&[DocPage]` - Ordered site documentation pages.
///
/// # Returns
///
/// - `(Vec<String>, Vec<String>, usize, usize)` - Tuple `(items, routes, toggle_idx, scheme_idx)`.
#[must_use]
pub(crate) fn build_docs_command_entries(
    pages: &[DocPage],
) -> (Vec<String>, Vec<String>, usize, usize) {
    let mut routes: Vec<String> = Vec::with_capacity(pages.len());
    let mut items: Vec<String> = Vec::with_capacity(pages.len() + 2);
    for page in pages.iter() {
        if !page.has_readable_content()
            || page.try_get_password().is_some()
            || (page.get_is_dir_index() && page.get_index_disabled())
        {
            continue;
        }
        routes.push(page.get_route().clone());
        items.push(format!("{} — {}", page.get_title(), page.get_section()));
    }
    let toggle_idx: usize = items.len();
    items.push(CMD_ACTION_TOGGLE_MODE.to_string());
    let scheme_idx: usize = items.len();
    items.push(CMD_ACTION_NEXT_SCHEME.to_string());
    (items, routes, toggle_idx, scheme_idx)
}

/// Computes the next highlighted command item index for `ArrowDown`, `Tab`, `ArrowUp`, `Home`, or `End` navigation.
///
/// # Arguments
///
/// - `&[usize]` - Currently visible filtered item indices.
/// - `Option<usize>` - Currently selected item index, if any.
/// - `KeyCode` - Navigation key pressed by the user.
///
/// # Returns
///
/// - `Option<usize>` - Updated selected item index, or `None` when `indices` is empty or `key` is unsupported.
#[must_use]
pub(crate) fn docs_command_next_selection(
    indices: &[usize],
    selected: Option<usize>,
    key: KeyCode,
) -> Option<usize> {
    if indices.is_empty() {
        return None;
    }
    let current: Option<usize> = selected.and_then(|selected_index: usize| {
        indices
            .iter()
            .position(|index: &usize| *index == selected_index)
    });
    let next_position: usize = match key {
        KeyCode::ArrowDown | KeyCode::Tab => {
            current.map_or(0, |position: usize| (position + 1) % indices.len())
        }
        KeyCode::ArrowUp => current.map_or(indices.len() - 1, |position: usize| {
            if position == 0 {
                indices.len() - 1
            } else {
                position - 1
            }
        }),
        KeyCode::Home => 0,
        KeyCode::End => indices.len() - 1,
        _ => return None,
    };
    indices.get(next_position).copied()
}

/// Resolves the command item index activated when pressing `Enter` in the docs command palette.
///
/// # Arguments
///
/// - `&[usize]` - Currently visible filtered item indices.
/// - `Option<usize>` - Currently highlighted item index, if any.
///
/// # Returns
///
/// - `Option<usize>` - Active filtered selection or the first matching visible item index.
#[must_use]
pub(crate) fn docs_command_resolve_enter(
    indices: &[usize],
    selected: Option<usize>,
) -> Option<usize> {
    selected
        .filter(|index: &usize| indices.contains(index))
        .or_else(|| indices.first().copied())
}
