use super::*;

#[test]
fn style_seven_domain_enums_cover_every_property_and_match_fluent_builder_parity() {
    let bg: Color = Color::hex(0x0F172A);
    let fg: Color = Color::hex(0xF8FAFC);
    let accent: Color = Color::hex(0x38BDF8);
    let sel: Color = Color::rgba(56, 189, 248, 96);
    let grad: LinearGradient = LinearGradient::new(135.0, bg, accent);
    let border: Border = Border::new(1.5, accent);
    let ring: Border = Border::new(2.0, fg);
    let corners: CornerRadius = CornerRadius::new(2.0, 4.0, 6.0, 8.0);
    let shadow: Shadow = Shadow::new(1.0, 3.0, 10.0, 0.5, bg);
    let tf: Transform2D = Transform2D::new(4.0, -2.0, 1.25, 0.8, 0.5);
    let inset: Inset = Inset::new(Some(6.0), Some(8.0), Some(10.0), Some(12.0));
    let applied: Style = Style::default()
        .apply(Flex::Direction(FlexDirection::ColumnReverse))
        .apply(Flex::Wrap(FlexWrap::Wrap))
        .apply(Flex::AlignItems(AlignItems::End))
        .apply(Flex::AlignSelf(AlignSelf::Stretch))
        .apply(Flex::JustifyContent(JustifyContent::SpaceEvenly))
        .apply(Flex::Grow(FlexFactor::Number(3.0)))
        .apply(Flex::Shrink(FlexFactor::Number(0.25)))
        .apply(Flex::Basis(Length::Number(96.0)))
        .apply(Layout::Display(Display::Flex))
        .apply(Layout::Position(Position::Fixed))
        .apply(Layout::Overflow(Overflow::Scroll))
        .apply(Layout::ZIndex(ZIndex::Layer(42)))
        .apply(Layout::GridColumns(GridTracks::Count(4)))
        .apply(Layout::Transform(tf))
        .apply(Width::Size(Length::Number(400.0)))
        .apply(Height::Size(Length::FitContent))
        .apply(Width::Min(Length::Number(100.0)))
        .apply(Height::Min(Length::Number(48.0)))
        .apply(Width::Max(Length::Percent(90.0)))
        .apply(Height::Max(Length::ViewportHeight(80.0)))
        .apply(Aspect::Ratio(Ratio::Number(16.0 / 9.0)))
        .apply(Space::Padding(Edges::symmetric(8.0, 16.0)))
        .apply(Space::Margin(Edges::all(4.0)))
        .apply(Space::Gap(Length::Number(6.0)))
        .apply(Space::RowGap(Length::Number(10.0)))
        .apply(Space::ColumnGap(Length::Number(14.0)))
        .apply(Space::Inset(inset))
        .apply(Paint::Background(bg))
        .apply(Paint::Gradient(grad))
        .apply(Paint::Border(border))
        .apply(Paint::FocusRing(ring))
        .apply(Paint::Radius(Length::Number(5.0)))
        .apply(Paint::CornerRadius(corners))
        .apply(Paint::Shadow(shadow))
        .apply(Paint::Opacity(Opacity::Number(0.85)))
        .apply(Text::Color(fg))
        .apply(Text::Size(Length::Number(15.0)))
        .apply(Text::Weight(FontWeight::Bold))
        .apply(Text::Family(FontFamily::Serif))
        .apply(Text::Align(TextAlign::Right))
        .apply(Text::Overflow(TextOverflow::Clip))
        .apply(Text::LineHeight(LineHeight::Number(1.6)))
        .apply(Text::LetterSpacing(Length::Number(0.75)))
        .apply(Text::Italic(Toggle::On))
        .apply(Text::Underline(Toggle::On))
        .apply(Text::Strikethrough(Toggle::On))
        .apply(Text::Selectable(Toggle::Off))
        .apply(Text::SelectMode(TextSelectMode::All))
        .apply(Text::SelectionColor(sel))
        .apply(Interact::Cursor(CursorIcon::Grab))
        .apply(Interact::PointerEvents(PointerEvents::None))
        .apply(Interact::StopScroll(Toggle::On))
        .apply(Interact::StopEvent(Toggle::On));
    let fluent: Style = Style::default()
        .direction(FlexDirection::ColumnReverse)
        .wrap(FlexWrap::Wrap)
        .align(AlignItems::End)
        .align_self(AlignSelf::Stretch)
        .justify(JustifyContent::SpaceEvenly)
        .flex_grow(3.0)
        .flex_shrink(0.25)
        .flex_basis(Length::Number(96.0))
        .display(Display::Flex)
        .position(Position::Fixed)
        .overflow(Overflow::Scroll)
        .z_index(42)
        .grid(4)
        .transform(tf)
        .width(Length::Number(400.0))
        .height(Length::FitContent)
        .min_width(Length::Number(100.0))
        .min_height(Length::Number(48.0))
        .max_width(Length::Percent(90.0))
        .max_height(Length::ViewportHeight(80.0))
        .aspect_ratio(16.0 / 9.0)
        .padding(Edges::symmetric(8.0, 16.0))
        .margin(Edges::all(4.0))
        .gap(6.0)
        .row_gap(10.0)
        .column_gap(14.0)
        .inset(Some(6.0), Some(8.0), Some(10.0), Some(12.0))
        .background(bg)
        .gradient(grad)
        .border(1.5, accent)
        .focus_ring(ring)
        .radius(5.0)
        .corner_radius(corners)
        .shadow(shadow)
        .opacity(0.85)
        .color(fg)
        .font_size(15.0)
        .font_weight(FontWeight::Bold)
        .font_family(FontFamily::Serif)
        .text_align(TextAlign::Right)
        .text_overflow(TextOverflow::Clip)
        .line_height(1.6)
        .letter_spacing(0.75)
        .italic(true)
        .underline(true)
        .strikethrough(true)
        .selectable(false)
        .text_select(TextSelectMode::All)
        .selection_color(sel)
        .cursor(CursorIcon::Grab)
        .pointer_events(PointerEvents::None)
        .stop_scroll_propagation(true)
        .stop_event_propagation(true);
    assert_eq!(applied, fluent);
    assert_eq!(applied.get_layout().get_align_self(), AlignSelf::Stretch);
    assert_eq!(applied.get_layout().get_flex_basis(), Length::Number(96.0));
    assert_eq!(applied.get_paint().get_transform(), tf);
    assert_eq!(applied.get_paint().get_radius(), corners);
    assert_eq!(applied.get_paint().focus_ring_border(), Some(ring));
    assert!(applied.get_text().get_underline());
    assert!(applied.get_text().get_strikethrough());
    assert_eq!(
        applied.get_text().text_select_mode(),
        Some(TextSelectMode::All)
    );
}

#[test]
fn text_style_unset_selection_returns_none_mode_without_panic() {
    let mut style: TextStyle = TextStyle::default();
    assert_eq!(style.text_select_mode(), None);
    assert!(!style.get_selectable());
    let selected: TextStyle = *style.set_text_select(Some(TextSelectMode::All));
    assert_eq!(selected.text_select_mode(), Some(TextSelectMode::All));
    assert!(selected.get_selectable());
}

#[test]
fn style_length_number_and_event_types_resolve_and_dispatch_cleanly() {
    let viewport: Size = Size::new(1280.0, 720.0);
    assert_eq!(Length::Number(64.0).resolve(500.0, viewport), Some(64.0));
    assert_eq!(Length::Percent(50.0).resolve(500.0, viewport), Some(250.0));
    assert_eq!(Length::Auto.resolve(500.0, viewport), None);
    assert_eq!(Length::FitContent.resolve(500.0, viewport), None);
    let hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let hits_cb: Rc<Cell<u32>> = Rc::clone(&hits);
    let handler: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
        if matches!(ev.get_kind(), EventKind::Click(_)) {
            hits_cb.set(hits_cb.get() + 1);
        }
    }));
    let mut handlers: EventHandlers = EventHandlers::empty();
    let _: &mut EventHandlers = handlers.set_on_click(Some(handler));
    let click: Event = Event::new(NodeId::default(), EventKind::Click(Point::new(12.0, 24.0)));
    let resolved: EventHandler = handlers.handler_for(click.get_kind()).unwrap();
    (resolved.borrow_mut())(&click);
    assert_eq!(hits.get(), 1);
}

#[test]
fn style_typed_value_enums_cover_presets_bounds_and_non_finite_fallbacks() {
    assert_eq!(Length::Number(14.0).to_px_or(10.0), 14.0);
    assert_eq!(Length::Number(f32::NAN).to_px_or(10.0), 10.0);
    assert_eq!(Length::Percent(50.0).to_px_or(10.0), 10.0);
    assert_eq!(Length::Auto.to_px_or(12.0), 12.0);
    assert_eq!(FlexFactor::None.value(), 0.0);
    assert_eq!(FlexFactor::One.value(), 1.0);
    assert_eq!(FlexFactor::Number(2.5).value(), 2.5);
    assert_eq!(FlexFactor::Number(-3.0).value(), 0.0);
    assert_eq!(FlexFactor::Number(f32::NAN).value(), 0.0);
    assert_eq!(Opacity::Transparent.factor(), 0.0);
    assert_eq!(Opacity::Opaque.factor(), 1.0);
    assert_eq!(Opacity::Number(0.5).factor(), 0.5);
    assert_eq!(Opacity::Number(2.0).factor(), 1.0);
    assert_eq!(Opacity::Number(f32::NAN).factor(), 0.0);
    assert!((Opacity::Percent(50.0).factor() - 0.5).abs() < 1e-6);
    assert_eq!(Opacity::Percent(-10.0).factor(), 0.0);
    assert_eq!(LineHeight::Normal.multiplier(), 1.4);
    assert_eq!(LineHeight::Tight.multiplier(), 1.2);
    assert_eq!(LineHeight::Relaxed.multiplier(), 1.6);
    assert_eq!(LineHeight::Number(1.8).multiplier(), 1.8);
    assert_eq!(LineHeight::Number(0.1).multiplier(), 0.5);
    assert_eq!(LineHeight::Number(f32::INFINITY).multiplier(), 1.4);
    assert_eq!(Ratio::Square.value(), Some(1.0));
    assert!((Ratio::Wide.value().unwrap() - (16.0 / 9.0)).abs() < 1e-6);
    assert!((Ratio::Classic.value().unwrap() - (4.0 / 3.0)).abs() < 1e-6);
    assert_eq!(Ratio::Number(2.0).value(), Some(2.0));
    assert_eq!(Ratio::Number(0.0).value(), None);
    assert_eq!(Ratio::Number(f32::NAN).value(), None);
    assert_eq!(Ratio::Fraction(8.0, 4.0).value(), Some(2.0));
    assert_eq!(Ratio::Fraction(8.0, 0.0).value(), None);
    assert_eq!(Ratio::Fraction(f32::MAX, f32::MIN_POSITIVE).value(), None);
    assert_eq!(ZIndex::Base.level(), 0);
    assert_eq!(ZIndex::Layer(-5).level(), -5);
    assert_eq!(GridTracks::Single.count(), 1);
    assert_eq!(GridTracks::Count(0).count(), 1);
    assert_eq!(GridTracks::Count(3).count(), 3);
    assert!(!Toggle::Off.is_on());
    assert!(Toggle::On.is_on());
    assert_eq!(Toggle::from_bool(true), Toggle::On);
    assert_eq!(Toggle::from_bool(false), Toggle::Off);
    assert_eq!(Toggle::from(true), Toggle::On);
    assert_eq!(Toggle::from(false), Toggle::Off);
    let applied_invalid: Style = Style::default()
        .apply(Aspect::Ratio(Ratio::Number(-1.0)))
        .apply(Text::Selectable(Toggle::On))
        .apply(Text::Size(Length::Auto))
        .apply(Flex::Grow(FlexFactor::One))
        .apply(Flex::Shrink(FlexFactor::None))
        .apply(Layout::ZIndex(ZIndex::Base))
        .apply(Layout::GridColumns(GridTracks::Single))
        .apply(Paint::Opacity(Opacity::Opaque))
        .apply(Text::LineHeight(LineHeight::Normal));
    assert_eq!(applied_invalid.get_layout().aspect_ratio_value(), None);
    assert_eq!(
        applied_invalid.get_text().text_select_mode(),
        Some(TextSelectMode::SelectAndCopy)
    );
    assert_eq!(applied_invalid.get_layout().get_grid_columns(), 1);
}

#[test]
fn style_merge_applies_all_overrides_including_direction_and_grid_col_span() {
    let mut base: Style = Style::default()
        .apply(Width::Size(Length::Number(240.0)))
        .apply(Height::Size(Length::Number(48.0)))
        .apply(Paint::Background(Color::rgb(12, 24, 36)))
        .apply(Text::Color(Color::rgb(240, 244, 248)))
        .apply(Layout::GridColumns(GridTracks::Count(4)));
    let _: &mut LayoutStyle = base.get_mut_layout().set_grid_col_span(1);
    let mut overrides: Style = Style::default()
        .apply(Paint::Background(Color::rgb(90, 10, 20)))
        .apply(Paint::CornerRadius(CornerRadius::all(14.0)))
        .apply(Text::Size(Length::Number(18.0)));
    let _: &mut LayoutStyle = overrides
        .get_mut_layout()
        .set_direction(LayoutDirection::Rtl)
        .set_grid_col_span(3);
    let merged: Style = base.merge(overrides);
    assert_eq!(merged.get_layout().get_width(), Length::Number(240.0));
    assert_eq!(merged.get_layout().get_height(), Length::Number(48.0));
    assert_eq!(merged.get_layout().get_grid_columns(), 4);
    assert_eq!(merged.get_layout().get_direction(), LayoutDirection::Rtl);
    assert_eq!(merged.get_layout().get_grid_col_span(), 3);
    assert_eq!(
        merged.get_paint().background_color(),
        Some(Color::rgb(90, 10, 20))
    );
    assert_eq!(merged.get_paint().get_radius(), CornerRadius::all(14.0));
    assert_eq!(merged.get_text().get_font_size(), 18.0);
    assert_eq!(merged.get_text().get_color(), Color::rgb(240, 244, 248));
}
