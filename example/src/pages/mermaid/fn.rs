use super::*;

/// Mounts the dedicated 11-family Mermaid diagram studio page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page node.
pub fn mount_mermaid_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    view! {
        EuvPage {
            title: MERMAID_TITLE.to_string()
            subtitle: MERMAID_SUBTITLE.to_string()
            tokens: tokens
        }
    }
}
