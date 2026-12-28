use super::*;

/// Counts visual lines in `text` under grapheme-safe soft wrapping at `max_cols` narrow cell units.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text containing optional hard `'\n'` line breaks.
/// - `f32` - Positive column budget per visual line in narrow-character cell units.
///
/// # Returns
///
/// - `usize` - Total number of wrapped visual lines (`>= 1`).
#[must_use]
fn count_wrapped_visual_lines(text: &str, max_cols: f32) -> usize {
    let mut total_lines: usize = 0;
    for line in text.split('\n') {
        let mut line_cols: f32 = 0.0;
        let mut wrapped: usize = 1;
        let mut pos: usize = 0;
        let len: usize = line.len();
        while pos < len {
            let min_next: usize = line[pos..]
                .chars()
                .next()
                .map_or(len, |ch: char| pos + ch.len_utf8());
            let next: usize = GlyphKey::next_grapheme_boundary(line, pos)
                .max(min_next)
                .min(len);
            let cluster: &str = &line[pos..next];
            let starts_wide: bool = cluster
                .chars()
                .next()
                .is_some_and(SystemFontInfo::is_wide_unicode);
            let cell_w: f32 = if starts_wide || cluster.contains('\u{200D}') {
                2.0
            } else {
                1.0
            };
            if line_cols > 0.0 && line_cols + cell_w > max_cols {
                wrapped += 1;
                line_cols = cell_w;
            } else {
                line_cols += cell_w;
            }
            pos = next;
        }
        total_lines += wrapped;
    }
    total_lines.max(1)
}

/// Computes the auto-growing logical height for the multi-line chat composer textarea accounting for `preedit` and grapheme-safe soft wrapping.
///
/// # Arguments
///
/// - `&str` - Committed composer draft text.
/// - `&str` - Active IME composition pre-edit text inserted at `caret_byte`.
/// - `usize` - Caret byte offset inside `draft` where `preedit` is displayed.
/// - `f32` - Available inner content width in logical pixels (falls back to `420.0` when `<= 0.0` or non-finite).
///
/// # Returns
///
/// - `f32` - Clamped height in `[CHAT_COMPOSER_MIN_HEIGHT, CHAT_COMPOSER_MAX_HEIGHT]`.
#[must_use]
pub(crate) fn compute_composer_height_with_layout(
    draft: &str,
    preedit: &str,
    caret_byte: usize,
    content_width_px: f32,
) -> f32 {
    let default_wrap_w: f32 = 420.0;
    let char_width: f32 = 8.0;
    let vertical_pad: f32 = 30.0;
    let avail_w: f32 = if content_width_px.is_finite() && content_width_px > 0.0 {
        content_width_px
    } else {
        default_wrap_w
    };
    let max_cols: f32 = (avail_w / char_width).max(1.0);
    let lines: usize = if preedit.is_empty() {
        count_wrapped_visual_lines(draft, max_cols)
    } else {
        let clamped: usize = caret_byte.min(draft.len());
        let mut split: usize = 0;
        while split < clamped {
            let min_next: usize = draft[split..]
                .chars()
                .next()
                .map_or(draft.len(), |ch: char| split + ch.len_utf8());
            let next: usize = GlyphKey::next_grapheme_boundary(draft, split)
                .max(min_next)
                .min(draft.len());
            if next > clamped {
                break;
            }
            split = next;
        }
        let mut combined: String = String::with_capacity(draft.len() + preedit.len());
        combined.push_str(&draft[..split]);
        combined.push_str(preedit);
        combined.push_str(&draft[split..]);
        count_wrapped_visual_lines(combined.as_str(), max_cols)
    };
    let raw: f32 = vertical_pad + (lines as f32) * CHAT_COMPOSER_LINE_HEIGHT;
    raw.clamp(CHAT_COMPOSER_MIN_HEIGHT, CHAT_COMPOSER_MAX_HEIGHT)
}

/// Computes the auto-growing logical height for the multi-line chat composer textarea based on line count and default soft-wrap width.
///
/// # Arguments
///
/// - `&str` - Current composer draft text.
///
/// # Returns
///
/// - `f32` - Clamped height in `[CHAT_COMPOSER_MIN_HEIGHT, CHAT_COMPOSER_MAX_HEIGHT]`.
#[must_use]
pub(crate) fn compute_composer_height(draft: &str) -> f32 {
    compute_composer_height_with_layout(draft, "", draft.len(), 0.0)
}

/// Draws a crisp upward send arrow vector glyph inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_chat_send_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 16.0;
    let sw: f32 = (side * 0.13).clamp(1.5, 2.2);
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 8.0 * u, oy + 12.8 * u),
        to: Point::new(ox + 8.0 * u, oy + 3.6 * u),
        color,
        width: sw,
    });
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 4.0 * u, oy + 7.6 * u),
        to: Point::new(ox + 8.0 * u, oy + 3.4 * u),
        color,
        width: sw,
    });
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 12.0 * u, oy + 7.6 * u),
        to: Point::new(ox + 8.0 * u, oy + 3.4 * u),
        color,
        width: sw,
    });
}

/// Draws a crisp rounded stop square glyph inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground fill color.
pub(crate) fn draw_chat_stop_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 16.0;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(ox + 4.2 * u, oy + 4.2 * u, 7.6 * u, 7.6 * u),
        color,
        radius: CornerRadius::all((1.6 * u).max(1.2)),
        border: Border::default(),
    });
}

/// Draws a crisp paperclip attachment vector glyph inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_chat_attach_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 16.0;
    let sw: f32 = (side * 0.11).clamp(1.25, 1.9);
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(ox + 5.0 * u, oy + 2.4 * u, 6.0 * u, 11.2 * u),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(3.0 * u),
        border: Border::new(sw, color),
    });
    dl.push(DrawCommand::Line {
        from: Point::new(ox + 8.0 * u, oy + 5.2 * u),
        to: Point::new(ox + 8.0 * u, oy + 10.6 * u),
        color,
        width: sw,
    });
}

/// Resolves the default display name and avatar initials for a `ChatRole`.
///
/// # Arguments
///
/// - `ChatRole` - Participant role.
///
/// # Returns
///
/// - `(&'static str, &'static str)` - `(default_author_label, avatar_initials)`.
#[must_use]
pub(crate) fn chat_role_identity(role: ChatRole) -> (&'static str, &'static str) {
    match role {
        ChatRole::User => (CHAT_ROLE_USER_LABEL, CHAT_AVATAR_USER),
        ChatRole::Assistant => (CHAT_ROLE_ASSISTANT_LABEL, CHAT_AVATAR_ASSISTANT),
        ChatRole::System => (CHAT_ROLE_SYSTEM_LABEL, CHAT_AVATAR_SYSTEM),
    }
}

/// Resolves the semantic surface role for a `ChatRole` avatar badge.
///
/// # Arguments
///
/// - `ChatRole` - Participant role.
///
/// # Returns
///
/// - `SurfaceRole` - Contrast-safe avatar surface role.
#[must_use]
pub(crate) fn chat_role_avatar_surface(role: ChatRole) -> SurfaceRole {
    match role {
        ChatRole::User => SurfaceRole::Primary,
        ChatRole::Assistant => SurfaceRole::Secondary,
        ChatRole::System => SurfaceRole::Muted,
    }
}

/// Resolves the contrast-safe bubble fill, foreground, and border colors for a `ChatRole`.
///
/// # Arguments
///
/// - `ThemePalette` - Active resolved theme palette.
/// - `ChatRole` - Message participant role.
///
/// # Returns
///
/// - `SurfaceColors` - Bubble background, guaranteed readable foreground, and refined border color.
#[must_use]
pub(crate) fn resolve_chat_bubble_surface(palette: ThemePalette, role: ChatRole) -> SurfaceColors {
    match role {
        ChatRole::User => {
            let card_surf: SurfaceColors = palette.surface(SurfaceRole::Card);
            let bg: Color = blend_over(palette.get_primary().with_alpha(20), card_surf.get_bg());
            let border: Color =
                blend_over(palette.get_primary().with_alpha(52), card_surf.get_border());
            let fg: Color = palette.readable_foreground_with(palette.get_foreground(), bg);
            SurfaceColors::new(bg, fg, border)
        }
        ChatRole::Assistant => palette.surface(SurfaceRole::Card),
        ChatRole::System => palette.surface(SurfaceRole::Muted),
    }
}

/// Draws a crisp vector thumbs-up or thumbs-down icon glyph inside `bounds`.
///
/// # Arguments
///
/// - `bool` - `true` for thumbs-up, `false` for thumbs-down.
/// - `Rect` - Target logical bounding rectangle.
/// - `&mut DisplayList` - Destination vector display list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_chat_thumb_icon(
    thumbs_up: bool,
    bounds: Rect,
    dl: &mut DisplayList,
    color: Color,
) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 16.0;
    let sw: f32 = (side * 0.11).clamp(1.2, 1.9);
    let cuff_y: f32 = if thumbs_up {
        oy + 7.2 * u
    } else {
        oy + 2.8 * u
    };
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(ox + 2.2 * u, cuff_y, 2.8 * u, 6.0 * u),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all((0.9 * u).max(0.8)),
        border: Border::new(sw, color),
    });
    let segs: [(f32, f32, f32, f32); 6] = [
        (5.0, 7.6, 7.6, 3.0),
        (7.6, 3.0, 9.2, 3.0),
        (9.2, 3.0, 8.8, 6.6),
        (8.8, 6.6, 13.4, 6.6),
        (13.4, 6.6, 12.2, 13.0),
        (12.2, 13.0, 5.0, 13.0),
    ];
    for (ax, ay, bx, by) in segs.into_iter() {
        let from_y: f32 = if thumbs_up {
            oy + ay * u
        } else {
            oy + (16.0 - ay) * u
        };
        let to_y: f32 = if thumbs_up {
            oy + by * u
        } else {
            oy + (16.0 - by) * u
        };
        dl.push(DrawCommand::Line {
            from: Point::new(ox + ax * u, from_y),
            to: Point::new(ox + bx * u, to_y),
            color,
            width: sw,
        });
    }
}

/// Mounts a compact hover-revealed 24x24 vector icon button for chat message actions.
///
/// # Arguments
///
/// - `&str` - Accessible button label.
/// - `ThemeTokens` - Base theme tokens.
/// - `PaintFn` - Vector icon painting closure receiving `(bounds, display_list, live_tokens)`.
/// - `ClickFn` - Click callback closure.
///
/// # Returns
///
/// - `NodeId` - Mounted icon action button handle.
#[must_use]
pub(crate) fn mount_chat_action_icon_btn<PaintFn, ClickFn>(
    a11y_label: &str,
    base_tokens: ThemeTokens,
    paint_fn: PaintFn,
    on_click: ClickFn,
) -> NodeId
where
    PaintFn: Fn(Rect, &mut DisplayList, ThemeTokens) + 'static,
    ClickFn: Fn(&Event) + 'static,
{
    let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
    let pal: ThemePalette = init_tok.get_palette();
    let geo: ThemeGeometry = init_tok.get_geometry();
    let btn_st: Style = style! {
        Width::Size(Length::Number(CHAT_ACTION_BTN_SIZE))
        Height::Size(Length::Number(CHAT_ACTION_BTN_SIZE))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Radius(Length::Number(geo.get_radius_sm()))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_st: Style = style! {
        Paint::Background(pal.get_accent())
    };
    let icon_st: Style = style! {
        Width::Size(Length::Number(14.0))
        Height::Size(Length::Number(14.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let painter = move |bounds: Rect, dl: &mut DisplayList| {
        let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        paint_fn(bounds, dl, cur_tok);
    };
    let label_owned: String = a11y_label.to_string();
    let btn_node: NodeId = view! {
        row {
            style: btn_st
            role: A11yRole::Button
            a11y_label: label_owned
            on_click: on_click
            canvas {
                style: icon_st
                painter: painter
            }
        }
    };
    let hover_paint: PaintStyle = hover_st.get_paint();
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    btn_node
}

/// Maps `ChatToolStatus` to its display badge label and semantic `EuvTone`.
///
/// # Arguments
///
/// - `ChatToolStatus` - Tool invocation status.
///
/// # Returns
///
/// - `(&'static str, EuvTone)` - `(status_label, semantic_tone)`.
#[must_use]
pub(crate) fn chat_tool_status_meta(status: ChatToolStatus) -> (&'static str, EuvTone) {
    match status {
        ChatToolStatus::Pending => (CHAT_TOOL_PENDING, EuvTone::Neutral),
        ChatToolStatus::Running => (CHAT_TOOL_RUNNING, EuvTone::Primary),
        ChatToolStatus::Succeeded => (CHAT_TOOL_SUCCEEDED, EuvTone::Success),
        ChatToolStatus::Failed => (CHAT_TOOL_FAILED, EuvTone::Destructive),
    }
}
