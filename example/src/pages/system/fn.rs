use super::*;

/// Mounts the dedicated System Events, Lifecycle & Input diagnostics page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page node.
pub fn mount_system_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    view! {
        EuvPage {
            title: SYSTEM_TITLE.to_string()
            subtitle: SYSTEM_SUBTITLE.to_string()
            tokens: tokens
        }
    }
}
