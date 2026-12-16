use super::*;

style! {
    pub(crate) c_full_col {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    }
    pub(crate) c_action_row {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    }
}

/// Resolves the adaptive column count for a fluid card grid from the live viewport width (1 column on compact phones, 2 on tablets/laptops, 3 on desktops, 4 on wide/ultrawide displays), capped at `max_cols`.
///
/// # Arguments
///
/// - `f32` - Live viewport width in logical pixels.
/// - `u16` - Maximum column count requested by the page section.
///
/// # Returns
///
/// - `u16` - Resolved column count in `1..=max_cols`.
pub(crate) fn responsive_grid_columns(viewport_w: f32, max_cols: u16) -> u16 {
    let fluid: u16 = if viewport_w < GRID_BP_TWO_COLS {
        1
    } else if viewport_w < GRID_BP_THREE_COLS {
        2
    } else if viewport_w < GRID_BP_FOUR_COLS {
        3
    } else {
        4
    };
    fluid.clamp(1, max_cols.max(1))
}

/// Mounts a fluid full-width card grid delegating to `EuvResponsiveGrid` with adaptive compact/medium/expanded breakpoints and uniform `SPACE_MD` gutters.
///
/// # Arguments
///
/// - `Vec<NodeId>` - Pre-mounted card children in reading order.
/// - `u16` - Maximum column count on wide/expanded displays.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive grid container.
pub(crate) fn mount_responsive_grid(children: Vec<NodeId>, max_cols: u16) -> NodeId {
    let live_tokens: ThemeTokens = UiThemeState::live_tokens_untracked(ThemeTokens::default());
    let safe_max: u16 = max_cols.max(1);
    EuvResponsiveGrid::new(live_tokens)
        .cols_compact(1)
        .cols_medium(safe_max.min(2))
        .cols_expanded(safe_max)
        .gap(SPACE_MD)
        .children(children)
        .mount()
}

/// Computes an adaptive studio viewport height from the live window height so 720p/800p laptops keep toolbars above the fold while 1080p/4K displays expand generously.
///
/// # Arguments
///
/// - `f32` - Live viewport height in logical pixels.
///
/// # Returns
///
/// - `f32` - Clamped studio canvas height in logical pixels.
pub(crate) fn adaptive_viewport_height(viewport_h: f32) -> f32 {
    (viewport_h - VIEWPORT_CHROME_RESERVE).clamp(VIEWPORT_MIN_HEIGHT, VIEWPORT_MAX_HEIGHT)
}

/// Mounts a wide studio workspace delegating main and rail column composition to `EuvStack`, keeping a comfortable inspector rail on wide screens and stacking cleanly on compact/tablet viewports.
///
/// # Arguments
///
/// - `NodeId` - Primary workspace node (canvas, table, preview).
/// - `NodeId` - Inspector / controls rail node.
///
/// # Returns
///
/// - `NodeId` - Mounted adaptive studio container.
pub(crate) fn mount_studio_layout(main: NodeId, rail: NodeId) -> NodeId {
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let live_tokens: ThemeTokens = UiThemeState::live_tokens_untracked(ThemeTokens::default());
    let main_stack: NodeId = EuvStack::vertical(live_tokens)
        .gap(SPACE_MD)
        .child(main)
        .mount();
    let rail_stack: NodeId = EuvStack::vertical(live_tokens)
        .gap(SPACE_MD)
        .child(rail)
        .mount();
    let shell_style = move || -> Style {
        let wide: bool = vp_sig.get().get_width() >= GRID_BP_STUDIO_SPLIT;
        let base: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
            Flex::AlignItems(AlignItems::Start)
        };
        if wide { base.row() } else { base.column() }
    };
    let main_style = move || -> Style {
        let wide: bool = vp_sig.get().get_width() >= GRID_BP_STUDIO_SPLIT;
        let base: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Min(Length::Number(0.0))
        };
        if wide {
            base.flex_grow(1.0).flex_shrink(1.0)
        } else {
            base.width(Length::Percent(100.0))
        }
    };
    let rail_style = move || -> Style {
        let wide: bool = vp_sig.get().get_width() >= GRID_BP_STUDIO_SPLIT;
        let base: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Shrink(FlexFactor::None)
        };
        if wide {
            base.width(Length::Number(STUDIO_RAIL_WIDTH))
        } else {
            base.width(Length::Percent(100.0))
        }
    };
    view! {
        view {
            bind_style: shell_style
            column {
                bind_style: main_style
                { main_stack }
            }
            column {
                bind_style: rail_style
                { rail_stack }
            }
        }
    }
}
