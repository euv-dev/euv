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
        .apply(Flex::Grow(3.0))
        .apply(Flex::Shrink(0.25))
        .apply(Flex::Basis(Length::Number(96.0)))
        .apply(Layout::Display(Display::Flex))
        .apply(Layout::Position(Position::Fixed))
        .apply(Layout::Overflow(Overflow::Scroll))
        .apply(Layout::ZIndex(42))
        .apply(Layout::GridColumns(4))
        .apply(Layout::Transform(tf))
        .apply(StyleSize::Width(Length::Number(400.0)))
        .apply(StyleSize::Height(Length::FitContent))
        .apply(StyleSize::MinWidth(Length::Number(100.0)))
        .apply(StyleSize::MinHeight(Length::Number(48.0)))
        .apply(StyleSize::MaxWidth(Length::Percent(90.0)))
        .apply(StyleSize::MaxHeight(Length::ViewportHeight(80.0)))
        .apply(StyleSize::AspectRatio(16.0 / 9.0))
        .apply(Space::Padding(Edges::symmetric(8.0, 16.0)))
        .apply(Space::Margin(Edges::all(4.0)))
        .apply(Space::Gap(6.0))
        .apply(Space::RowGap(10.0))
        .apply(Space::ColumnGap(14.0))
        .apply(Space::Inset(inset))
        .apply(Paint::Background(bg))
        .apply(Paint::Gradient(grad))
        .apply(Paint::Border(border))
        .apply(Paint::FocusRing(ring))
        .apply(Paint::Radius(5.0))
        .apply(Paint::CornerRadius(corners))
        .apply(Paint::Shadow(shadow))
        .apply(Paint::Opacity(0.85))
        .apply(Text::Color(fg))
        .apply(Text::Size(15.0))
        .apply(Text::Weight(FontWeight::Bold))
        .apply(Text::Family(FontFamily::Serif))
        .apply(Text::Align(TextAlign::Right))
        .apply(Text::Overflow(TextOverflow::Clip))
        .apply(Text::LineHeight(1.6))
        .apply(Text::LetterSpacing(0.75))
        .apply(Text::Italic(true))
        .apply(Text::Underline(true))
        .apply(Text::Strikethrough(true))
        .apply(Text::Selectable(false))
        .apply(Text::SelectMode(TextSelectMode::All))
        .apply(Text::SelectionColor(sel))
        .apply(Interact::Cursor(CursorIcon::Grab))
        .apply(Interact::PointerEvents(PointerEvents::None))
        .apply(Interact::StopScroll(true))
        .apply(Interact::StopEvent(true));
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
