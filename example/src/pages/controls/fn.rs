use super::*;

/// Mounts the dedicated Buttons & Navigation page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page node.
pub fn mount_controls_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    view! {
        EuvPage {
            title: CONTROLS_TITLE.to_string()
            subtitle: CONTROLS_SUBTITLE.to_string()
            tokens: tokens
        }
    }
}
