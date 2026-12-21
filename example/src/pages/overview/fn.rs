use super::*;

/// Formats the dynamic overview Hero version badge label for `version` (falling back to `SHOWCASE_RELEASE_VERSION` when empty).
///
/// # Arguments
///
/// - `&str` - Active semantic version string (with or without leading `"v"`).
///
/// # Returns
///
/// - `String` - Dynamic Hero badge text (for example `"Euv 0.75.0"`).
#[must_use]
pub(crate) fn overview_hero_version_badge_for(version: &str) -> String {
    let clean: &str = version.trim().trim_start_matches('v');
    let resolved: &str = if clean.is_empty() {
        SHOWCASE_RELEASE_VERSION.trim_start_matches('v')
    } else {
        clean
    };
    format!("{HERO_BADGE_VER_PREFIX} {resolved}")
}

/// Formats the dynamic overview Hero version badge label from the compiled showcase package version.
///
/// # Returns
///
/// - `String` - Dynamic Hero badge text (for example `"Euv 0.75.0"`).
#[cfg(test)]
#[must_use]
pub(crate) fn overview_hero_version_badge() -> String {
    overview_hero_version_badge_for(SHOWCASE_RELEASE_VERSION)
}

/// Resolves the uniform column count (`>= 1`) for an overview card grid at `bp`.
///
/// # Arguments
///
/// - `Breakpoint` - Live viewport breakpoint classification.
/// - `u16` - Compact-viewport column count.
/// - `u16` - Medium-viewport column count.
/// - `u16` - Expanded desktop column count.
///
/// # Returns
///
/// - `usize` - Active column count (`>= 1`).
fn resolve_overview_grid_cols(
    bp: Breakpoint,
    cols_compact: u16,
    cols_medium: u16,
    cols_expanded: u16,
) -> usize {
    let raw: u16 = match bp {
        Breakpoint::Compact => cols_compact,
        Breakpoint::Medium => cols_medium,
        Breakpoint::Expanded => cols_expanded,
    };
    usize::from(raw.max(1))
}

/// Reparents uniform grid cells and trailing invisible track spacers into fixed-column rows so every card keeps strictly equal width across all rows and sections.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable active scene tree.
/// - `NodeId` - Grid root container node.
/// - `(&[NodeId], &[NodeId], &[NodeId], NodeId)` - Pre-allocated `(row_nodes, cell_nodes, spacer_nodes, spacer_pool)`.
/// - `usize` - Active column count for the current breakpoint.
fn apply_overview_uniform_grid_rows(
    tree: &mut SceneTree,
    root: NodeId,
    slots: (&[NodeId], &[NodeId], &[NodeId], NodeId),
    active_cols: usize,
) {
    let (row_nodes, cell_nodes, spacer_nodes, spacer_pool): (
        &[NodeId],
        &[NodeId],
        &[NodeId],
        NodeId,
    ) = slots;
    let cols: usize = active_cols.max(1);
    let mut remaining: &[NodeId] = cell_nodes;
    let mut used_spacers: usize = 0;
    for &row_id in row_nodes {
        let take_n: usize = remaining.len().min(cols);
        let (row_cells, rest): (&[NodeId], &[NodeId]) = remaining.split_at(take_n);
        remaining = rest;
        let active_row: bool = !row_cells.is_empty();
        if let Some(node) = tree.get_node_mut(row_id) {
            let _: &mut LayoutStyle =
                node.get_mut_style()
                    .get_mut_layout()
                    .set_display(if active_row {
                        Display::Flex
                    } else {
                        Display::None
                    });
        }
        for &cell_id in row_cells {
            tree.append_child(row_id, cell_id);
        }
        if active_row && take_n < cols {
            let need: usize = (cols - take_n).min(spacer_nodes.len());
            for &spacer_id in &spacer_nodes[..need] {
                if let Some(sp) = tree.get_node_mut(spacer_id) {
                    let _: &mut LayoutStyle = sp
                        .get_mut_style()
                        .get_mut_layout()
                        .set_display(Display::Flex);
                }
                tree.append_child(row_id, spacer_id);
                tree.mark_dirty(spacer_id, DIRTY_LAYOUT);
            }
            used_spacers = need;
        }
        tree.mark_dirty(row_id, DIRTY_LAYOUT | DIRTY_PAINT);
    }
    for &spacer_id in &spacer_nodes[used_spacers..] {
        if let Some(sp) = tree.get_node_mut(spacer_id) {
            let _: &mut LayoutStyle = sp
                .get_mut_style()
                .get_mut_layout()
                .set_display(Display::None);
        }
        tree.append_child(spacer_pool, spacer_id);
        tree.mark_dirty(spacer_id, DIRTY_LAYOUT);
    }
    tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
}

/// Mounts a responsive uniform-column overview card grid whose cells use `FlexGrow(1) + FlexBasis(0) + MinWidth(0)` and pad partial trailing rows with invisible track spacers so sibling cards always share identical width and row height.
///
/// # Arguments
///
/// - `Vec<NodeId>` - Pre-mounted card children in reading order.
/// - `u16` - Column count on `Breakpoint::Compact`.
/// - `u16` - Column count on `Breakpoint::Medium`.
/// - `u16` - Column count on `Breakpoint::Expanded`.
///
/// # Returns
///
/// - `NodeId` - Mounted uniform-column grid container.
pub(crate) fn mount_overview_uniform_grid(
    children: Vec<NodeId>,
    cols_compact: u16,
    cols_medium: u16,
    cols_expanded: u16,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let bp_sig: Signal<Breakpoint> = EuvHooks::use_breakpoint();
    let handle: SceneHandle = ctx.get_scene().clone();
    let cell_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Stretch)
    };
    let spacer_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Interact::PointerEvents(PointerEvents::None)
        Layout::Display(Display::None)
    };
    let spacer_pool_style: Style = style! {
        Layout::Display(Display::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Stretch)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let root_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let child_count: usize = children.len();
    let cell_nodes: Vec<NodeId> = children
        .into_iter()
        .map(|child_id: NodeId| {
            view! {
                column {
                    style: cell_style
                    { child_id }
                }
            }
        })
        .collect();
    let min_cols: usize = usize::from(
        cols_compact
            .max(1)
            .min(cols_medium.max(1))
            .min(cols_expanded.max(1)),
    );
    let max_cols: usize = usize::from(
        cols_compact
            .max(1)
            .max(cols_medium.max(1))
            .max(cols_expanded.max(1)),
    );
    let max_rows: usize = child_count.div_ceil(min_cols);
    let mut row_nodes: Vec<NodeId> = Vec::with_capacity(max_rows);
    for _ in 0..max_rows {
        let row_id: NodeId = view! {
            row {
                style: row_style
            }
        };
        row_nodes.push(row_id);
    }
    let spacer_count: usize = max_cols.saturating_sub(1);
    let mut spacer_nodes: Vec<NodeId> = Vec::with_capacity(spacer_count);
    for _ in 0..spacer_count {
        let sp_id: NodeId = view! {
            view {
                style: spacer_style
            }
        };
        spacer_nodes.push(sp_id);
    }
    let spacer_pool: NodeId = view! {
        view {
            style: spacer_pool_style
        }
    };
    let root: NodeId = view! {
        column {
            style: root_style
            role: A11yRole::Group
            a11y_label: OVERVIEW_UNIFORM_GRID_A11Y.to_string()
        }
    };
    ctx.append_many(root, &row_nodes);
    ctx.append(root, spacer_pool);
    let init_cols: usize = resolve_overview_grid_cols(
        bp_sig.get_untracked(),
        cols_compact,
        cols_medium,
        cols_expanded,
    );
    handle.with_write(
        |tree: &mut SceneTree| {
            apply_overview_uniform_grid_rows(
                tree,
                root,
                (&row_nodes, &cell_nodes, &spacer_nodes, spacer_pool),
                init_cols,
            );
        },
        (),
    );
    let prev_cols: Cell<usize> = Cell::new(init_cols);
    let handle_fx: SceneHandle = handle.clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_cols: usize =
                resolve_overview_grid_cols(bp_sig.get(), cols_compact, cols_medium, cols_expanded);
            if prev_cols.replace(next_cols) == next_cols {
                return;
            }
            handle_fx.with_write(
                |tree: &mut SceneTree| {
                    apply_overview_uniform_grid_rows(
                        tree,
                        root,
                        (&row_nodes, &cell_nodes, &spacer_nodes, spacer_pool),
                        next_cols,
                    );
                },
                (),
            );
        })
    });
    handle.with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, scope);
        },
        (),
    );
    root
}

/// Mounts one contrast-safe quick-launch tile for a single `ShowcaseRouteSpec`.
///
/// # Arguments
///
/// - `&ShowcaseRouteSpec` - Route metadata entry.
/// - `Signal<String>` - Active route signal mutated on click.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive quick-launch tile node.
pub(crate) fn mount_overview_route_tile(
    spec: &ShowcaseRouteSpec,
    route_sig: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let target: String = spec.get_path().to_string();
    let badge_txt: String = spec.get_tag().to_string();
    let title_txt: String = spec.get_label().to_string();
    let desc_txt: String = spec.get_summary().to_string();
    let tile_a11y: String = format!("{title_txt} — {desc_txt}");
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let on_tile_enter = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_tile_leave = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_tile_down = move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_tile_up = move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_dir_click = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(target.clone());
    };
    let tile_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let is_hov: bool = hovered_sig.get();
        let is_press: bool = pressed_sig.get();
        let surface: SurfaceColors =
            live_p.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, is_press);
        let tile_bg: Color = if is_hov || is_press {
            surface.get_bg()
        } else {
            live_p.get_background()
        };
        style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Grow(FlexFactor::One)
            Flex::AlignSelf(AlignSelf::Stretch)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Paint::Radius(Length::Number(live_g.get_radius_md()))
            Paint::Background(tile_bg)
            Paint::Border(Border::new(live_g.get_border_width(), surface.get_border()))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let badge_box_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(OVERVIEW_TAG_BADGE_SIZE))
            Height::Size(Length::Number(OVERVIEW_TAG_BADGE_SIZE))
            Flex::Shrink(FlexFactor::None)
            Paint::Radius(Length::Number(OVERVIEW_PILL_RADIUS))
            Paint::Background(live_p.get_primary())
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
        }
    };
    let badge_text_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Weight(FontWeight::Bold)
            Text::Color(live_p.get_primary_foreground())
            Text::Align(TextAlign::Center)
            Text::Overflow(TextOverflow::Clip)
        }
    };
    let title_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live_p.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let desc_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(live_p.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let arrow_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        style! {
            Flex::Shrink(FlexFactor::None)
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(live_p.get_muted_foreground())
            Text::Overflow(TextOverflow::Clip)
        }
    };
    let row_tertiary_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Layout::Overflow(Overflow::Hidden)
    };
    let column_quaternary_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_XS))
        Layout::Overflow(Overflow::Hidden)
    };
    let tile_node: NodeId = view! {
        row {
            bind_style: tile_style
            role: A11yRole::Link
            a11y_label: tile_a11y
            on_pointer_enter: on_tile_enter
            on_pointer_leave: on_tile_leave
            on_pointer_down: on_tile_down
            on_pointer_up: on_tile_up
            on_click: on_dir_click
            row {
                style: row_tertiary_style
                row {
                    bind_style: badge_box_style
                    text {
                        bind_style: badge_text_style
                        { badge_txt }
                    }
                }
                column {
                    style: column_quaternary_style
                    text {
                        bind_style: title_style
                        { title_txt }
                    }
                    text {
                        bind_style: desc_style
                        { desc_txt }
                    }
                }
            }
            text {
                bind_style: arrow_style
                { HOME_DIR_ARROW }
            }
        }
    };
    let mut ctx: Context = Context::current();
    ctx.on_pointer_cancel(tile_node, move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    });
    tile_node
}

/// Mounts a single categorized section block inside the overview quick-launch directory.
///
/// # Arguments
///
/// - `&'static str` - Section heading matching `ShowcaseRouteSpec::section`.
/// - `Signal<String>` - Active route signal mutated on tile click.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted section block, or `None` when the section has no non-overview routes.
pub(crate) fn mount_overview_section_block(
    section: &'static str,
    route_sig: Signal<String>,
    tokens: ThemeTokens,
) -> Option<NodeId> {
    let tiles: Vec<NodeId> = SHOWCASE_ROUTES
        .iter()
        .filter(|spec: &&ShowcaseRouteSpec| {
            spec.get_section() == section && spec.get_path() != ROUTE_OVERVIEW
        })
        .map(|spec: &ShowcaseRouteSpec| mount_overview_route_tile(spec, route_sig, tokens))
        .collect();
    if tiles.is_empty() {
        return None;
    }
    let count_badge: String = format!("{}", tiles.len());
    let grid_node: NodeId = mount_overview_uniform_grid(
        tiles,
        OVERVIEW_COMPACT_GRID_COLS,
        OVERVIEW_MEDIUM_GRID_COLS,
        OVERVIEW_DESKTOP_GRID_COLS,
    );
    let header_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    Some({
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let row_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_tertiary_style
                row {
                    style: row_secondary_style
                    text {
                        bind_style: header_style
                        { section }
                    }
                    EuvBadge {
                        label: count_badge
                        tone: EuvTone::Neutral
                        tokens: tokens
                    }
                }
                { grid_node }
            }
        }
    })
}

/// Mounts a concise runtime KPI card with reactive value text and contrast-safe surface tokens.
///
/// # Arguments
///
/// - `&str` - Upper KPI label.
/// - `String` - Static caption text.
/// - `NodeId` - Mounted value text node.
/// - `ThemeTokens` - Design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted KPI card node.
pub(crate) fn mount_overview_kpi_card(
    label: &str,
    caption: String,
    value_node: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let label_txt: String = label.to_string();
    let card_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::AlignSelf(AlignSelf::Stretch)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(live_p.get_card())
            Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
            Paint::Radius(Length::Number(live_g.get_radius_lg()))
        }
    };
    let label_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let cap_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    view! {
        column {
            bind_style: card_style
            text {
                bind_style: label_style
                { label_txt }
            }
            { value_node }
            text {
                bind_style: cap_style
                { caption }
            }
        }
    }
}

/// Mounts the executive Overview landing page with remote brand hero (`https://devhub.vip/pages/docs/img/euv.png`), live runtime KPI strip, categorized quick-launch cards, and framework highlights.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted overview page node.
pub(crate) fn mount_overview_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let route_sig: Signal<String> = state.get_route();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let hero_header_style = move || -> Style {
        let box_size: Size = vp_sig.get();
        let is_compact: bool = box_size.get_width() < 640.0;
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(if is_compact { SPACE_SM } else { SPACE_MD }))
        }
    };
    let hero_logo_style = move || -> Style {
        let viewport_size: Size = vp_sig.get();
        let size: f32 = if viewport_size.get_width() < 640.0 {
            OVERVIEW_LOGO_MOBILE_SIZE
        } else {
            OVERVIEW_LOGO_SIZE
        };
        style! {
            Width::Size(Length::Number(size))
            Height::Size(Length::Number(size))
            Flex::Shrink(FlexFactor::None)
        }
    };
    let hero_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Hidden)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_XL))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(live_p.get_card())
            Paint::Border(Border::new(live_g.get_border_width().max(1.0), live_p.get_primary().with_alpha(96)))
            Paint::Radius(Length::Number(live_g.get_radius_xl()))
        }
    };
    let headline_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(20.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(live.get_palette().get_card_foreground())
        }
    };
    let hero_desc_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.5))
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let kpi_val_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(17.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(live.get_palette().get_card_foreground())
        }
    };
    let theme_kpi_text = move || -> String {
        let scheme: DesignScheme = scheme_sig.get();
        let mode: ThemeMode = mode_sig.get();
        format!("{} ({mode:?})", scheme.as_str())
    };
    let theme_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { theme_kpi_text }
        }
    };
    let render_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { KPI_RENDER_VAL }
        }
    };
    let modules_val: String = format!("{} Routes", SHOWCASE_ROUTES.len());
    let modules_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { modules_val }
        }
    };
    let targets_val_node: NodeId = view! {
        text {
            bind_style: kpi_val_style
            { KPI_TARGETS_VAL }
        }
    };
    let kpi_cards: Vec<NodeId> = vec![
        mount_overview_kpi_card(
            KPI_THEME_LABEL,
            KPI_THEME_CAP.to_string(),
            theme_val_node,
            tokens,
        ),
        mount_overview_kpi_card(
            KPI_RENDER_LABEL,
            KPI_RENDER_CAP.to_string(),
            render_val_node,
            tokens,
        ),
        mount_overview_kpi_card(
            KPI_MODULES_LABEL,
            KPI_MODULES_CAP.to_string(),
            modules_val_node,
            tokens,
        ),
        mount_overview_kpi_card(
            KPI_TARGETS_LABEL,
            KPI_TARGETS_CAP.to_string(),
            targets_val_node,
            tokens,
        ),
    ];
    let kpi_strip: NodeId = mount_overview_uniform_grid(
        kpi_cards,
        OVERVIEW_COMPACT_GRID_COLS,
        OVERVIEW_MEDIUM_GRID_COLS,
        OVERVIEW_DESKTOP_GRID_COLS,
    );
    let sections: [&'static str; 5] = [
        NAV_SEC_CONTENT,
        NAV_SEC_COMPONENTS,
        NAV_SEC_PLATFORM,
        NAV_SEC_ENGINES,
        NAV_SEC_START,
    ];
    let section_blocks: Vec<NodeId> = sections
        .iter()
        .filter_map(|sec: &&'static str| mount_overview_section_block(sec, route_sig, tokens))
        .collect();
    let highlight_card_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::AlignSelf(AlignSelf::Stretch)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
    };
    let highlight_cards: Vec<NodeId> = HIGHLIGHT_TITLES
        .iter()
        .zip(HIGHLIGHT_BODIES.iter())
        .map(|(title, body): (&&str, &&str)| {
            let title_str: String = (*title).to_string();
            let body_str: String = (*body).to_string();
            let body_style = move || -> Style {
                let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(13.0))
                    Text::Color(live.get_palette().get_muted_foreground())
                }
            };
            view! {
                EuvCard {
                    title: title_str
                    tokens: tokens
                    style: highlight_card_style
                    text {
                        bind_style: body_style
                        { body_str }
                    }
                }
            }
        })
        .collect();
    let highlight_grid: NodeId = mount_overview_uniform_grid(
        highlight_cards,
        OVERVIEW_COMPACT_GRID_COLS,
        OVERVIEW_MEDIUM_GRID_COLS,
        OVERVIEW_HIGHLIGHTS_DESKTOP_COLS,
    );
    let on_open_charts = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_CHARTS.to_string());
    };
    let on_open_markdown = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_MARKDOWN.to_string());
    };
    let on_open_3d = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_GAME_3D.to_string());
    };
    let on_open_water = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_WATER.to_string());
    };
    let on_open_stress = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_STRESS.to_string());
    };
    let on_open_themes = move |_: &Event| {
        let _: bool = route_sig.set_if_changed(ROUTE_THEMES.to_string());
    };
    let on_open_github = move |_: &Event| {
        let _: bool = SystemCapabilities::open_external_url(PROJECT_GITHUB_URL);
    };
    let on_open_github_link = move |_: &Event| {
        let _: bool = SystemCapabilities::open_external_url(PROJECT_GITHUB_URL);
    };
    let github_hovered: Signal<bool> = Signal::new(false);
    let on_github_enter = move |_: &Event| {
        let _: bool = github_hovered.set_if_changed(true);
    };
    let on_github_leave = move |_: &Event| {
        let _: bool = github_hovered.set_if_changed(false);
    };
    let github_bar_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live.get_palette();
        let live_geometry: ThemeGeometry = live.get_geometry();
        let is_hov: bool = github_hovered.get();
        let surf: SurfaceColors =
            live_palette.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, false);
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(live_geometry.get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(live_geometry.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let github_url_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live.get_palette();
        let link_fg: Color = live_palette
            .readable_foreground_with(live_palette.get_primary(), live_palette.get_card());
        style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignSelf(AlignSelf::Center)
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(link_fg)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let github_arrow_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignSelf(AlignSelf::Center)
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live.get_palette().get_muted_foreground())
            Text::Overflow(TextOverflow::Clip)
        }
    };
    let github_left_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Layout::Overflow(Overflow::Hidden)
    };
    let hero_brand_logo: ImageBuffer = EuvBrandLogo::image();
    let column_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_XS))
        Layout::Overflow(Overflow::Hidden)
    };
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_LG))
    };
    let state_ver_badge: ShowcaseState = state.clone();
    let ver_badge_slot = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let ver_label: String =
            overview_hero_version_badge_for(&state_ver_badge.effective_release_version());
        vec![view! {
            EuvBadge {
                label: ver_label
                tone: EuvTone::Primary
                tokens: live_tok
            }
        }]
    };
    let ver_badge_host_style: Style = style! {
        Width::Size(Length::FitContent)
        Flex::Shrink(FlexFactor::None)
    };
    view! {
        EuvPage {
            title: OVERVIEW_TITLE.to_string()
            subtitle: OVERVIEW_SUBTITLE.to_string()
            tokens: tokens
            view {
                bind_style: hero_style
                row {
                    bind_style: hero_header_style
                    image {
                        source: hero_brand_logo
                        bind_style: hero_logo_style
                    }
                    column {
                        style: column_style
                        row {
                            style: row_style
                            view {
                                style: ver_badge_host_style
                                bind_children: ver_badge_slot
                            }
                            EuvBadge {
                                label: HERO_BADGE_ZERO_WV.to_string()
                                tone: EuvTone::Success
                                tokens: tokens
                            }
                            EuvBadge {
                                label: HERO_BADGE_TARGETS.to_string()
                                tone: EuvTone::Neutral
                                tokens: tokens
                            }
                            EuvBadge {
                                label: HERO_BADGE_FREEZE.to_string()
                                tone: EuvTone::Warning
                                tokens: tokens
                            }
                        }
                        text {
                            bind_style: headline_style
                            { HERO_HEADLINE }
                        }
                    }
                }
                text {
                    bind_style: hero_desc_style
                    { HERO_DESCRIPTION }
                }
                row {
                    bind_style: github_bar_style
                    role: A11yRole::Link
                    a11y_label: OVERVIEW_GITHUB_LINK_A11Y.to_string()
                    on_pointer_enter: on_github_enter
                    on_pointer_leave: on_github_leave
                    on_click: on_open_github_link
                    row {
                        style: github_left_style
                        EuvBadge {
                            label: OVERVIEW_GITHUB_BADGE.to_string()
                            tone: EuvTone::Neutral
                            tokens: tokens
                        }
                        text {
                            bind_style: github_url_style
                            { PROJECT_GITHUB_URL }
                        }
                    }
                    text {
                        bind_style: github_arrow_style
                        { HOME_DIR_ARROW }
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: BTN_OPEN_GITHUB.to_string()
                        tokens: tokens
                        small()
                        on_click: on_open_github
                    }
                    EuvButton {
                        label: BTN_OPEN_CHARTS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_charts
                    }
                    EuvButton {
                        label: BTN_OPEN_MARKDOWN.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_markdown
                    }
                    EuvButton {
                        label: BTN_OPEN_3D_RT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_3d
                    }
                    EuvButton {
                        label: BTN_OPEN_WATER.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_water
                    }
                    EuvButton {
                        label: BTN_OPEN_STRESS_LAB.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_stress
                    }
                    EuvButton {
                        label: BTN_OPEN_THEMES.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_open_themes
                    }
                }
            }
            { kpi_strip }
            EuvSection {
                title: HOME_DIR_TITLE.to_string()
                tokens: tokens
                subtitle: HOME_DIR_SUBTITLE
                column {
                    style: column_secondary_style
                    ..section_blocks
                }
            }
            EuvSection {
                title: HIGHLIGHTS_TITLE.to_string()
                tokens: tokens
                subtitle: HIGHLIGHTS_SUBTITLE
                { highlight_grid }
            }
        }
    }
}
