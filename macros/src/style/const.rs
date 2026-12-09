/// Legacy style property keys rejected with explicit keyless type migration hints.
pub(crate) const LEGACY_STYLE_KEY_HINTS: &[(&str, &str)] = &[
    ("direction", "FlexDirection::Row or FlexDirection::Column"),
    ("display", "Display::Flex, Display::Grid, or Display::None"),
    (
        "position",
        "Position::Relative, Position::Absolute, or Position::Fixed",
    ),
    ("inset", "Inset::new(top, right, bottom, left)"),
    ("width", "Width::new(...)"),
    ("height", "Height::new(...)"),
    ("min_width", "MinWidth::new(...)"),
    ("min_height", "MinHeight::new(...)"),
    ("max_width", "MaxWidth::new(...)"),
    ("max_height", "MaxHeight::new(...)"),
    ("flex_basis", "FlexBasis::new(...)"),
    ("aspect_ratio", "AspectRatio::new(...)"),
    ("padding", "Padding::new(...)"),
    ("margin", "Margin::new(...)"),
    ("gap", "Gap::new(...)"),
    ("row_gap", "RowGap::new(...)"),
    ("column_gap", "ColumnGap::new(...)"),
    ("background", "Background::new(...)"),
    ("gradient", "LinearGradient::new(...)"),
    ("shadow", "Shadow::new(...)"),
    ("focus_ring", "FocusRing::new(width, color)"),
    ("cursor", "CursorIcon::Pointer"),
    (
        "pointer_events",
        "PointerEvents::None or PointerEvents::Auto",
    ),
    ("stop_scroll_propagation", "StopScrollPropagation::new(...)"),
    ("stop_event_propagation", "StopEventPropagation::new(...)"),
    ("color", "TextColor::new(...)"),
    ("radius", "Radius::new(...) or CornerRadius::all(...)"),
    ("align", "AlignItems::Center"),
    ("align_self", "AlignSelf::Stretch"),
    ("justify", "JustifyContent::SpaceBetween"),
    ("flex_grow", "FlexGrow::new(...)"),
    ("flex_shrink", "FlexShrink::new(...)"),
    ("flex_wrap", "FlexWrap::Wrap"),
    ("overflow", "Overflow::Hidden or Overflow::Scroll"),
    ("font_size", "FontSize::new(...)"),
    ("font_weight", "FontWeight::SemiBold"),
    ("font_family", "FontFamily::Sans or FontFamily::Monospace"),
    ("line_height", "LineHeight::new(...)"),
    ("letter_spacing", "LetterSpacing::new(...)"),
    ("italic", "Italic::new(...)"),
    ("underline", "Underline::new(...)"),
    ("strikethrough", "Strikethrough::new(...)"),
    ("text_align", "TextAlign::Center"),
    ("text_overflow", "TextOverflow::Ellipsis"),
    ("selectable", "Selectable::new(...)"),
    ("text_select", "TextSelectMode::SelectAndCopy"),
    ("selection_color", "SelectionColor::new(...)"),
    ("opacity", "Opacity::new(...)"),
    ("z_index", "ZIndex::new(...)"),
    ("border", "Border::new(width, color)"),
    ("columns", "GridColumns::new(...)"),
    ("grid", "GridColumns::new(...)"),
];

/// Error message when a `style!` rule contains a disallowed semicolon.
pub(crate) const ERR_STYLE_UNEXPECTED_SEMI: &str =
    "unexpected `;` in `style!` — place each typed style rule on its own line without semicolons";

/// Error message when two `style!` statements appear on the same source line.
pub(crate) const ERR_STYLE_NEWLINE_REQUIRED: &str =
    "each typed style rule in `style!` must start on a new line";
