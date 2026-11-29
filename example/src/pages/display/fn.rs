use super::*;

/// Mounts the dedicated Cards, Badges & Content Display page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page node.
pub fn mount_display_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    view! {
        EuvPage {
            title: DISPLAY_TITLE.to_string()
            subtitle: DISPLAY_SUBTITLE.to_string()
            tokens: tokens
        }
    }
}
