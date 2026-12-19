use super::*;

/// Extracts the UTF-8 substring slice spanning `[start_char, end_char)` from `text`, safely clamping to valid character boundaries.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Inclusive starting character index.
/// - `usize` - Exclusive ending character index.
///
/// # Returns
///
/// - `&str` - Extracted UTF-8 slice (empty when `start_char >= end_char`).
#[must_use]
pub(crate) fn extract_char_range(text: &str, start_char: usize, end_char: usize) -> &str {
    if start_char >= end_char || text.is_empty() {
        return "";
    }
    let mut start_byte: usize = text.len();
    let mut end_byte: usize = text.len();
    for (char_idx, (byte_idx, _)) in text.char_indices().enumerate() {
        if char_idx == start_char {
            start_byte = byte_idx;
        }
        if char_idx == end_char {
            end_byte = byte_idx;
            break;
        }
    }
    if start_byte >= end_byte {
        ""
    } else {
        &text[start_byte..end_byte]
    }
}

/// Maps each wrapped `TextLine` back to its inclusive-start, exclusive-end character indices inside `text`.
///
/// # Arguments
///
/// - `&str` - Original source UTF-8 text.
/// - `&TextLayoutResult` - Wrapped layout produced by `DeterministicTextMeasurer`.
///
/// # Returns
///
/// - `Vec<(usize, usize, f32)>` - Ordered `(start_char, end_char, line_width)` tuples for each line.
#[must_use]
pub(crate) fn map_text_lines_to_char_ranges(
    text: &str,
    layout: &TextLayoutResult,
) -> Vec<(usize, usize, f32)> {
    let chars: Vec<char> = text.chars().collect();
    let total: usize = chars.len();
    let lines: &[TextLine] = layout.get_lines().as_slice();
    let mut ranges: Vec<(usize, usize, f32)> = Vec::with_capacity(lines.len());
    let mut cursor: usize = 0;
    for (line_idx, line) in lines.iter().enumerate() {
        let line_str: &str = line.get_text().as_str();
        let first_line_char: Option<char> = line_str.chars().next();
        if line_idx > 0 && cursor < total {
            if chars[cursor] == '\n' {
                cursor += 1;
            } else {
                let mut peek: usize = cursor;
                while peek < total && chars[peek] == ' ' {
                    peek += 1;
                }
                if peek < total && chars[peek] == '\n' {
                    cursor = peek + 1;
                } else if first_line_char != Some(' ') {
                    cursor = peek;
                }
            }
        }
        let start_char: usize = cursor.min(total);
        let line_char_len: usize = line_str.chars().count();
        let end_char: usize = start_char.saturating_add(line_char_len).min(total);
        cursor = end_char;
        ranges.push((start_char, end_char, line.get_width()));
    }
    ranges
}

/// Computes the aligned horizontal starting coordinate for a laid-out line inside `rect`.
///
/// # Arguments
///
/// - `Rect` - Logical text content bounding rectangle.
/// - `f32` - Measured logical width of the line.
/// - `TextAlign` - Horizontal text alignment mode.
///
/// # Returns
///
/// - `f32` - Logical X origin where the line's first glyph starts.
#[must_use]
pub(crate) fn line_aligned_origin_x(rect: Rect, line_width: f32, align: TextAlign) -> f32 {
    match align {
        TextAlign::Left => rect.get_x(),
        TextAlign::Center => rect.get_x() + ((rect.get_width() - line_width) * 0.5).max(0.0),
        TextAlign::Right => rect.get_x() + (rect.get_width() - line_width).max(0.0),
    }
}

/// Hit-tests logical pointer coordinates `point` against `text` inside `rect` to return the nearest character boundary index.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `TextStyle` - Typography style used for measurement and alignment.
/// - `Rect` - Screen-space logical text content bounding box.
/// - `Point` - Screen-space logical pointer coordinates.
///
/// # Returns
///
/// - `usize` - Nearest character index in `0..=text.chars().count()`.
#[must_use]
pub(crate) fn hit_test_text_char(text: &str, style: TextStyle, rect: Rect, point: Point) -> usize {
    let total_chars: usize = text.chars().count();
    if total_chars == 0 {
        return 0;
    }
    let max_w: f32 = rect.get_width().max(1.0);
    let layout: TextLayoutResult = DeterministicTextMeasurer.measure(text, style, Some(max_w));
    let lines: &[TextLine] = layout.get_lines().as_slice();
    if lines.is_empty() {
        return 0;
    }
    let line_h: f32 = layout.get_line_height_px().max(1.0);
    let ranges: Vec<(usize, usize, f32)> = map_text_lines_to_char_ranges(text, &layout);
    let raw_line: isize = ((point.get_y() - rect.get_y()) / line_h).floor() as isize;
    if raw_line < 0 {
        return 0;
    }
    let max_line: usize = lines.len().saturating_sub(1);
    if (raw_line as usize) > max_line {
        return total_chars;
    }
    let line_idx: usize = raw_line as usize;
    let (start_char, end_char, line_w): (usize, usize, f32) = ranges[line_idx];
    let line_str: &str = lines[line_idx].get_text().as_str();
    let origin_x: f32 = line_aligned_origin_x(rect, line_w, style.get_align());
    if text_has_bidi_or_complex(line_str) {
        let mut visual: Vec<(usize, usize, usize, usize, bool, f32)> = Vec::new();
        fill_visual_line_clusters(line_str, style, &mut visual);
        if let Some(&(_, _, first_cs, first_cl, first_rtl, _)) = visual.first()
            && point.get_x() <= origin_x
        {
            let edge: usize = if first_rtl {
                first_cs.saturating_add(first_cl)
            } else {
                first_cs
            };
            return start_char.saturating_add(edge).min(total_chars);
        }
        let mut pen_x: f32 = origin_x;
        for &(_, _, cs, cl, is_rtl, adv) in visual.iter() {
            let safe_adv: f32 = adv.max(0.0);
            if point.get_x() < pen_x + safe_adv * 0.5 {
                let edge: usize = if is_rtl { cs.saturating_add(cl) } else { cs };
                return start_char.saturating_add(edge).min(total_chars);
            }
            if point.get_x() < pen_x + safe_adv {
                let edge: usize = if is_rtl { cs } else { cs.saturating_add(cl) };
                return start_char.saturating_add(edge).min(total_chars);
            }
            pen_x += safe_adv;
        }
        if let Some(&(_, _, last_cs, last_cl, last_rtl, _)) = visual.last() {
            let edge: usize = if last_rtl {
                last_cs
            } else {
                last_cs.saturating_add(last_cl)
            };
            return start_char.saturating_add(edge).min(total_chars);
        }
        return end_char.min(total_chars);
    }
    if point.get_x() <= origin_x {
        return start_char;
    }
    let mut pen_x: f32 = origin_x;
    let mut byte_idx: usize = 0;
    let mut col_idx: usize = 0;
    while byte_idx < line_str.len() {
        let next_idx: usize = next_grapheme_boundary(line_str, byte_idx);
        let cluster: &str = &line_str[byte_idx..next_idx];
        byte_idx = next_idx;
        let cluster_chars: usize = cluster.chars().count();
        let adv: f32 = measure_effective_grapheme_advance(cluster, style).max(0.0);
        if point.get_x() < pen_x + adv * 0.5 {
            return start_char.saturating_add(col_idx).min(total_chars);
        }
        pen_x += adv;
        col_idx = col_idx.saturating_add(cluster_chars);
    }
    end_char.min(total_chars)
}

/// Computes visual highlight rectangles covering the ordered character range `range` within laid-out `text`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `TextStyle` - Typography style matching the rendered `TextRun`.
/// - `Rect` - Logical text content bounding box.
/// - `(usize, usize)` - Ordered `(start_char, end_char)` selection span.
///
/// # Returns
///
/// - `Vec<Rect>` - Per-line logical highlight rectangles in top-to-bottom order.
#[must_use]
pub(crate) fn compute_text_selection_rects(
    text: &str,
    style: TextStyle,
    rect: Rect,
    range: (usize, usize),
) -> Vec<Rect> {
    let (sel_start, sel_end): (usize, usize) = range;
    if sel_start >= sel_end || text.is_empty() {
        return Vec::new();
    }
    let max_w: f32 = rect.get_width().max(1.0);
    let layout: TextLayoutResult = DeterministicTextMeasurer.measure(text, style, Some(max_w));
    let lines: &[TextLine] = layout.get_lines().as_slice();
    if lines.is_empty() {
        return Vec::new();
    }
    let line_h: f32 = layout.get_line_height_px().max(1.0);
    let is_single_line: bool = lines.len() == 1;
    let is_left_aligned: bool = style.get_align() == TextAlign::Left;
    let ranges: Vec<(usize, usize, f32)> = map_text_lines_to_char_ranges(text, &layout);
    let mut out: Vec<Rect> = Vec::new();
    for (line_idx, &(line_start, line_end, line_w)) in ranges.iter().enumerate() {
        let ov_start: usize = sel_start.max(line_start);
        let ov_end: usize = sel_end.min(line_end);
        let origin_x: f32 = line_aligned_origin_x(rect, line_w, style.get_align());
        let line_y0: f32 = rect.get_y() + (line_idx as f32) * line_h;
        let line_y1: f32 = rect.get_y() + ((line_idx + 1) as f32) * line_h;
        let rect_h: f32 = (line_y1 - line_y0).max(1.0);
        if ov_start < ov_end {
            let rel_start: usize = ov_start.saturating_sub(line_start);
            let rel_end: usize = ov_end.saturating_sub(line_start);
            let line_str: &str = lines[line_idx].get_text().as_str();
            if text_has_bidi_or_complex(line_str) {
                let mut visual: Vec<(usize, usize, usize, usize, bool, f32)> = Vec::new();
                fill_visual_line_clusters(line_str, style, &mut visual);
                let mut pen_x: f32 = origin_x;
                let mut span_opt: Option<(f32, f32)> = None;
                for &(_, _, cs, cl, _, adv) in visual.iter() {
                    let safe_adv: f32 = adv.max(0.0);
                    let selected: bool = cs < rel_end && cs.saturating_add(cl) > rel_start;
                    if selected {
                        match span_opt.as_mut() {
                            Some((_, sx1)) => *sx1 = pen_x + safe_adv,
                            None => span_opt = Some((pen_x, pen_x + safe_adv)),
                        }
                    } else if let Some((sx0, sx1)) = span_opt.take() {
                        let clamped_x1: f32 = sx1.min(rect.right());
                        out.push(Rect::new(sx0, line_y0, (clamped_x1 - sx0).max(2.0), rect_h));
                    }
                    pen_x += safe_adv;
                }
                if let Some((sx0, sx1)) = span_opt {
                    let clamped_x1: f32 = sx1.min(rect.right());
                    out.push(Rect::new(sx0, line_y0, (clamped_x1 - sx0).max(2.0), rect_h));
                }
                continue;
            }
            let mut x0: f32 = origin_x;
            let mut x1: f32 = origin_x;
            let mut byte_idx: usize = 0;
            let mut col_idx: usize = 0;
            while byte_idx < line_str.len() {
                let next_idx: usize = next_grapheme_boundary(line_str, byte_idx);
                let cluster: &str = &line_str[byte_idx..next_idx];
                byte_idx = next_idx;
                let cluster_chars: usize = cluster.chars().count();
                let adv: f32 = measure_effective_grapheme_advance(cluster, style).max(0.0);
                if col_idx.saturating_add(cluster_chars) <= rel_start {
                    x0 += adv;
                }
                if col_idx < rel_end {
                    x1 += adv;
                } else {
                    break;
                }
                col_idx = col_idx.saturating_add(cluster_chars);
            }
            if is_single_line && is_left_aligned && ov_start == line_start {
                x0 = rect.get_x();
            }
            if ov_end == line_end {
                let line_right: f32 = origin_x + line_w;
                x1 = x1.max(line_right).min(rect.right());
            } else {
                x1 = x1.min(rect.right());
            }
            let width: f32 = (x1 - x0).max(2.0);
            out.push(Rect::new(x0, line_y0, width, rect_h));
        } else if line_start == line_end && sel_start <= line_start && sel_end > line_end {
            let empty_w: f32 = (style.get_font_size() * 0.35).max(4.0);
            out.push(Rect::new(origin_x, line_y0, empty_w, rect_h));
        }
    }
    out
}

/// Classifies a Unicode character into word, whitespace, or punctuation group for double-click word selection.
///
/// # Arguments
///
/// - `char` - Character to classify.
///
/// # Returns
///
/// - `u8` - Class tag (`0` = word/identifier, `1` = whitespace, `2` = punctuation).
#[must_use]
fn selection_char_class(ch: char) -> u8 {
    if ch.is_alphanumeric() || ch == '_' {
        0
    } else if ch.is_whitespace() {
        1
    } else {
        2
    }
}

/// Computes the inclusive-start, exclusive-end word character range enclosing `char_idx` for double-click selection.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Clicked character index.
///
/// # Returns
///
/// - `(usize, usize)` - Ordered `(start_char, end_char)` range spanning the enclosing word or token.
#[must_use]
pub(crate) fn word_bounds_at_char(text: &str, char_idx: usize) -> (usize, usize) {
    let chars: Vec<char> = text.chars().collect();
    let len: usize = chars.len();
    if len == 0 {
        return (0, 0);
    }
    let anchor: usize = if char_idx >= len {
        len.saturating_sub(1)
    } else {
        char_idx
    };
    let cls: u8 = selection_char_class(chars[anchor]);
    let mut start: usize = anchor;
    while start > 0 && selection_char_class(chars[start - 1]) == cls {
        start -= 1;
    }
    let mut end: usize = anchor + 1;
    while end < len && selection_char_class(chars[end]) == cls {
        end += 1;
    }
    (start, end)
}

/// Resolves a crisp opaque handle accent color from a translucent selection highlight tint.
///
/// # Arguments
///
/// - `Color` - Effective selection highlight color.
///
/// # Returns
///
/// - `Color` - Opaque accent color for caret stems and teardrop handles.
#[must_use]
pub(crate) fn selection_accent_from_highlight(highlight: Color) -> Color {
    let [r, g, b, a]: [u8; 4] = highlight.to_rgba_bytes();
    if a == 0 {
        TOUCH_SELECTION_ACCENT_FALLBACK
    } else {
        Color::rgba(r, g, b, 255)
    }
}

/// Builds complete handle and floating Copy / Select All toolbar geometry from first and last selection highlight rectangles.
///
/// # Arguments
///
/// - `Rect` - First (leading) logical highlight rectangle of the selection.
/// - `Rect` - Last (trailing) logical highlight rectangle of the selection.
/// - `Color` - Solid accent color for stems and teardrop handles.
/// - `Size` - Active logical viewport size for clamping and auto-flip positioning.
/// - `bool` - Whether the floating action toolbar should be visible.
/// - `&TouchSelectionToolbarTheme` - Active project-aligned toolbar geometry and spacing theme.
///
/// # Returns
///
/// - `TouchSelectionOverlayGeometry` - Resolved logical overlay geometry.
#[must_use]
pub(crate) fn build_touch_selection_overlay_geometry(
    first_rect: Rect,
    last_rect: Rect,
    accent_color: Color,
    viewport: Size,
    toolbar_visible: bool,
    theme: &TouchSelectionToolbarTheme,
) -> TouchSelectionOverlayGeometry {
    let start_x: f32 = first_rect.get_x();
    let start_top_y: f32 = first_rect.get_y();
    let start_bottom_y: f32 = first_rect.bottom();
    let end_x: f32 = last_rect.right();
    let end_top_y: f32 = last_rect.get_y();
    let end_bottom_y: f32 = last_rect.bottom();
    let start_handle_center: Point = Point::new(
        start_x - TOUCH_SELECTION_HANDLE_SPREAD_X_DP,
        start_bottom_y + TOUCH_SELECTION_HANDLE_DROP_OFFSET_DP,
    );
    let end_handle_center: Point = Point::new(
        end_x + TOUCH_SELECTION_HANDLE_SPREAD_X_DP,
        end_bottom_y + TOUCH_SELECTION_HANDLE_DROP_OFFSET_DP,
    );
    let inset: f32 = theme.get_inset().max(0.0);
    let btn_h: f32 = theme.get_button_height().max(24.0);
    let div_w: f32 = TOUCH_SELECTION_TOOLBAR_DIVIDER_WIDTH_DP;
    let copy_w: f32 = TOUCH_SELECTION_TOOLBAR_COPY_WIDTH_DP;
    let all_w: f32 = TOUCH_SELECTION_TOOLBAR_SELECT_ALL_WIDTH_DP;
    let tb_w: f32 = inset + copy_w + inset + div_w + inset + all_w + inset;
    let tb_h: f32 = btn_h + inset * 2.0;
    let margin: f32 = theme.get_margin().max(0.0);
    let gap: f32 = theme.get_gap().max(4.0);
    let vp_w: f32 = viewport.get_width().max(tb_w + margin * 2.0);
    let vp_h: f32 = viewport.get_height().max(tb_h + margin * 2.0);
    let anchor_mid_x: f32 = if (end_top_y - start_top_y).abs() <= 4.0 {
        (start_x + end_x) * 0.5
    } else {
        (first_rect.get_x() + first_rect.right()) * 0.5
    };
    let max_tb_x: f32 = (vp_w - tb_w - margin).max(margin);
    let tb_x: f32 = (anchor_mid_x - tb_w * 0.5).clamp(margin, max_tb_x);
    let above_y: f32 = start_top_y - gap - tb_h;
    let max_tb_y: f32 = (vp_h - tb_h - margin).max(margin);
    let tb_y: f32 = if above_y >= margin {
        above_y.clamp(margin, max_tb_y)
    } else {
        let below_y: f32 = end_bottom_y
            + TOUCH_SELECTION_HANDLE_DROP_OFFSET_DP
            + TOUCH_SELECTION_HANDLE_RADIUS_DP
            + gap;
        below_y.clamp(margin, max_tb_y)
    };
    let toolbar_rect: Rect = Rect::new(tb_x, tb_y, tb_w, tb_h);
    let copy_rect: Rect = Rect::new(tb_x + inset, tb_y + inset, copy_w, btn_h);
    let divider_x: f32 = copy_rect.right() + inset;
    let select_all_rect: Rect = Rect::new(divider_x + div_w + inset, tb_y + inset, all_w, btn_h);
    TouchSelectionOverlayGeometry {
        start_x,
        start_top_y,
        start_bottom_y,
        start_handle_center,
        end_x,
        end_top_y,
        end_bottom_y,
        end_handle_center,
        accent_color,
        toolbar_rect,
        copy_rect,
        divider_x,
        select_all_rect,
        toolbar_visible,
    }
}
