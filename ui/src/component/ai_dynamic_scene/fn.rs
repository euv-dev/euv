use super::*;

/// Parses a hex color (`#RGB`, `#RRGGBB`, `#RRGGBBAA`) or semantic theme token name into an `euv::Color`.
///
/// # Arguments
///
/// - `&str` - Hex color or semantic token name.
/// - `ThemePalette` - Live theme palette used to resolve semantic tokens.
///
/// # Returns
///
/// - `Option<Color>` - Resolved color, or `None` when empty or unrecognized.
#[must_use]
pub(crate) fn parse_ai_dynamic_color(raw: &str, pal: ThemePalette) -> Option<Color> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(hex) = trimmed.strip_prefix('#') {
        if !hex.is_ascii() {
            return None;
        }
        let len: usize = hex.len();
        if len == 3 {
            let r: u8 = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g: u8 = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b: u8 = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            return Some(Color::rgba(r, g, b, 255));
        }
        if len == 6 {
            let r: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(Color::rgba(r, g, b, 255));
        }
        if len == 8 {
            let r: u8 = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g: u8 = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b: u8 = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a: u8 = u8::from_str_radix(&hex[6..8], 16).ok()?;
            return Some(Color::rgba(r, g, b, a));
        }
        return None;
    }
    match trimmed.to_ascii_lowercase().as_str() {
        AI_TOK_PRIMARY => Some(pal.get_primary()),
        AI_TOK_SECONDARY => Some(pal.get_secondary()),
        AI_TOK_MUTED => Some(pal.get_muted()),
        AI_TOK_MUTED_FG => Some(pal.get_muted_foreground()),
        AI_TOK_CARD => Some(pal.get_card()),
        AI_TOK_BACKGROUND => Some(pal.get_background()),
        AI_TOK_FOREGROUND => Some(pal.get_foreground()),
        AI_TOK_BORDER => Some(pal.get_border()),
        AI_TOK_SUCCESS => Some(pal.get_success()),
        AI_TOK_WARNING => Some(pal.get_warning()),
        AI_TOK_DESTRUCTIVE => Some(pal.get_destructive()),
        AI_TOK_TRANSPARENT => Some(COLOR_TRANSPARENT),
        _ => None,
    }
}

/// Maps a dynamic sound cue name string onto an `euv::SoundCue`.
///
/// # Arguments
///
/// - `&str` - Raw sound cue name.
///
/// # Returns
///
/// - `SoundCue` - Matching `euv::SoundCue` variant.
#[must_use]
pub(crate) fn resolve_ai_sound_cue(name: &str) -> SoundCue {
    match name.trim().to_ascii_lowercase().as_str() {
        AI_CUE_LASER | AI_CUE_SHOOT => SoundCue::Laser,
        AI_CUE_EXPLOSION | "hit" => SoundCue::Explosion,
        AI_CUE_PICKUP | AI_CUE_COIN => SoundCue::Pickup,
        AI_CUE_BOUNCE => SoundCue::Bounce,
        AI_CUE_DASH | AI_CUE_JUMP => SoundCue::Dash,
        AI_CUE_GAMEOVER => SoundCue::GameOver,
        AI_CUE_VICTORY | "win" => SoundCue::Victory,
        AI_CUE_COMBO => SoundCue::ComboChime,
        AI_CUE_CHECKPOINT => SoundCue::Checkpoint,
        AI_CUE_WAVE_CLEAR => SoundCue::WaveClear,
        AI_CUE_SPLASH => SoundCue::WaterSplash,
        AI_CUE_CLICK => SoundCue::UiClick,
        _ => SoundCue::UiClick,
    }
}

/// Maps a native `KeyCode` to its canonical dynamic script key string.
///
/// # Arguments
///
/// - `KeyCode` - Keyboard key code.
///
/// # Returns
///
/// - `Option<String>` - Canonical key name exposed in `event.key` and `event.keys`.
#[must_use]
pub(crate) fn key_code_to_ai_key_name(code: KeyCode) -> Option<String> {
    match code {
        KeyCode::ArrowUp => Some(AI_KEY_ARROW_UP.to_string()),
        KeyCode::ArrowDown => Some(AI_KEY_ARROW_DOWN.to_string()),
        KeyCode::ArrowLeft => Some(AI_KEY_ARROW_LEFT.to_string()),
        KeyCode::ArrowRight => Some(AI_KEY_ARROW_RIGHT.to_string()),
        KeyCode::Space => Some(AI_KEY_SPACE.to_string()),
        KeyCode::Enter => Some(AI_KEY_ENTER.to_string()),
        KeyCode::Escape => Some(AI_KEY_ESCAPE.to_string()),
        KeyCode::Backspace => Some(AI_KEY_BACKSPACE.to_string()),
        KeyCode::Tab => Some(AI_KEY_TAB.to_string()),
        KeyCode::Character(ch) => Some(ch.to_string()),
        _ => None,
    }
}

/// Paints a slice of [`AiCanvasDrawCmd`] commands directly onto a native `euv::DisplayList` with guaranteed clip-stack balance.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination native display list.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `&[AiCanvasDrawCmd]` - Ordered 2D drawing commands.
/// - `ThemePalette` - Active theme palette for token color resolution and fallbacks.
pub(crate) fn paint_ai_canvas_commands(
    dl: &mut DisplayList,
    bounds: Rect,
    cmds: &[AiCanvasDrawCmd],
    pal: ThemePalette,
) {
    let ox: f32 = bounds.get_x();
    let oy: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width().max(1.0);
    let bh: f32 = bounds.get_height().max(1.0);
    dl.push(DrawCommand::PushClip(bounds));
    let mut user_clip_depth: usize = 0;
    for cmd in cmds.iter() {
        match cmd {
            AiCanvasDrawCmd::Clear { color } => {
                let fill: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_background());
                dl.push(DrawCommand::FillRoundedRect {
                    rect: bounds,
                    color: fill,
                    radius: CornerRadius::all(0.0),
                    border: Border::new(0.0, COLOR_TRANSPARENT),
                });
            }
            AiCanvasDrawCmd::Rect {
                x,
                y,
                w,
                h,
                radius,
                color,
                filled,
                stroke_width,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                let (fill_c, border): (Color, Border) = if *filled {
                    (col, Border::new(0.0, COLOR_TRANSPARENT))
                } else {
                    (
                        COLOR_TRANSPARENT,
                        Border::new(stroke_width.clamp(0.5, 24.0), col),
                    )
                };
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(ox + *x, oy + *y, w.max(0.5), h.max(0.5)),
                    color: fill_c,
                    radius: CornerRadius::all(radius.max(0.0)),
                    border,
                });
            }
            AiCanvasDrawCmd::GradientRect {
                x,
                y,
                w,
                h,
                radius,
                color_start,
                color_end,
                angle_deg,
            } => {
                let c1: Color =
                    parse_ai_dynamic_color(color_start, pal).unwrap_or_else(|| pal.get_primary());
                let c2: Color =
                    parse_ai_dynamic_color(color_end, pal).unwrap_or_else(|| pal.get_secondary());
                dl.push(DrawCommand::LinearGradientRect {
                    rect: Rect::new(ox + *x, oy + *y, w.max(0.5), h.max(0.5)),
                    gradient: LinearGradient::new(*angle_deg, c1, c2),
                    radius: CornerRadius::all(radius.max(0.0)),
                });
            }
            AiCanvasDrawCmd::RadialGradientRect {
                x,
                y,
                w,
                h,
                radius,
                inner_color,
                outer_color,
                center_x,
                center_y,
                grad_radius,
            } => {
                let c1: Color =
                    parse_ai_dynamic_color(inner_color, pal).unwrap_or_else(|| pal.get_primary());
                let c2: Color =
                    parse_ai_dynamic_color(outer_color, pal).unwrap_or_else(|| pal.get_secondary());
                dl.push(DrawCommand::RadialGradientRect {
                    rect: Rect::new(ox + *x, oy + *y, w.max(0.5), h.max(0.5)),
                    gradient: RadialGradient::new(
                        center_x.clamp(0.0, 1.0),
                        center_y.clamp(0.0, 1.0),
                        grad_radius.clamp(0.05, 4.0),
                        c1,
                        c2,
                    ),
                    radius: CornerRadius::all(radius.max(0.0)),
                });
            }
            AiCanvasDrawCmd::ConicGradientRect {
                x,
                y,
                w,
                h,
                radius,
                color_start,
                color_end,
                start_angle_deg,
                center_x,
                center_y,
            } => {
                let c1: Color =
                    parse_ai_dynamic_color(color_start, pal).unwrap_or_else(|| pal.get_primary());
                let c2: Color =
                    parse_ai_dynamic_color(color_end, pal).unwrap_or_else(|| pal.get_secondary());
                dl.push(DrawCommand::ConicGradientRect {
                    rect: Rect::new(ox + *x, oy + *y, w.max(0.5), h.max(0.5)),
                    gradient: ConicGradient::new(
                        center_x.clamp(0.0, 1.0),
                        center_y.clamp(0.0, 1.0),
                        *start_angle_deg,
                        c1,
                        c2,
                    ),
                    radius: CornerRadius::all(radius.max(0.0)),
                });
            }
            AiCanvasDrawCmd::BoxShadow {
                x,
                y,
                w,
                h,
                radius,
                blur,
                offset_x,
                offset_y,
                color,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| Color::rgba(0, 0, 0, 72));
                dl.push(DrawCommand::BoxShadow {
                    rect: Rect::new(ox + *x, oy + *y, w.max(1.0), h.max(1.0)),
                    radius: CornerRadius::all(radius.max(0.0)),
                    shadow: Shadow::new(*offset_x, *offset_y, blur.max(0.0), 0.0, col),
                });
            }
            AiCanvasDrawCmd::Circle {
                cx,
                cy,
                r,
                color,
                filled,
                stroke_width,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                let rad: f32 = r.max(0.5);
                if *filled {
                    dl.push(DrawCommand::Circle {
                        center: Point::new(ox + *cx, oy + *cy),
                        radius: rad,
                        color: col,
                    });
                } else {
                    dl.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(ox + *cx - rad, oy + *cy - rad, rad * 2.0, rad * 2.0),
                        color: COLOR_TRANSPARENT,
                        radius: CornerRadius::all(rad),
                        border: Border::new(stroke_width.clamp(0.5, 24.0), col),
                    });
                }
            }
            AiCanvasDrawCmd::Ellipse {
                cx,
                cy,
                rx,
                ry,
                color,
                filled,
                stroke_width,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                let r_x: f32 = rx.max(1.0);
                let r_y: f32 = ry.max(1.0);
                let segs: usize = 24;
                let center: Point = Point::new(ox + *cx, oy + *cy);
                let sw: f32 = stroke_width.clamp(0.5, 24.0);
                for idx in 0..segs {
                    let a0: f32 = (idx as f32 / segs as f32) * TAU;
                    let a1: f32 = ((idx + 1) as f32 / segs as f32) * TAU;
                    let p0: Point =
                        Point::new(ox + *cx + a0.cos() * r_x, oy + *cy + a0.sin() * r_y);
                    let p1: Point =
                        Point::new(ox + *cx + a1.cos() * r_x, oy + *cy + a1.sin() * r_y);
                    if *filled {
                        dl.push(DrawCommand::Triangle {
                            p0: center,
                            p1: p0,
                            p2: p1,
                            color: col,
                        });
                    } else {
                        dl.push(DrawCommand::Line {
                            from: p0,
                            to: p1,
                            color: col,
                            width: sw,
                        });
                    }
                }
            }
            AiCanvasDrawCmd::Triangle {
                x0,
                y0,
                x1,
                y1,
                x2,
                y2,
                color,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                dl.push(DrawCommand::Triangle {
                    p0: Point::new(ox + *x0, oy + *y0),
                    p1: Point::new(ox + *x1, oy + *y1),
                    p2: Point::new(ox + *x2, oy + *y2),
                    color: col,
                });
            }
            AiCanvasDrawCmd::Polygon {
                points,
                color,
                filled,
                stroke_width,
            } => {
                if points.len() >= 3 {
                    let col: Color =
                        parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                    if *filled {
                        let p0: Point = Point::new(ox + points[0][0], oy + points[0][1]);
                        for idx in 1..(points.len() - 1) {
                            let p1: Point = Point::new(ox + points[idx][0], oy + points[idx][1]);
                            let p2: Point =
                                Point::new(ox + points[idx + 1][0], oy + points[idx + 1][1]);
                            dl.push(DrawCommand::Triangle {
                                p0,
                                p1,
                                p2,
                                color: col,
                            });
                        }
                    } else {
                        let sw: f32 = stroke_width.clamp(0.5, 24.0);
                        for idx in 0..points.len() {
                            let next: usize = (idx + 1) % points.len();
                            dl.push(DrawCommand::Line {
                                from: Point::new(ox + points[idx][0], oy + points[idx][1]),
                                to: Point::new(ox + points[next][0], oy + points[next][1]),
                                color: col,
                                width: sw,
                            });
                        }
                    }
                }
            }
            AiCanvasDrawCmd::Polyline {
                points,
                width,
                color,
                closed,
            } => {
                if points.len() >= 2 {
                    let col: Color =
                        parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                    let sw: f32 = width.clamp(0.5, 24.0);
                    for seg in points.windows(2) {
                        dl.push(DrawCommand::Line {
                            from: Point::new(ox + seg[0][0], oy + seg[0][1]),
                            to: Point::new(ox + seg[1][0], oy + seg[1][1]),
                            color: col,
                            width: sw,
                        });
                    }
                    if *closed && points.len() >= 3 {
                        let last: [f32; 2] = points[points.len() - 1];
                        dl.push(DrawCommand::Line {
                            from: Point::new(ox + last[0], oy + last[1]),
                            to: Point::new(ox + points[0][0], oy + points[0][1]),
                            color: col,
                            width: sw,
                        });
                    }
                }
            }
            AiCanvasDrawCmd::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                color,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                dl.push(DrawCommand::Line {
                    from: Point::new(ox + *x1, oy + *y1),
                    to: Point::new(ox + *x2, oy + *y2),
                    color: col,
                    width: width.clamp(0.5, 24.0),
                });
            }
            AiCanvasDrawCmd::DashedLine {
                x1,
                y1,
                x2,
                y2,
                width,
                color,
                dash_len,
                gap_len,
                phase,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                dl.push(DrawCommand::DashedLine {
                    from: Point::new(ox + *x1, oy + *y1),
                    to: Point::new(ox + *x2, oy + *y2),
                    color: col,
                    width: width.clamp(0.5, 24.0),
                    dash: StrokeDash::new(dash_len.max(0.5), gap_len.max(0.0), *phase),
                });
            }
            AiCanvasDrawCmd::Arc {
                cx,
                cy,
                r,
                start_deg,
                end_deg,
                color,
                width,
                filled,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                let rad: f32 = r.max(1.0);
                let sweep: f32 = (*end_deg - *start_deg).clamp(-360.0, 360.0);
                let segs: usize = ((sweep.abs() / 10.0).ceil() as usize).clamp(4, 48);
                let center: Point = Point::new(ox + *cx, oy + *cy);
                let sw: f32 = width.clamp(0.5, 24.0);
                for idx in 0..segs {
                    let a0: f32 = (start_deg + sweep * (idx as f32 / segs as f32)).to_radians();
                    let a1: f32 =
                        (start_deg + sweep * ((idx + 1) as f32 / segs as f32)).to_radians();
                    let p0: Point =
                        Point::new(ox + *cx + a0.cos() * rad, oy + *cy + a0.sin() * rad);
                    let p1: Point =
                        Point::new(ox + *cx + a1.cos() * rad, oy + *cy + a1.sin() * rad);
                    if *filled {
                        dl.push(DrawCommand::Triangle {
                            p0: center,
                            p1: p0,
                            p2: p1,
                            color: col,
                        });
                    } else {
                        dl.push(DrawCommand::Line {
                            from: p0,
                            to: p1,
                            color: col,
                            width: sw,
                        });
                    }
                }
            }
            AiCanvasDrawCmd::Text {
                x,
                y,
                text,
                size,
                color,
                bold,
                mono,
                align,
            } => {
                let col: Color =
                    parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_foreground());
                let fsize: f32 = size.clamp(9.0, 64.0);
                let mut ts: TextStyle = TextStyle::default();
                let _: &mut TextStyle = ts.set_font_size(fsize).set_color(col);
                if *bold {
                    let _: &mut TextStyle = ts.set_weight(FontWeight::Bold);
                }
                if *mono {
                    let _: &mut TextStyle = ts.set_family(FontFamily::Monospace);
                }
                let est_w: f32 = ((text.chars().count() as f32) * fsize * 0.64).max(24.0);
                let draw_x: f32 = match align {
                    AiCanvasTextAlign::Left => ox + *x,
                    AiCanvasTextAlign::Center => {
                        let _: &mut TextStyle = ts.set_align(TextAlign::Center);
                        ox + *x - est_w * 0.5
                    }
                    AiCanvasTextAlign::Right => {
                        let _: &mut TextStyle = ts.set_align(TextAlign::Right);
                        ox + *x - est_w
                    }
                };
                dl.push(DrawCommand::TextRun {
                    rect: Rect::new(draw_x, oy + *y, est_w.max(bw - *x).max(40.0), fsize * 1.45),
                    text: text.clone(),
                    style: ts,
                });
            }
            AiCanvasDrawCmd::Grid {
                cell_w,
                cell_h,
                color,
                width,
            } => {
                let col: Color = parse_ai_dynamic_color(color, pal)
                    .unwrap_or_else(|| pal.get_border().with_alpha(96));
                let cw: f32 = cell_w.max(6.0);
                let ch: f32 = cell_h.max(6.0);
                let sw: f32 = width.clamp(0.5, 4.0);
                let mut gx: f32 = cw;
                while gx < bw {
                    dl.push(DrawCommand::Line {
                        from: Point::new(ox + gx, oy),
                        to: Point::new(ox + gx, oy + bh),
                        color: col,
                        width: sw,
                    });
                    gx += cw;
                }
                let mut gy: f32 = ch;
                while gy < bh {
                    dl.push(DrawCommand::Line {
                        from: Point::new(ox, oy + gy),
                        to: Point::new(ox + bw, oy + gy),
                        color: col,
                        width: sw,
                    });
                    gy += ch;
                }
            }
            AiCanvasDrawCmd::SpriteGrid {
                x,
                y,
                pixel_size,
                rows,
                palette,
            } => {
                let ps: f32 = pixel_size.clamp(1.0, 64.0);
                for (ry, row) in rows.iter().enumerate() {
                    for (rx, ch) in row.chars().enumerate() {
                        if ch == '.' || ch == ' ' {
                            continue;
                        }
                        let key: String = ch.to_string();
                        if let Some(hex) = palette.get(&key)
                            && let Some(col) = parse_ai_dynamic_color(hex, pal)
                        {
                            dl.push(DrawCommand::FillRoundedRect {
                                rect: Rect::new(
                                    ox + *x + (rx as f32) * ps,
                                    oy + *y + (ry as f32) * ps,
                                    ps,
                                    ps,
                                ),
                                color: col,
                                radius: CornerRadius::all(0.0),
                                border: Border::new(0.0, COLOR_TRANSPARENT),
                            });
                        }
                    }
                }
            }
            AiCanvasDrawCmd::PushClip { x, y, w, h, radius } => {
                let clip_rect: Rect = Rect::new(ox + *x, oy + *y, w.max(0.0), h.max(0.0));
                if *radius > 0.0 {
                    dl.push(DrawCommand::PushRoundedClip {
                        rect: clip_rect,
                        radius: CornerRadius::all(*radius),
                    });
                } else {
                    dl.push(DrawCommand::PushClip(clip_rect));
                }
                user_clip_depth += 1;
            }
            AiCanvasDrawCmd::PopClip => {
                if user_clip_depth > 0 {
                    dl.push(DrawCommand::PopClip);
                    user_clip_depth -= 1;
                }
            }
        }
    }
    while user_clip_depth > 0 {
        dl.push(DrawCommand::PopClip);
        user_clip_depth -= 1;
    }
    dl.push(DrawCommand::PopClip);
}

/// Builds unit procedural 3D vertex positions and triangle indices for an [`AiScene3dShape`].
///
/// # Arguments
///
/// - `AiScene3dShape` - Requested primitive shape.
///
/// # Returns
///
/// - `(Vec<[f32; 3]>, Vec<[usize; 3]>)` - Vertex positions and counter-clockwise triangle indices.
#[must_use]
pub(crate) fn build_ai_scene3d_mesh(shape: AiScene3dShape) -> (Vec<[f32; 3]>, Vec<[usize; 3]>) {
    match shape {
        AiScene3dShape::Cube => {
            let verts: Vec<[f32; 3]> = vec![
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ];
            let tris: Vec<[usize; 3]> = vec![
                [0, 2, 1],
                [0, 3, 2],
                [4, 5, 6],
                [4, 6, 7],
                [0, 4, 7],
                [0, 7, 3],
                [1, 2, 6],
                [1, 6, 5],
                [3, 7, 6],
                [3, 6, 2],
                [0, 1, 5],
                [0, 5, 4],
            ];
            (verts, tris)
        }
        AiScene3dShape::Plane => {
            let verts: Vec<[f32; 3]> = vec![
                [-0.5, 0.0, -0.5],
                [0.5, 0.0, -0.5],
                [0.5, 0.0, 0.5],
                [-0.5, 0.0, 0.5],
            ];
            let tris: Vec<[usize; 3]> = vec![[0, 2, 1], [0, 3, 2], [0, 1, 2], [0, 2, 3]];
            (verts, tris)
        }
        AiScene3dShape::Octahedron => {
            let verts: Vec<[f32; 3]> = vec![
                [0.0, 0.65, 0.0],
                [0.0, -0.65, 0.0],
                [0.6, 0.0, 0.0],
                [-0.6, 0.0, 0.0],
                [0.0, 0.0, 0.6],
                [0.0, 0.0, -0.6],
            ];
            let tris: Vec<[usize; 3]> = vec![
                [0, 4, 2],
                [0, 2, 5],
                [0, 5, 3],
                [0, 3, 4],
                [1, 2, 4],
                [1, 5, 2],
                [1, 3, 5],
                [1, 4, 3],
            ];
            (verts, tris)
        }
        AiScene3dShape::Pyramid => {
            let verts: Vec<[f32; 3]> = vec![
                [0.0, 0.6, 0.0],
                [-0.55, -0.45, -0.55],
                [0.55, -0.45, -0.55],
                [0.55, -0.45, 0.55],
                [-0.55, -0.45, 0.55],
            ];
            let tris: Vec<[usize; 3]> = vec![
                [0, 1, 2],
                [0, 2, 3],
                [0, 3, 4],
                [0, 4, 1],
                [1, 3, 2],
                [1, 4, 3],
            ];
            (verts, tris)
        }
        AiScene3dShape::Cone => {
            let segs: usize = 16;
            let mut verts: Vec<[f32; 3]> = vec![[0.0, 0.6, 0.0], [0.0, -0.5, 0.0]];
            for i in 0..segs {
                let a: f32 = (i as f32 / segs as f32) * TAU;
                verts.push([a.cos() * 0.55, -0.5, a.sin() * 0.55]);
            }
            let mut tris: Vec<[usize; 3]> = Vec::new();
            for i in 0..segs {
                let curr: usize = 2 + i;
                let next: usize = 2 + ((i + 1) % segs);
                tris.push([0, next, curr]);
                tris.push([1, curr, next]);
            }
            (verts, tris)
        }
        AiScene3dShape::Cylinder => {
            let segs: usize = 16;
            let mut verts: Vec<[f32; 3]> = vec![[0.0, 0.5, 0.0], [0.0, -0.5, 0.0]];
            for i in 0..segs {
                let a: f32 = (i as f32 / segs as f32) * TAU;
                let x: f32 = a.cos() * 0.5;
                let z: f32 = a.sin() * 0.5;
                verts.push([x, 0.5, z]);
                verts.push([x, -0.5, z]);
            }
            let mut tris: Vec<[usize; 3]> = Vec::new();
            for i in 0..segs {
                let t0: usize = 2 + i * 2;
                let b0: usize = t0 + 1;
                let t1: usize = 2 + ((i + 1) % segs) * 2;
                let b1: usize = t1 + 1;
                tris.push([0, t1, t0]);
                tris.push([1, b0, b1]);
                tris.push([t0, t1, b1]);
                tris.push([t0, b1, b0]);
            }
            (verts, tris)
        }
        AiScene3dShape::Sphere => {
            let stacks: usize = 8;
            let slices: usize = 14;
            let mut verts: Vec<[f32; 3]> = Vec::new();
            let mut tris: Vec<[usize; 3]> = Vec::new();
            for i in 0..=stacks {
                let phi: f32 = (i as f32 / stacks as f32) * PI;
                let y: f32 = 0.55 * phi.cos();
                let ring_r: f32 = 0.55 * phi.sin();
                for j in 0..slices {
                    let theta: f32 = (j as f32 / slices as f32) * TAU;
                    verts.push([ring_r * theta.cos(), y, ring_r * theta.sin()]);
                }
            }
            for i in 0..stacks {
                for j in 0..slices {
                    let next_j: usize = (j + 1) % slices;
                    let a: usize = i * slices + j;
                    let b: usize = i * slices + next_j;
                    let c: usize = (i + 1) * slices + j;
                    let d: usize = (i + 1) * slices + next_j;
                    tris.push([a, b, d]);
                    tris.push([a, d, c]);
                }
            }
            (verts, tris)
        }
        AiScene3dShape::Torus => {
            let rings: usize = 16;
            let sides: usize = 10;
            let major_r: f32 = 0.48;
            let minor_r: f32 = 0.18;
            let mut verts: Vec<[f32; 3]> = Vec::new();
            let mut tris: Vec<[usize; 3]> = Vec::new();
            for i in 0..rings {
                let u: f32 = (i as f32 / rings as f32) * TAU;
                let cu: f32 = u.cos();
                let su: f32 = u.sin();
                for j in 0..sides {
                    let v: f32 = (j as f32 / sides as f32) * TAU;
                    let radial: f32 = major_r + minor_r * v.cos();
                    verts.push([radial * cu, minor_r * v.sin(), radial * su]);
                }
            }
            for i in 0..rings {
                let next_i: usize = (i + 1) % rings;
                for j in 0..sides {
                    let next_j: usize = (j + 1) % sides;
                    let a: usize = i * sides + j;
                    let b: usize = next_i * sides + j;
                    let c: usize = next_i * sides + next_j;
                    let d: usize = i * sides + next_j;
                    tris.push([a, b, c]);
                    tris.push([a, c, d]);
                }
            }
            (verts, tris)
        }
    }
}

/// Returns a cached static reference to the unit-space `AiScene3dUnitMesh` primitive for `shape` with zero per-frame allocation.
///
/// # Arguments
///
/// - `AiScene3dShape` - Primitive 3D shape variant.
///
/// # Returns
///
/// - `&'static AiScene3dUnitMesh` - Shared static mesh geometry.
#[must_use]
pub(crate) fn cached_ai_scene3d_mesh(shape: AiScene3dShape) -> &'static AiScene3dUnitMesh {
    let table: &'static [AiScene3dUnitMesh; 8] = AI_SCENE3D_MESH_CACHE.get_or_init(|| {
        let build_entry: fn(AiScene3dShape) -> AiScene3dUnitMesh =
            |kind: AiScene3dShape| -> AiScene3dUnitMesh {
                let (verts, tris): (Vec<[f32; 3]>, Vec<[usize; 3]>) = build_ai_scene3d_mesh(kind);
                AiScene3dUnitMesh { verts, tris }
            };
        [
            build_entry(AiScene3dShape::Cube),
            build_entry(AiScene3dShape::Plane),
            build_entry(AiScene3dShape::Octahedron),
            build_entry(AiScene3dShape::Pyramid),
            build_entry(AiScene3dShape::Cone),
            build_entry(AiScene3dShape::Cylinder),
            build_entry(AiScene3dShape::Sphere),
            build_entry(AiScene3dShape::Torus),
        ]
    });
    let idx: usize = match shape {
        AiScene3dShape::Cube => 0,
        AiScene3dShape::Plane => 1,
        AiScene3dShape::Octahedron => 2,
        AiScene3dShape::Pyramid => 3,
        AiScene3dShape::Cone => 4,
        AiScene3dShape::Cylinder => 5,
        AiScene3dShape::Sphere => 6,
        AiScene3dShape::Torus => 7,
    };
    &table[idx]
}

/// Normalizes a 3D vector, returning `[0.0, 1.0, 0.0]` when near zero length.
///
/// # Arguments
///
/// - `[f32; 3]` - Input vector.
///
/// # Returns
///
/// - `[f32; 3]` - Unit vector.
#[must_use]
fn vec3_norm(v: [f32; 3]) -> [f32; 3] {
    let len: f32 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len < 1.0e-6 {
        [0.0, 1.0, 0.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// Computes the 3D cross product `a x b`.
///
/// # Arguments
///
/// - `[f32; 3]` - Left vector.
/// - `[f32; 3]` - Right vector.
///
/// # Returns
///
/// - `[f32; 3]` - Cross product vector.
#[must_use]
fn vec3_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Computes the 3D dot product `a . b`.
///
/// # Arguments
///
/// - `[f32; 3]` - Left vector.
/// - `[f32; 3]` - Right vector.
///
/// # Returns
///
/// - `f32` - Dot product scalar.
#[must_use]
fn vec3_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Applies scale, Euler XYZ rotation, and translation to a local 3D vertex.
///
/// # Arguments
///
/// - `[f32; 3]` - Local vertex coordinate.
/// - `[f32; 3]` - Scale `[sx, sy, sz]`.
/// - `[f32; 3]` - Euler rotation `[rx, ry, rz]` in radians.
/// - `[f32; 3]` - World translation `[tx, ty, tz]`.
///
/// # Returns
///
/// - `[f32; 3]` - Transformed world-space vertex.
#[must_use]
fn transform_mesh_vert(v: [f32; 3], scale: [f32; 3], rot: [f32; 3], pos: [f32; 3]) -> [f32; 3] {
    let sx: f32 = v[0] * scale[0];
    let sy: f32 = v[1] * scale[1];
    let sz: f32 = v[2] * scale[2];
    let (cx, sx_r): (f32, f32) = (rot[0].cos(), rot[0].sin());
    let y1: f32 = sy * cx - sz * sx_r;
    let z1: f32 = sy * sx_r + sz * cx;
    let (cy, sy_r): (f32, f32) = (rot[1].cos(), rot[1].sin());
    let x2: f32 = sx * cy + z1 * sy_r;
    let z2: f32 = -sx * sy_r + z1 * cy;
    let (cz, sz_r): (f32, f32) = (rot[2].cos(), rot[2].sin());
    let x3: f32 = x2 * cz - y1 * sz_r;
    let y3: f32 = x2 * sz_r + y1 * cz;
    [x3 + pos[0], y3 + pos[1], z2 + pos[2]]
}

/// Converts an `euv::Color` into normalized linear-like `[r, g, b]` floats in `0.0..=1.0`.
///
/// # Arguments
///
/// - `Color` - Source RGBA color.
///
/// # Returns
///
/// - `[f32; 3]` - Normalized RGB components.
#[must_use]
fn color_to_rgb_norm(col: Color) -> [f32; 3] {
    [
        (col.get_red() as f32) / 255.0,
        (col.get_green() as f32) / 255.0,
        (col.get_blue() as f32) / 255.0,
    ]
}

/// Returns `(frames_rendered, peak_triangle_capacity)` from the thread-local reusable 3D scratch buffers.
///
/// # Returns
///
/// - `(u64, usize)` - Cumulative 3D frame count and retained triangle capacity high-water mark.
#[must_use]
pub(crate) fn ai_scene3d_scratch_stats() -> (u64, usize) {
    AI_SCENE3D_SCRATCH.with(|cell: &RefCell<AiScene3dScratchBuffers>| {
        let guard: Ref<'_, AiScene3dScratchBuffers> = cell.borrow();
        (guard.frames_rendered, guard.peak_tris)
    })
}

/// Resets the thread-local 3D rendering scratch telemetry counters while clearing cached per-frame buffers.
pub(crate) fn reset_ai_scene3d_scratch_stats() {
    AI_SCENE3D_SCRATCH.with(|cell: &RefCell<AiScene3dScratchBuffers>| {
        let mut guard: RefMut<'_, AiScene3dScratchBuffers> = cell.borrow_mut();
        guard.tris_out.clear();
        guard.world_verts.clear();
        guard.projected.clear();
        guard.point_lights.clear();
        guard.frames_rendered = 0;
        guard.peak_tris = 0;
    });
}

/// Renders a scriptable 3D scene using thread-local zero-alloc scratch buffers, PBR multi-light shading, atmospheric fog, and contact shadows.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target GPU display list.
/// - `Rect` - Viewport logical bounds.
/// - `&[AiScene3dCmd]` - Ordered 3D scene commands.
/// - `(f32, f32, f32)` - Camera orbit `(yaw, pitch, zoom)`.
/// - `ThemePalette` - Live theme color palette.
/// - `&mut Vec<AiScene3dHitBox>` - Output projected picking hitboxes sorted nearest-first.
pub(crate) fn paint_ai_scene3d_commands(
    dl: &mut DisplayList,
    bounds: Rect,
    cmds: &[AiScene3dCmd],
    orbit: (f32, f32, f32),
    pal: ThemePalette,
    hitboxes_out: &mut Vec<AiScene3dHitBox>,
) {
    AI_SCENE3D_SCRATCH.with(|cell: &RefCell<AiScene3dScratchBuffers>| {
        let mut scratch: RefMut<'_, AiScene3dScratchBuffers> = cell.borrow_mut();
        paint_ai_scene3d_with_scratch(dl, bounds, cmds, orbit, pal, hitboxes_out, &mut scratch);
    });
}

/// Inner zero-allocation 3D frame renderer operating directly on reusable `AiScene3dScratchBuffers`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target GPU display list.
/// - `Rect` - Viewport logical bounds.
/// - `&[AiScene3dCmd]` - Ordered 3D scene commands.
/// - `(f32, f32, f32)` - Camera orbit `(yaw, pitch, zoom)`.
/// - `ThemePalette` - Live theme color palette.
/// - `&mut Vec<AiScene3dHitBox>` - Output projected picking hitboxes sorted nearest-first.
/// - `&mut AiScene3dScratchBuffers` - Reusable per-thread scratch buffers.
fn paint_ai_scene3d_with_scratch(
    dl: &mut DisplayList,
    bounds: Rect,
    cmds: &[AiScene3dCmd],
    orbit: (f32, f32, f32),
    pal: ThemePalette,
    hitboxes_out: &mut Vec<AiScene3dHitBox>,
    scratch: &mut AiScene3dScratchBuffers,
) {
    hitboxes_out.clear();
    scratch.tris_out.clear();
    scratch.world_verts.clear();
    scratch.projected.clear();
    scratch.point_lights.clear();
    let ox: f32 = bounds.get_x();
    let oy: f32 = bounds.get_y();
    let bw: f32 = bounds.get_width().max(1.0);
    let bh: f32 = bounds.get_height().max(1.0);
    let mut sky_top: Color = pal.get_background();
    let mut sky_bot: Color = pal.get_muted();
    let mut cam_eye: [f32; 3] = [0.0, 2.6, 5.2];
    let mut cam_target: [f32; 3] = [0.0, 0.0, 0.0];
    let mut fov_deg: f32 = 50.0;
    let mut light_dir: [f32; 3] = vec3_norm([0.45, 0.85, 0.55]);
    let mut light_rgb: [f32; 3] = [1.0, 0.98, 0.95];
    let mut light_intensity: f32 = 1.0;
    let mut fog_opt: Option<AiScene3dFog> = None;
    let mut shadow_opt: Option<AiScene3dShadowPlane> = None;
    for cmd in cmds.iter() {
        match cmd {
            AiScene3dCmd::Sky {
                top_color,
                bottom_color,
            } => {
                if let Some(c) = parse_ai_dynamic_color(top_color, pal) {
                    sky_top = c;
                }
                if let Some(c) = parse_ai_dynamic_color(bottom_color, pal) {
                    sky_bot = c;
                }
            }
            AiScene3dCmd::Camera {
                eye,
                target,
                fov_deg: f,
            } => {
                cam_eye = *eye;
                cam_target = *target;
                fov_deg = f.clamp(20.0, 110.0);
            }
            AiScene3dCmd::Light {
                dir,
                color,
                intensity,
            } => {
                light_dir = vec3_norm(*dir);
                if let Some(c) = parse_ai_dynamic_color(color, pal) {
                    light_rgb = color_to_rgb_norm(c);
                }
                light_intensity = intensity.clamp(0.1, 3.0);
            }
            AiScene3dCmd::PointLight {
                pos,
                color,
                intensity,
                radius,
            } => {
                if scratch.point_lights.len() < AI_S3D_MAX_POINT_LIGHTS {
                    let col: Color =
                        parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                    scratch.point_lights.push(AiScene3dPointLight {
                        pos: *pos,
                        rgb: color_to_rgb_norm(col),
                        intensity: intensity.clamp(0.0, 5.0),
                        radius: radius.clamp(0.5, 60.0),
                    });
                }
            }
            AiScene3dCmd::Fog {
                color,
                near,
                far,
                density,
            } => {
                let col: Color = parse_ai_dynamic_color(color, pal).unwrap_or(sky_bot);
                let n: f32 = near.clamp(0.5, 80.0);
                let f: f32 = far.clamp(n + 0.5, 200.0);
                fog_opt = Some(AiScene3dFog {
                    rgb: color_to_rgb_norm(col),
                    near: n,
                    far: f,
                    density: density.clamp(0.0, 1.0),
                });
            }
            AiScene3dCmd::ShadowPlane { y, opacity, blur } => {
                shadow_opt = Some(AiScene3dShadowPlane {
                    y: y.clamp(-50.0, 50.0),
                    opacity: opacity.clamp(0.0, 0.85),
                    blur: blur.clamp(0.8, 2.0),
                });
            }
            _ => {}
        }
    }
    let sky_top_rgb: [f32; 3] = color_to_rgb_norm(sky_top);
    let sky_bot_rgb: [f32; 3] = color_to_rgb_norm(sky_bot);
    let rel: [f32; 3] = [
        cam_eye[0] - cam_target[0],
        cam_eye[1] - cam_target[1],
        cam_eye[2] - cam_target[2],
    ];
    let base_dist: f32 = (rel[0] * rel[0] + rel[1] * rel[1] + rel[2] * rel[2])
        .sqrt()
        .max(0.5);
    let dist: f32 = (base_dist / orbit.2.clamp(AI_S3D_MIN_ZOOM, AI_S3D_MAX_ZOOM)).clamp(0.6, 120.0);
    let base_yaw: f32 = rel[0].atan2(rel[2]);
    let base_pitch: f32 = (rel[1] / base_dist).clamp(-0.98, 0.98).asin();
    let yaw: f32 = base_yaw + orbit.0;
    let pitch: f32 = (base_pitch + orbit.1).clamp(-1.42, 1.42);
    let eye: [f32; 3] = [
        cam_target[0] + dist * pitch.cos() * yaw.sin(),
        cam_target[1] + dist * pitch.sin(),
        cam_target[2] + dist * pitch.cos() * yaw.cos(),
    ];
    let forward: [f32; 3] = vec3_norm([
        cam_target[0] - eye[0],
        cam_target[1] - eye[1],
        cam_target[2] - eye[2],
    ]);
    let right: [f32; 3] = vec3_norm(vec3_cross(forward, [0.0, 1.0, 0.0]));
    let up: [f32; 3] = vec3_cross(right, forward);
    let focal: f32 = (bh * 0.5) / (fov_deg.to_radians() * 0.5).tan().max(0.1);
    let project: &dyn Fn([f32; 3]) -> Option<(Point, f32)> =
        &|world_pt: [f32; 3]| -> Option<(Point, f32)> {
            let d: [f32; 3] = [
                world_pt[0] - eye[0],
                world_pt[1] - eye[1],
                world_pt[2] - eye[2],
            ];
            let cam_z: f32 = vec3_dot(d, forward);
            if cam_z <= 0.15 {
                return None;
            }
            let cam_x: f32 = vec3_dot(d, right);
            let cam_y: f32 = vec3_dot(d, up);
            let sx: f32 = ox + bw * 0.5 + (cam_x * focal) / cam_z;
            let sy: f32 = oy + bh * 0.5 - (cam_y * focal) / cam_z;
            Some((Point::new(sx, sy), cam_z))
        };
    dl.push(DrawCommand::PushClip(bounds));
    dl.push(DrawCommand::LinearGradientRect {
        rect: bounds,
        gradient: LinearGradient::new(0.0, sky_top, sky_bot),
        radius: CornerRadius::all(0.0),
    });
    for cmd in cmds.iter() {
        if let AiScene3dCmd::Grid {
            size,
            step,
            y,
            color,
        } = cmd
        {
            let grid_c: Color = parse_ai_dynamic_color(color, pal)
                .unwrap_or_else(|| pal.get_border().with_alpha(120));
            let s: f32 = size.clamp(1.0, 40.0);
            let st: f32 = step.clamp(0.25, 10.0);
            let steps: i32 = (s / st).floor() as i32;
            for idx in -steps..=steps {
                let offset: f32 = (idx as f32) * st;
                if let (Some((a, _)), Some((b, _))) =
                    (project([-s, *y, offset]), project([s, *y, offset]))
                {
                    dl.push(DrawCommand::Line {
                        from: a,
                        to: b,
                        color: grid_c,
                        width: 1.0,
                    });
                }
                if let (Some((a, _)), Some((b, _))) =
                    (project([offset, *y, -s]), project([offset, *y, s]))
                {
                    dl.push(DrawCommand::Line {
                        from: a,
                        to: b,
                        color: grid_c,
                        width: 1.0,
                    });
                }
            }
        }
    }
    if let Some(shadow) = shadow_opt
        && shadow.opacity > 0.01
    {
        for cmd in cmds.iter() {
            if let AiScene3dCmd::Mesh {
                shape,
                pos,
                scale,
                wireframe,
                ..
            } = cmd
                && !*wireframe
                && *shape != AiScene3dShape::Plane
            {
                let height_above: f32 = (pos[1] - shadow.y).max(0.0);
                let fade: f32 = (1.0 - height_above / 8.0).clamp(0.18, 1.0);
                let spread: f32 = (1.0 + height_above * 0.14) * shadow.blur;
                let rx: f32 = scale[0].abs().max(0.25) * 0.58 * spread;
                let rz: f32 = scale[2].abs().max(0.25) * 0.58 * spread;
                let sy: f32 = shadow.y + 0.004;
                let rings: [(f32, f32); 2] = [(1.0, 0.45), (0.62, 1.0)];
                for (scale_mul, ring_weight) in rings {
                    let a_u8: u8 =
                        (shadow.opacity * fade * ring_weight * 255.0).clamp(6.0, 210.0) as u8;
                    let col: Color = Color::rgba(8, 12, 20, a_u8);
                    let rxx: f32 = rx * scale_mul;
                    let rzz: f32 = rz * scale_mul;
                    let Some((c_pt, _)) = project([pos[0], sy, pos[2]]) else {
                        continue;
                    };
                    let mut ring_pts: [Option<Point>; 8] = [None; 8];
                    for (slot, pt_out) in ring_pts.iter_mut().enumerate() {
                        let ang: f32 = (slot as f32) * (TAU / 8.0);
                        *pt_out = project([pos[0] + rxx * ang.cos(), sy, pos[2] + rzz * ang.sin()])
                            .map(|p: (Point, f32)| p.0);
                    }
                    for slot in 0..8 {
                        let next_slot: usize = (slot + 1) % 8;
                        if let (Some(p1), Some(p2)) = (ring_pts[slot], ring_pts[next_slot]) {
                            dl.push(DrawCommand::Triangle {
                                p0: c_pt,
                                p1,
                                p2,
                                color: col,
                            });
                        }
                    }
                }
            }
        }
    }
    let AiScene3dScratchBuffers {
        tris_out,
        world_verts,
        projected,
        point_lights,
        frames_rendered,
        peak_tris,
    } = scratch;
    for cmd in cmds.iter() {
        if let AiScene3dCmd::Mesh {
            id,
            shape,
            pos,
            rot,
            scale,
            color,
            wireframe,
            metallic,
            roughness,
            emissive,
        } = cmd
        {
            let base_col: Color =
                parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
            let albedo: [f32; 3] = color_to_rgb_norm(base_col);
            let metal: f32 = metallic.clamp(0.0, 1.0);
            let rough: f32 = roughness.clamp(0.05, 1.0);
            let emis: f32 = emissive.clamp(0.0, 2.0);
            let spec_exp: f32 = 4.0 + (1.0 - rough) * (1.0 - rough) * 92.0;
            let diff_k: f32 = 1.0 - metal * 0.78;
            let f0: [f32; 3] = [
                0.04 + (albedo[0] - 0.04) * metal,
                0.04 + (albedo[1] - 0.04) * metal,
                0.04 + (albedo[2] - 0.04) * metal,
            ];
            let cached_mesh: &AiScene3dUnitMesh = cached_ai_scene3d_mesh(*shape);
            let local_verts: &[[f32; 3]] = cached_mesh.verts.as_slice();
            let indices: &[[usize; 3]] = cached_mesh.tris.as_slice();
            world_verts.clear();
            world_verts.reserve(local_verts.len());
            for v in local_verts.iter() {
                world_verts.push(transform_mesh_vert(*v, *scale, *rot, *pos));
            }
            projected.clear();
            projected.reserve(world_verts.len());
            for v in world_verts.iter() {
                projected.push(project(*v));
            }
            let mut min_x: f32 = f32::MAX;
            let mut min_y: f32 = f32::MAX;
            let mut max_x: f32 = f32::MIN;
            let mut max_y: f32 = f32::MIN;
            let mut depth_sum: f32 = 0.0;
            let mut depth_cnt: usize = 0;
            for pr in projected.iter().flatten() {
                let lx: f32 = pr.0.get_x() - ox;
                let ly: f32 = pr.0.get_y() - oy;
                min_x = min_x.min(lx);
                min_y = min_y.min(ly);
                max_x = max_x.max(lx);
                max_y = max_y.max(ly);
                depth_sum += pr.1;
                depth_cnt += 1;
            }
            let out_x: bool = max_x < 0.0 || min_x > bw;
            let out_y: bool = max_y < 0.0 || min_y > bh;
            let out_bounds: bool = out_x || out_y;
            if depth_cnt == 0 || out_bounds {
                continue;
            }
            if !id.is_empty() && depth_cnt > 0 {
                hitboxes_out.push(AiScene3dHitBox {
                    object_id: id.clone(),
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    depth: depth_sum / (depth_cnt as f32),
                });
            }
            for tri in indices.iter() {
                let (Some((p0, z0)), Some((p1, z1)), Some((p2, z2))) =
                    (projected[tri[0]], projected[tri[1]], projected[tri[2]])
                else {
                    continue;
                };
                let w0: [f32; 3] = world_verts[tri[0]];
                let w1: [f32; 3] = world_verts[tri[1]];
                let w2: [f32; 3] = world_verts[tri[2]];
                let e1: [f32; 3] = [w1[0] - w0[0], w1[1] - w0[1], w1[2] - w0[2]];
                let e2: [f32; 3] = [w2[0] - w0[0], w2[1] - w0[1], w2[2] - w0[2]];
                let normal: [f32; 3] = vec3_norm(vec3_cross(e1, e2));
                let center_w: [f32; 3] = [
                    (w0[0] + w1[0] + w2[0]) / 3.0,
                    (w0[1] + w1[1] + w2[1]) / 3.0,
                    (w0[2] + w1[2] + w2[2]) / 3.0,
                ];
                let view_dir: [f32; 3] = vec3_norm([
                    eye[0] - center_w[0],
                    eye[1] - center_w[1],
                    eye[2] - center_w[2],
                ]);
                let ndotv: f32 = vec3_dot(normal, view_dir);
                if !*wireframe && *shape != AiScene3dShape::Plane && ndotv < -0.1 {
                    continue;
                }
                let hemi_t: f32 = (normal[1] * 0.5 + 0.5).clamp(0.0, 1.0);
                let amb_r: f32 =
                    0.24 + 0.14 * (sky_bot_rgb[0] * (1.0 - hemi_t) + sky_top_rgb[0] * hemi_t);
                let amb_g: f32 =
                    0.24 + 0.14 * (sky_bot_rgb[1] * (1.0 - hemi_t) + sky_top_rgb[1] * hemi_t);
                let amb_b: f32 =
                    0.24 + 0.14 * (sky_bot_rgb[2] * (1.0 - hemi_t) + sky_top_rgb[2] * hemi_t);
                let ndotl: f32 = vec3_dot(normal, light_dir).abs();
                let half_v: [f32; 3] = vec3_norm([
                    light_dir[0] + view_dir[0],
                    light_dir[1] + view_dir[1],
                    light_dir[2] + view_dir[2],
                ]);
                let spec_s: f32 = vec3_dot(normal, half_v).max(0.0).powf(spec_exp)
                    * (0.35 + 0.85 * (1.0 - rough))
                    * light_intensity;
                let mut out_r: f32 = albedo[0]
                    * (amb_r + 0.72 * diff_k * ndotl * light_intensity * light_rgb[0] + emis)
                    + (0.35 + f0[0]) * spec_s * light_rgb[0];
                let mut out_g: f32 = albedo[1]
                    * (amb_g + 0.72 * diff_k * ndotl * light_intensity * light_rgb[1] + emis)
                    + (0.35 + f0[1]) * spec_s * light_rgb[1];
                let mut out_b: f32 = albedo[2]
                    * (amb_b + 0.72 * diff_k * ndotl * light_intensity * light_rgb[2] + emis)
                    + (0.35 + f0[2]) * spec_s * light_rgb[2];
                for pl in point_lights.iter() {
                    let to_l: [f32; 3] = [
                        pl.pos[0] - center_w[0],
                        pl.pos[1] - center_w[1],
                        pl.pos[2] - center_w[2],
                    ];
                    let d_sq: f32 = to_l[0] * to_l[0] + to_l[1] * to_l[1] + to_l[2] * to_l[2];
                    let r_sq: f32 = pl.radius * pl.radius;
                    if d_sq >= r_sq || d_sq <= 1e-6 {
                        continue;
                    }
                    let inv_d: f32 = 1.0 / d_sq.sqrt();
                    let ldir: [f32; 3] = [to_l[0] * inv_d, to_l[1] * inv_d, to_l[2] * inv_d];
                    let atten_w: f32 = 1.0 - d_sq / r_sq;
                    let atten: f32 = atten_w * atten_w * pl.intensity;
                    let p_ndotl: f32 = vec3_dot(normal, ldir).max(0.0);
                    let phalf: [f32; 3] = vec3_norm([
                        ldir[0] + view_dir[0],
                        ldir[1] + view_dir[1],
                        ldir[2] + view_dir[2],
                    ]);
                    let p_spec: f32 = vec3_dot(normal, phalf).max(0.0).powf(spec_exp)
                        * (0.3 + 0.7 * (1.0 - rough));
                    out_r += (albedo[0] * diff_k * p_ndotl + (0.35 + f0[0]) * p_spec)
                        * atten
                        * pl.rgb[0];
                    out_g += (albedo[1] * diff_k * p_ndotl + (0.35 + f0[1]) * p_spec)
                        * atten
                        * pl.rgb[1];
                    out_b += (albedo[2] * diff_k * p_ndotl + (0.35 + f0[2]) * p_spec)
                        * atten
                        * pl.rgb[2];
                }
                let tri_depth: f32 = (z0 + z1 + z2) / 3.0;
                if let Some(fog) = fog_opt {
                    let fog_t: f32 = ((tri_depth - fog.near) / (fog.far - fog.near).max(0.01))
                        .clamp(0.0, 1.0)
                        * fog.density;
                    out_r = out_r * (1.0 - fog_t) + fog.rgb[0] * fog_t;
                    out_g = out_g * (1.0 - fog_t) + fog.rgb[1] * fog_t;
                    out_b = out_b * (1.0 - fog_t) + fog.rgb[2] * fog_t;
                }
                let r: u8 = (out_r * 255.0).clamp(0.0, 255.0) as u8;
                let g: u8 = (out_g * 255.0).clamp(0.0, 255.0) as u8;
                let b: u8 = (out_b * 255.0).clamp(0.0, 255.0) as u8;
                let fill: Color = Color::rgba(r, g, b, base_col.get_alpha());
                let edge: Color = if *wireframe {
                    base_col
                } else {
                    Color::rgba(
                        ((r as f32) * 0.72) as u8,
                        ((g as f32) * 0.72) as u8,
                        ((b as f32) * 0.72) as u8,
                        120,
                    )
                };
                tris_out.push(AiScene3dProjectedTri {
                    p0,
                    p1,
                    p2,
                    depth: tri_depth,
                    fill,
                    edge,
                    wireframe: *wireframe,
                });
            }
        }
    }
    *frames_rendered = frames_rendered.saturating_add(1);
    *peak_tris = (*peak_tris).max(tris_out.capacity());
    tris_out.sort_by(|a: &AiScene3dProjectedTri, b: &AiScene3dProjectedTri| {
        b.depth.partial_cmp(&a.depth).unwrap_or(Ordering::Equal)
    });
    for tri in tris_out.iter() {
        if !tri.wireframe {
            dl.push(DrawCommand::Triangle {
                p0: tri.p0,
                p1: tri.p1,
                p2: tri.p2,
                color: tri.fill,
            });
        }
        let edge_w: f32 = if tri.wireframe { 1.35 } else { 0.6 };
        dl.push(DrawCommand::Line {
            from: tri.p0,
            to: tri.p1,
            color: tri.edge,
            width: edge_w,
        });
        dl.push(DrawCommand::Line {
            from: tri.p1,
            to: tri.p2,
            color: tri.edge,
            width: edge_w,
        });
        dl.push(DrawCommand::Line {
            from: tri.p2,
            to: tri.p0,
            color: tri.edge,
            width: edge_w,
        });
    }
    for cmd in cmds.iter() {
        match cmd {
            AiScene3dCmd::Line3d {
                from,
                to,
                color,
                width,
            } => {
                if let (Some((a, _)), Some((b, _))) = (project(*from), project(*to)) {
                    let col: Color =
                        parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_primary());
                    dl.push(DrawCommand::Line {
                        from: a,
                        to: b,
                        color: col,
                        width: width.clamp(0.5, 12.0),
                    });
                }
            }
            AiScene3dCmd::BillboardText {
                pos,
                text,
                size,
                color,
            } => {
                if let Some((pt, _)) = project(*pos) {
                    let col: Color =
                        parse_ai_dynamic_color(color, pal).unwrap_or_else(|| pal.get_foreground());
                    let fsize: f32 = size.clamp(9.0, 48.0);
                    let mut ts: TextStyle = TextStyle::default();
                    let _: &mut TextStyle = ts
                        .set_font_size(fsize)
                        .set_weight(FontWeight::SemiBold)
                        .set_color(col)
                        .set_align(TextAlign::Center);
                    let est_w: f32 = ((text.chars().count() as f32) * fsize * 0.65).max(32.0);
                    dl.push(DrawCommand::TextRun {
                        rect: Rect::new(
                            pt.get_x() - est_w * 0.5,
                            pt.get_y() - fsize * 0.7,
                            est_w,
                            fsize * 1.4,
                        ),
                        text: text.clone(),
                        style: ts,
                    });
                }
            }
            _ => {}
        }
    }
    hitboxes_out.sort_by(|a: &AiScene3dHitBox, b: &AiScene3dHitBox| {
        a.depth.partial_cmp(&b.depth).unwrap_or(Ordering::Equal)
    });
    dl.push(DrawCommand::PopClip);
}

/// Parses a declarative CSS-like length token (`"100%"`, `"240"`, `"fit"`, `"auto"`) into an `euv::Length`.
///
/// # Arguments
///
/// - `&str` - Raw length string.
///
/// # Returns
///
/// - `Option<Length>` - Parsed length or `None` when empty/unrecognized.
#[must_use]
fn parse_ai_dynamic_length(raw: &str) -> Option<Length> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower == "auto" {
        return Some(Length::Auto);
    }
    if lower == "fit" || lower == "fit-content" {
        return Some(Length::FitContent);
    }
    if let Some(pct) = lower.strip_suffix('%') {
        let val: f32 = pct.trim().parse::<f32>().ok()?;
        if val.is_finite() {
            return Some(Length::Percent(val));
        }
        return None;
    }
    let clean: &str = lower.strip_suffix("px").unwrap_or(lower.as_str()).trim();
    let val: f32 = clean.parse::<f32>().ok()?;
    if val.is_finite() {
        Some(Length::Number(val))
    } else {
        None
    }
}

/// Compiles a declarative [`AiDynamicStyle`] descriptor directly onto a native `euv::Style` using live theme tokens.
///
/// # Arguments
///
/// - `&AiDynamicStyle` - Declarative dynamic style overrides.
/// - `ThemeTokens` - Live resolved theme tokens.
///
/// # Returns
///
/// - `Style` - Compiled native `euv::Style`.
#[must_use]
pub(crate) fn compile_ai_dynamic_style(spec: &AiDynamicStyle, live: ThemeTokens) -> Style {
    let pal: ThemePalette = live.get_palette();
    let mut st: Style = Style::default();
    if let Some(w) = parse_ai_dynamic_length(spec.get_width()) {
        st = st.apply(Width::Size(w));
    }
    if let Some(h) = parse_ai_dynamic_length(spec.get_height()) {
        st = st.apply(Height::Size(h));
    }
    if let Some(mw) = parse_ai_dynamic_length(spec.get_min_width()) {
        st = st.apply(Width::Min(mw));
    }
    if let Some(xw) = parse_ai_dynamic_length(spec.get_max_width()) {
        st = st.apply(Width::Max(xw));
    }
    if let Some(mh) = parse_ai_dynamic_length(spec.get_min_height()) {
        st = st.apply(Height::Min(mh));
    }
    if let Some(xh) = parse_ai_dynamic_length(spec.get_max_height()) {
        st = st.apply(Height::Max(xh));
    }
    if spec.get_padding().is_some()
        || spec.get_padding_x().is_some()
        || spec.get_padding_y().is_some()
        || spec.get_padding_top().is_some()
        || spec.get_padding_right().is_some()
        || spec.get_padding_bottom().is_some()
        || spec.get_padding_left().is_some()
    {
        let base_p: f32 = spec.get_padding().unwrap_or(0.0).max(0.0);
        let px: f32 = spec.get_padding_x().unwrap_or(base_p).max(0.0);
        let py: f32 = spec.get_padding_y().unwrap_or(base_p).max(0.0);
        let pt: f32 = spec.get_padding_top().unwrap_or(py).max(0.0);
        let pr: f32 = spec.get_padding_right().unwrap_or(px).max(0.0);
        let pb: f32 = spec.get_padding_bottom().unwrap_or(py).max(0.0);
        let pl: f32 = spec.get_padding_left().unwrap_or(px).max(0.0);
        st = st.apply(Space::Padding(Edges::new(pt, pr, pb, pl)));
    }
    if let Some(m) = spec.get_margin() {
        st = st.apply(Space::Margin(Edges::all(m)));
    }
    if let Some(g) = spec.get_gap() {
        st = st.apply(Space::Gap(Length::Number(g.max(0.0))));
    }
    match spec
        .get_flex_direction()
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "row" => st = st.apply(Flex::Direction(FlexDirection::Row)),
        "column" | "col" => st = st.apply(Flex::Direction(FlexDirection::Column)),
        _ => {}
    }
    if let Some(wrap) = spec.get_flex_wrap() {
        let mode: FlexWrap = if wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        };
        st = st.apply(Flex::Wrap(mode));
    }
    match spec.get_justify().trim().to_ascii_lowercase().as_str() {
        AI_STYLE_START => st = st.apply(Flex::JustifyContent(JustifyContent::Start)),
        "center" => st = st.apply(Flex::JustifyContent(JustifyContent::Center)),
        "end" => st = st.apply(Flex::JustifyContent(JustifyContent::End)),
        "between" | "space_between" | "space-between" => {
            st = st.apply(Flex::JustifyContent(JustifyContent::SpaceBetween));
        }
        "around" | "space_around" | "space-around" => {
            st = st.apply(Flex::JustifyContent(JustifyContent::SpaceAround));
        }
        "evenly" | "space_evenly" | "space-evenly" => {
            st = st.apply(Flex::JustifyContent(JustifyContent::SpaceEvenly));
        }
        _ => {}
    }
    match spec.get_align().trim().to_ascii_lowercase().as_str() {
        AI_STYLE_START => st = st.apply(Flex::AlignItems(AlignItems::Start)),
        "center" => st = st.apply(Flex::AlignItems(AlignItems::Center)),
        "end" => st = st.apply(Flex::AlignItems(AlignItems::End)),
        "stretch" => st = st.apply(Flex::AlignItems(AlignItems::Stretch)),
        AI_STYLE_BASELINE => st = st.apply(Flex::AlignItems(AlignItems::Baseline)),
        _ => {}
    }
    if let Some(grow) = spec.get_flex_grow() {
        st = st.apply(Flex::Grow(FlexFactor::Number(grow.max(0.0))));
    }
    if let Some(shrink) = spec.get_flex_shrink() {
        st = st.apply(Flex::Shrink(FlexFactor::Number(shrink.max(0.0))));
    }
    match spec.get_position().trim().to_ascii_lowercase().as_str() {
        "absolute" => st = st.apply(Layout::Position(Position::Absolute)),
        "relative" => st = st.apply(Layout::Position(Position::Relative)),
        AI_STYLE_STICKY => st = st.apply(Layout::Position(Position::Sticky)),
        _ => {}
    }
    if !spec.get_grid_template().trim().is_empty() {
        st = st.apply(Layout::GridColumns(GridTracks::template(
            spec.get_grid_template(),
        )));
    }
    if let Some(span) = spec.get_col_span() {
        st = st.apply(Layout::GridSpan(GridSpan::Columns(span.max(1))));
    }
    let inset_top: Option<f32> = spec.get_top();
    let inset_right: Option<f32> = spec.get_right();
    let inset_bottom: Option<f32> = spec.get_bottom();
    let inset_left: Option<f32> = spec.get_left();
    if inset_top.is_some()
        || inset_right.is_some()
        || inset_bottom.is_some()
        || inset_left.is_some()
    {
        st = st.apply(Space::Inset(Inset::new(
            inset_top,
            inset_right,
            inset_bottom,
            inset_left,
        )));
    }
    if let Some(z) = spec.get_z_index() {
        st = st.apply(Layout::ZIndex(ZIndex::Layer(z)));
    }
    if let Some(bg) = parse_ai_dynamic_color(spec.get_background(), pal) {
        st = st.apply(Paint::Background(bg));
    }
    if !spec.get_gradient_start().is_empty()
        && !spec.get_gradient_end().is_empty()
        && let (Some(c1), Some(c2)) = (
            parse_ai_dynamic_color(spec.get_gradient_start(), pal),
            parse_ai_dynamic_color(spec.get_gradient_end(), pal),
        )
    {
        let angle: f32 = spec.get_gradient_angle().unwrap_or(135.0);
        st = st.apply(Paint::Gradient(LinearGradient::new(angle, c1, c2)));
    }
    if let Some(fg) = parse_ai_dynamic_color(spec.get_color(), pal) {
        st = st.apply(Text::Color(fg));
    }
    if let Some(bw) = spec.get_border_width() {
        let bc: Color = parse_ai_dynamic_color(spec.get_border_color(), pal)
            .unwrap_or_else(|| pal.get_border());
        st = st.apply(Paint::Border(Border::new(bw.max(0.0), bc)));
    } else if let Some(bc) = parse_ai_dynamic_color(spec.get_border_color(), pal) {
        st = st.apply(Paint::Border(Border::new(
            live.get_geometry().get_border_width(),
            bc,
        )));
    }
    if spec.get_radius_tl().is_some()
        || spec.get_radius_tr().is_some()
        || spec.get_radius_br().is_some()
        || spec.get_radius_bl().is_some()
    {
        let base_r: f32 = spec.get_radius().unwrap_or(0.0).max(0.0);
        let tl: f32 = spec.get_radius_tl().unwrap_or(base_r).max(0.0);
        let tr: f32 = spec.get_radius_tr().unwrap_or(base_r).max(0.0);
        let br: f32 = spec.get_radius_br().unwrap_or(base_r).max(0.0);
        let bl: f32 = spec.get_radius_bl().unwrap_or(base_r).max(0.0);
        st = st.apply(Paint::CornerRadius(CornerRadius::new(tl, tr, br, bl)));
    } else if let Some(rad) = spec.get_radius() {
        st = st.apply(Paint::Radius(Length::Number(rad.max(0.0))));
    }
    if spec.get_translate_x().is_some()
        || spec.get_translate_y().is_some()
        || spec.get_scale_x().is_some()
        || spec.get_scale_y().is_some()
        || spec.get_rotate_deg().is_some()
    {
        let tx: f32 = spec.get_translate_x().unwrap_or(0.0);
        let ty: f32 = spec.get_translate_y().unwrap_or(0.0);
        let sx: f32 = spec.get_scale_x().unwrap_or(1.0);
        let sy: f32 = spec.get_scale_y().unwrap_or(1.0);
        let rot: f32 = spec.get_rotate_deg().unwrap_or(0.0).to_radians();
        st = st.transform(Transform2D::new(tx, ty, sx, sy, rot));
    }
    match spec
        .get_pointer_events()
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        AI_STYLE_POINTER_NONE => st = st.apply(Interact::PointerEvents(PointerEvents::None)),
        AI_STYLE_POINTER_AUTO => st = st.apply(Interact::PointerEvents(PointerEvents::Auto)),
        _ => {}
    }
    if let Some(op) = spec.get_opacity() {
        st = st.apply(Paint::Opacity(Opacity::Number(op.clamp(0.0, 1.0))));
    }
    if let Some(blur) = spec.get_shadow_blur() {
        let scol: Color = parse_ai_dynamic_color(spec.get_shadow_color(), pal)
            .unwrap_or_else(|| Color::rgba(0, 0, 0, 64));
        let sy: f32 = spec.get_shadow_y().unwrap_or(4.0);
        st = st.apply(Paint::Shadow(Shadow::new(
            0.0,
            sy,
            blur.max(0.0),
            0.0,
            scol,
        )));
    }
    match spec.get_overflow().trim().to_ascii_lowercase().as_str() {
        "hidden" => st = st.apply(Layout::Overflow(Overflow::Hidden)),
        "scroll" => st = st.apply(Layout::Overflow(Overflow::Scroll)),
        "visible" => st = st.apply(Layout::Overflow(Overflow::Visible)),
        _ => {}
    }
    match spec.get_cursor().trim().to_ascii_lowercase().as_str() {
        "pointer" => st = st.apply(Interact::Cursor(CursorIcon::Pointer)),
        "grab" => st = st.apply(Interact::Cursor(CursorIcon::Grab)),
        "default" => st = st.apply(Interact::Cursor(CursorIcon::Default)),
        _ => {}
    }
    if let Some(fs) = spec.get_font_size() {
        st = st.apply(Text::Size(Length::Number(fs.clamp(9.0, 72.0))));
    }
    match spec.get_font_weight().trim().to_ascii_lowercase().as_str() {
        "medium" => st = st.apply(Text::Weight(FontWeight::Medium)),
        "semibold" => st = st.apply(Text::Weight(FontWeight::SemiBold)),
        "bold" => st = st.apply(Text::Weight(FontWeight::Bold)),
        "normal" => st = st.apply(Text::Weight(FontWeight::Normal)),
        _ => {}
    }
    match spec.get_text_align().trim().to_ascii_lowercase().as_str() {
        AI_SCRIPT_ALIGN_CENTER => st = st.apply(Text::Align(TextAlign::Center)),
        AI_SCRIPT_ALIGN_RIGHT => st = st.apply(Text::Align(TextAlign::Right)),
        AI_SCRIPT_ALIGN_LEFT => st = st.apply(Text::Align(TextAlign::Left)),
        _ => {}
    }
    if spec.get_monospace() == Some(true) {
        st = st.apply(Text::Family(FontFamily::Monospace));
    }
    st
}

/// Converts a set of held key names into a JSON object `{ "ArrowLeft": true, ... }` for `event.keys`.
///
/// # Arguments
///
/// - `&BTreeSet<String>` - Active held key set.
///
/// # Returns
///
/// - `Value` - JSON object mapping held keys to `true`.
#[must_use]
fn held_keys_to_json(held: &BTreeSet<String>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(held.len());
    for k in held.iter() {
        let _: Option<Value> = map.insert(k.clone(), Value::Bool(true));
    }
    Value::Object(map)
}

/// Dispatches a named `Canvas2d` or `Viewport3d` event handler inside `runtime` with `event` payload bound into `AiDynamicScriptVm`.
///
/// # Arguments
///
/// - `&AiDynamicRuntime` - Active dynamic UI runtime.
/// - `&str` - Handler name inside `runtime.get_handlers()`.
/// - `BTreeMap<String, Value>` - Event fields (`dt`, `time`, `frame`, `key`, `down`, `keys`, `x`, `y`, `object_id`, `width`, `height`).
/// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
pub(crate) fn dispatch_ai_scene_handler(
    runtime: &AiDynamicRuntime,
    handler_name: &str,
    event_map: BTreeMap<String, Value>,
    dims: (f32, f32),
) {
    let Some(ops) = runtime.get_handlers().get(handler_name) else {
        return;
    };
    runtime.execute_ops_with_event(ops, &AiDynamicEvalScope::default(), &event_map, dims);
}

/// Schedules the next lifecycle-safe interactive 60-240Hz fixed-timestep tick for a mounted `Canvas2d` or `Viewport3d`, automatically halting when unmounted.
///
/// # Arguments
///
/// - `(Context, NodeId)` - UI context and live target scene node.
/// - `(String, u64)` - Tick handler name and interval in milliseconds (`4..=1000`).
/// - `Signal<bool>` - Running/paused toggle signal.
/// - `Rc<RefCell<BTreeSet<String>>>` - Live held keyboard keys set.
/// - `Rc<Cell<(f32, f32, bool)>>` - Live pointer `(x, y, down)` state.
/// - `Rc<Cell<AiGameLoopAccumulator>>` - Fixed-timestep accumulator and FPS telemetry state.
/// - `AiDynamicRuntime` - Shared dynamic runtime.
fn schedule_ai_scene_tick(
    (ctx, target_node): (Context, NodeId),
    (handler_name, tick_ms): (String, u64),
    running_sig: Signal<bool>,
    held_keys: Rc<RefCell<BTreeSet<String>>>,
    pointer_cell: Rc<Cell<(f32, f32, bool)>>,
    clock_cell: Rc<Cell<AiGameLoopAccumulator>>,
    runtime: AiDynamicRuntime,
) {
    let scene: SceneHandle = ctx.get_scene().clone();
    let next_ctx: Context = ctx.clone();
    let _: u64 = ctx.schedule_timeout(tick_ms, move || {
        let bounds_opt: Option<(f32, f32)> = scene.with_read(
            |tree: &SceneTree| {
                tree.get_node(target_node).map(|n: &SceneNode| {
                    let b: Rect = n.get_layout_box().get_bounds();
                    (b.get_width().max(1.0), b.get_height().max(1.0))
                })
            },
            None,
        );
        let Some((cw, ch)) = bounds_opt else {
            return;
        };
        if running_sig.get_untracked() {
            let dt: f64 = (tick_ms as f64) / 1000.0;
            let mut acc: AiGameLoopAccumulator = clock_cell.get();
            let (_steps, alpha): (u32, f64) = acc.advance(dt);
            let frame: u64 = acc.get_total_steps();
            let elapsed: f64 = acc.get_elapsed_secs();
            let fixed_dt: f64 = acc.get_fixed_dt();
            let fps: f64 = acc.get_smoothed_fps();
            clock_cell.set(acc);
            let keys_val: Value = held_keys
                .try_borrow()
                .map(|g: Ref<'_, BTreeSet<String>>| held_keys_to_json(&g))
                .unwrap_or_else(|_| Value::Object(Map::new()));
            let (px, py, pdown): (f32, f32, bool) = pointer_cell.get();
            let mut ev: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> = ev.insert(AI_EV_DT.to_string(), ai_script_num_to_val(dt));
            let _: Option<Value> =
                ev.insert(AI_EV_FIXED_DT.to_string(), ai_script_num_to_val(fixed_dt));
            let _: Option<Value> = ev.insert(AI_EV_ALPHA.to_string(), ai_script_num_to_val(alpha));
            let _: Option<Value> = ev.insert(AI_EV_FPS.to_string(), ai_script_num_to_val(fps));
            let _: Option<Value> = ev.insert(AI_EV_TIME.to_string(), ai_script_num_to_val(elapsed));
            let _: Option<Value> = ev.insert(AI_EV_FRAME.to_string(), Value::from(frame));
            let _: Option<Value> = ev.insert(AI_EV_KEYS.to_string(), keys_val);
            let _: Option<Value> = ev.insert(
                AI_EV_POINTER.to_string(),
                json!({ "x": px, "y": py, "down": pdown }),
            );
            let _: Option<Value> =
                ev.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(cw as f64));
            let _: Option<Value> =
                ev.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(ch as f64));
            dispatch_ai_scene_handler(&runtime, &handler_name, ev, (cw, ch));
        }
        schedule_ai_scene_tick(
            (next_ctx, target_node),
            (handler_name, tick_ms),
            running_sig,
            held_keys,
            pointer_cell,
            clock_cell,
            runtime,
        );
    });
}

/// Mounts a full-parity interactive 60fps 2D `DisplayList` game/graphics canvas (`AiDynamicNode::Canvas2d`).
///
/// # Arguments
///
/// - `&AiDynamicNode` - `Canvas2d` node specification.
/// - `AiDynamicRuntime` - Active dynamic UI runtime.
///
/// # Returns
///
/// - `NodeId` - Mounted canvas wrapper with pre-compiled AST rendering, held-key/pointer/wheel events, tick loop, controls, and fullscreen toggle.
#[must_use]
pub(crate) fn mount_ai_dynamic_canvas2d(node: &AiDynamicNode, runtime: AiDynamicRuntime) -> NodeId {
    let AiDynamicNode::Canvas2d {
        width,
        height,
        background,
        commands,
        draw_script,
        on_mount_handler,
        on_tick_handler,
        tick_ms,
        on_key_handler,
        on_pointer_down_handler,
        on_pointer_move_handler,
        on_pointer_up_handler,
        on_wheel_handler,
        interactive_controls,
        allow_fullscreen,
    } = node
    else {
        return view! { view {} };
    };
    let base_tokens: ThemeTokens = runtime.get_tokens();
    let w: f32 = width.clamp(80.0, 1280.0);
    let h: f32 = height.clamp(40.0, 800.0);
    let bg_spec: String = background.clone();
    let static_cmds: Vec<AiCanvasDrawCmd> = commands.clone();
    let compiled_draw: Option<Rc<CompiledDynamicScript>> = if draw_script.trim().is_empty() {
        None
    } else {
        AiDynamicScriptVm::compile_cached(draw_script).ok()
    };
    let fullscreen_sig: Signal<bool> = Signal::new(false);
    let running_sig: Signal<bool> = Signal::new(true);
    let held_keys: Rc<RefCell<BTreeSet<String>>> = Rc::new(RefCell::new(BTreeSet::new()));
    let pointer_cell: Rc<Cell<(f32, f32, bool)>> = Rc::new(Cell::new((0.0, 0.0, false)));
    let target_hz: f64 = if *tick_ms > 0 {
        1000.0 / ((*tick_ms).clamp(AI_DYNAMIC_MIN_TICK_MS, 1000) as f64)
    } else {
        60.0
    };
    let clock_cell: Rc<Cell<AiGameLoopAccumulator>> =
        Rc::new(Cell::new(AiGameLoopAccumulator::for_hz(target_hz)));
    if !on_mount_handler.trim().is_empty() {
        let mut init_ev: BTreeMap<String, Value> = BTreeMap::new();
        let _: Option<Value> =
            init_ev.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(w as f64));
        let _: Option<Value> =
            init_ev.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(h as f64));
        dispatch_ai_scene_handler(&runtime, on_mount_handler.trim(), init_ev, (w, h));
    }
    let bg_style_str: String = bg_spec.clone();
    let canvas_style_fn = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        let is_fs: bool = fullscreen_sig.get();
        let bg: Color =
            parse_ai_dynamic_color(&bg_style_str, pal).unwrap_or_else(|| pal.get_background());
        if is_fs {
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Paint::Background(bg)
                Layout::Overflow(Overflow::Hidden)
            }
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Number(w))
                Height::Size(Length::Number(h))
                Paint::Background(bg)
                Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Flex::Shrink(FlexFactor::One)
            }
        }
    };
    let rt_paint: AiDynamicRuntime = runtime.clone();
    let painter = move |bounds: Rect, dl: &mut DisplayList| {
        let pal: ThemePalette = UiThemeState::live_tokens_untracked(base_tokens).get_palette();
        let st: AiDynamicStateMap = rt_paint.get_state().get_untracked();
        let bw: f32 = bounds.get_width().max(1.0);
        let bh: f32 = bounds.get_height().max(1.0);
        let mut frame_cmds: Vec<AiCanvasDrawCmd> = static_cmds.clone();
        if let Some(ref compiled) = compiled_draw
            && let Ok(script_cmds) =
                AiDynamicScriptVm::render_canvas_compiled(compiled, &st, (bw, bh))
        {
            frame_cmds.extend(script_cmds);
        }
        paint_ai_canvas_commands(dl, bounds, &frame_cmds, pal);
    };
    let canvas_node: NodeId = view! {
        canvas {
            bind_style: canvas_style_fn
            painter: painter
        }
    };
    let mut ctx: Context = Context::current();
    let paint_scene: SceneHandle = ctx.get_scene().clone();
    let rt_dirty: AiDynamicRuntime = runtime.clone();
    let (dirty_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: AiDynamicStateMap = rt_dirty.get_state().get();
            paint_scene.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(canvas_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    let ptr_down_h: String = on_pointer_down_handler.trim().to_string();
    let ptr_move_h: String = on_pointer_move_handler.trim().to_string();
    let ptr_up_h: String = on_pointer_up_handler.trim().to_string();
    let wheel_h: String = on_wheel_handler.trim().to_string();
    let key_h: String = on_key_handler.trim().to_string();
    let tick_h: String = on_tick_handler.trim().to_string();
    let sc_down: SceneHandle = ctx.get_scene().clone();
    let pt_down_cell: Rc<Cell<(f32, f32, bool)>> = Rc::clone(&pointer_cell);
    let rt_down: AiDynamicRuntime = runtime.clone();
    ctx.on_pointer_down(canvas_node, move |ev: &Event| {
        let EventKind::PointerDown(pt) = ev.get_kind() else {
            return;
        };
        let (lx, ly, cw, ch): (f32, f32, f32, f32) = sc_down.with_write(
            |tree: &mut SceneTree| {
                tree.get_mut_focus().set_focused(Some(canvas_node));
                if let Some(n) = tree.get_node_mut(canvas_node) {
                    let _: &mut InteractionState = n.get_mut_interaction().set_focused(true);
                }
                tree.get_node(canvas_node)
                    .map(|n: &SceneNode| {
                        let b: Rect = n.get_layout_box().get_bounds();
                        (
                            (pt.get_x() - b.get_x()).clamp(0.0, b.get_width().max(1.0)),
                            (pt.get_y() - b.get_y()).clamp(0.0, b.get_height().max(1.0)),
                            b.get_width().max(1.0),
                            b.get_height().max(1.0),
                        )
                    })
                    .unwrap_or((0.0, 0.0, w, h))
            },
            (0.0, 0.0, w, h),
        );
        pt_down_cell.set((lx, ly, true));
        if !ptr_down_h.is_empty() {
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> = map.insert("x".to_string(), ai_script_num_to_val(lx as f64));
            let _: Option<Value> = map.insert("y".to_string(), ai_script_num_to_val(ly as f64));
            let _: Option<Value> = map.insert(AI_EV_DOWN.to_string(), Value::Bool(true));
            let _: Option<Value> =
                map.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(cw as f64));
            let _: Option<Value> =
                map.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(ch as f64));
            dispatch_ai_scene_handler(&rt_down, &ptr_down_h, map, (cw, ch));
        }
    });
    let sc_move: SceneHandle = ctx.get_scene().clone();
    let pt_move_cell: Rc<Cell<(f32, f32, bool)>> = Rc::clone(&pointer_cell);
    let rt_move: AiDynamicRuntime = runtime.clone();
    ctx.on_pointer_move(canvas_node, move |ev: &Event| {
        let EventKind::PointerMove(pt) = ev.get_kind() else {
            return;
        };
        let (lx, ly, cw, ch): (f32, f32, f32, f32) = sc_move.with_read(
            |tree: &SceneTree| {
                tree.get_node(canvas_node)
                    .map(|n: &SceneNode| {
                        let b: Rect = n.get_layout_box().get_bounds();
                        (
                            (pt.get_x() - b.get_x()).clamp(0.0, b.get_width().max(1.0)),
                            (pt.get_y() - b.get_y()).clamp(0.0, b.get_height().max(1.0)),
                            b.get_width().max(1.0),
                            b.get_height().max(1.0),
                        )
                    })
                    .unwrap_or((0.0, 0.0, w, h))
            },
            (0.0, 0.0, w, h),
        );
        let is_down: bool = pt_move_cell.get().2;
        pt_move_cell.set((lx, ly, is_down));
        if !ptr_move_h.is_empty() {
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> = map.insert("x".to_string(), ai_script_num_to_val(lx as f64));
            let _: Option<Value> = map.insert("y".to_string(), ai_script_num_to_val(ly as f64));
            let _: Option<Value> = map.insert(AI_EV_DOWN.to_string(), Value::Bool(is_down));
            let _: Option<Value> =
                map.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(cw as f64));
            let _: Option<Value> =
                map.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(ch as f64));
            dispatch_ai_scene_handler(&rt_move, &ptr_move_h, map, (cw, ch));
        }
    });
    let sc_up: SceneHandle = ctx.get_scene().clone();
    let pt_up_cell: Rc<Cell<(f32, f32, bool)>> = Rc::clone(&pointer_cell);
    let rt_up: AiDynamicRuntime = runtime.clone();
    ctx.on_pointer_up(canvas_node, move |ev: &Event| {
        let EventKind::PointerUp(pt) = ev.get_kind() else {
            return;
        };
        let (lx, ly, cw, ch): (f32, f32, f32, f32) = sc_up.with_read(
            |tree: &SceneTree| {
                tree.get_node(canvas_node)
                    .map(|n: &SceneNode| {
                        let b: Rect = n.get_layout_box().get_bounds();
                        (
                            (pt.get_x() - b.get_x()).clamp(0.0, b.get_width().max(1.0)),
                            (pt.get_y() - b.get_y()).clamp(0.0, b.get_height().max(1.0)),
                            b.get_width().max(1.0),
                            b.get_height().max(1.0),
                        )
                    })
                    .unwrap_or((0.0, 0.0, w, h))
            },
            (0.0, 0.0, w, h),
        );
        pt_up_cell.set((lx, ly, false));
        if !ptr_up_h.is_empty() {
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> = map.insert("x".to_string(), ai_script_num_to_val(lx as f64));
            let _: Option<Value> = map.insert("y".to_string(), ai_script_num_to_val(ly as f64));
            let _: Option<Value> = map.insert(AI_EV_DOWN.to_string(), Value::Bool(false));
            let _: Option<Value> =
                map.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(cw as f64));
            let _: Option<Value> =
                map.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(ch as f64));
            dispatch_ai_scene_handler(&rt_up, &ptr_up_h, map, (cw, ch));
        }
    });
    if !wheel_h.is_empty() {
        let rt_wheel: AiDynamicRuntime = runtime.clone();
        ctx.on_scroll(canvas_node, move |ev: &Event| {
            let EventKind::Scroll(delta) = ev.get_kind() else {
                return;
            };
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> = map.insert(
                AI_EV_DELTA_X.to_string(),
                ai_script_num_to_val(delta.get_x() as f64),
            );
            let _: Option<Value> = map.insert(
                AI_EV_DELTA_Y.to_string(),
                ai_script_num_to_val(delta.get_y() as f64),
            );
            let _: Option<Value> =
                map.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(w as f64));
            let _: Option<Value> =
                map.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(h as f64));
            dispatch_ai_scene_handler(&rt_wheel, &wheel_h, map, (w, h));
        });
    }
    let hk_key: Rc<RefCell<BTreeSet<String>>> = Rc::clone(&held_keys);
    let key_h_ev: String = key_h.clone();
    let rt_key: AiDynamicRuntime = runtime.clone();
    ctx.on_key(canvas_node, move |ev: &Event| {
        let (code, is_down): (KeyCode, bool) = match ev.get_kind() {
            EventKind::KeyDown(c, _) => (*c, true),
            EventKind::KeyUp(c, _) => (*c, false),
            _ => return,
        };
        if is_down
            && matches!(code, KeyCode::Escape | KeyCode::Back)
            && fullscreen_sig.get_untracked()
        {
            let _: bool = fullscreen_sig.set(false);
            return;
        }
        let Some(kname) = key_code_to_ai_key_name(code) else {
            return;
        };
        let keys_val: Value = if let Ok(mut guard) = hk_key.try_borrow_mut() {
            if is_down {
                let _: bool = guard.insert(kname.clone());
            } else {
                let _: bool = guard.remove(&kname);
            }
            held_keys_to_json(&guard)
        } else {
            Value::Object(Map::new())
        };
        if !key_h_ev.is_empty() {
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> = map.insert(AI_EV_KEY.to_string(), Value::String(kname));
            let _: Option<Value> = map.insert(AI_EV_DOWN.to_string(), Value::Bool(is_down));
            let _: Option<Value> = map.insert(AI_EV_KEYS.to_string(), keys_val);
            let _: Option<Value> =
                map.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(w as f64));
            let _: Option<Value> =
                map.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(h as f64));
            dispatch_ai_scene_handler(&rt_key, &key_h_ev, map, (w, h));
        }
    });
    let clamped_tick: u64 = if !tick_h.is_empty() && *tick_ms > 0 {
        (*tick_ms).clamp(AI_DYNAMIC_MIN_TICK_MS, 1000) as u64
    } else {
        0
    };
    if clamped_tick > 0 {
        schedule_ai_scene_tick(
            (ctx.clone(), canvas_node),
            (tick_h, clamped_tick),
            running_sig,
            Rc::clone(&held_keys),
            Rc::clone(&pointer_cell),
            Rc::clone(&clock_cell),
            runtime.clone(),
        );
    }
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let wrap_style_fn = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        if fullscreen_sig.get() {
            let safe_lay: FullscreenSafeLayout =
                resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
            let hdr_pad: Edges = safe_lay.get_header_padding();
            let fs_pad: Edges = Edges::new(
                hdr_pad.get_top(),
                hdr_pad.get_right(),
                safe_lay.get_footer_padding().get_bottom(),
                hdr_pad.get_left(),
            );
            style! {
                Layout::Position(Position::Fixed)
                Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
                Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Padding(fs_pad)
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(pal.get_background())
                Interact::StopScroll(Toggle::On)
                Interact::StopEvent(Toggle::On)
            }
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::Shrink(FlexFactor::None)
            }
        }
    };
    let mut wrap_children: Vec<NodeId> = vec![canvas_node];
    if *interactive_controls || *allow_fullscreen {
        let ctrl_row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Number(w))
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let grp_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let mut ctrl_items: Vec<NodeId> = Vec::new();
        if *interactive_controls {
            let toggle_host_st: Style = style! { Width::Size(Length::FitContent) };
            let toggle_btn_build = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let lbl: String = if running_sig.get() {
                    AI_SCENE_BTN_PAUSE.to_string()
                } else {
                    AI_SCENE_BTN_PLAY.to_string()
                };
                vec![view! {
                    EuvButton {
                        label: lbl
                        tokens: live
                        outline()
                        small()
                        on_click: move |_: &Event| {
                            let _: bool = running_sig.set(!running_sig.get_untracked());
                        }
                    }
                }]
            };
            let rt_reset: AiDynamicRuntime = runtime.clone();
            let reset_mount_h: String = on_mount_handler.trim().to_string();
            let reset_clk: Rc<Cell<AiGameLoopAccumulator>> = Rc::clone(&clock_cell);
            let reset_btn: NodeId = view! {
                EuvButton {
                    label: AI_SCENE_BTN_RESET.to_string()
                    tokens: base_tokens
                    outline()
                    small()
                    on_click: move |_: &Event| {
                        let mut next_acc: AiGameLoopAccumulator = reset_clk.get();
                        next_acc.reset();
                        reset_clk.set(next_acc);
                        let _: bool = rt_reset.get_state().set(rt_reset.get_initial_state().as_ref().clone());
                        let _: bool = rt_reset.get_toast().set(None);
                        if !reset_mount_h.is_empty() {
                            let mut ev: BTreeMap<String, Value> = BTreeMap::new();
                            let _: Option<Value> = ev.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(w as f64));
                            let _: Option<Value> = ev.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(h as f64));
                            dispatch_ai_scene_handler(&rt_reset, &reset_mount_h, ev, (w, h));
                        }
                    }
                }
            };
            let left_grp: NodeId = view! {
                row {
                    style: grp_st
                    row {
                        style: toggle_host_st
                        bind_children: toggle_btn_build
                    }
                    { reset_btn }
                }
            };
            ctrl_items.push(left_grp);
            if !key_h.is_empty() {
                let dpad_specs: [(&str, &str); 4] = [
                    (AI_DPAD_LEFT, AI_KEY_ARROW_LEFT),
                    (AI_DPAD_UP, AI_KEY_ARROW_UP),
                    (AI_DPAD_DOWN, AI_KEY_ARROW_DOWN),
                    (AI_DPAD_RIGHT, AI_KEY_ARROW_RIGHT),
                ];
                let mut dpad_btns: Vec<NodeId> = Vec::with_capacity(4);
                for (glyph, key_const) in dpad_specs {
                    let rt_pad: AiDynamicRuntime = runtime.clone();
                    let h_pad: String = key_h.clone();
                    let k_str: String = key_const.to_string();
                    dpad_btns.push(view! {
                        EuvButton {
                            label: glyph.to_string()
                            tokens: base_tokens
                            outline()
                            small()
                            on_click: move |_: &Event| {
                                let mut map: BTreeMap<String, Value> = BTreeMap::new();
                                let _: Option<Value> = map.insert(AI_EV_KEY.to_string(), Value::String(k_str.clone()));
                                let _: Option<Value> = map.insert(AI_EV_DOWN.to_string(), Value::Bool(true));
                                let _: Option<Value> = map.insert(AI_EV_WIDTH.to_string(), ai_script_num_to_val(w as f64));
                                let _: Option<Value> = map.insert(AI_EV_HEIGHT.to_string(), ai_script_num_to_val(h as f64));
                                dispatch_ai_scene_handler(&rt_pad, &h_pad, map, (w, h));
                            }
                        }
                    });
                }
                ctrl_items.push(view! {
                    row {
                        style: grp_st
                        ..dpad_btns
                    }
                });
            }
        }
        if *allow_fullscreen {
            ctrl_items.push(EuvFullscreenButton::toggle(fullscreen_sig, base_tokens).mount());
        }
        wrap_children.push(view! {
            row {
                style: ctrl_row_st
                ..ctrl_items
            }
        });
    }
    let root: NodeId = view! {
        column {
            bind_style: wrap_style_fn
            ..wrap_children
        }
    };
    EuvFullscreenContext::bind(&ctx);
    ctx.on_key(root, move |ev: &Event| {
        if let EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _) = ev.get_kind()
            && fullscreen_sig.get_untracked()
        {
            let _: bool = fullscreen_sig.set(false);
        }
    });
    let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
    let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let in_enter_watch: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
    let ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
    let global_fs_sig: Signal<bool> = EuvFullscreenContext::use_active();
    let focus_scene: SceneHandle = ctx.get_scene().clone();
    let (fs_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            if fs_cleanup.replace(false) {
                EuvFullscreenContext::exit();
            }
        });
        let _: Effect = EuvOverlayStack::bind_signal(
            fullscreen_sig,
            AI_SCENE_OVERLAY_GAME2D,
            Z_INDEX_FULLSCREEN,
        );
        let _: Effect = Effect::new(move || {
            let global_active: bool = global_fs_sig.get();
            let ctx_active: bool = ctx_fs_sig.get();
            if !in_enter_watch.get()
                && fullscreen_sig.get_untracked()
                && (!global_active || !ctx_active)
            {
                let _: bool = fullscreen_sig.set(false);
            }
        });
        Effect::new(move || {
            if fullscreen_sig.get() {
                if !fs_acquired.replace(true) {
                    in_enter_guard.set(true);
                    EuvFullscreenContext::enter();
                    in_enter_guard.set(false);
                }
                focus_scene.with_write(
                    |tree: &mut SceneTree| {
                        tree.update_focus(Some(root));
                    },
                    (),
                );
            } else if fs_acquired.replace(false) {
                EuvFullscreenContext::exit();
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(root) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            mark_theme_owned(tree, &[root]);
            tree.attach_scope(root, dirty_scope);
            tree.attach_scope(root, fs_scope);
        },
        (),
    );
    root
}

/// Mounts a full-parity interactive 3D GPU lit scene viewport (`AiDynamicNode::Viewport3d`).
///
/// # Arguments
///
/// - `&AiDynamicNode` - `Viewport3d` node specification.
/// - `AiDynamicRuntime` - Active dynamic UI runtime.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive 3D scene card with orbit/zoom/pick, 60fps scripting, and fullscreen toggle.
#[must_use]
pub(crate) fn mount_ai_dynamic_viewport3d(
    node: &AiDynamicNode,
    runtime: AiDynamicRuntime,
) -> NodeId {
    let AiDynamicNode::Viewport3d {
        title,
        shape,
        accent_hex,
        auto_rotate,
        height,
        commands,
        draw_script,
        on_tick_handler,
        tick_ms,
        on_key_handler,
        on_pick_handler,
        allow_fullscreen,
    } = node
    else {
        return view! { view {} };
    };
    let base_tokens: ThemeTokens = runtime.get_tokens();
    let h: f32 = height.clamp(140.0, 720.0);
    let shape_val: AiScene3dShape = *shape;
    let accent_str: String = accent_hex.clone();
    let static_cmds: Vec<AiScene3dCmd> = commands.clone();
    let compiled_3d: Option<Rc<CompiledDynamicScript>> = if draw_script.trim().is_empty() {
        None
    } else {
        AiDynamicScriptVm::compile_cached(draw_script).ok()
    };
    let yaw_sig: Signal<f32> = Signal::new(AI_S3D_DEFAULT_YAW);
    let pitch_sig: Signal<f32> = Signal::new(AI_S3D_DEFAULT_PITCH);
    let zoom_sig: Signal<f32> = Signal::new(AI_S3D_DEFAULT_ZOOM);
    let fullscreen_sig: Signal<bool> = Signal::new(false);
    let running_sig: Signal<bool> = Signal::new(true);
    let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let moved_dist: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let last_pt: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new((0.0, 0.0)));
    let hitboxes: Rc<RefCell<Vec<AiScene3dHitBox>>> = Rc::new(RefCell::new(Vec::new()));
    let held_keys: Rc<RefCell<BTreeSet<String>>> = Rc::new(RefCell::new(BTreeSet::new()));
    let pointer_cell: Rc<Cell<(f32, f32, bool)>> = Rc::new(Cell::new((0.0, 0.0, false)));
    let vp_hz: f64 = if *tick_ms > 0 {
        1000.0 / ((*tick_ms).clamp(AI_DYNAMIC_MIN_TICK_MS, 1000) as f64)
    } else {
        60.0
    };
    let clock_cell: Rc<Cell<AiGameLoopAccumulator>> =
        Rc::new(Cell::new(AiGameLoopAccumulator::for_hz(vp_hz)));
    let canvas_style_fn = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        if fullscreen_sig.get() {
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Paint::Background(pal.get_background())
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Grab)
            }
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Height::Size(Length::Number(h))
                Paint::Background(pal.get_background())
                Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Grab)
            }
        }
    };
    let rt_paint: AiDynamicRuntime = runtime.clone();
    let hb_paint: Rc<RefCell<Vec<AiScene3dHitBox>>> = Rc::clone(&hitboxes);
    let painter = move |bounds: Rect, dl: &mut DisplayList| {
        let pal: ThemePalette = UiThemeState::live_tokens_untracked(base_tokens).get_palette();
        let st: AiDynamicStateMap = rt_paint.get_state().get_untracked();
        let bw: f32 = bounds.get_width().max(1.0);
        let bh: f32 = bounds.get_height().max(1.0);
        let mut frame_cmds: Vec<AiScene3dCmd> = static_cmds.clone();
        if let Some(ref compiled) = compiled_3d
            && let Ok(script_cmds) =
                AiDynamicScriptVm::render_scene3d_compiled(compiled, &st, (bw, bh))
        {
            frame_cmds.extend(script_cmds);
        }
        if frame_cmds.is_empty() {
            frame_cmds.push(AiScene3dCmd::ShadowPlane {
                y: -0.9,
                opacity: 0.34,
                blur: 1.15,
            });
            frame_cmds.push(AiScene3dCmd::Grid {
                size: 5.0,
                step: 1.0,
                y: -0.9,
                color: String::new(),
            });
            frame_cmds.push(AiScene3dCmd::Mesh {
                id: AI_SCENE_PRIMARY_MESH_ID.to_string(),
                shape: shape_val,
                pos: [0.0, 0.0, 0.0],
                rot: [0.0, 0.0, 0.0],
                scale: [1.6, 1.6, 1.6],
                color: accent_str.clone(),
                wireframe: false,
                metallic: 0.18,
                roughness: 0.36,
                emissive: 0.0,
            });
        }
        let orbit: (f32, f32, f32) = (
            yaw_sig.get_untracked(),
            pitch_sig.get_untracked(),
            zoom_sig.get_untracked(),
        );
        if let Ok(mut guard) = hb_paint.try_borrow_mut() {
            paint_ai_scene3d_commands(dl, bounds, &frame_cmds, orbit, pal, &mut guard);
        }
    };
    let canvas_node: NodeId = view! {
        canvas {
            bind_style: canvas_style_fn
            painter: painter
        }
    };
    let mut ctx: Context = Context::current();
    let d_down: Rc<Cell<bool>> = Rc::clone(&dragging);
    let m_down: Rc<Cell<f32>> = Rc::clone(&moved_dist);
    let p_down: Rc<Cell<(f32, f32)>> = Rc::clone(&last_pt);
    let sc_focus: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_down(canvas_node, move |ev: &Event| {
        if let EventKind::PointerDown(pt) = ev.get_kind() {
            d_down.set(true);
            m_down.set(0.0);
            p_down.set((pt.get_x(), pt.get_y()));
            sc_focus.with_write(
                |tree: &mut SceneTree| {
                    tree.get_mut_focus().set_focused(Some(canvas_node));
                },
                (),
            );
        }
    });
    let d_move: Rc<Cell<bool>> = Rc::clone(&dragging);
    let m_move: Rc<Cell<f32>> = Rc::clone(&moved_dist);
    let p_move: Rc<Cell<(f32, f32)>> = Rc::clone(&last_pt);
    ctx.on_pointer_move(canvas_node, move |ev: &Event| {
        if !d_move.get() {
            return;
        }
        if let EventKind::PointerMove(pt) = ev.get_kind() {
            let (px, py): (f32, f32) = p_move.replace((pt.get_x(), pt.get_y()));
            let dx: f32 = pt.get_x() - px;
            let dy: f32 = pt.get_y() - py;
            m_move.set(m_move.get() + dx.abs() + dy.abs());
            let _: bool = yaw_sig.set(yaw_sig.get_untracked() + dx * 0.012);
            let _: bool =
                pitch_sig.set((pitch_sig.get_untracked() + dy * 0.012).clamp(-1.35, 1.35));
        }
    });
    let d_up: Rc<Cell<bool>> = Rc::clone(&dragging);
    let m_up: Rc<Cell<f32>> = Rc::clone(&moved_dist);
    let hb_pick: Rc<RefCell<Vec<AiScene3dHitBox>>> = Rc::clone(&hitboxes);
    let pick_h: String = on_pick_handler.trim().to_string();
    let sc_pick: SceneHandle = ctx.get_scene().clone();
    let rt_pick: AiDynamicRuntime = runtime.clone();
    ctx.on_pointer_up(canvas_node, move |ev: &Event| {
        d_up.set(false);
        if pick_h.is_empty() || m_up.get() > 6.0 {
            return;
        }
        let EventKind::PointerUp(pt) = ev.get_kind() else {
            return;
        };
        let (lx, ly, cw, ch): (f32, f32, f32, f32) = sc_pick.with_read(
            |tree: &SceneTree| {
                tree.get_node(canvas_node)
                    .map(|n: &SceneNode| {
                        let b: Rect = n.get_layout_box().get_bounds();
                        (
                            pt.get_x() - b.get_x(),
                            pt.get_y() - b.get_y(),
                            b.get_width().max(1.0),
                            b.get_height().max(1.0),
                        )
                    })
                    .unwrap_or((0.0, 0.0, 320.0, h))
            },
            (0.0, 0.0, 320.0, h),
        );
        let picked_id: String = hb_pick
            .try_borrow()
            .ok()
            .and_then(|list: Ref<'_, Vec<AiScene3dHitBox>>| {
                list.iter()
                    .find(|hb: &&AiScene3dHitBox| {
                        lx >= hb.min_x && lx <= hb.max_x && ly >= hb.min_y && ly <= hb.max_y
                    })
                    .map(|hb: &AiScene3dHitBox| hb.object_id.clone())
            })
            .unwrap_or_default();
        if !picked_id.is_empty() {
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            let _: Option<Value> =
                map.insert(AI_EV_OBJECT_ID.to_string(), Value::String(picked_id));
            let _: Option<Value> = map.insert("x".to_string(), ai_script_num_to_val(lx as f64));
            let _: Option<Value> = map.insert("y".to_string(), ai_script_num_to_val(ly as f64));
            dispatch_ai_scene_handler(&rt_pick, &pick_h, map, (cw, ch));
        }
    });
    ctx.on_scroll(canvas_node, move |ev: &Event| {
        if let EventKind::Scroll(delta) = ev.get_kind() {
            let next_z: f32 = (zoom_sig.get_untracked() - delta.get_y() * 0.002)
                .clamp(AI_S3D_MIN_ZOOM, AI_S3D_MAX_ZOOM);
            let _: bool = zoom_sig.set(next_z);
        }
    });
    let key_h: String = on_key_handler.trim().to_string();
    let rt_key: AiDynamicRuntime = runtime.clone();
    let hk_3d: Rc<RefCell<BTreeSet<String>>> = Rc::clone(&held_keys);
    ctx.on_key(canvas_node, move |ev: &Event| {
        let (code, is_down): (KeyCode, bool) = match ev.get_kind() {
            EventKind::KeyDown(c, _) => (*c, true),
            EventKind::KeyUp(c, _) => (*c, false),
            _ => return,
        };
        if is_down
            && matches!(code, KeyCode::Escape | KeyCode::Back)
            && fullscreen_sig.get_untracked()
        {
            let _: bool = fullscreen_sig.set(false);
            return;
        }
        if key_h.is_empty() {
            return;
        }
        let Some(kname) = key_code_to_ai_key_name(code) else {
            return;
        };
        let keys_val: Value = if let Ok(mut guard) = hk_3d.try_borrow_mut() {
            if is_down {
                let _: bool = guard.insert(kname.clone());
            } else {
                let _: bool = guard.remove(&kname);
            }
            held_keys_to_json(&guard)
        } else {
            Value::Object(Map::new())
        };
        let mut map: BTreeMap<String, Value> = BTreeMap::new();
        let _: Option<Value> = map.insert(AI_EV_KEY.to_string(), Value::String(kname));
        let _: Option<Value> = map.insert(AI_EV_DOWN.to_string(), Value::Bool(is_down));
        let _: Option<Value> = map.insert(AI_EV_KEYS.to_string(), keys_val);
        dispatch_ai_scene_handler(&rt_key, &key_h, map, (400.0, h));
    });
    let paint_scene: SceneHandle = ctx.get_scene().clone();
    let rt_dirty: AiDynamicRuntime = runtime.clone();
    let (vp_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: f32 = yaw_sig.get();
            let _: f32 = pitch_sig.get();
            let _: f32 = zoom_sig.get();
            let _: AiDynamicStateMap = rt_dirty.get_state().get();
            paint_scene.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(canvas_node, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    let tick_h: String = on_tick_handler.trim().to_string();
    if !tick_h.is_empty() && *tick_ms > 0 {
        schedule_ai_scene_tick(
            (ctx.clone(), canvas_node),
            (
                tick_h,
                (*tick_ms).clamp(AI_DYNAMIC_MIN_TICK_MS, 1000) as u64,
            ),
            running_sig,
            Rc::clone(&held_keys),
            Rc::clone(&pointer_cell),
            Rc::clone(&clock_cell),
            runtime.clone(),
        );
    } else if *auto_rotate {
        schedule_ai_scene3d_autorotate(ctx.clone(), canvas_node, yaw_sig, Rc::clone(&dragging));
    }
    let title_tpl: String = if title.trim().is_empty() {
        AI_S3D_DEFAULT_TITLE.to_string()
    } else {
        title.clone()
    };
    let rt_t: AiDynamicRuntime = runtime.clone();
    let title_text = move || -> String {
        let st: AiDynamicStateMap = rt_t.get_state().get();
        interpolate_ai_dynamic_template(&title_tpl, &st, &AiDynamicEvalScope::default())
    };
    let reset_btn: NodeId = view! {
        EuvButton {
            label: AI_SCENE_BTN_RESET.to_string()
            tokens: base_tokens
            outline()
            small()
            on_click: move |_: &Event| {
                let _: bool = yaw_sig.set(AI_S3D_DEFAULT_YAW);
                let _: bool = pitch_sig.set(AI_S3D_DEFAULT_PITCH);
                let _: bool = zoom_sig.set(AI_S3D_DEFAULT_ZOOM);
            }
        }
    };
    let mut head_right: Vec<NodeId> = vec![reset_btn];
    if *allow_fullscreen {
        head_right.push(EuvFullscreenButton::toggle(fullscreen_sig, base_tokens).mount());
    }
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let card_style_fn = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        if fullscreen_sig.get() {
            let safe_lay: FullscreenSafeLayout =
                resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
            let hdr_pad: Edges = safe_lay.get_header_padding();
            let fs_pad: Edges = Edges::new(
                hdr_pad.get_top(),
                hdr_pad.get_right(),
                safe_lay.get_footer_padding().get_bottom(),
                hdr_pad.get_left(),
            );
            style! {
                Layout::Position(Position::Fixed)
                Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
                Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Padding(fs_pad)
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(pal.get_background())
                Interact::StopScroll(Toggle::On)
                Interact::StopEvent(Toggle::On)
            }
        } else {
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_XS))
                Space::Padding(Edges::all(SPACE_SM))
                Paint::Background(pal.get_card())
                Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_md()))
            }
        }
    };
    let head_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let right_grp_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let title_st = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let hint_st = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        style! {
            Text::Size(Length::Number(11.0))
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let vp_card: NodeId = view! {
        column {
            bind_style: card_style_fn
            row {
                style: head_st
                text {
                    bind_style: title_st
                    { title_text }
                }
                row {
                    style: right_grp_st
                    ..head_right
                }
            }
            { canvas_node }
            text {
                bind_style: hint_st
                { AI_S3D_DRAG_HINT }
            }
        }
    };
    EuvFullscreenContext::bind(&ctx);
    ctx.on_key(vp_card, move |ev: &Event| {
        if let EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _) = ev.get_kind()
            && fullscreen_sig.get_untracked()
        {
            let _: bool = fullscreen_sig.set(false);
        }
    });
    let vp_fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let vp_fs_cleanup: Rc<Cell<bool>> = Rc::clone(&vp_fs_acquired);
    let vp_in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let vp_in_enter_watch: Rc<Cell<bool>> = Rc::clone(&vp_in_enter_guard);
    let vp_ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
    let vp_global_fs_sig: Signal<bool> = EuvFullscreenContext::use_active();
    let vp_focus_scene: SceneHandle = ctx.get_scene().clone();
    let (vp_fs_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            if vp_fs_cleanup.replace(false) {
                EuvFullscreenContext::exit();
            }
        });
        let _: Effect = EuvOverlayStack::bind_signal(
            fullscreen_sig,
            AI_SCENE_OVERLAY_VIEWPORT3D,
            Z_INDEX_FULLSCREEN,
        );
        let _: Effect = Effect::new(move || {
            let global_active: bool = vp_global_fs_sig.get();
            let ctx_active: bool = vp_ctx_fs_sig.get();
            if !vp_in_enter_watch.get()
                && fullscreen_sig.get_untracked()
                && (!global_active || !ctx_active)
            {
                let _: bool = fullscreen_sig.set(false);
            }
        });
        Effect::new(move || {
            if fullscreen_sig.get() {
                if !vp_fs_acquired.replace(true) {
                    vp_in_enter_guard.set(true);
                    EuvFullscreenContext::enter();
                    vp_in_enter_guard.set(false);
                }
                vp_focus_scene.with_write(
                    |tree: &mut SceneTree| {
                        tree.update_focus(Some(vp_card));
                    },
                    (),
                );
            } else if vp_fs_acquired.replace(false) {
                EuvFullscreenContext::exit();
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(vp_card) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            }
            mark_theme_owned(tree, &[vp_card]);
            tree.attach_scope(vp_card, vp_scope);
            tree.attach_scope(vp_card, vp_fs_scope);
        },
        (),
    );
    vp_card
}

/// Schedules gentle lifecycle-safe idle orbit rotation for a 3D viewport when `auto_rotate` is enabled.
///
/// # Arguments
///
/// - `Context` - Active UI context.
/// - `NodeId` - Mounted 3D canvas node handle.
/// - `Signal<f32>` - Reactive yaw angle signal.
/// - `Rc<Cell<bool>>` - Active drag flag pausing auto-rotation while dragging.
fn schedule_ai_scene3d_autorotate(
    ctx: Context,
    canvas_node: NodeId,
    yaw_sig: Signal<f32>,
    dragging: Rc<Cell<bool>>,
) {
    let scene: SceneHandle = ctx.get_scene().clone();
    let next_ctx: Context = ctx.clone();
    let _: u64 = ctx.schedule_timeout(33, move || {
        let alive: bool = scene.with_read(
            |tree: &SceneTree| tree.get_node(canvas_node).is_some(),
            false,
        );
        if !alive {
            return;
        }
        if !dragging.get() {
            let _: bool = yaw_sig.set(yaw_sig.get_untracked() + 0.015);
        }
        schedule_ai_scene3d_autorotate(next_ctx, canvas_node, yaw_sig, dragging);
    });
}
