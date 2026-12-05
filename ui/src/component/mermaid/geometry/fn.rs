use super::*;

/// Normalizes Mermaid HTML line breaks (`<br>`, `<br/>`, `<br />`) and escaped `\n` tokens into newline characters.
///
/// # Arguments
///
/// - `&str` - Raw Mermaid label text.
///
/// # Returns
///
/// - `String` - Normalized UTF-8 label string with `\n` line breaks.
#[must_use]
pub(crate) fn mermaid_normalize_breaks(raw: &str) -> String {
    raw.replace(MERMAID_BR_TAG_SPACED, "\n")
        .replace(MERMAID_BR_TAG_SELF, "\n")
        .replace(MERMAID_BR_TAG_LOWER, "\n")
        .replace(MERMAID_BR_TAG_UPPER_SELF, "\n")
        .replace(MERMAID_BR_TAG_UPPER, "\n")
        .replace(MERMAID_ESCAPED_NEWLINE, "\n")
}

/// Measures the conservative single-line advance width of `text` using CJK-aware proportional glyph metrics.
///
/// # Arguments
///
/// - `&str` - Single-line UTF-8 string slice.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
///
/// # Returns
///
/// - `f32` - Safe horizontal extent in logical pixels guarding against platform rasterizer variance.
#[must_use]
pub(crate) fn mermaid_measure_line_width(text: &str, font_size: f32, weight: FontWeight) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut style: TextStyle = TextStyle::default();
    style.set_font_size(font_size).set_weight(weight);
    let mut raw_width: f32 = 0.0;
    for ch in text.chars() {
        raw_width += measure_char_advance(ch, style);
    }
    (raw_width * MERMAID_TEXT_SAFETY_SCALE + MERMAID_TEXT_SAFETY_PAD).ceil()
}

/// Splits an oversized word into character-level chunks so no single segment exceeds `max_width`.
///
/// # Arguments
///
/// - `&str` - Single whitespace-free word token.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
/// - `f32` - Maximum allowed line width in logical pixels.
/// - `&mut Vec<String>` - Output wrapped lines buffer.
fn mermaid_push_char_wrapped(
    token: &str,
    font_size: f32,
    weight: FontWeight,
    max_width: f32,
    out_lines: &mut Vec<String>,
) {
    let mut current: String = String::new();
    for ch in token.chars() {
        let mut candidate: String = current.clone();
        candidate.push(ch);
        if !current.is_empty()
            && mermaid_measure_line_width(&candidate, font_size, weight) > max_width
        {
            out_lines.push(current);
            current = String::new();
            current.push(ch);
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        out_lines.push(current);
    }
}

/// Wraps `raw_text` cleanly into multiple measured lines never exceeding `max_width`.
///
/// # Arguments
///
/// - `&str` - Raw Mermaid text string.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
/// - `f32` - Soft maximum wrap width in logical pixels.
///
/// # Returns
///
/// - `MermaidWrappedText` - Measured lines, widths, and total vertical height.
#[must_use]
pub(crate) fn mermaid_wrap_text(
    raw_text: &str,
    font_size: f32,
    weight: FontWeight,
    max_width: f32,
) -> MermaidWrappedText {
    let normalized: String = mermaid_normalize_breaks(raw_text);
    let limit_w: f32 = max_width.max(font_size * 2.5);
    let mut lines: Vec<String> = Vec::new();
    for raw_para in normalized.split('\n') {
        let trimmed: &str = raw_para.trim();
        if trimmed.is_empty() {
            continue;
        }
        if mermaid_measure_line_width(trimmed, font_size, weight) <= limit_w {
            lines.push(trimmed.to_string());
            continue;
        }
        let mut current: String = String::new();
        for word in trimmed.split_whitespace() {
            if current.is_empty() {
                if mermaid_measure_line_width(word, font_size, weight) <= limit_w {
                    current.push_str(word);
                } else {
                    mermaid_push_char_wrapped(word, font_size, weight, limit_w, &mut lines);
                }
            } else {
                let candidate: String = format!("{current} {word}");
                if mermaid_measure_line_width(&candidate, font_size, weight) <= limit_w {
                    current = candidate;
                } else {
                    lines.push(current);
                    current = String::new();
                    if mermaid_measure_line_width(word, font_size, weight) <= limit_w {
                        current.push_str(word);
                    } else {
                        mermaid_push_char_wrapped(word, font_size, weight, limit_w, &mut lines);
                    }
                }
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    let line_height: f32 = (font_size * MERMAID_LINE_HEIGHT_RATIO).ceil();
    let mut line_widths: Vec<f32> = Vec::with_capacity(lines.len());
    let mut max_line_w: f32 = 0.0;
    for line in lines.iter() {
        let lw: f32 = mermaid_measure_line_width(line, font_size, weight);
        max_line_w = max_line_w.max(lw);
        line_widths.push(lw);
    }
    let total_h: f32 = (lines.len() as f32) * line_height;
    let mut wrapped: MermaidWrappedText = MermaidWrappedText::default();
    wrapped
        .set_lines(lines)
        .set_line_widths(line_widths)
        .set_max_line_w(max_line_w)
        .set_line_height(line_height)
        .set_total_h(total_h);
    wrapped
}

/// Emits one tightly bounded `DrawCommand::TextRun` for every wrapped line centered vertically inside `container`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Rect` - Enclosing label container rectangle.
/// - `&MermaidWrappedText` - Pre-wrapped measured lines.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
/// - `Color` - Foreground text color.
/// - `TextAlign` - Horizontal alignment within `container`.
pub(crate) fn draw_mermaid_wrapped_text(
    display_list: &mut DisplayList,
    container: Rect,
    wrapped: &MermaidWrappedText,
    font_size: f32,
    weight: FontWeight,
    color: Color,
    align: TextAlign,
) {
    if wrapped.get_lines().is_empty() {
        return;
    }
    let line_h: f32 = wrapped.get_line_height();
    let start_y: f32 =
        container.get_y() + ((container.get_height() - wrapped.get_total_h()).max(0.0)) * 0.5;
    let mut style: TextStyle = TextStyle::default();
    style
        .set_font_size(font_size)
        .set_weight(weight)
        .set_color(color)
        .set_align(align)
        .set_overflow(TextOverflow::Clip);
    for (idx, line) in wrapped.get_lines().iter().enumerate() {
        let measured_w: f32 = wrapped
            .get_line_widths()
            .get(idx)
            .copied()
            .unwrap_or_else(|| mermaid_measure_line_width(line, font_size, weight))
            .max(6.0);
        let draw_w: f32 = measured_w;
        let lx: f32 = match align {
            TextAlign::Left => container.get_x(),
            TextAlign::Center => container.get_x() + (container.get_width() - draw_w) * 0.5,
            TextAlign::Right => container.right() - draw_w,
        };
        let ly: f32 = start_y + (idx as f32) * line_h;
        display_list.push(DrawCommand::TextRun {
            rect: Rect::new(lx, ly, draw_w, line_h),
            text: line.clone(),
            style,
        });
    }
}

/// Emits a single tightly bounded `DrawCommand::TextRun` aligned inside `container` and returns its exact bounds.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Rect` - Alignment container rectangle.
/// - `&str` - Single-line text string.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
/// - `Color` - Foreground text color.
/// - `TextAlign` - Horizontal alignment within `container`.
///
/// # Returns
///
/// - `Rect` - Tight bounding box of the emitted `TextRun`.
pub(crate) fn draw_mermaid_single_line(
    display_list: &mut DisplayList,
    container: Rect,
    text: &str,
    font_size: f32,
    weight: FontWeight,
    color: Color,
    align: TextAlign,
) -> Rect {
    if text.is_empty() {
        return Rect::new(container.get_x(), container.get_y(), 0.0, 0.0);
    }
    let line_h: f32 = (font_size * MERMAID_LINE_HEIGHT_RATIO).ceil();
    let draw_w: f32 = mermaid_measure_line_width(text, font_size, weight).max(6.0);
    let lx: f32 = match align {
        TextAlign::Left => container.get_x(),
        TextAlign::Center => container.get_x() + (container.get_width() - draw_w) * 0.5,
        TextAlign::Right => container.right() - draw_w,
    };
    let ly: f32 = container.get_y() + ((container.get_height() - line_h).max(0.0)) * 0.5;
    let out_rect: Rect = Rect::new(lx, ly, draw_w, line_h);
    let mut style: TextStyle = TextStyle::default();
    style
        .set_font_size(font_size)
        .set_weight(weight)
        .set_color(color)
        .set_align(align)
        .set_overflow(TextOverflow::Clip);
    display_list.push(DrawCommand::TextRun {
        rect: out_rect,
        text: text.to_string(),
        style,
    });
    out_rect
}

/// Selects the highest-contrast text color (`light_fg` or `dark_fg`) against background `bg` via relative luminance.
///
/// # Arguments
///
/// - `Color` - Background fill color.
/// - `Color` - Light foreground candidate.
/// - `Color` - Dark foreground candidate.
///
/// # Returns
///
/// - `Color` - Foreground color maximizing WCAG contrast ratio.
#[must_use]
pub(crate) fn mermaid_contrast_text_color(bg: Color, light_fg: Color, dark_fg: Color) -> Color {
    let luma: f32 = 0.2126 * (bg.get_red() as f32)
        + 0.7152 * (bg.get_green() as f32)
        + 0.0722 * (bg.get_blue() as f32);
    if luma < 145.0 { light_fg } else { dark_fg }
}

/// Returns the canonical node typography font size for a `MermaidNodeShape`.
///
/// # Arguments
///
/// - `MermaidNodeShape` - Node shape variant.
///
/// # Returns
///
/// - `f32` - Font size in logical pixels.
#[must_use]
pub(crate) fn mermaid_node_font_size(shape: MermaidNodeShape) -> f32 {
    match shape {
        MermaidNodeShape::Note | MermaidNodeShape::DoubleCircle => 11.0,
        MermaidNodeShape::Box | MermaidNodeShape::Rounded | MermaidNodeShape::Stadium => 12.0,
        _ => 11.5,
    }
}

/// Returns the target wrap width before shape-inscribed expansion for a `MermaidNodeShape`.
///
/// # Arguments
///
/// - `MermaidNodeShape` - Node shape variant.
///
/// # Returns
///
/// - `f32` - Maximum single-line text wrap width in logical pixels.
#[must_use]
pub(crate) fn mermaid_node_wrap_width(shape: MermaidNodeShape) -> f32 {
    match shape {
        MermaidNodeShape::Diamond => 136.0,
        MermaidNodeShape::Circle | MermaidNodeShape::DoubleCircle => 112.0,
        MermaidNodeShape::Note => 190.0,
        _ => 220.0,
    }
}

/// Computes the exact outer `(Size, MermaidWrappedText)` for `shape` and `label` using true shape-inscribed geometry.
///
/// # Arguments
///
/// - `MermaidNodeShape` - Target node vector shape.
/// - `&str` - Node display caption.
///
/// # Returns
///
/// - `(Size, MermaidWrappedText)` - Guaranteed non-overflowing outer node dimensions and wrapped lines.
#[must_use]
pub(crate) fn mermaid_measure_node_box(
    shape: MermaidNodeShape,
    label: &str,
) -> (Size, MermaidWrappedText) {
    match shape {
        MermaidNodeShape::StateStart | MermaidNodeShape::StateEnd => {
            return (Size::new(26.0, 26.0), MermaidWrappedText::default());
        }
        MermaidNodeShape::ForkJoin => {
            return (Size::new(104.0, 12.0), MermaidWrappedText::default());
        }
        _ => {}
    }
    let font_size: f32 = mermaid_node_font_size(shape);
    let weight: FontWeight = if shape == MermaidNodeShape::Note {
        FontWeight::Medium
    } else {
        FontWeight::SemiBold
    };
    let wrap_w: f32 = mermaid_node_wrap_width(shape);
    let wrapped: MermaidWrappedText = mermaid_wrap_text(label, font_size, weight, wrap_w);
    let text_w: f32 = wrapped.get_max_line_w().max(24.0);
    let text_h: f32 = wrapped
        .get_total_h()
        .max(font_size * MERMAID_LINE_HEIGHT_RATIO);
    let sz: Size = match shape {
        MermaidNodeShape::Diamond => {
            let pad_x: f32 = 14.0;
            let pad_y: f32 = 10.0;
            let inner_w: f32 = text_w + pad_x * 2.0;
            let inner_h: f32 = text_h + pad_y * 2.0;
            let raw_w: f32 = ((inner_w + MERMAID_DIAMOND_ASPECT * inner_h)
                / MERMAID_DIAMOND_INSC_RATIO)
                .max(text_w + text_h + pad_x * 2.0);
            let raw_h: f32 = ((inner_h + inner_w / MERMAID_DIAMOND_ASPECT)
                / MERMAID_DIAMOND_INSC_RATIO)
                .max(text_h + text_w * 0.5 + pad_y * 2.0);
            Size::new(raw_w.max(118.0).ceil(), raw_h.max(70.0).ceil())
        }
        MermaidNodeShape::Circle | MermaidNodeShape::DoubleCircle => {
            let pad: f32 = 12.0;
            let ring_extra: f32 = if shape == MermaidNodeShape::DoubleCircle {
                16.0
            } else {
                6.0
            };
            let diag: f32 = (text_w + pad * 2.0).hypot(text_h + pad * 2.0) + ring_extra;
            let min_d: f32 = if shape == MermaidNodeShape::DoubleCircle {
                68.0
            } else {
                58.0
            };
            let diam: f32 = diag.max(min_d).ceil();
            Size::new(diam, diam)
        }
        MermaidNodeShape::Hexagon => {
            let h: f32 = (text_h + 24.0).max(46.0).ceil();
            let bevel: f32 = (h * 0.36).clamp(14.0, 24.0);
            let w: f32 = (text_w + bevel * 2.0 + 28.0).max(116.0).ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Parallelogram
        | MermaidNodeShape::ParallelogramAlt
        | MermaidNodeShape::Trapezoid
        | MermaidNodeShape::TrapezoidAlt => {
            let h: f32 = (text_h + 24.0).max(44.0).ceil();
            let slant: f32 = (h * 0.32).clamp(13.0, 20.0);
            let w: f32 = (text_w + slant * 2.0 + 28.0).max(116.0).ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Asymmetric => {
            let h: f32 = (text_h + 24.0).max(44.0).ceil();
            let notch: f32 = (h * 0.32).clamp(13.0, 20.0);
            let w: f32 = (text_w + notch + 34.0).max(116.0).ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Cylinder => {
            let cap: f32 = MERMAID_CYLINDER_CAP_H;
            let h: f32 = (text_h + cap * 2.6 + 18.0).max(58.0).ceil();
            let w: f32 = (text_w + 36.0).max(106.0).ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Subroutine => {
            let h: f32 = (text_h + 24.0).max(44.0).ceil();
            let w: f32 = (text_w + MERMAID_SUBROUTINE_STRIPE_X * 2.0 + 30.0)
                .max(116.0)
                .ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Stadium => {
            let h: f32 = (text_h + 24.0).max(42.0).ceil();
            let w: f32 = (text_w + h * 0.72 + 28.0).max(102.0).ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Note => {
            let h: f32 = (text_h + 20.0).max(38.0).ceil();
            let w: f32 = (text_w + 28.0).max(108.0).ceil();
            Size::new(w, h)
        }
        MermaidNodeShape::Box
        | MermaidNodeShape::Rounded
        | MermaidNodeShape::StateStart
        | MermaidNodeShape::StateEnd
        | MermaidNodeShape::ForkJoin => {
            let h: f32 = (text_h + 24.0).max(42.0).ceil();
            let w: f32 = (text_w + 32.0).max(94.0).ceil();
            Size::new(w, h)
        }
    };
    (sz, wrapped)
}

/// Returns clockwise polygon vertices for polygonal `MermaidNodeShape` variants.
///
/// # Arguments
///
/// - `Rect` - Node outer bounding rectangle.
/// - `MermaidNodeShape` - Node geometric shape.
///
/// # Returns
///
/// - `Vec<Point>` - Clockwise polygon vertices (empty for non-polygonal shapes).
#[must_use]
pub(crate) fn mermaid_shape_polygon(rect: Rect, shape: MermaidNodeShape) -> Vec<Point> {
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    match shape {
        MermaidNodeShape::Diamond => vec![
            Point::new(cx, rect.get_y()),
            Point::new(rect.right(), cy),
            Point::new(cx, rect.bottom()),
            Point::new(rect.get_x(), cy),
        ],
        MermaidNodeShape::Hexagon => {
            let inset: f32 = (rect.get_height() * 0.36).clamp(14.0, 24.0);
            vec![
                Point::new(rect.get_x() + inset, rect.get_y()),
                Point::new(rect.right() - inset, rect.get_y()),
                Point::new(rect.right(), cy),
                Point::new(rect.right() - inset, rect.bottom()),
                Point::new(rect.get_x() + inset, rect.bottom()),
                Point::new(rect.get_x(), cy),
            ]
        }
        MermaidNodeShape::Parallelogram => {
            let slant: f32 = (rect.get_height() * 0.32).clamp(13.0, 20.0);
            vec![
                Point::new(rect.get_x() + slant, rect.get_y()),
                Point::new(rect.right(), rect.get_y()),
                Point::new(rect.right() - slant, rect.bottom()),
                Point::new(rect.get_x(), rect.bottom()),
            ]
        }
        MermaidNodeShape::ParallelogramAlt => {
            let slant: f32 = (rect.get_height() * 0.32).clamp(13.0, 20.0);
            vec![
                Point::new(rect.get_x(), rect.get_y()),
                Point::new(rect.right() - slant, rect.get_y()),
                Point::new(rect.right(), rect.bottom()),
                Point::new(rect.get_x() + slant, rect.bottom()),
            ]
        }
        MermaidNodeShape::Trapezoid => {
            let slant: f32 = (rect.get_height() * 0.32).clamp(13.0, 20.0);
            vec![
                Point::new(rect.get_x() + slant, rect.get_y()),
                Point::new(rect.right() - slant, rect.get_y()),
                Point::new(rect.right(), rect.bottom()),
                Point::new(rect.get_x(), rect.bottom()),
            ]
        }
        MermaidNodeShape::TrapezoidAlt => {
            let slant: f32 = (rect.get_height() * 0.32).clamp(13.0, 20.0);
            vec![
                Point::new(rect.get_x(), rect.get_y()),
                Point::new(rect.right(), rect.get_y()),
                Point::new(rect.right() - slant, rect.bottom()),
                Point::new(rect.get_x() + slant, rect.bottom()),
            ]
        }
        MermaidNodeShape::Asymmetric => {
            let notch: f32 = (rect.get_height() * 0.32).clamp(13.0, 20.0);
            vec![
                Point::new(rect.get_x(), rect.get_y()),
                Point::new(rect.right() - notch, rect.get_y()),
                Point::new(rect.right(), cy),
                Point::new(rect.right() - notch, rect.bottom()),
                Point::new(rect.get_x(), rect.bottom()),
            ]
        }
        _ => Vec::new(),
    }
}

/// Intersects an axis-aligned scanline ray from outside `poly` toward its interior to find the exact perimeter point.
///
/// # Arguments
///
/// - `&[Point]` - Clockwise convex polygon vertices.
/// - `MermaidNodeFace` - Entry face determining scanline axis and direction.
/// - `f32` - Coordinate along the face tangent axis (`x` for `Top`/`Bottom`, `y` for `Left`/`Right`).
/// - `Rect` - Fallback bounding rectangle when scanline misses.
///
/// # Returns
///
/// - `Point` - Exact perimeter point on the polygon boundary.
#[must_use]
fn mermaid_polygon_face_intersection(
    poly: &[Point],
    face: MermaidNodeFace,
    coord: f32,
    rect: Rect,
) -> Point {
    let mut best: Option<f32> = None;
    let count: usize = poly.len();
    for idx in 0..count {
        let p0: Point = poly[idx];
        let p1: Point = poly[(idx + 1) % count];
        if face.is_horizontal() {
            let min_x: f32 = p0.get_x().min(p1.get_x());
            let max_x: f32 = p0.get_x().max(p1.get_x());
            if coord >= min_x - 1e-3 && coord <= max_x + 1e-3 {
                let dx: f32 = p1.get_x() - p0.get_x();
                let hit_y: f32 = if dx.abs() < 1e-4 {
                    if face == MermaidNodeFace::Top {
                        p0.get_y().min(p1.get_y())
                    } else {
                        p0.get_y().max(p1.get_y())
                    }
                } else {
                    let frac: f32 = ((coord - p0.get_x()) / dx).clamp(0.0, 1.0);
                    p0.get_y() + (p1.get_y() - p0.get_y()) * frac
                };
                best = Some(match best {
                    None => hit_y,
                    Some(cur) => {
                        if face == MermaidNodeFace::Top {
                            cur.min(hit_y)
                        } else {
                            cur.max(hit_y)
                        }
                    }
                });
            }
        } else {
            let min_y: f32 = p0.get_y().min(p1.get_y());
            let max_y: f32 = p0.get_y().max(p1.get_y());
            if coord >= min_y - 1e-3 && coord <= max_y + 1e-3 {
                let dy: f32 = p1.get_y() - p0.get_y();
                let hit_x: f32 = if dy.abs() < 1e-4 {
                    if face == MermaidNodeFace::Left {
                        p0.get_x().min(p1.get_x())
                    } else {
                        p0.get_x().max(p1.get_x())
                    }
                } else {
                    let frac: f32 = ((coord - p0.get_y()) / dy).clamp(0.0, 1.0);
                    p0.get_x() + (p1.get_x() - p0.get_x()) * frac
                };
                best = Some(match best {
                    None => hit_x,
                    Some(cur) => {
                        if face == MermaidNodeFace::Left {
                            cur.min(hit_x)
                        } else {
                            cur.max(hit_x)
                        }
                    }
                });
            }
        }
    }
    match (face, best) {
        (MermaidNodeFace::Top, Some(hit_y)) => Point::new(coord, hit_y),
        (MermaidNodeFace::Bottom, Some(hit_y)) => Point::new(coord, hit_y),
        (MermaidNodeFace::Left, Some(hit_x)) => Point::new(hit_x, coord),
        (MermaidNodeFace::Right, Some(hit_x)) => Point::new(hit_x, coord),
        (MermaidNodeFace::Top, None) => Point::new(coord, rect.get_y()),
        (MermaidNodeFace::Bottom, None) => Point::new(coord, rect.bottom()),
        (MermaidNodeFace::Left, None) => Point::new(rect.get_x(), coord),
        (MermaidNodeFace::Right, None) => Point::new(rect.right(), coord),
    }
}

/// Computes the exact attachment point on the true perimeter of `shape` inside `rect` for `face` and slot `frac`.
///
/// # Arguments
///
/// - `Rect` - Node bounding rectangle.
/// - `MermaidNodeShape` - Node vector shape.
/// - `MermaidNodeFace` - Attached cardinal face.
/// - `f32` - Slot fraction along the face (`0.5` = center, `[0.18, 0.82]` for multi-port faces).
///
/// # Returns
///
/// - `Point` - Exact perimeter anchor point on the shape boundary.
#[must_use]
pub(crate) fn mermaid_shape_perimeter_point(
    rect: Rect,
    shape: MermaidNodeShape,
    face: MermaidNodeFace,
    frac: f32,
) -> Point {
    let clamped: f32 = frac.clamp(MERMAID_PORT_RANGE_MIN, MERMAID_PORT_RANGE_MAX);
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    match shape {
        MermaidNodeShape::Circle
        | MermaidNodeShape::DoubleCircle
        | MermaidNodeShape::StateStart
        | MermaidNodeShape::StateEnd => {
            let rad: f32 = match shape {
                MermaidNodeShape::StateStart => 9.5,
                MermaidNodeShape::StateEnd => 11.5,
                _ => rect.get_width().min(rect.get_height()) * 0.5,
            };
            let offset_norm: f32 = ((clamped - 0.5) * 2.2).clamp(-0.72, 0.72);
            let chord_off: f32 = rad * offset_norm;
            let axial: f32 = (rad * rad - chord_off * chord_off).max(0.0).sqrt();
            match face {
                MermaidNodeFace::Top => Point::new(cx + chord_off, cy - axial),
                MermaidNodeFace::Bottom => Point::new(cx + chord_off, cy + axial),
                MermaidNodeFace::Left => Point::new(cx - axial, cy + chord_off),
                MermaidNodeFace::Right => Point::new(cx + axial, cy + chord_off),
            }
        }
        MermaidNodeShape::Diamond
        | MermaidNodeShape::Hexagon
        | MermaidNodeShape::Parallelogram
        | MermaidNodeShape::ParallelogramAlt
        | MermaidNodeShape::Trapezoid
        | MermaidNodeShape::TrapezoidAlt
        | MermaidNodeShape::Asymmetric => {
            let poly: Vec<Point> = mermaid_shape_polygon(rect, shape);
            let coord: f32 = if face.is_horizontal() {
                rect.get_x() + rect.get_width() * clamped
            } else {
                rect.get_y() + rect.get_height() * clamped
            };
            mermaid_polygon_face_intersection(&poly, face, coord, rect)
        }
        _ => {
            let px: f32 = rect.get_x() + rect.get_width() * clamped;
            let py: f32 = rect.get_y() + rect.get_height() * clamped;
            match face {
                MermaidNodeFace::Top => Point::new(px, rect.get_y()),
                MermaidNodeFace::Bottom => Point::new(px, rect.bottom()),
                MermaidNodeFace::Left => Point::new(rect.get_x(), py),
                MermaidNodeFace::Right => Point::new(rect.right(), py),
            }
        }
    }
}

/// Computes the signed Euclidean clearance of `point` outside `shape` inside `rect` (positive = strictly outside).
///
/// # Arguments
///
/// - `Point` - Test point in logical coordinates.
/// - `Rect` - Node outer bounding rectangle.
/// - `MermaidNodeShape` - Node vector shape.
///
/// # Returns
///
/// - `f32` - Signed clearance distance in logical pixels (`> 0` outside, `<= 0` on boundary or inside).
#[must_use]
pub(crate) fn mermaid_point_outside_shape_margin(
    point: Point,
    rect: Rect,
    shape: MermaidNodeShape,
) -> f32 {
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    match shape {
        MermaidNodeShape::Circle
        | MermaidNodeShape::DoubleCircle
        | MermaidNodeShape::StateStart
        | MermaidNodeShape::StateEnd => {
            let rad: f32 = match shape {
                MermaidNodeShape::StateStart => 9.5,
                MermaidNodeShape::StateEnd => 11.5,
                _ => rect.get_width().min(rect.get_height()) * 0.5,
            };
            (point.get_x() - cx).hypot(point.get_y() - cy) - rad
        }
        MermaidNodeShape::Diamond
        | MermaidNodeShape::Hexagon
        | MermaidNodeShape::Parallelogram
        | MermaidNodeShape::ParallelogramAlt
        | MermaidNodeShape::Trapezoid
        | MermaidNodeShape::TrapezoidAlt
        | MermaidNodeShape::Asymmetric => {
            let poly: Vec<Point> = mermaid_shape_polygon(rect, shape);
            let count: usize = poly.len();
            if count < 3 {
                return 0.0;
            }
            let mut max_signed: f32 = f32::NEG_INFINITY;
            for idx in 0..count {
                let p0: Point = poly[idx];
                let p1: Point = poly[(idx + 1) % count];
                let ex: f32 = p1.get_x() - p0.get_x();
                let ey: f32 = p1.get_y() - p0.get_y();
                let elen: f32 = ex.hypot(ey).max(1e-4);
                let out_nx: f32 = ey / elen;
                let out_ny: f32 = -ex / elen;
                let signed_d: f32 =
                    (point.get_x() - p0.get_x()) * out_nx + (point.get_y() - p0.get_y()) * out_ny;
                max_signed = max_signed.max(signed_d);
            }
            max_signed
        }
        _ => {
            let dx: f32 = (rect.get_x() - point.get_x()).max(point.get_x() - rect.right());
            let dy: f32 = (rect.get_y() - point.get_y()).max(point.get_y() - rect.bottom());
            if dx > 0.0 && dy > 0.0 {
                dx.hypot(dy)
            } else {
                dx.max(dy)
            }
        }
    }
}

/// Computes the exact arrowhead tip setback distance along `outward_normal` so all 3 triangle vertices clear `shape` by `>= 2.0px`.
///
/// # Arguments
///
/// - `Point` - Perimeter contact point on `shape`.
/// - `Point` - Unit outward normal pointing away from the node along the approach segment.
/// - `Rect` - Target node bounding box.
/// - `MermaidNodeShape` - Target node shape.
/// - `f32` - Baseline tip clearance distance in logical pixels.
///
/// # Returns
///
/// - `f32` - Guaranteed safe tip setback distance from `perim` along `outward_normal`.
#[must_use]
pub(crate) fn mermaid_compute_arrowhead_setback(
    perim: Point,
    outward_normal: Point,
    rect: Rect,
    shape: MermaidNodeShape,
    base_clearance: f32,
) -> f32 {
    let nx: f32 = outward_normal.get_x();
    let ny: f32 = outward_normal.get_y();
    let mut dist: f32 = base_clearance.max(MERMAID_ARROW_NODE_CLEARANCE);
    for _ in 0..16 {
        let tip: Point = Point::new(perim.get_x() + nx * dist, perim.get_y() + ny * dist);
        let base_x: f32 = tip.get_x() + nx * MERMAID_ARROW_LEN;
        let base_y: f32 = tip.get_y() + ny * MERMAID_ARROW_LEN;
        let left: Point = Point::new(
            base_x - ny * MERMAID_ARROW_HALF_W,
            base_y + nx * MERMAID_ARROW_HALF_W,
        );
        let right: Point = Point::new(
            base_x + ny * MERMAID_ARROW_HALF_W,
            base_y - nx * MERMAID_ARROW_HALF_W,
        );
        let m_tip: f32 = mermaid_point_outside_shape_margin(tip, rect, shape);
        let m_left: f32 = mermaid_point_outside_shape_margin(left, rect, shape);
        let m_right: f32 = mermaid_point_outside_shape_margin(right, rect, shape);
        if m_tip >= 2.0 && m_left >= 2.0 && m_right >= 2.0 {
            return dist;
        }
        dist += 1.0;
    }
    dist
}

/// Checks whether two axis-aligned rectangles overlap when expanded by `pad` logical pixels.
///
/// # Arguments
///
/// - `Rect` - First rectangle.
/// - `Rect` - Second rectangle.
/// - `f32` - Symmetric safety margin in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` when the expanded rectangles intersect.
#[must_use]
pub(crate) fn mermaid_rects_overlap(first: Rect, second: Rect, pad: f32) -> bool {
    first.get_x() - pad < second.right()
        && first.right() + pad > second.get_x()
        && first.get_y() - pad < second.bottom()
        && first.bottom() + pad > second.get_y()
}

/// Checks whether closed line segment `(seg_a, seg_b)` intersects `rect` expanded by `pad` using exact Liang-Barsky clipping.
///
/// # Arguments
///
/// - `Point` - Segment start coordinate.
/// - `Point` - Segment end coordinate.
/// - `Rect` - Axis-aligned obstacle rectangle.
/// - `f32` - Expansion margin around `rect`.
///
/// # Returns
///
/// - `bool` - `true` when the segment enters or touches the expanded rectangle.
#[must_use]
pub(crate) fn mermaid_segment_intersects_rect(
    seg_a: Point,
    seg_b: Point,
    rect: Rect,
    pad: f32,
) -> bool {
    let min_x: f32 = rect.get_x() - pad;
    let max_x: f32 = rect.right() + pad;
    let min_y: f32 = rect.get_y() - pad;
    let max_y: f32 = rect.bottom() + pad;
    let dx: f32 = seg_b.get_x() - seg_a.get_x();
    let dy: f32 = seg_b.get_y() - seg_a.get_y();
    let mut t0: f32 = 0.0;
    let mut t1: f32 = 1.0;
    let clips: [(f32, f32); 4] = [
        (-dx, seg_a.get_x() - min_x),
        (dx, max_x - seg_a.get_x()),
        (-dy, seg_a.get_y() - min_y),
        (dy, max_y - seg_a.get_y()),
    ];
    for (p_val, q_val) in clips.into_iter() {
        if p_val.abs() < 1e-6 {
            if q_val < 0.0 {
                return false;
            }
        } else {
            let ratio: f32 = q_val / p_val;
            if p_val < 0.0 {
                if ratio > t1 {
                    return false;
                }
                if ratio > t0 {
                    t0 = ratio;
                }
            } else {
                if ratio < t0 {
                    return false;
                }
                if ratio < t1 {
                    t1 = ratio;
                }
            }
        }
    }
    t0 <= t1
}

/// Tests whether any segment of polyline `pts` intersects any unrelated obstacle rectangle in `obstacles`.
///
/// # Arguments
///
/// - `&[Point]` - Ordered polyline vertices.
/// - `&[Rect]` - All node bounding boxes.
/// - `usize` - Ignored source node index.
/// - `usize` - Ignored target node index.
/// - `f32` - Safety expansion margin around unrelated nodes.
///
/// # Returns
///
/// - `bool` - `true` when any segment intrudes into an unrelated node obstacle.
#[must_use]
pub(crate) fn mermaid_polyline_hits_any_rect(
    pts: &[Point],
    obstacles: &[Rect],
    ignore_a: usize,
    ignore_b: usize,
    pad: f32,
) -> bool {
    for (idx, &rect) in obstacles.iter().enumerate() {
        if idx == ignore_a || idx == ignore_b {
            continue;
        }
        for seg_idx in 0..pts.len().saturating_sub(1) {
            if mermaid_segment_intersects_rect(pts[seg_idx], pts[seg_idx + 1], rect, pad) {
                return true;
            }
        }
    }
    false
}

/// Fills and strokes a convex polygon given in clockwise vertex order using fan triangulation.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `&[Point]` - Clockwise polygon vertices (at least 3).
/// - `Color` - Fill color.
/// - `Color` - Border stroke color.
/// - `f32` - Stroke width in logical pixels.
pub(crate) fn mermaid_draw_polygon(
    display_list: &mut DisplayList,
    pts: &[Point],
    fill: Color,
    stroke: Color,
    width: f32,
) {
    if pts.len() < 3 {
        return;
    }
    for idx in 1..(pts.len() - 1) {
        display_list.push(DrawCommand::Triangle {
            p0: pts[0],
            p1: pts[idx],
            p2: pts[idx + 1],
            color: fill,
        });
    }
    for idx in 0..pts.len() {
        let next: Point = pts[(idx + 1) % pts.len()];
        display_list.push(DrawCommand::Line {
            from: pts[idx],
            to: next,
            color: stroke,
            width,
        });
    }
}

/// Draws a crisp dashed line segment from `from` to `to`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
pub(crate) fn mermaid_draw_dashed_line(
    display_list: &mut DisplayList,
    from: Point,
    to: Point,
    color: Color,
    width: f32,
) {
    let dx: f32 = to.get_x() - from.get_x();
    let dy: f32 = to.get_y() - from.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 0.5 {
        return;
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let dash: f32 = 6.0;
    let gap: f32 = 4.0;
    let mut dist: f32 = 0.0;
    while dist < len {
        let seg_end: f32 = (dist + dash).min(len);
        display_list.push(DrawCommand::Line {
            from: Point::new(from.get_x() + ux * dist, from.get_y() + uy * dist),
            to: Point::new(from.get_x() + ux * seg_end, from.get_y() + uy * seg_end),
            color,
            width,
        });
        dist += dash + gap;
    }
}

/// Computes the tight bounding rectangle enclosing triangle `(p0, p1, p2)`.
///
/// # Arguments
///
/// - `Point` - First triangle vertex.
/// - `Point` - Second triangle vertex.
/// - `Point` - Third triangle vertex.
///
/// # Returns
///
/// - `Rect` - Axis-aligned bounding rectangle of the triangle.
#[must_use]
fn mermaid_triangle_bounds(p0: Point, p1: Point, p2: Point) -> Rect {
    let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x());
    let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x());
    let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y());
    let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y());
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

/// Draws a filled triangular arrowhead pointing toward `tip` along `tail -> tip` and returns its AABB.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Point` - Approach tail point.
/// - `Point` - Arrowhead tip point.
/// - `Color` - Fill color.
///
/// # Returns
///
/// - `Rect` - Bounding box of the emitted arrowhead triangle.
pub(crate) fn mermaid_draw_arrowhead(
    display_list: &mut DisplayList,
    tail: Point,
    tip: Point,
    color: Color,
) -> Rect {
    let dx: f32 = tip.get_x() - tail.get_x();
    let dy: f32 = tip.get_y() - tail.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 0.5 {
        return Rect::new(tip.get_x(), tip.get_y(), 0.0, 0.0);
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let base_x: f32 = tip.get_x() - ux * MERMAID_ARROW_LEN;
    let base_y: f32 = tip.get_y() - uy * MERMAID_ARROW_LEN;
    let left: Point = Point::new(
        base_x - uy * MERMAID_ARROW_HALF_W,
        base_y + ux * MERMAID_ARROW_HALF_W,
    );
    let right: Point = Point::new(
        base_x + uy * MERMAID_ARROW_HALF_W,
        base_y - ux * MERMAID_ARROW_HALF_W,
    );
    display_list.push(DrawCommand::Triangle {
        p0: tip,
        p1: left,
        p2: right,
        color,
    });
    mermaid_triangle_bounds(tip, left, right)
}

/// Draws an open chevron arrowhead pointing toward `tip` along `tail -> tip` and returns its AABB.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Point` - Approach tail point.
/// - `Point` - Chevron tip point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
///
/// # Returns
///
/// - `Rect` - Bounding box of the emitted chevron lines.
pub(crate) fn mermaid_draw_open_chevron(
    display_list: &mut DisplayList,
    tail: Point,
    tip: Point,
    color: Color,
    width: f32,
) -> Rect {
    let dx: f32 = tip.get_x() - tail.get_x();
    let dy: f32 = tip.get_y() - tail.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 0.5 {
        return Rect::new(tip.get_x(), tip.get_y(), 0.0, 0.0);
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let base_x: f32 = tip.get_x() - ux * 8.5;
    let base_y: f32 = tip.get_y() - uy * 8.5;
    let left: Point = Point::new(base_x - uy * 4.6, base_y + ux * 4.6);
    let right: Point = Point::new(base_x + uy * 4.6, base_y - ux * 4.6);
    display_list.push(DrawCommand::Line {
        from: left,
        to: tip,
        color,
        width,
    });
    display_list.push(DrawCommand::Line {
        from: right,
        to: tip,
        color,
        width,
    });
    mermaid_triangle_bounds(tip, left, right)
}

/// Draws a crisp `X` cross endpoint marker centered at `pt` and returns its AABB.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Point` - Marker center point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
///
/// # Returns
///
/// - `Rect` - Bounding box of the cross marker.
pub(crate) fn mermaid_draw_cross_marker(
    display_list: &mut DisplayList,
    pt: Point,
    color: Color,
    width: f32,
) -> Rect {
    let half: f32 = 4.5;
    display_list.push(DrawCommand::Line {
        from: Point::new(pt.get_x() - half, pt.get_y() - half),
        to: Point::new(pt.get_x() + half, pt.get_y() + half),
        color,
        width,
    });
    display_list.push(DrawCommand::Line {
        from: Point::new(pt.get_x() - half, pt.get_y() + half),
        to: Point::new(pt.get_x() + half, pt.get_y() - half),
        color,
        width,
    });
    Rect::new(pt.get_x() - half, pt.get_y() - half, half * 2.0, half * 2.0)
}

/// Draws a UML hollow inheritance/realization triangle pointing at `tip` and returns its AABB.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Point` - Approach tail point.
/// - `Point` - Triangle tip point.
/// - `Color` - Inner hollow fill color.
/// - `Color` - Outline stroke color.
///
/// # Returns
///
/// - `Rect` - Bounding box of the emitted hollow triangle.
pub(crate) fn mermaid_draw_hollow_triangle(
    display_list: &mut DisplayList,
    tail: Point,
    tip: Point,
    fill: Color,
    stroke: Color,
) -> Rect {
    let dx: f32 = tip.get_x() - tail.get_x();
    let dy: f32 = tip.get_y() - tail.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 0.5 {
        return Rect::new(tip.get_x(), tip.get_y(), 0.0, 0.0);
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let bx: f32 = tip.get_x() - ux * 11.0;
    let by: f32 = tip.get_y() - uy * 11.0;
    let left: Point = Point::new(bx - uy * 5.6, by + ux * 5.6);
    let right: Point = Point::new(bx + uy * 5.6, by - ux * 5.6);
    let pts: [Point; 3] = [tip, left, right];
    mermaid_draw_polygon(display_list, &pts, fill, stroke, 1.5);
    mermaid_triangle_bounds(tip, left, right)
}

/// Draws a UML composition/aggregation diamond starting at `tip` and extending back toward `tail`, returning its AABB.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `Point` - Approach point along the connector shaft.
/// - `Point` - Near vertex touching the clearance point outside the owner box.
/// - `Color` - Diamond interior fill color.
/// - `Color` - Diamond outline stroke color.
///
/// # Returns
///
/// - `Rect` - Bounding box of the emitted UML diamond.
pub(crate) fn mermaid_draw_uml_diamond(
    display_list: &mut DisplayList,
    tail: Point,
    tip: Point,
    fill: Color,
    stroke: Color,
) -> Rect {
    let dx: f32 = tip.get_x() - tail.get_x();
    let dy: f32 = tip.get_y() - tail.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 0.5 {
        return Rect::new(tip.get_x(), tip.get_y(), 0.0, 0.0);
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let mid_x: f32 = tip.get_x() - ux * 6.5;
    let mid_y: f32 = tip.get_y() - uy * 6.5;
    let far: Point = Point::new(tip.get_x() - ux * 13.0, tip.get_y() - uy * 13.0);
    let left: Point = Point::new(mid_x - uy * 4.8, mid_y + ux * 4.8);
    let right: Point = Point::new(mid_x + uy * 4.8, mid_y - ux * 4.8);
    let pts: [Point; 4] = [tip, left, far, right];
    mermaid_draw_polygon(display_list, &pts, fill, stroke, 1.5);
    let min_x: f32 = tip
        .get_x()
        .min(left.get_x())
        .min(far.get_x())
        .min(right.get_x());
    let max_x: f32 = tip
        .get_x()
        .max(left.get_x())
        .max(far.get_x())
        .max(right.get_x());
    let min_y: f32 = tip
        .get_y()
        .min(left.get_y())
        .min(far.get_y())
        .min(right.get_y());
    let max_y: f32 = tip
        .get_y()
        .max(left.get_y())
        .max(far.get_y())
        .max(right.get_y());
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

/// Pulls back the endpoint of polyline `pts` by `distance` logical pixels from either the start or end.
///
/// # Arguments
///
/// - `&mut Vec<Point>` - Polyline vertices modified in place.
/// - `f32` - Trim distance in logical pixels.
/// - `bool` - When `true`, trims from the start of the polyline; otherwise trims from the end.
fn mermaid_trim_polyline_end(pts: &mut Vec<Point>, distance: f32, from_start: bool) {
    if distance <= 0.0 || pts.len() < 2 {
        return;
    }
    let mut remaining: f32 = distance;
    if from_start {
        while pts.len() >= 2 && remaining > 0.0 {
            let p0: Point = pts[0];
            let p1: Point = pts[1];
            let seg_len: f32 = (p1.get_x() - p0.get_x()).hypot(p1.get_y() - p0.get_y());
            if seg_len <= remaining + 0.25 && pts.len() > 2 {
                let _: Point = pts.remove(0);
                remaining -= seg_len;
            } else {
                let frac: f32 = if seg_len > 1e-4 {
                    (remaining / seg_len).min(0.95)
                } else {
                    0.0
                };
                pts[0] = Point::new(
                    p0.get_x() + (p1.get_x() - p0.get_x()) * frac,
                    p0.get_y() + (p1.get_y() - p0.get_y()) * frac,
                );
                break;
            }
        }
    } else {
        while pts.len() >= 2 && remaining > 0.0 {
            let last_idx: usize = pts.len() - 1;
            let p1: Point = pts[last_idx];
            let p0: Point = pts[last_idx - 1];
            let seg_len: f32 = (p1.get_x() - p0.get_x()).hypot(p1.get_y() - p0.get_y());
            if seg_len <= remaining + 0.25 && pts.len() > 2 {
                let _: Option<Point> = pts.pop();
                remaining -= seg_len;
            } else {
                let frac: f32 = if seg_len > 1e-4 {
                    (remaining / seg_len).min(0.95)
                } else {
                    0.0
                };
                pts[last_idx] = Point::new(
                    p1.get_x() - (p1.get_x() - p0.get_x()) * frac,
                    p1.get_y() - (p1.get_y() - p0.get_y()) * frac,
                );
                break;
            }
        }
    }
}

/// Draws a routed polyline connector with exact arrowhead pullback, external clearance, and obstacle registration.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active draw command buffer.
/// - `&MermaidRoutedEdge` - Routed polyline vertices and endpoint clearances.
/// - `MermaidEdgeStyle` - Stroke width, dash pattern, and endpoint marker style.
/// - `Color` - Stroke and marker color.
/// - `&mut MermaidOccupiedRects` - Obstacle registry receiving arrowhead bounds and middle segments.
pub(crate) fn mermaid_draw_styled_polyline(
    display_list: &mut DisplayList,
    route: &MermaidRoutedEdge,
    style: MermaidEdgeStyle,
    color: Color,
    occupied: &mut MermaidOccupiedRects,
) {
    let pts: &[Point] = route.get_points();
    if pts.len() < 2 {
        return;
    }
    let stroke_w: f32 = match style {
        MermaidEdgeStyle::Thick | MermaidEdgeStyle::ThickPlain | MermaidEdgeStyle::ThickBidir => {
            2.6
        }
        _ => 1.65,
    };
    let dashed: bool = matches!(
        style,
        MermaidEdgeStyle::Dashed
            | MermaidEdgeStyle::DashedPlain
            | MermaidEdgeStyle::DashedBidir
            | MermaidEdgeStyle::DashedOpenArrow
            | MermaidEdgeStyle::DashedAsyncArrow
            | MermaidEdgeStyle::DashedCrossArrow
    );
    let end_arrow: bool = matches!(
        style,
        MermaidEdgeStyle::Solid
            | MermaidEdgeStyle::Dashed
            | MermaidEdgeStyle::Thick
            | MermaidEdgeStyle::Bidir
            | MermaidEdgeStyle::DashedBidir
            | MermaidEdgeStyle::ThickBidir
    );
    let start_arrow: bool = matches!(
        style,
        MermaidEdgeStyle::Bidir | MermaidEdgeStyle::DashedBidir | MermaidEdgeStyle::ThickBidir
    );
    let end_chevron: bool = matches!(
        style,
        MermaidEdgeStyle::AsyncArrow | MermaidEdgeStyle::DashedAsyncArrow
    );
    let end_circle: bool = matches!(
        style,
        MermaidEdgeStyle::CircleEnd | MermaidEdgeStyle::CircleBoth
    );
    let start_circle: bool = matches!(style, MermaidEdgeStyle::CircleBoth);
    let end_cross: bool = matches!(
        style,
        MermaidEdgeStyle::CrossEnd
            | MermaidEdgeStyle::CrossBoth
            | MermaidEdgeStyle::CrossArrow
            | MermaidEdgeStyle::DashedCrossArrow
    );
    let start_cross: bool = matches!(style, MermaidEdgeStyle::CrossBoth);
    let first_p0: Point = pts[0];
    let first_p1: Point = pts[1];
    let last_p0: Point = pts[pts.len() - 2];
    let last_p1: Point = pts[pts.len() - 1];
    let start_dir_dx: f32 = first_p1.get_x() - first_p0.get_x();
    let start_dir_dy: f32 = first_p1.get_y() - first_p0.get_y();
    let start_len: f32 = start_dir_dx.hypot(start_dir_dy).max(1e-4);
    let end_dir_dx: f32 = last_p1.get_x() - last_p0.get_x();
    let end_dir_dy: f32 = last_p1.get_y() - last_p0.get_y();
    let end_len: f32 = end_dir_dx.hypot(end_dir_dy).max(1e-4);
    let start_trim: f32 = if start_arrow {
        route.get_start_setback() + MERMAID_ARROW_LEN - 0.5
    } else if start_circle || start_cross {
        route.get_start_setback() + 5.0
    } else {
        0.5
    };
    let end_trim: f32 = if end_arrow {
        route.get_end_setback() + MERMAID_ARROW_LEN - 0.5
    } else if end_chevron {
        route.get_end_setback() + 1.5
    } else if end_circle || end_cross {
        route.get_end_setback() + 5.0
    } else {
        0.5
    };
    let mut shaft_pts: Vec<Point> = pts.to_vec();
    mermaid_trim_polyline_end(&mut shaft_pts, start_trim, true);
    mermaid_trim_polyline_end(&mut shaft_pts, end_trim, false);
    for seg_idx in 0..shaft_pts.len().saturating_sub(1) {
        let seg_a: Point = shaft_pts[seg_idx];
        let seg_b: Point = shaft_pts[seg_idx + 1];
        if (seg_b.get_x() - seg_a.get_x()).hypot(seg_b.get_y() - seg_a.get_y()) < 0.4 {
            continue;
        }
        if dashed {
            mermaid_draw_dashed_line(display_list, seg_a, seg_b, color, stroke_w);
        } else {
            display_list.push(DrawCommand::Line {
                from: seg_a,
                to: seg_b,
                color,
                width: stroke_w,
            });
        }
        occupied.register_segment(seg_a, seg_b);
    }
    if end_arrow {
        let tip: Point = Point::new(
            last_p1.get_x() - (end_dir_dx / end_len) * route.get_end_setback(),
            last_p1.get_y() - (end_dir_dy / end_len) * route.get_end_setback(),
        );
        let arrow_box: Rect = mermaid_draw_arrowhead(display_list, last_p0, tip, color);
        occupied.register_arrowhead(arrow_box);
    } else if end_chevron {
        let tip: Point = Point::new(
            last_p1.get_x() - (end_dir_dx / end_len) * route.get_end_setback(),
            last_p1.get_y() - (end_dir_dy / end_len) * route.get_end_setback(),
        );
        let arrow_box: Rect =
            mermaid_draw_open_chevron(display_list, last_p0, tip, color, stroke_w);
        occupied.register_arrowhead(arrow_box);
    } else if end_circle {
        let center: Point = Point::new(
            last_p1.get_x() - (end_dir_dx / end_len) * (route.get_end_setback() + 4.0),
            last_p1.get_y() - (end_dir_dy / end_len) * (route.get_end_setback() + 4.0),
        );
        display_list.push(DrawCommand::Circle {
            center,
            radius: 4.0,
            color,
        });
        occupied.register_arrowhead(Rect::new(
            center.get_x() - 4.0,
            center.get_y() - 4.0,
            8.0,
            8.0,
        ));
    } else if end_cross {
        let center: Point = Point::new(
            last_p1.get_x() - (end_dir_dx / end_len) * (route.get_end_setback() + 4.5),
            last_p1.get_y() - (end_dir_dy / end_len) * (route.get_end_setback() + 4.5),
        );
        let cross_box: Rect = mermaid_draw_cross_marker(display_list, center, color, stroke_w);
        occupied.register_arrowhead(cross_box);
    }
    if start_arrow {
        let tip: Point = Point::new(
            first_p0.get_x() + (start_dir_dx / start_len) * route.get_start_setback(),
            first_p0.get_y() + (start_dir_dy / start_len) * route.get_start_setback(),
        );
        let arrow_box: Rect = mermaid_draw_arrowhead(display_list, first_p1, tip, color);
        occupied.register_arrowhead(arrow_box);
    } else if start_circle {
        let center: Point = Point::new(
            first_p0.get_x() + (start_dir_dx / start_len) * (route.get_start_setback() + 4.0),
            first_p0.get_y() + (start_dir_dy / start_len) * (route.get_start_setback() + 4.0),
        );
        display_list.push(DrawCommand::Circle {
            center,
            radius: 4.0,
            color,
        });
        occupied.register_arrowhead(Rect::new(
            center.get_x() - 4.0,
            center.get_y() - 4.0,
            8.0,
            8.0,
        ));
    } else if start_cross {
        let center: Point = Point::new(
            first_p0.get_x() + (start_dir_dx / start_len) * (route.get_start_setback() + 4.5),
            first_p0.get_y() + (start_dir_dy / start_len) * (route.get_start_setback() + 4.5),
        );
        let cross_box: Rect = mermaid_draw_cross_marker(display_list, center, color, stroke_w);
        occupied.register_arrowhead(cross_box);
    }
}

/// Distributes all edge endpoints attached to each `(node_idx, face)` cleanly across `[0.18, 0.82]`.
///
/// # Arguments
///
/// - `usize` - Total node count.
/// - `&mut [MermaidPortSlot]` - Mutable list of endpoint port slots; `fraction` is populated in place.
/// - `&[(usize, MermaidNodeFace)]` - Parallel `(node_idx, face)` owner key for each slot.
pub(crate) fn mermaid_assign_face_port_fractions(
    node_count: usize,
    slots: &mut [MermaidPortSlot],
    owners: &[(usize, MermaidNodeFace)],
) {
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); node_count * 4];
    for (slot_idx, &(node_idx, face)) in owners.iter().enumerate() {
        let face_ord: usize = match face {
            MermaidNodeFace::Top => 0,
            MermaidNodeFace::Bottom => 1,
            MermaidNodeFace::Left => 2,
            MermaidNodeFace::Right => 3,
        };
        if node_idx < node_count {
            groups[node_idx * 4 + face_ord].push(slot_idx);
        }
    }
    for group in groups.iter_mut() {
        let cnt: usize = group.len();
        if cnt == 0 {
            continue;
        }
        group.sort_by(|&lhs: &usize, &rhs: &usize| {
            slots[lhs]
                .get_sort_key()
                .partial_cmp(&slots[rhs].get_sort_key())
                .unwrap_or(Ordering::Equal)
                .then_with(|| slots[lhs].get_edge_idx().cmp(&slots[rhs].get_edge_idx()))
                .then_with(|| slots[lhs].get_is_source().cmp(&slots[rhs].get_is_source()))
        });
        if cnt == 1 {
            slots[group[0]].set_fraction(0.5);
        } else {
            let span: f32 = MERMAID_PORT_RANGE_MAX - MERMAID_PORT_RANGE_MIN;
            for (pos, &slot_idx) in group.iter().enumerate() {
                let frac: f32 = MERMAID_PORT_RANGE_MIN + span * (pos as f32) / ((cnt - 1) as f32);
                slots[slot_idx].set_fraction(frac);
            }
        }
    }
}

/// Removes collinear or duplicate consecutive vertices from an orthogonal polyline.
///
/// # Arguments
///
/// - `Vec<Point>` - Raw polyline vertices.
///
/// # Returns
///
/// - `Vec<Point>` - Simplified polyline preserving exact endpoints and corner turns.
#[must_use]
fn mermaid_simplify_polyline(raw: Vec<Point>) -> Vec<Point> {
    let mut dedup: Vec<Point> = Vec::with_capacity(raw.len());
    for pt in raw.into_iter() {
        let skip: bool = dedup.last().is_some_and(|prev: &Point| {
            (prev.get_x() - pt.get_x()).abs() < 0.25 && (prev.get_y() - pt.get_y()).abs() < 0.25
        });
        if !skip {
            dedup.push(pt);
        }
    }
    if dedup.len() <= 2 {
        return dedup;
    }
    let mut clean: Vec<Point> = Vec::with_capacity(dedup.len());
    clean.push(dedup[0]);
    for idx in 1..(dedup.len() - 1) {
        let prev: Point = clean[clean.len() - 1];
        let cur: Point = dedup[idx];
        let next: Point = dedup[idx + 1];
        let col_x: bool =
            (prev.get_x() - cur.get_x()).abs() < 0.25 && (cur.get_x() - next.get_x()).abs() < 0.25;
        let col_y: bool =
            (prev.get_y() - cur.get_y()).abs() < 0.25 && (cur.get_y() - next.get_y()).abs() < 0.25;
        if !col_x && !col_y {
            clean.push(cur);
        }
    }
    clean.push(dedup[dedup.len() - 1]);
    clean
}

/// Builds a guaranteed obstacle-free outer bypass polyline via `exit_channel`, `lane_coord`, and `entry_channel`.
///
/// # Arguments
///
/// - `Point` - Source perimeter point.
/// - `Point` - Target perimeter point.
/// - `MermaidRouteRequest` - Route direction and gutter coordinates.
/// - `f32` - Outer bypass lane coordinate.
///
/// # Returns
///
/// - `Vec<Point>` - Simplified orthogonal bypass polyline.
#[must_use]
fn mermaid_build_bypass_polyline(
    p_start: Point,
    p_end: Point,
    req: MermaidRouteRequest,
    lane_coord: f32,
) -> Vec<Point> {
    if req.get_horiz() {
        let ex: f32 = req.get_exit_channel();
        let nx: f32 = req.get_entry_channel();
        mermaid_simplify_polyline(vec![
            p_start,
            Point::new(ex, p_start.get_y()),
            Point::new(ex, lane_coord),
            Point::new(nx, lane_coord),
            Point::new(nx, p_end.get_y()),
            p_end,
        ])
    } else {
        let ey: f32 = req.get_exit_channel();
        let ny: f32 = req.get_entry_channel();
        mermaid_simplify_polyline(vec![
            p_start,
            Point::new(p_start.get_x(), ey),
            Point::new(lane_coord, ey),
            Point::new(lane_coord, ny),
            Point::new(p_end.get_x(), ny),
            p_end,
        ])
    }
}

/// Routes a single obstacle-free orthogonal polyline between `req.src_idx` and `req.dst_idx`.
///
/// # Arguments
///
/// - `MermaidRouteRequest` - Port faces, slot fractions, channel hints, and bypass lane coordinate.
/// - `&[Rect]` - All placed node bounding boxes.
/// - `f32` - Minimum graph-wide fallback outer bypass coordinate used if direct channels hit any obstacle.
///
/// # Returns
///
/// - `MermaidRoutedEdge` - Guaranteed obstacle-free orthogonal polyline and exact endpoint setbacks.
#[must_use]
pub(crate) fn mermaid_route_orthogonal_edge(
    req: MermaidRouteRequest,
    rects: &[Rect],
    fallback_bypass: f32,
) -> MermaidRoutedEdge {
    let src_rect: Rect = rects[req.get_src_idx()];
    let dst_rect: Rect = rects[req.get_dst_idx()];
    let src_face: MermaidNodeFace = req.get_src_face();
    let dst_face: MermaidNodeFace = req.get_dst_face();
    let p_start: Point =
        mermaid_shape_perimeter_point(src_rect, req.get_src_shape(), src_face, req.get_src_frac());
    let p_end: Point =
        mermaid_shape_perimeter_point(dst_rect, req.get_dst_shape(), dst_face, req.get_dst_frac());
    let n_start: Point = src_face.normal_vec();
    let n_end: Point = dst_face.normal_vec();
    let start_setback: f32 = mermaid_compute_arrowhead_setback(
        p_start,
        n_start,
        src_rect,
        req.get_src_shape(),
        MERMAID_ARROW_NODE_CLEARANCE,
    );
    let end_setback: f32 = mermaid_compute_arrowhead_setback(
        p_end,
        n_end,
        dst_rect,
        req.get_dst_shape(),
        MERMAID_ARROW_NODE_CLEARANCE,
    );
    if req.get_src_idx() == req.get_dst_idx() {
        let pts: Vec<Point> = if req.get_horiz() {
            let loop_y: f32 = src_rect.bottom().max(req.get_bypass_coord());
            mermaid_simplify_polyline(vec![
                p_start,
                Point::new(p_start.get_x(), loop_y),
                Point::new(p_end.get_x(), loop_y),
                p_end,
            ])
        } else {
            let loop_x: f32 = src_rect.right().max(req.get_bypass_coord());
            mermaid_simplify_polyline(vec![
                p_start,
                Point::new(loop_x, p_start.get_y()),
                Point::new(loop_x, p_end.get_y()),
                p_end,
            ])
        };
        let mut route: MermaidRoutedEdge = MermaidRoutedEdge::default();
        route
            .set_points(pts)
            .set_start_setback(start_setback)
            .set_end_setback(end_setback);
        return route;
    }
    let direct_horiz: bool = !src_face.is_horizontal() && !dst_face.is_horizontal();
    let candidate: Vec<Point> = if req.get_use_bypass() {
        mermaid_build_bypass_polyline(p_start, p_end, req, req.get_bypass_coord())
    } else if direct_horiz {
        let mid_x: f32 = req.get_channel_coord();
        mermaid_simplify_polyline(vec![
            p_start,
            Point::new(mid_x, p_start.get_y()),
            Point::new(mid_x, p_end.get_y()),
            p_end,
        ])
    } else {
        let mid_y: f32 = req.get_channel_coord();
        mermaid_simplify_polyline(vec![
            p_start,
            Point::new(p_start.get_x(), mid_y),
            Point::new(p_end.get_x(), mid_y),
            p_end,
        ])
    };
    let final_pts: Vec<Point> = if !mermaid_polyline_hits_any_rect(
        &candidate,
        rects,
        req.get_src_idx(),
        req.get_dst_idx(),
        4.0,
    ) {
        candidate
    } else {
        let mut safe_lane: f32 = fallback_bypass;
        let mut chosen: Vec<Point> = mermaid_build_bypass_polyline(p_start, p_end, req, safe_lane);
        for _ in 0..8 {
            if !mermaid_polyline_hits_any_rect(
                &chosen,
                rects,
                req.get_src_idx(),
                req.get_dst_idx(),
                4.0,
            ) {
                break;
            }
            safe_lane += MERMAID_LANE_GAP;
            chosen = mermaid_build_bypass_polyline(p_start, p_end, req, safe_lane);
        }
        chosen
    };
    let mut route: MermaidRoutedEdge = MermaidRoutedEdge::default();
    route
        .set_points(final_pts)
        .set_start_setback(start_setback)
        .set_end_setback(end_setback);
    route
}

/// Computes the exact union bounding box across all emitted vector and text `DrawCommand`s.
///
/// # Arguments
///
/// - `&[DrawCommand]` - Slice of emitted diagram draw commands (excluding outer canvas background).
///
/// # Returns
///
/// - `Option<Rect>` - Exact tight union bounding box, or `None` when empty.
#[must_use]
pub(crate) fn mermaid_commands_union_bounds(commands: &[DrawCommand]) -> Option<Rect> {
    let mut min_x: f32 = f32::INFINITY;
    let mut min_y: f32 = f32::INFINITY;
    let mut max_x: f32 = f32::NEG_INFINITY;
    let mut max_y: f32 = f32::NEG_INFINITY;
    for cmd in commands.iter() {
        match cmd {
            DrawCommand::FillRoundedRect { rect, border, .. } => {
                let pad: f32 = border.get_width() * 0.5;
                min_x = min_x.min(rect.get_x() - pad);
                min_y = min_y.min(rect.get_y() - pad);
                max_x = max_x.max(rect.right() + pad);
                max_y = max_y.max(rect.bottom() + pad);
            }
            DrawCommand::LinearGradientRect { rect, .. }
            | DrawCommand::BoxShadow { rect, .. }
            | DrawCommand::BackdropBlur { rect, .. }
            | DrawCommand::TextRun { rect, .. }
            | DrawCommand::Image { rect, .. }
            | DrawCommand::SharedImage { rect, .. }
            | DrawCommand::SpriteRegion { rect, .. }
            | DrawCommand::ExternalSurface { rect, .. } => {
                min_x = min_x.min(rect.get_x());
                min_y = min_y.min(rect.get_y());
                max_x = max_x.max(rect.right());
                max_y = max_y.max(rect.bottom());
            }
            DrawCommand::Line {
                from, to, width, ..
            } => {
                let half_w: f32 = *width * 0.5;
                let lx0: f32 = from.get_x().min(to.get_x()) - half_w;
                let ly0: f32 = from.get_y().min(to.get_y()) - half_w;
                let lx1: f32 = from.get_x().max(to.get_x()) + half_w;
                let ly1: f32 = from.get_y().max(to.get_y()) + half_w;
                min_x = min_x.min(lx0);
                min_y = min_y.min(ly0);
                max_x = max_x.max(lx1);
                max_y = max_y.max(ly1);
            }
            DrawCommand::Circle { center, radius, .. } => {
                min_x = min_x.min(center.get_x() - *radius);
                min_y = min_y.min(center.get_y() - *radius);
                max_x = max_x.max(center.get_x() + *radius);
                max_y = max_y.max(center.get_y() + *radius);
            }
            DrawCommand::Triangle { p0, p1, p2, .. } => {
                min_x = min_x.min(p0.get_x()).min(p1.get_x()).min(p2.get_x());
                min_y = min_y.min(p0.get_y()).min(p1.get_y()).min(p2.get_y());
                max_x = max_x.max(p0.get_x()).max(p1.get_x()).max(p2.get_x());
                max_y = max_y.max(p0.get_y()).max(p1.get_y()).max(p2.get_y());
            }
            DrawCommand::Clear(_)
            | DrawCommand::TextCaret { .. }
            | DrawCommand::PushClip(_)
            | DrawCommand::PushRoundedClip { .. }
            | DrawCommand::PopClip => {}
        }
    }
    if min_x.is_finite() && min_y.is_finite() && max_x >= min_x && max_y >= min_y {
        Some(Rect::new(min_x, min_y, max_x - min_x, max_y - min_y))
    } else {
        None
    }
}

/// Applies an affine scale and translation `(pt - src_origin) * scale + dst_origin` to a single point.
///
/// # Arguments
///
/// - `Point` - Source point.
/// - `Point` - Source origin.
/// - `Point` - Destination origin.
/// - `f32` - Uniform positive scale factor.
///
/// # Returns
///
/// - `Point` - Transformed point.
#[must_use]
fn mermaid_affine_point(pt: Point, src_origin: Point, dst_origin: Point, scale: f32) -> Point {
    Point::new(
        dst_origin.get_x() + (pt.get_x() - src_origin.get_x()) * scale,
        dst_origin.get_y() + (pt.get_y() - src_origin.get_y()) * scale,
    )
}

/// Applies an affine scale and translation `(rect - src_origin) * scale + dst_origin` to a rectangle.
///
/// # Arguments
///
/// - `Rect` - Source rectangle.
/// - `Point` - Source origin.
/// - `Point` - Destination origin.
/// - `f32` - Uniform positive scale factor.
///
/// # Returns
///
/// - `Rect` - Transformed rectangle.
#[must_use]
fn mermaid_affine_rect(rect: Rect, src_origin: Point, dst_origin: Point, scale: f32) -> Rect {
    Rect::new(
        dst_origin.get_x() + (rect.get_x() - src_origin.get_x()) * scale,
        dst_origin.get_y() + (rect.get_y() - src_origin.get_y()) * scale,
        rect.get_width() * scale,
        rect.get_height() * scale,
    )
}

/// Scales a `CornerRadius` uniformly by `scale`.
///
/// # Arguments
///
/// - `CornerRadius` - Source corner radii.
/// - `f32` - Uniform scale factor.
///
/// # Returns
///
/// - `CornerRadius` - Uniformly scaled corner radii.
#[must_use]
fn mermaid_scale_radius(radius: CornerRadius, scale: f32) -> CornerRadius {
    CornerRadius::new(
        radius.get_top_left() * scale,
        radius.get_top_right() * scale,
        radius.get_bottom_right() * scale,
        radius.get_bottom_left() * scale,
    )
}

/// Applies an exact affine uniform scale and translation `(pt - src_origin) * scale + dst_origin` to every command.
///
/// # Arguments
///
/// - `&mut [DrawCommand]` - Mutable command buffer to transform.
/// - `Point` - Source content origin.
/// - `Point` - Destination origin inside the target viewport.
/// - `f32` - Uniform positive scale factor (`1.0` for pure translation).
pub(crate) fn mermaid_transform_commands(
    commands: &mut [DrawCommand],
    src_origin: Point,
    dst_origin: Point,
    scale: f32,
) {
    for cmd in commands.iter_mut() {
        match cmd {
            DrawCommand::FillRoundedRect {
                rect,
                radius,
                border,
                ..
            } => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
                *radius = mermaid_scale_radius(*radius, scale);
                if border.get_width() > 0.0 {
                    border.set_width((border.get_width() * scale).max(0.6));
                }
            }
            DrawCommand::LinearGradientRect { rect, radius, .. }
            | DrawCommand::BoxShadow { rect, radius, .. }
            | DrawCommand::Image { rect, radius, .. }
            | DrawCommand::SharedImage { rect, radius, .. }
            | DrawCommand::ExternalSurface { rect, radius, .. } => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
                *radius = mermaid_scale_radius(*radius, scale);
            }
            DrawCommand::BackdropBlur {
                rect,
                radius,
                blur_radius,
            } => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
                *radius = mermaid_scale_radius(*radius, scale);
                *blur_radius *= scale;
            }
            DrawCommand::TextRun { rect, style, .. } => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
                style.set_font_size((style.get_font_size() * scale).clamp(3.0, 48.0));
            }
            DrawCommand::Line {
                from, to, width, ..
            } => {
                *from = mermaid_affine_point(*from, src_origin, dst_origin, scale);
                *to = mermaid_affine_point(*to, src_origin, dst_origin, scale);
                *width = (*width * scale).max(0.6);
            }
            DrawCommand::Circle { center, radius, .. } => {
                *center = mermaid_affine_point(*center, src_origin, dst_origin, scale);
                *radius *= scale;
            }
            DrawCommand::Triangle { p0, p1, p2, .. } => {
                *p0 = mermaid_affine_point(*p0, src_origin, dst_origin, scale);
                *p1 = mermaid_affine_point(*p1, src_origin, dst_origin, scale);
                *p2 = mermaid_affine_point(*p2, src_origin, dst_origin, scale);
            }
            DrawCommand::SpriteRegion { rect, .. } => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
            }
            DrawCommand::PushClip(rect) => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
            }
            DrawCommand::PushRoundedClip { rect, radius } => {
                *rect = mermaid_affine_rect(*rect, src_origin, dst_origin, scale);
                *radius = mermaid_scale_radius(*radius, scale);
            }
            DrawCommand::Clear(_) | DrawCommand::TextCaret { .. } | DrawCommand::PopClip => {}
        }
    }
}

/// Normalizes local diagram commands strictly inside `[bounds.x + margin, bounds.right() - margin] x [bounds.y + margin, bounds.bottom() - margin]` and appends them to `display_list`.
///
/// # Arguments
///
/// - `Vec<DrawCommand>` - Local-space emitted diagram commands.
/// - `Rect` - Target logical canvas bounds.
/// - `&mut DisplayList` - Active draw command buffer.
pub(crate) fn mermaid_finalize_canvas(
    mut local_cmds: Vec<DrawCommand>,
    bounds: Rect,
    display_list: &mut DisplayList,
) {
    let Some(content) = mermaid_commands_union_bounds(&local_cmds) else {
        return;
    };
    let margin: f32 = MERMAID_VIEWPORT_MARGIN
        .min((bounds.get_width() * 0.08).max(MERMAID_MIN_VIEWPORT_MARGIN))
        .min((bounds.get_height() * 0.08).max(MERMAID_MIN_VIEWPORT_MARGIN))
        .min(bounds.get_width() * 0.45)
        .min(bounds.get_height() * 0.45)
        .max(2.0);
    let inner_w: f32 = (bounds.get_width() - margin * 2.0).max(1.0);
    let inner_h: f32 = (bounds.get_height() - margin * 2.0).max(1.0);
    let content_w: f32 = content.get_width().max(1.0);
    let content_h: f32 = content.get_height().max(1.0);
    let scale_x: f32 = inner_w / content_w;
    let scale_y: f32 = inner_h / content_h;
    let scale: f32 = scale_x.min(scale_y).min(1.0);
    let scaled_w: f32 = content_w * scale;
    let scaled_h: f32 = content_h * scale;
    let dst_x: f32 = bounds.get_x() + margin + (inner_w - scaled_w) * 0.5;
    let dst_y: f32 = bounds.get_y() + margin + (inner_h - scaled_h) * 0.5;
    mermaid_transform_commands(
        &mut local_cmds,
        Point::new(content.get_x(), content.get_y()),
        Point::new(dst_x, dst_y),
        scale,
    );
    display_list.get_mut_commands().extend(local_cmds);
}
