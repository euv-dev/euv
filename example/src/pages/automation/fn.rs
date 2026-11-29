use super::*;

/// Mounts the dedicated AI Bridge & E2E automation inspection page.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page node.
pub fn mount_automation_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    view! {
        EuvPage {
            title: AUTOMATION_TITLE.to_string()
            subtitle: AUTOMATION_SUBTITLE.to_string()
            tokens: tokens
        }
    }
}
