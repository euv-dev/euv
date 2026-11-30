use super::*;

/// Projects a normalized 24x24 icon coordinate into `bounds` centered on the largest inscribed square.
///
/// # Arguments
///
/// - `f32` - Square origin X coordinate.
/// - `f32` - Square origin Y coordinate.
/// - `f32` - Unit scale (`side / 24.0`).
/// - `f32` - Normalized X coordinate in `[0.0, 24.0]`.
/// - `f32` - Normalized Y coordinate in `[0.0, 24.0]`.
///
/// # Returns
///
/// - `Point` - Projected logical canvas coordinate.
#[must_use]
fn tb_icon_pt(ox: f32, oy: f32, u: f32, x: f32, y: f32) -> Point {
    Point::new(ox + x * u, oy + y * u)
}

/// Appends one stroked vector line segment for a toolbox icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination draw command buffer.
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
fn tb_icon_line(dl: &mut DisplayList, from: Point, to: Point, color: Color, width: f32) {
    dl.push(DrawCommand::Line {
        from,
        to,
        color,
        width,
    });
}

/// Renders a crisp, optically centered 24x24 normalized vector icon for `EuvEChart` toolbox buttons with safe `[3.5..20.5]` inset margins.
///
/// # Arguments
///
/// - `ChartToolboxIcon` - Semantic toolbox icon variant.
/// - `Rect` - Target logical canvas bounding box.
/// - `&mut DisplayList` - Destination draw command list.
/// - `Color` - Foreground stroke and bar fill color.
pub fn draw_chart_toolbox_icon(
    icon: ChartToolboxIcon,
    bounds: Rect,
    dl: &mut DisplayList,
    color: Color,
) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 24.0;
    let sw: f32 = (side * 0.095).clamp(1.25, 2.0);
    let join_ext: f32 = (sw / u) * 0.35;
    match icon {
        ChartToolboxIcon::Restore => {
            let cx: f32 = 12.0;
            let cy: f32 = 12.0;
            let r: f32 = 6.6;
            let segs: usize = 14;
            let a_start: f32 = 0.55;
            let a_end: f32 = 5.45;
            let mut prev: Point =
                tb_icon_pt(ox, oy, u, cx + r * a_start.cos(), cy + r * a_start.sin());
            for i in 1..=segs {
                let frac: f32 = (i as f32) / (segs as f32);
                let ang: f32 = a_start + (a_end - a_start) * frac;
                let cur: Point = tb_icon_pt(ox, oy, u, cx + r * ang.cos(), cy + r * ang.sin());
                tb_icon_line(dl, prev, cur, color, sw);
                prev = cur;
            }
            let tip_x: f32 = cx + r * a_end.cos();
            let tip_y: f32 = cy + r * a_end.sin();
            let tip: Point = tb_icon_pt(ox, oy, u, tip_x, tip_y);
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, (tip_x - 3.6).max(3.5), (tip_y + 0.6).min(20.5)),
                tip,
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, (tip_x + 0.7).min(20.5), (tip_y - 3.4).max(3.5)),
                tip,
                color,
                sw,
            );
        }
        ChartToolboxIcon::MagicType => {
            let bar_r: CornerRadius = CornerRadius::all((1.1 * u).max(0.8));
            let bars: [(f32, f32, f32); 3] =
                [(4.2, 14.2, 5.4), (10.3, 11.4, 8.2), (16.4, 13.0, 6.6)];
            for (bx, by, bh) in bars {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(ox + bx * u, oy + by * u, 3.4 * u, bh * u),
                    color,
                    radius: bar_r,
                    border: Border::default(),
                });
            }
            let trend: [(f32, f32); 4] = [(4.6, 10.4), (9.8, 6.4), (14.4, 8.6), (19.4, 4.4)];
            for idx in 0..3 {
                tb_icon_line(
                    dl,
                    tb_icon_pt(ox, oy, u, trend[idx].0, trend[idx].1),
                    tb_icon_pt(ox, oy, u, trend[idx + 1].0, trend[idx + 1].1),
                    color,
                    sw,
                );
            }
        }
        ChartToolboxIcon::DataView => {
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 3.8 * u, oy + 4.4 * u, 16.4 * u, 15.2 * u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((2.2 * u).max(1.2)),
                border: Border::new(sw, color),
            });
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 4.2, 9.2),
                tb_icon_pt(ox, oy, u, 19.8, 9.2),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 4.2, 14.4),
                tb_icon_pt(ox, oy, u, 19.8, 14.4),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 10.2, 9.2),
                tb_icon_pt(ox, oy, u, 10.2, 19.2),
                color,
                sw,
            );
        }
        ChartToolboxIcon::Fullscreen => {
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 14.2, 4.4),
                tb_icon_pt(ox, oy, u, 19.6 + join_ext, 4.4),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 19.6, 4.4 - join_ext),
                tb_icon_pt(ox, oy, u, 19.6, 9.8),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 13.8, 10.2),
                tb_icon_pt(ox, oy, u, 19.4, 4.6),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 9.8, 19.6),
                tb_icon_pt(ox, oy, u, 4.4 - join_ext, 19.6),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 4.4, 19.6 + join_ext),
                tb_icon_pt(ox, oy, u, 4.4, 14.2),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 10.2, 13.8),
                tb_icon_pt(ox, oy, u, 4.6, 19.4),
                color,
                sw,
            );
        }
        ChartToolboxIcon::ExitFullscreen => {
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 14.0, 4.4),
                tb_icon_pt(ox, oy, u, 14.0, 10.0 + join_ext),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 14.0 - join_ext, 10.0),
                tb_icon_pt(ox, oy, u, 19.6, 10.0),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 19.6, 4.4),
                tb_icon_pt(ox, oy, u, 14.2, 9.8),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 4.4, 14.0),
                tb_icon_pt(ox, oy, u, 10.0 + join_ext, 14.0),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 10.0, 14.0 - join_ext),
                tb_icon_pt(ox, oy, u, 10.0, 19.6),
                color,
                sw,
            );
            tb_icon_line(
                dl,
                tb_icon_pt(ox, oy, u, 4.4, 19.6),
                tb_icon_pt(ox, oy, u, 9.8, 14.2),
                color,
                sw,
            );
        }
    }
}

/// Builds a compact square native vector icon-only toolbox button for `EuvEChart`.
///
/// # Arguments
///
/// - `ThemeTokens` - Active UI theme tokens.
/// - `ChartToolboxIcon` - Semantic 24x24 vector toolbox icon variant.
/// - `&'static str` - Accessible button label.
/// - `F` - Click callback closure.
///
/// # Returns
///
/// - `NodeId` - Mounted compact icon button node.
pub(crate) fn build_toolbox_icon_btn<F>(
    tokens: ThemeTokens,
    icon: ChartToolboxIcon,
    a11y_label: &'static str,
    on_click: F,
) -> NodeId
where
    F: FnMut(&UiEvent) + 'static,
{
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let p: ThemePalette = init_tok.get_palette();
    let g: ThemeGeometry = init_tok.get_geometry();
    let btn_sz: f32 = g.get_control_sm();
    let paint_icon = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        let eff_bg: Color = blend_over(live_p.get_muted().multiply_alpha(0.55), live_p.get_card());
        let fg: Color = live_p.readable_foreground_with(live_p.get_muted_foreground(), eff_bg);
        draw_chart_toolbox_icon(icon, bounds, dl, fg);
    };
    let mut icon_canvas: NodeId = NodeId::default();
    let btn: NodeId = view! {
        row {
            style: {
                width: Length::Px(btn_sz)
                height: Length::Px(btn_sz)
                flex_shrink: 0.0
                justify: JustifyContent::Center
                align: AlignItems::Center
                radius: g.get_radius_sm()
                overflow: Overflow::Hidden
                background: p.get_muted().multiply_alpha(0.55)
                border: (1.0, p.get_border())
                cursor: CursorIcon::Pointer
            }
            role: A11yRole::Button
            a11y_label: a11y_label.to_string()
            on_click: on_click
            canvas {
                node_ref: icon_canvas
                caching: CanvasCaching::RetainedStatic
                style: {
                    width: Length::Px(16.0)
                    height: Length::Px(16.0)
                    flex_shrink: 0.0
                }
                painter: paint_icon
            }
        }
    };
    let ctx: Context = current_context();
    let scene: SceneHandle = ctx.get_scene().clone();
    let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(tokens);
            let next_key: ThemeKey = live_tok.key();
            if prev_key.replace(next_key) == next_key {
                return;
            }
            let live_p: ThemePalette = live_tok.get_palette();
            scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(n) = tree.get_node_mut(btn) {
                        n.get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(live_p.get_muted().multiply_alpha(0.55)))
                            .set_border(Border::new(1.0, live_p.get_border()));
                        tree.mark_dirty(btn, DIRTY_PAINT);
                    }
                    tree.mark_dirty(icon_canvas, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(btn, scope);
        },
        (),
    );
    btn
}

/// Converts a screen-space pointer coordinate into canvas-local logical coordinates matching `render_echart_to_display_list`.
///
/// # Arguments
///
/// - `&SceneHandle` - Active scene handle.
/// - `NodeId` - Canvas node handle.
/// - `Point` - Screen-space pointer coordinate.
/// - `&RefCell<Rect>` - Last painted logical canvas rect.
///
/// # Returns
///
/// - `Option<Point>` - Canvas coordinate matching emitted hit boxes.
#[must_use]
pub(crate) fn to_canvas_point(
    scene: &SceneHandle,
    node: NodeId,
    screen_pt: Point,
    last_bounds: &RefCell<Rect>,
) -> Option<Point> {
    let sb: Rect = scene.node_screen_bounds(node)?;
    let paint_b: Rect = last_bounds
        .try_borrow()
        .map(|g: Ref<'_, Rect>| *g)
        .unwrap_or(sb);
    Some(Point::new(
        paint_b.get_x() + (screen_pt.get_x() - sb.get_x()),
        paint_b.get_y() + (screen_pt.get_y() - sb.get_y()),
    ))
}

/// Tests whether `pt` lies inside `rect`.
///
/// # Arguments
///
/// - `Rect` - Target hit rectangle.
/// - `Point` - Probe point.
///
/// # Returns
///
/// - `bool` - True when `pt` is inside `rect`.
#[must_use]
pub(crate) fn rect_contains(rect: Rect, pt: Point) -> bool {
    pt.get_x() >= rect.get_x()
        && pt.get_x() <= rect.get_x() + rect.get_width()
        && pt.get_y() >= rect.get_y()
        && pt.get_y() <= rect.get_y() + rect.get_height()
}

/// Computes the currently visible viewport rect inside `bounds` given an optional enclosing scroll container's scroll offset and viewport size.
///
/// # Arguments
///
/// - `Rect` - Full logical canvas bounds passed to the painter.
/// - `Option<(Point, Size)>` - Optional `(scroll_offset, viewport_size)` of the enclosing chart `ScrollView`.
///
/// # Returns
///
/// - `Rect` - Visible viewport rectangle in logical canvas coordinates.
#[must_use]
pub(crate) fn compute_visible_chart_viewport(
    bounds: Rect,
    scroll_view: Option<(Point, Size)>,
) -> Rect {
    let Some((off, vp)) = scroll_view else {
        return bounds;
    };
    let vw: f32 = if vp.get_width() > 16.0 {
        vp.get_width().min(bounds.get_width())
    } else {
        bounds.get_width()
    };
    let vh: f32 = if vp.get_height() > 16.0 {
        vp.get_height().min(bounds.get_height())
    } else {
        bounds.get_height()
    };
    let max_x: f32 = (bounds.get_width() - vw).max(0.0);
    let max_y: f32 = (bounds.get_height() - vh).max(0.0);
    Rect::new(
        bounds.get_x() + off.get_x().clamp(0.0, max_x),
        bounds.get_y() + off.get_y().clamp(0.0, max_y),
        vw,
        vh,
    )
}

/// Computes readable per-column widths and total table width for the inline `DataView` table.
///
/// # Arguments
///
/// - `&EuvChartDataViewTable` - Extracted headers and rows.
///
/// # Returns
///
/// - `(Vec<f32>, f32)` - Tuple `(column_widths, total_width)` in logical pixels.
#[must_use]
pub(crate) fn compute_data_view_col_widths(table: &EuvChartDataViewTable) -> (Vec<f32>, f32) {
    let col_count: usize = table.get_headers().len().max(1);
    let mut widths: Vec<f32> = Vec::with_capacity(col_count);
    for ci in 0..col_count {
        let mut max_chars: usize = table
            .get_headers()
            .get(ci)
            .map(|s: &String| s.chars().count())
            .unwrap_or(6);
        for r in table.get_rows().iter().take(40) {
            if let Some(cell) = r.get(ci) {
                max_chars = max_chars.max(cell.chars().count());
            }
        }
        let col_w: f32 = ((max_chars as f32) * 7.2 + 24.0)
            .clamp(ECHART_DATA_VIEW_MIN_COL_W, ECHART_DATA_VIEW_MAX_COL_W);
        widths.push(col_w);
    }
    let total_w: f32 = widths
        .iter()
        .copied()
        .sum::<f32>()
        .max(ECHART_DATA_VIEW_MIN_COL_W);
    (widths, total_w)
}

/// Attaches pointer hover, click, drag, and wheel DataZoom listeners onto the `EuvEChart` canvas node.
///
/// # Arguments
///
/// - `&mut Context` - Active framework context.
/// - `ChartPointerWiring` - Bundled canvas node, state signal, hit caches, and user callbacks.
pub(crate) fn wire_chart_pointer_events(ctx: &mut Context, w: ChartPointerWiring) {
    let canvas_node: NodeId = w.canvas_node;
    let state_sig: Signal<EuvChartState> = w.state_sig;
    let opt_sig: Option<Signal<EuvChartOption>> = w.opt_sig;
    if w.enable_drag {
        let scene_down: SceneHandle = ctx.get_scene().clone();
        let res_down: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&w.last_render);
        let b_down: Rc<RefCell<Rect>> = Rc::clone(&w.last_bounds);
        let drag_down: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> = Rc::clone(&w.drag_state);
        let opt_down: Rc<EuvChartOption> = Rc::clone(&w.static_opt);
        let z_cb_down: Option<Rc<dyn Fn(f32, f32)>> = w.on_zoom_change.clone();
        ctx.on_pointer_down(canvas_node, move |ev: &UiEvent| {
            let UiEventKind::PointerDown(raw_pt) = ev.get_kind() else {
                return;
            };
            let Some(pt) = to_canvas_point(&scene_down, canvas_node, *raw_pt, &b_down) else {
                return;
            };
            let cur_st: EuvChartState = state_sig.get_untracked();
            let cur_opt: EuvChartOption = match opt_sig {
                Some(sig) => sig.get_untracked(),
                None => (*opt_down).clone(),
            };
            let min_span: f32 = cur_opt
                .get_data_zoom()
                .first()
                .map(EuvChartDataZoom::get_min_span_pct)
                .unwrap_or(ECHART_ZOOM_DEFAULT_MIN_SPAN);
            let mut next_jump: Option<(f32, f32)> = None;
            if let Ok(r_guard) = res_down.try_borrow() {
                if let Some(sl) = r_guard.slider_rects_opt() {
                    let s_pct: f32 = cur_st.get_zoom_start_pct();
                    let e_pct: f32 = cur_st.get_zoom_end_pct();
                    let span: f32 = e_pct - s_pct;
                    let in_left: bool = rect_contains(sl.get_left_handle(), pt);
                    let in_right: bool = rect_contains(sl.get_right_handle(), pt);
                    if in_left && in_right {
                        let lc: f32 =
                            sl.get_left_handle().get_x() + sl.get_left_handle().get_width() * 0.5;
                        let rc: f32 =
                            sl.get_right_handle().get_x() + sl.get_right_handle().get_width() * 0.5;
                        let target: ChartDragTarget =
                            if (pt.get_x() - lc).abs() <= (pt.get_x() - rc).abs() {
                                ChartDragTarget::SliderLeft
                            } else {
                                ChartDragTarget::SliderRight
                            };
                        drag_down.set((target, pt.get_x(), s_pct, e_pct));
                        return;
                    }
                    if in_left {
                        drag_down.set((ChartDragTarget::SliderLeft, pt.get_x(), s_pct, e_pct));
                        return;
                    }
                    if in_right {
                        drag_down.set((ChartDragTarget::SliderRight, pt.get_x(), s_pct, e_pct));
                        return;
                    }
                    let tw: f32 = sl.get_track_rect().get_width().max(1.0);
                    let click_pct: f32 = (((pt.get_x() - sl.get_track_rect().get_x()) / tw)
                        * 100.0)
                        .clamp(0.0, 100.0);
                    if rect_contains(sl.get_window_rect(), pt) {
                        if span >= 99.5 {
                            drag_down.set((ChartDragTarget::SliderBrush, click_pct, s_pct, e_pct));
                        } else {
                            drag_down.set((
                                ChartDragTarget::SliderWindow,
                                pt.get_x(),
                                s_pct,
                                e_pct,
                            ));
                        }
                        return;
                    }
                    if rect_contains(sl.get_track_rect(), pt) {
                        if span >= 99.5 {
                            let (lo, hi): (f32, f32) = if click_pct < 50.0 {
                                (click_pct.min(100.0 - min_span), 100.0)
                            } else {
                                (0.0, click_pct.max(min_span))
                            };
                            next_jump = Some((lo, hi));
                            let target: ChartDragTarget = if click_pct < 50.0 {
                                ChartDragTarget::SliderLeft
                            } else {
                                ChartDragTarget::SliderRight
                            };
                            drag_down.set((target, pt.get_x(), lo, hi));
                        } else {
                            let lo: f32 = (click_pct - span * 0.5).clamp(0.0, 100.0 - span);
                            let hi: f32 = lo + span;
                            next_jump = Some((lo, hi));
                            drag_down.set((ChartDragTarget::SliderWindow, pt.get_x(), lo, hi));
                        }
                    }
                }
                if next_jump.is_none() {
                    let has_inside: bool = cur_opt
                        .get_data_zoom()
                        .iter()
                        .any(|dz: &EuvChartDataZoom| dz.get_kind() == EuvChartDataZoomKind::Inside);
                    let cur_span: f32 = cur_st.get_zoom_end_pct() - cur_st.get_zoom_start_pct();
                    if has_inside && cur_span < 99.9 && rect_contains(r_guard.get_plot_rect(), pt) {
                        drag_down.set((
                            ChartDragTarget::InsidePan,
                            pt.get_x(),
                            cur_st.get_zoom_start_pct(),
                            cur_st.get_zoom_end_pct(),
                        ));
                    }
                }
            }
            if let Some((lo, hi)) = next_jump {
                let _: bool = state_sig.update(|st: &mut EuvChartState| {
                    st.set_zoom(lo, hi, min_span);
                });
                scene_down.mark_dirty(canvas_node, DIRTY_PAINT);
                if let Some(cb) = z_cb_down.as_ref() {
                    cb(lo, hi);
                }
            }
        });
    }
    let scene_move: SceneHandle = ctx.get_scene().clone();
    let res_move: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&w.last_render);
    let b_move: Rc<RefCell<Rect>> = Rc::clone(&w.last_bounds);
    let drag_move: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> = Rc::clone(&w.drag_state);
    let opt_move: Rc<EuvChartOption> = Rc::clone(&w.static_opt);
    let z_cb_move: Option<Rc<dyn Fn(f32, f32)>> = w.on_zoom_change.clone();
    ctx.on_pointer_move(canvas_node, move |ev: &UiEvent| {
        let UiEventKind::PointerMove(raw_pt) = ev.get_kind() else {
            return;
        };
        let Some(pt) = to_canvas_point(&scene_move, canvas_node, *raw_pt, &b_move) else {
            return;
        };
        let (target, start_x, orig_s, orig_e): (ChartDragTarget, f32, f32, f32) = drag_move.get();
        if target != ChartDragTarget::None
            && let Ok(r_guard) = res_move.try_borrow()
        {
            let cur_opt: EuvChartOption = match opt_sig {
                Some(sig) => sig.get_untracked(),
                None => (*opt_move).clone(),
            };
            let min_span: f32 = cur_opt
                .get_data_zoom()
                .first()
                .map(EuvChartDataZoom::get_min_span_pct)
                .unwrap_or(ECHART_ZOOM_DEFAULT_MIN_SPAN);
            let mut next_range: Option<(f32, f32)> = None;
            match target {
                ChartDragTarget::SliderLeft => {
                    if let Some(sl) = r_guard.slider_rects_opt() {
                        let tw: f32 = sl.get_track_rect().get_width().max(1.0);
                        let frac: f32 =
                            ((pt.get_x() - sl.get_track_rect().get_x()) / tw).clamp(0.0, 1.0);
                        let lo: f32 = (frac * 100.0).min(orig_e - min_span);
                        next_range = Some((lo.max(0.0), orig_e));
                    }
                }
                ChartDragTarget::SliderRight => {
                    if let Some(sl) = r_guard.slider_rects_opt() {
                        let tw: f32 = sl.get_track_rect().get_width().max(1.0);
                        let frac: f32 =
                            ((pt.get_x() - sl.get_track_rect().get_x()) / tw).clamp(0.0, 1.0);
                        let hi: f32 = (frac * 100.0).max(orig_s + min_span);
                        next_range = Some((orig_s, hi.min(100.0)));
                    }
                }
                ChartDragTarget::SliderWindow => {
                    if let Some(sl) = r_guard.slider_rects_opt() {
                        let tw: f32 = sl.get_track_rect().get_width().max(1.0);
                        let delta_pct: f32 = ((pt.get_x() - start_x) / tw) * 100.0;
                        let span: f32 = orig_e - orig_s;
                        let lo: f32 = (orig_s + delta_pct).clamp(0.0, 100.0 - span);
                        next_range = Some((lo, lo + span));
                    }
                }
                ChartDragTarget::SliderBrush => {
                    if let Some(sl) = r_guard.slider_rects_opt() {
                        let tw: f32 = sl.get_track_rect().get_width().max(1.0);
                        let cur_pct: f32 = (((pt.get_x() - sl.get_track_rect().get_x()) / tw)
                            * 100.0)
                            .clamp(0.0, 100.0);
                        if (cur_pct - start_x).abs() >= 1.5 {
                            let raw_lo: f32 = start_x.min(cur_pct);
                            let raw_hi: f32 = start_x.max(cur_pct);
                            let span: f32 = (raw_hi - raw_lo).max(min_span);
                            let lo: f32 = if raw_lo + span > 100.0 {
                                (100.0 - span).max(0.0)
                            } else {
                                raw_lo
                            };
                            next_range = Some((lo, (lo + span).min(100.0)));
                        }
                    }
                }
                ChartDragTarget::InsidePan => {
                    let pw: f32 = r_guard.get_plot_rect().get_width().max(1.0);
                    let span: f32 = orig_e - orig_s;
                    let delta_pct: f32 = -((pt.get_x() - start_x) / pw) * span;
                    let lo: f32 = (orig_s + delta_pct).clamp(0.0, 100.0 - span);
                    next_range = Some((lo, lo + span));
                }
                ChartDragTarget::None => {}
            }
            if let Some((lo, hi)) = next_range {
                let _: bool = state_sig.update(|st: &mut EuvChartState| {
                    st.set_zoom(lo, hi, min_span);
                });
                scene_move.mark_dirty(canvas_node, DIRTY_PAINT);
                if let Some(cb) = z_cb_move.as_ref() {
                    cb(lo, hi);
                }
                return;
            }
        }
        let _: bool = state_sig.update(|st: &mut EuvChartState| {
            st.set_hover_pos(Some(pt));
        });
        scene_move.mark_dirty(canvas_node, DIRTY_PAINT);
    });
    let drag_up: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> = Rc::clone(&w.drag_state);
    ctx.on_pointer_up(canvas_node, move |_: &UiEvent| {
        drag_up.set((ChartDragTarget::None, 0.0, 0.0, 100.0));
    });
    let drag_cancel: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> = Rc::clone(&w.drag_state);
    ctx.on_pointer_cancel(canvas_node, move |_: &UiEvent| {
        drag_cancel.set((ChartDragTarget::None, 0.0, 0.0, 100.0));
        let _: bool = state_sig.update(|st: &mut EuvChartState| {
            st.set_hover_pos(None);
        });
    });
    let drag_leave: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> = Rc::clone(&w.drag_state);
    ctx.on_pointer_leave(canvas_node, move |_: &UiEvent| {
        if drag_leave.get().0 == ChartDragTarget::None {
            let _: bool = state_sig.update(|st: &mut EuvChartState| {
                st.set_hover_pos(None);
            });
        }
    });
    let scene_click: SceneHandle = ctx.get_scene().clone();
    let res_click: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&w.last_render);
    let b_click: Rc<RefCell<Rect>> = Rc::clone(&w.last_bounds);
    let opt_click: Rc<EuvChartOption> = Rc::clone(&w.static_opt);
    let click_cb: Option<EuvChartHitCallback> = w.on_point_click;
    let legend_cb: Option<EuvChartLegendCallback> = w.on_legend_change;
    ctx.on_click(canvas_node, move |ev: &UiEvent| {
        let UiEventKind::Click(raw_pt) = ev.get_kind() else {
            return;
        };
        let Some(pt) = to_canvas_point(&scene_click, canvas_node, *raw_pt, &b_click) else {
            return;
        };
        let Ok(r_guard) = res_click.try_borrow() else {
            return;
        };
        for l_hit in r_guard.get_legend_hits().iter() {
            if rect_contains(l_hit.get_rect(), pt) {
                let name: String = l_hit.get_name().clone();
                let mut now_vis: bool = true;
                let _: bool = state_sig.update(|st: &mut EuvChartState| {
                    now_vis = st.toggle_series(name.as_str());
                });
                scene_click.mark_dirty(canvas_node, DIRTY_PAINT);
                if let Some(cb) = legend_cb.as_ref() {
                    cb(name.as_str(), now_vis);
                }
                return;
            }
        }
        let matched: Vec<EuvChartDatumHit> =
            hit_test_chart(r_guard.get_hits(), pt, EuvChartTooltipTrigger::Item);
        if let Some(hit) = matched.first() {
            let cur_opt: EuvChartOption = match opt_sig {
                Some(sig) => sig.get_untracked(),
                None => (*opt_click).clone(),
            };
            if let Some(s) = cur_opt.get_series().get(hit.get_series_index())
                && matches!(s.get_data(), EuvChartSeriesData::Pie(_))
            {
                let d_idx: usize = hit.get_data_index();
                let _: bool = state_sig.update(|st: &mut EuvChartState| {
                    st.toggle_pie_slice(d_idx);
                });
                scene_click.mark_dirty(canvas_node, DIRTY_PAINT);
            }
            if let Some(cb) = click_cb.as_ref() {
                cb(hit);
            }
        }
    });
    let opt_scroll: Rc<EuvChartOption> = Rc::clone(&w.static_opt);
    let res_scroll: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&w.last_render);
    let scene_scroll: SceneHandle = ctx.get_scene().clone();
    let z_cb_scroll: Option<Rc<dyn Fn(f32, f32)>> = w.on_zoom_change;
    ctx.on_scroll(canvas_node, move |ev: &UiEvent| {
        let UiEventKind::Scroll(delta) = ev.get_kind() else {
            return;
        };
        if delta.get_x().abs() <= delta.get_y().abs() || delta.get_x().abs() < 1e-4 {
            return;
        }
        let cur_opt: EuvChartOption = match opt_sig {
            Some(sig) => sig.get_untracked(),
            None => (*opt_scroll).clone(),
        };
        if cur_opt.get_data_zoom().is_empty() {
            return;
        }
        let plot_w: f32 = res_scroll
            .try_borrow()
            .ok()
            .map(|r: Ref<'_, EuvChartRenderResult>| r.get_plot_rect().get_width())
            .filter(|w: &f32| *w > 16.0)
            .unwrap_or(240.0);
        let mut out_range: Option<(f32, f32)> = None;
        let _: bool = state_sig.update(|st: &mut EuvChartState| {
            let span: f32 = st.get_zoom_end_pct() - st.get_zoom_start_pct();
            if span < 99.9 {
                let delta_pct: f32 = (delta.get_x() / plot_w) * span;
                if st.pan_by_pct(delta_pct) {
                    out_range = Some((st.get_zoom_start_pct(), st.get_zoom_end_pct()));
                }
            }
        });
        if let Some((lo, hi)) = out_range {
            scene_scroll.mark_dirty(canvas_node, DIRTY_PAINT);
            if let Some(cb) = z_cb_scroll.as_ref() {
                cb(lo, hi);
            }
        }
    });
}
