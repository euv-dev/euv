use super::*;

style! {
    pub(crate) c_full_col {
        FlexDirection::Column
        width: Length::Percent(100.0)
        height: Length::Percent(100.0)
    }
    pub(crate) c_action_row {
        FlexDirection::Row
        FlexWrap::Wrap
        AlignItems::Center
        width: Length::Percent(100.0)
        gap: SPACE_SM
    }
    pub(crate) c_scheme_grid {
        columns: 4
        width: Length::Percent(100.0)
        gap: SPACE_SM
    }
}

/// Mounts a responsive 2-column Bento card pair (2 columns on desktop `Expanded`, 1 column on tablet/mobile).
///
/// # Arguments
///
/// - `NodeId` - First card node.
/// - `NodeId` - Second card node.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive Bento container node.
pub(crate) fn mount_bento_pair(left: NodeId, right: NodeId) -> NodeId {
    let bp_sig: Signal<Breakpoint> = use_breakpoint();
    view! {
        grid {
            bind_style: move || {
                let cols: u16 = if bp_sig.get() == Breakpoint::Expanded { 2 } else { 1 };
                Style::default()
                .grid(cols)
                .width(Length::Percent(100.0))
                .gap(SPACE_MD)
            }
            { left }
            { right }
        }
    }
}
