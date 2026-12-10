use super::*;

/// Paints a downward disclosure chevron centered inside `bounds` using the live muted foreground token.
///
/// # Arguments
///
/// - `ThemeTokens` - Fallback theme tokens resolved via `live_tokens_untracked`.
/// - `Rect` - Canvas bounds.
/// - `&mut DisplayList` - Target display list.
pub(crate) fn paint_selector_chevron(
    base_tokens: ThemeTokens,
    bounds: Rect,
    display_list: &mut DisplayList,
) {
    let chevron_color: Color = live_tokens_untracked(base_tokens)
        .get_palette()
        .get_muted_foreground();
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    display_list.push(DrawCommand::Line {
        from: Point::new(cx - 4.0, cy - 2.0),
        to: Point::new(cx, cy + 2.5),
        color: chevron_color,
        width: 1.6,
    });
    display_list.push(DrawCommand::Line {
        from: Point::new(cx, cy + 2.5),
        to: Point::new(cx + 4.0, cy - 2.0),
        color: chevron_color,
        width: 1.6,
    });
}

/// Checks whether `query` matches `haystack` case-insensitively (empty query always matches).
///
/// # Arguments
///
/// - `&str` - Candidate text.
/// - `&str` - Search filter query.
///
/// # Returns
///
/// - `bool` - Whether `haystack` matches `query`.
pub(crate) fn selector_matches_query(haystack: &str, query: &str) -> bool {
    let trimmed: &str = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    if haystack.is_ascii() && trimmed.is_ascii() {
        contains_ascii_ignore_case(haystack, trimmed)
    } else {
        haystack.to_lowercase().contains(&trimmed.to_lowercase())
    }
}

/// Renders a crisp leading color swatch, vector icon, or avatar node for a `EuvRichSelectOption`.
///
/// # Arguments
///
/// - `&EuvRichSelectOption` - Rich option descriptor.
/// - `ThemeTokens` - Active live theme tokens.
/// - `Color` - Paired foreground ink color for icon tinting.
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted leading visual node, or `None` if no adornment is set.
pub(crate) fn build_rich_leading_node(
    option: &EuvRichSelectOption,
    tokens: ThemeTokens,
    icon_fg: Color,
) -> Option<NodeId> {
    if let Some(swatch_color) = option.swatch_color() {
        let border_color: Color = tokens.get_palette().get_border();
        let swatch_style: Style = style! {
            Width::Size(Length::Number(RICH_SELECT_SWATCH_SIZE))
            Height::Size(Length::Number(RICH_SELECT_SWATCH_SIZE))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(swatch_color)
            Paint::Border(Border::new(1.0, border_color))
            Paint::Radius(Length::Number(RADIUS_PILL))
        };
        let swatch_node: NodeId = view! {
            view {
                style: swatch_style
            }
        };
        return Some(swatch_node);
    }
    if let Some(icon_name) = option.icon_name() {
        let icon_override: Style = style! {
            Text::Color(icon_fg)
            Flex::Shrink(FlexFactor::None)
        };
        let icon_node: NodeId = view! {
            EuvIcon {
                symbol: String::new()
                size: 16.0
                icon: Some(icon_name)
                style: Some(icon_override)
            }
        };
        return Some(icon_node);
    }
    if !option.get_avatar().trim().is_empty() {
        let avatar_node: NodeId = view! {
            EuvAvatar {
                initials: option.get_avatar().clone()
                size: 20.0
                tokens: tokens
            }
        };
        return Some(avatar_node);
    }
    None
}
