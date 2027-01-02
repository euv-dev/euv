/// Target architecture name excluded from inline hints on WebAssembly builds.
pub(crate) const TARGET_ARCH_WASM32: &str = "wasm32";

/// Legacy style property keys rejected with explicit subject-first enum migration hints.
pub(crate) const LEGACY_STYLE_KEY_HINTS: &[(&str, &str)] = &[
    (
        "direction",
        "Flex::Direction(FlexDirection::Row) or Flex::Direction(FlexDirection::Column)",
    ),
    (
        "display",
        "Layout::Display(Display::Flex), Layout::Display(Display::Grid), or Layout::Display(Display::None)",
    ),
    (
        "position",
        "Layout::Position(Position::Relative), Layout::Position(Position::Absolute), or Layout::Position(Position::Fixed)",
    ),
    (
        "inset",
        "Space::Inset(Inset::new(top, right, bottom, left))",
    ),
    ("width", "Width::Size(Length::Number(...))"),
    ("height", "Height::Size(Length::Number(...))"),
    ("min_width", "Width::Min(Length::Number(...))"),
    ("min_height", "Height::Min(Length::Number(...))"),
    ("max_width", "Width::Max(Length::Number(...))"),
    ("max_height", "Height::Max(Length::Number(...))"),
    ("flex_basis", "Flex::Basis(Length::Auto)"),
    ("aspect_ratio", "Aspect::Ratio(Ratio::Number(...))"),
    ("padding", "Space::Padding(Edges::all(...))"),
    ("margin", "Space::Margin(Edges::all(...))"),
    ("gap", "Space::Gap(Length::Number(...))"),
    ("row_gap", "Space::RowGap(Length::Number(...))"),
    ("column_gap", "Space::ColumnGap(Length::Number(...))"),
    ("background", "Paint::Background(Color::...)"),
    ("gradient", "Paint::Gradient(LinearGradient::new(...))"),
    ("shadow", "Paint::Shadow(Shadow::new(...))"),
    ("focus_ring", "Paint::FocusRing(Border::new(width, color))"),
    ("cursor", "Interact::Cursor(CursorIcon::Pointer)"),
    (
        "pointer_events",
        "Interact::PointerEvents(PointerEvents::None) or Interact::PointerEvents(PointerEvents::Auto)",
    ),
    (
        "stop_scroll_propagation",
        "Interact::StopScroll(Toggle::On)",
    ),
    ("stop_event_propagation", "Interact::StopEvent(Toggle::On)"),
    ("color", "Text::Color(Color::...)"),
    (
        "radius",
        "Paint::Radius(Length::Number(...)) or Paint::CornerRadius(CornerRadius::all(...))",
    ),
    ("align", "Flex::AlignItems(AlignItems::Center)"),
    ("align_self", "Flex::AlignSelf(AlignSelf::Stretch)"),
    (
        "justify",
        "Flex::JustifyContent(JustifyContent::SpaceBetween)",
    ),
    ("flex_grow", "Flex::Grow(FlexFactor::One)"),
    ("flex_shrink", "Flex::Shrink(FlexFactor::None)"),
    ("flex_wrap", "Flex::Wrap(FlexWrap::Wrap)"),
    (
        "overflow",
        "Layout::Overflow(Overflow::Hidden) or Layout::Overflow(Overflow::Scroll)",
    ),
    ("font_size", "Text::Size(Length::Number(...))"),
    ("font_weight", "Text::Weight(FontWeight::SemiBold)"),
    (
        "font_family",
        "Text::Family(FontFamily::Sans) or Text::Family(FontFamily::Monospace)",
    ),
    ("line_height", "Text::LineHeight(LineHeight::Number(...))"),
    ("letter_spacing", "Text::LetterSpacing(Length::Number(...))"),
    ("italic", "Text::Italic(Toggle::On)"),
    ("underline", "Text::Underline(Toggle::On)"),
    ("strikethrough", "Text::Strikethrough(Toggle::On)"),
    ("text_align", "Text::Align(TextAlign::Center)"),
    ("text_overflow", "Text::Overflow(TextOverflow::Ellipsis)"),
    ("selectable", "Text::Selectable(Toggle::On)"),
    (
        "text_select",
        "Text::SelectMode(TextSelectMode::SelectAndCopy)",
    ),
    ("selection_color", "Text::SelectionColor(Color::...)"),
    ("opacity", "Paint::Opacity(Opacity::Number(...))"),
    ("z_index", "Layout::ZIndex(ZIndex::Layer(...))"),
    ("border", "Paint::Border(Border::new(width, color))"),
    ("columns", "Layout::GridColumns(GridTracks::Count(...))"),
    ("grid", "Layout::GridColumns(GridTracks::Count(...))"),
    ("transform", "Layout::Transform(Transform2D::new(...))"),
];

/// Canonical subject-first style domain enum identifiers recognized inside `style!`.
pub(crate) const STYLE_DOMAIN_ENUMS: &[(&str, &str)] = &[
    ("Width", "Width"),
    ("Height", "Height"),
    ("Aspect", "Aspect"),
    ("Flex", "Flex"),
    ("Layout", "Layout"),
    ("Space", "Space"),
    ("Paint", "Paint"),
    ("Text", "Text"),
    ("Interact", "Interact"),
];

/// Crate root path segment emitted when qualifying `style!` domain enums.
pub(crate) const EUV_CRATE_IDENT: &str = "euv";

/// Removed inverted `Size::*` / `StyleSize::*` dimension rules mapped to subject-first replacements.
pub(crate) const LEGACY_SIZE_DOMAIN_HINTS: &[(&str, &str)] = &[
    ("Width", "Width::Size(Length::...)"),
    ("Height", "Height::Size(Length::...)"),
    ("MinWidth", "Width::Min(Length::...)"),
    ("MinHeight", "Height::Min(Length::...)"),
    ("MaxWidth", "Width::Max(Length::...)"),
    ("MaxHeight", "Height::Max(Length::...)"),
    ("AspectRatio", "Aspect::Ratio(Ratio::...)"),
];

/// Legacy bare enum rule types rejected inside `style!` mapped to their domain enum replacement.
pub(crate) const LEGACY_BARE_ENUM_HINTS: &[(&str, &str)] = &[
    ("Display", "Layout::Display"),
    ("Position", "Layout::Position"),
    ("FlexDirection", "Flex::Direction"),
    ("FlexWrap", "Flex::Wrap"),
    ("JustifyContent", "Flex::JustifyContent"),
    ("AlignItems", "Flex::AlignItems"),
    ("AlignSelf", "Flex::AlignSelf"),
    ("Overflow", "Layout::Overflow"),
    ("CursorIcon", "Interact::Cursor"),
    ("PointerEvents", "Interact::PointerEvents"),
    ("FontWeight", "Text::Weight"),
    ("FontFamily", "Text::Family"),
    ("TextAlign", "Text::Align"),
    ("TextOverflow", "Text::Overflow"),
    ("TextSelectMode", "Text::SelectMode"),
];

/// Legacy single-field wrappers and bare value structs rejected inside `style!` mapped to domain enum rules.
pub(crate) const LEGACY_WRAPPER_HINTS: &[(&str, &str)] = &[
    ("Width", "Width::Size(Length::...)"),
    ("Height", "Height::Size(Length::...)"),
    ("MinWidth", "Width::Min(Length::...)"),
    ("MinHeight", "Height::Min(Length::...)"),
    ("MaxWidth", "Width::Max(Length::...)"),
    ("MaxHeight", "Height::Max(Length::...)"),
    ("AspectRatio", "Aspect::Ratio(Ratio::...)"),
    ("FlexBasis", "Flex::Basis(Length::...)"),
    ("FlexGrow", "Flex::Grow(FlexFactor::...)"),
    ("FlexShrink", "Flex::Shrink(FlexFactor::...)"),
    ("Padding", "Space::Padding(Edges::...)"),
    ("Margin", "Space::Margin(Edges::...)"),
    ("Gap", "Space::Gap(Length::Number(...))"),
    ("RowGap", "Space::RowGap(Length::Number(...))"),
    ("ColumnGap", "Space::ColumnGap(Length::Number(...))"),
    ("Inset", "Space::Inset(Inset::new(...))"),
    ("ZIndex", "Layout::ZIndex(ZIndex::Layer(...))"),
    ("GridColumns", "Layout::GridColumns(GridTracks::Count(...))"),
    ("Transform2D", "Layout::Transform(Transform2D::new(...))"),
    ("Background", "Paint::Background(Color::...)"),
    (
        "LinearGradient",
        "Paint::Gradient(LinearGradient::new(...))",
    ),
    ("Border", "Paint::Border(Border::new(...))"),
    ("FocusRing", "Paint::FocusRing(Border::new(...))"),
    ("Radius", "Paint::Radius(Length::Number(...))"),
    ("CornerRadius", "Paint::CornerRadius(CornerRadius::...)"),
    ("Shadow", "Paint::Shadow(Shadow::new(...))"),
    ("Opacity", "Paint::Opacity(Opacity::Number(...))"),
    ("TextColor", "Text::Color(Color::...)"),
    ("FontSize", "Text::Size(Length::Number(...))"),
    ("LineHeight", "Text::LineHeight(LineHeight::Number(...))"),
    ("LetterSpacing", "Text::LetterSpacing(Length::Number(...))"),
    ("Italic", "Text::Italic(Toggle::On)"),
    ("Underline", "Text::Underline(Toggle::On)"),
    ("Strikethrough", "Text::Strikethrough(Toggle::On)"),
    ("Selectable", "Text::Selectable(Toggle::On)"),
    ("SelectionColor", "Text::SelectionColor(Color::...)"),
    ("StopScrollPropagation", "Interact::StopScroll(Toggle::On)"),
    ("StopEventPropagation", "Interact::StopEvent(Toggle::On)"),
];

/// Forbidden bare variant words rejected inside `style!` domain arguments mapped to their explicit enum type.
pub(crate) const FORBIDDEN_BARE_VARIANT_ARGS: &[(&str, &str, &str, &[&str])] = &[
    (
        "Flex",
        "Direction",
        "FlexDirection",
        &["Row", "Column", "RowReverse", "ColumnReverse"],
    ),
    ("Flex", "Wrap", "FlexWrap", &["NoWrap", "Wrap"]),
    (
        "Flex",
        "AlignItems",
        "AlignItems",
        &["Stretch", "Start", "Center", "End"],
    ),
    (
        "Flex",
        "AlignSelf",
        "AlignSelf",
        &["Auto", "Stretch", "Start", "Center", "End"],
    ),
    (
        "Flex",
        "JustifyContent",
        "JustifyContent",
        &[
            "Start",
            "Center",
            "End",
            "SpaceBetween",
            "SpaceAround",
            "SpaceEvenly",
        ],
    ),
    ("Flex", "Grow", "FlexFactor", &["None", "One"]),
    ("Flex", "Shrink", "FlexFactor", &["None", "One"]),
    ("Flex", "Basis", "Length", &["Auto", "FitContent"]),
    ("Width", "Size", "Length", &["Auto", "FitContent"]),
    ("Width", "Min", "Length", &["Auto", "FitContent"]),
    ("Width", "Max", "Length", &["Auto", "FitContent"]),
    ("Height", "Size", "Length", &["Auto", "FitContent"]),
    ("Height", "Min", "Length", &["Auto", "FitContent"]),
    ("Height", "Max", "Length", &["Auto", "FitContent"]),
    ("Aspect", "Ratio", "Ratio", &["Square", "Wide", "Classic"]),
    (
        "Layout",
        "Display",
        "Display",
        &["Flex", "Block", "Grid", "None"],
    ),
    (
        "Layout",
        "Position",
        "Position",
        &["Relative", "Absolute", "Fixed"],
    ),
    (
        "Layout",
        "Overflow",
        "Overflow",
        &["Visible", "Hidden", "Scroll"],
    ),
    ("Layout", "ZIndex", "ZIndex", &["Base"]),
    ("Layout", "GridColumns", "GridTracks", &["Single"]),
    ("Paint", "Opacity", "Opacity", &["Transparent", "Opaque"]),
    (
        "Text",
        "Weight",
        "FontWeight",
        &["Light", "Normal", "Medium", "SemiBold", "Bold"],
    ),
    (
        "Text",
        "Family",
        "FontFamily",
        &["Sans", "Monospace", "Serif"],
    ),
    ("Text", "Align", "TextAlign", &["Left", "Center", "Right"]),
    (
        "Text",
        "Overflow",
        "TextOverflow",
        &["Wrap", "Clip", "Ellipsis"],
    ),
    (
        "Text",
        "LineHeight",
        "LineHeight",
        &["Normal", "Tight", "Relaxed"],
    ),
    ("Text", "Italic", "Toggle", &["Off", "On"]),
    ("Text", "Underline", "Toggle", &["Off", "On"]),
    ("Text", "Strikethrough", "Toggle", &["Off", "On"]),
    ("Text", "Selectable", "Toggle", &["Off", "On"]),
    (
        "Text",
        "SelectMode",
        "TextSelectMode",
        &["None", "SelectAndCopy", "All"],
    ),
    (
        "Interact",
        "Cursor",
        "CursorIcon",
        &[
            "Default",
            "Pointer",
            "Text",
            "Crosshair",
            "Move",
            "NotAllowed",
            "EwResize",
            "NsResize",
            "Grab",
            "Grabbing",
        ],
    ),
    (
        "Interact",
        "PointerEvents",
        "PointerEvents",
        &["Auto", "None"],
    ),
    ("Interact", "StopScroll", "Toggle", &["Off", "On"]),
    ("Interact", "StopEvent", "Toggle", &["Off", "On"]),
];

/// Expected typed enum wrapper hint when a raw numeric or boolean literal is passed directly to a style domain rule.
pub(crate) const DOMAIN_LITERAL_ENUM_HINTS: &[(&str, &str, &str)] = &[
    ("Width", "Size", "Length::Number(...)"),
    ("Width", "Min", "Length::Number(...)"),
    ("Width", "Max", "Length::Number(...)"),
    ("Height", "Size", "Length::Number(...)"),
    ("Height", "Min", "Length::Number(...)"),
    ("Height", "Max", "Length::Number(...)"),
    ("Aspect", "Ratio", "Ratio::Number(...) or Ratio::Wide"),
    ("Flex", "Grow", "FlexFactor::One or FlexFactor::Number(...)"),
    (
        "Flex",
        "Shrink",
        "FlexFactor::None or FlexFactor::Number(...)",
    ),
    ("Flex", "Basis", "Length::Number(...) or Length::Auto"),
    ("Layout", "ZIndex", "ZIndex::Layer(...) or ZIndex::Base"),
    (
        "Layout",
        "GridColumns",
        "GridTracks::Count(...) or GridTracks::Single",
    ),
    ("Space", "Gap", "Length::Number(...)"),
    ("Space", "RowGap", "Length::Number(...)"),
    ("Space", "ColumnGap", "Length::Number(...)"),
    ("Paint", "Radius", "Length::Number(...)"),
    (
        "Paint",
        "Opacity",
        "Opacity::Number(...) or Opacity::Percent(...)",
    ),
    ("Text", "Size", "Length::Number(...)"),
    (
        "Text",
        "LineHeight",
        "LineHeight::Number(...) or LineHeight::Normal",
    ),
    ("Text", "LetterSpacing", "Length::Number(...)"),
    ("Text", "Italic", "Toggle::On or Toggle::Off"),
    ("Text", "Underline", "Toggle::On or Toggle::Off"),
    ("Text", "Strikethrough", "Toggle::On or Toggle::Off"),
    ("Text", "Selectable", "Toggle::On or Toggle::Off"),
    ("Interact", "StopScroll", "Toggle::On or Toggle::Off"),
    ("Interact", "StopEvent", "Toggle::On or Toggle::Off"),
];

/// Legacy inverted size domain names rejected inside `style!`.
pub(crate) const LEGACY_SIZE_DOMAIN_NAMES: &[&str] = &["Size", "StyleSize"];

/// Legacy single-field wrapper constructor identifier (`::new`).
pub(crate) const LEGACY_WRAPPER_NEW_METHOD: &str = "new";

/// Error message when a `style!` rule contains a disallowed semicolon.
pub(crate) const ERR_STYLE_UNEXPECTED_SEMI: &str =
    "unexpected `;` in `style!` — place each typed style rule on its own line without semicolons";

/// Error message when two `style!` statements appear on the same source line.
pub(crate) const ERR_STYLE_NEWLINE_REQUIRED: &str =
    "each typed style rule in `style!` must start on a new line";
