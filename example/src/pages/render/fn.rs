use super::*;

/// Mounts the multi-mode rendering inspector with live mode switcher and vector `canvas` via `view!`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted rendering page node.
pub fn mount_render_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let mode_idx: Signal<usize> = state.get_render_mode_index();
    let pipeline_label = move || -> String {
        let mode_name: &str = match mode_idx.get() {
            1 => MODE_SOFTWARE,
            2 => MODE_HARDWARE,
            3 => MODE_HYBRID,
            _ => MODE_AUTO,
        };
        format!("Demo Preview Pipeline: {mode_name} (Card-Scoped — Global App Unchanged)")
    };
    let paint_preview = move |bounds: Rect, dl: &mut DisplayList| {
        let bw: f32 = bounds.get_width().max(120.0);
        let rect_w: f32 = (bw * 0.28).clamp(56.0, 160.0);
        let circle_r: f32 = (bw * 0.08).clamp(20.0, 42.0);
        let circle_x: f32 = bounds.get_x() + 16.0 + rect_w + circle_r + 20.0;
        let line_x0: f32 = (circle_x + circle_r + 16.0).min(bounds.right() - 24.0);
        let line_x1: f32 = (bounds.right() - 16.0).max(line_x0);
        dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(bounds.get_x() + 16.0, bounds.get_y() + 16.0, rect_w, 108.0),
            color: p.get_primary(),
            radius: CornerRadius::all(14.0),
            border: Border::default(),
        });
        dl.push(DrawCommand::Circle {
            center: Point::new(
                circle_x.min(bounds.right() - circle_r - 8.0),
                bounds.get_y() + 70.0,
            ),
            radius: circle_r,
            color: p.get_success(),
        });
        dl.push(DrawCommand::Line {
            from: Point::new(line_x0, bounds.get_y() + 28.0),
            to: Point::new(line_x1, bounds.get_y() + 112.0),
            color: p.get_warning(),
            width: 3.0,
        });
    };
    view! {
        EuvPage {
            title: RENDER_TITLE.to_string()
            subtitle: RENDER_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: RENDER_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: RENDER_CARD_SUB
                EuvSegmented {
                    options: vec![
                        MODE_AUTO.to_string(),
                        MODE_SOFTWARE.to_string(),
                        MODE_HARDWARE.to_string(),
                        MODE_HYBRID.to_string(),
                    ]
                    selected: mode_idx
                    tokens: tokens
                }
                column {
                    style: {
                        gap: SPACE_SM
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::Medium
                            color: p.get_primary()
                        }
                        { pipeline_label }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::Medium
                            color: p.get_muted_foreground()
                        }
                        { CANVAS_LABEL }
                    }
                    canvas {
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(140.0)
                            background: p.get_muted()
                            border: (g.get_border_width(), p.get_border())
                            radius: g.get_radius_md()
                        }
                        painter: paint_preview
                    }
                }
            }
        }
    }
}
