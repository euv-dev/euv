use super::*;

/// Returns whether participant `p_idx` has an active execution bar covering message row `row_idx`.
///
/// # Arguments
///
/// - `&MermaidSequence` - Parsed sequence diagram.
/// - `usize` - Participant column index.
/// - `usize` - Message step index.
///
/// # Returns
///
/// - `bool` - `true` when an activation bar covers `(p_idx, row_idx)`.
#[must_use]
fn seq_is_active_at(seq: &MermaidSequence, p_idx: usize, row_idx: usize) -> bool {
    seq.get_activations()
        .iter()
        .any(|act: &MermaidSeqActivation| {
            act.get_participant_idx() == p_idx
                && row_idx >= act.get_start_row()
                && row_idx <= act.get_end_row()
        })
}

/// Draws one directed sequence connector with shaft pullback and optional endpoint markers.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active local draw command buffer.
/// - `Point` - Source lifeline/activation edge point.
/// - `Point` - Target lifeline/activation edge point.
/// - `MermaidEdgeStyle` - Sequence connector line and arrow style.
/// - `Color` - Stroke and marker color.
fn draw_seq_arrow(
    display_list: &mut DisplayList,
    from: Point,
    to: Point,
    style: MermaidEdgeStyle,
    color: Color,
) {
    let dx: f32 = to.get_x() - from.get_x();
    let dy: f32 = to.get_y() - from.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 1.0 {
        return;
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let dashed: bool = matches!(
        style,
        MermaidEdgeStyle::Dashed
            | MermaidEdgeStyle::DashedPlain
            | MermaidEdgeStyle::DashedBidir
            | MermaidEdgeStyle::DashedOpenArrow
            | MermaidEdgeStyle::DashedAsyncArrow
            | MermaidEdgeStyle::DashedCrossArrow
    );
    let end_filled: bool = matches!(
        style,
        MermaidEdgeStyle::Solid
            | MermaidEdgeStyle::Dashed
            | MermaidEdgeStyle::Thick
            | MermaidEdgeStyle::Bidir
            | MermaidEdgeStyle::DashedBidir
            | MermaidEdgeStyle::ThickBidir
    );
    let end_chevron: bool = matches!(
        style,
        MermaidEdgeStyle::AsyncArrow | MermaidEdgeStyle::DashedAsyncArrow
    );
    let end_cross: bool = matches!(
        style,
        MermaidEdgeStyle::CrossArrow
            | MermaidEdgeStyle::DashedCrossArrow
            | MermaidEdgeStyle::CrossEnd
            | MermaidEdgeStyle::CrossBoth
    );
    let pullback: f32 = if end_filled {
        MERMAID_ARROW_LEN - 0.5
    } else if end_cross {
        4.5
    } else {
        0.0
    };
    let shaft_end: Point = Point::new(to.get_x() - ux * pullback, to.get_y() - uy * pullback);
    if dashed {
        mermaid_draw_dashed_line(display_list, from, shaft_end, color, 1.6);
    } else {
        display_list.push(DrawCommand::Line {
            from,
            to: shaft_end,
            color,
            width: 1.6,
        });
    }
    if end_filled {
        let _: Rect = mermaid_draw_arrowhead(display_list, from, to, color);
    } else if end_chevron {
        let _: Rect = mermaid_draw_open_chevron(display_list, from, to, color, 1.6);
    } else if end_cross {
        let cross_c: Point = Point::new(to.get_x() - ux * 4.5, to.get_y() - uy * 4.5);
        let _: Rect = mermaid_draw_cross_marker(display_list, cross_c, color, 1.6);
    }
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `sequenceDiagram`.
///
/// # Arguments
///
/// - `&MermaidSequence` - Parsed sequence diagram AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_sequence_commands(
    seq: &MermaidSequence,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let count: usize = seq.get_participants().len();
    if count == 0 {
        return Vec::new();
    }
    let mut part_wrapped: Vec<MermaidWrappedText> = Vec::with_capacity(count);
    let mut box_widths: Vec<f32> = Vec::with_capacity(count);
    let mut header_h: f32 = 38.0;
    for (idx, (_, label)) in seq.get_participants().iter().enumerate() {
        let is_actor: bool = seq.get_actor_flags().get(idx).copied().unwrap_or(false);
        let font_sz: f32 = if is_actor {
            SEQ_ACTOR_FONT
        } else {
            SEQ_PARTICIPANT_FONT
        };
        let wrapped: MermaidWrappedText =
            mermaid_wrap_text(label, font_sz, FontWeight::Bold, SEQ_PARTICIPANT_WRAP_W);
        let bw: f32 = (wrapped.get_max_line_w() + 26.0).max(94.0).ceil();
        let req_h: f32 = if is_actor {
            28.0 + wrapped.get_total_h() + 8.0
        } else {
            wrapped.get_total_h() + 18.0
        };
        header_h = header_h.max(req_h.ceil());
        box_widths.push(bw);
        part_wrapped.push(wrapped);
    }
    let mut min_dist: Vec<f32> = vec![0.0; count * count];
    for idx in 0..count.saturating_sub(1) {
        let base_d: f32 = (box_widths[idx] + box_widths[idx + 1]) * 0.5 + SEQ_MIN_BOX_GAP;
        min_dist[idx * count + (idx + 1)] = base_d;
    }
    let msg_count: usize = seq.get_messages().len();
    let mut row_layouts: Vec<SeqRowLayout> = Vec::with_capacity(msg_count);
    let mut seq_num: usize = 0;
    for msg in seq.get_messages().iter() {
        let mut rl: SeqRowLayout = SeqRowLayout::default();
        if msg.get_is_note() {
            let wrapped: MermaidWrappedText = mermaid_wrap_text(
                msg.get_text(),
                SEQ_NOTE_FONT,
                FontWeight::Medium,
                SEQ_NOTE_WRAP_W,
            );
            let nw: f32 = (wrapped.get_max_line_w() + 24.0).max(108.0).ceil();
            let nh: f32 = (wrapped.get_total_h() + 16.0).max(30.0).ceil();
            let from_i: usize = msg.get_from_idx().min(count - 1);
            let to_i: usize = msg.get_to_idx().min(count - 1);
            match msg.get_note_placement() {
                MermaidSeqNotePlacement::LeftOf => {
                    if from_i > 0 {
                        let slot: usize = (from_i - 1) * count + from_i;
                        min_dist[slot] = min_dist[slot].max(nw + 38.0);
                    }
                }
                MermaidSeqNotePlacement::RightOf => {
                    if from_i + 1 < count {
                        let slot: usize = from_i * count + (from_i + 1);
                        min_dist[slot] = min_dist[slot].max(nw + 38.0);
                    }
                }
                MermaidSeqNotePlacement::Over => {
                    let lo: usize = from_i.min(to_i);
                    let hi: usize = from_i.max(to_i);
                    if lo < hi {
                        let slot: usize = lo * count + hi;
                        min_dist[slot] = min_dist[slot].max(nw - 36.0);
                    } else {
                        let half_need: f32 = nw.max(84.0) * 0.5 + 24.0;
                        if lo > 0 {
                            let left_slot: usize = (lo - 1) * count + lo;
                            min_dist[left_slot] = min_dist[left_slot].max(half_need);
                        }
                        if lo + 1 < count {
                            let right_slot: usize = lo * count + (lo + 1);
                            min_dist[right_slot] = min_dist[right_slot].max(half_need);
                        }
                    }
                }
            }
            rl.set_wrapped(wrapped).set_note_w(nw).set_note_h(nh);
        } else {
            seq_num += 1;
            let text_str: String = if seq.get_autonumber() {
                format!("{seq_num}. {}", msg.get_text())
            } else {
                msg.get_text().clone()
            };
            let wrapped: MermaidWrappedText = mermaid_wrap_text(
                &text_str,
                SEQ_MESSAGE_FONT,
                FontWeight::Medium,
                SEQ_MESSAGE_WRAP_W,
            );
            let from_i: usize = msg.get_from_idx().min(count - 1);
            let to_i: usize = msg.get_to_idx().min(count - 1);
            if from_i == to_i {
                if from_i + 1 < count {
                    let slot: usize = from_i * count + (from_i + 1);
                    let req: f32 = SEQ_SELF_LOOP_W + wrapped.get_max_line_w() + 36.0;
                    min_dist[slot] = min_dist[slot].max(req);
                }
            } else {
                let lo: usize = from_i.min(to_i);
                let hi: usize = from_i.max(to_i);
                let slot: usize = lo * count + hi;
                min_dist[slot] = min_dist[slot].max(wrapped.get_max_line_w() + 48.0);
            }
            rl.set_wrapped(wrapped);
        }
        row_layouts.push(rl);
    }
    let mut centers: Vec<f32> = vec![0.0; count];
    centers[0] = box_widths[0] * 0.5;
    for j_idx in 1..count {
        let mut cx: f32 = centers[j_idx - 1] + min_dist[(j_idx - 1) * count + j_idx];
        for i_idx in 0..j_idx {
            cx = cx.max(centers[i_idx] + min_dist[i_idx * count + j_idx]);
        }
        centers[j_idx] = cx;
    }
    let top_y: f32 = 0.0;
    let mut cursor_y: f32 = top_y + header_h + 24.0;
    let blk_count: usize = seq.get_blocks().len();
    let mut blk_layouts: Vec<SeqBlockLayout> = (0..blk_count)
        .map(|b_idx: usize| {
            let mut bl: SeqBlockLayout = SeqBlockLayout::default();
            bl.set_divider_ys(vec![0.0; seq.get_blocks()[b_idx].get_dividers().len()]);
            bl
        })
        .collect();
    for (m_idx, rl) in row_layouts.iter_mut().enumerate() {
        let mut opens: Vec<(usize, usize)> = Vec::new();
        for (b_idx, blk) in seq.get_blocks().iter().enumerate() {
            if blk.get_start_row() == m_idx {
                opens.push((blk.get_depth(), b_idx));
            }
        }
        opens.sort_by_key(|&(depth, b_idx): &(usize, usize)| (depth, b_idx));
        for (_, b_idx) in opens.into_iter() {
            blk_layouts[b_idx].set_top_y(cursor_y);
            cursor_y += SEQ_BLOCK_HEADER_H;
        }
        for (b_idx, blk) in seq.get_blocks().iter().enumerate() {
            for (d_idx, div) in blk.get_dividers().iter().enumerate() {
                if div.get_row_idx() == m_idx {
                    blk_layouts[b_idx].get_mut_divider_ys()[d_idx] = cursor_y + 2.0;
                    cursor_y += SEQ_BLOCK_DIVIDER_H;
                }
            }
        }
        let msg: &MermaidSequenceMessage = &seq.get_messages()[m_idx];
        rl.set_top_y(cursor_y);
        if msg.get_is_note() {
            let nh: f32 = rl.get_note_h();
            rl.set_anchor_y(cursor_y + nh * 0.5)
                .set_bottom_y(cursor_y + nh);
            cursor_y += nh + 14.0;
        } else if msg.get_from_idx() == msg.get_to_idx() {
            let text_h: f32 = rl.get_wrapped().get_total_h().max(16.0);
            let loop_h: f32 = (text_h + 10.0).max(26.0);
            let y0: f32 = cursor_y + 6.0;
            let y1: f32 = y0 + loop_h;
            rl.set_anchor_y(y0).set_bottom_y(y1 + 6.0);
            cursor_y = y1 + 18.0;
        } else {
            let text_h: f32 = rl.get_wrapped().get_total_h().max(15.0);
            let arrow_y: f32 = cursor_y + text_h + 10.0;
            rl.set_anchor_y(arrow_y).set_bottom_y(arrow_y + 8.0);
            cursor_y = arrow_y + 20.0;
        }
        let mut closes: Vec<(usize, usize)> = Vec::new();
        for (b_idx, blk) in seq.get_blocks().iter().enumerate() {
            if blk.get_end_row() == m_idx {
                closes.push((blk.get_depth(), b_idx));
            }
        }
        closes.sort_by(|lhs: &(usize, usize), rhs: &(usize, usize)| {
            rhs.0.cmp(&lhs.0).then_with(|| rhs.1.cmp(&lhs.1))
        });
        for (_, b_idx) in closes.into_iter() {
            blk_layouts[b_idx].set_bottom_y(cursor_y);
            cursor_y += SEQ_BLOCK_FOOTER_PAD;
        }
    }
    let bot_y: f32 = cursor_y + 14.0;
    let mut local_dl: DisplayList = DisplayList::default();
    let mut frame_left: f32 = centers[0] - box_widths[0] * 0.5 - 12.0;
    let mut frame_right: f32 = centers[count - 1] + box_widths[count - 1] * 0.5 + 12.0;
    for (m_idx, msg) in seq.get_messages().iter().enumerate() {
        let rl: &SeqRowLayout = &row_layouts[m_idx];
        let x0: f32 = centers[msg.get_from_idx().min(count - 1)];
        let x1: f32 = centers[msg.get_to_idx().min(count - 1)];
        if msg.get_is_note() {
            match msg.get_note_placement() {
                MermaidSeqNotePlacement::LeftOf => {
                    frame_left = frame_left.min(x0 - rl.get_note_w() - 18.0);
                }
                MermaidSeqNotePlacement::RightOf => {
                    frame_right = frame_right.max(x0 + rl.get_note_w() + 18.0);
                }
                MermaidSeqNotePlacement::Over => {
                    let mid_x: f32 = (x0 + x1) * 0.5;
                    let half_w: f32 = ((x0 - x1).abs() + 84.0).max(rl.get_note_w()) * 0.5;
                    frame_left = frame_left.min(mid_x - half_w - 8.0);
                    frame_right = frame_right.max(mid_x + half_w + 8.0);
                }
            }
        } else if msg.get_from_idx() == msg.get_to_idx() {
            let lbl_right: f32 =
                x0 + SEQ_SELF_LOOP_W + 12.0 + rl.get_wrapped().get_max_line_w() + 10.0;
            frame_right = frame_right.max(lbl_right);
        }
    }
    for (b_idx, blk) in seq.get_blocks().iter().enumerate() {
        let kind_str: &str = match blk.get_kind() {
            MermaidSeqBlockKind::Loop => MERMAID_BLK_LOOP,
            MermaidSeqBlockKind::Alt => MERMAID_BLK_ALT,
            MermaidSeqBlockKind::Opt => MERMAID_BLK_OPT,
            MermaidSeqBlockKind::Par => MERMAID_BLK_PAR,
            MermaidSeqBlockKind::Critical => MERMAID_BLK_CRITICAL,
            MermaidSeqBlockKind::Break => MERMAID_BLK_BREAK,
            MermaidSeqBlockKind::Rect => MERMAID_BLK_RECT,
        };
        let tab_w: f32 =
            (mermaid_measure_line_width(kind_str, SEQ_BLOCK_TAB_FONT, FontWeight::Bold) + 16.0)
                .max(48.0);
        let lbl_w: f32 =
            mermaid_measure_line_width(blk.get_label(), SEQ_BLOCK_LABEL_FONT, FontWeight::SemiBold);
        let inset: f32 = (blk.get_depth() as f32) * 10.0;
        let need_right: f32 = frame_left + inset + tab_w + lbl_w + 34.0 + inset;
        frame_right = frame_right.max(need_right);
        for div in blk.get_dividers().iter() {
            if !div.get_label().is_empty() {
                let dl_w: f32 = mermaid_measure_line_width(
                    div.get_label(),
                    SEQ_BLOCK_TAB_FONT,
                    FontWeight::SemiBold,
                );
                let div_need: f32 = frame_left + inset + dl_w + 30.0 + inset;
                frame_right = frame_right.max(div_need);
            }
        }
        let _: usize = b_idx;
    }
    for (b_idx, blk) in seq.get_blocks().iter().enumerate() {
        let bl: &SeqBlockLayout = &blk_layouts[b_idx];
        if bl.get_bottom_y() <= bl.get_top_y() {
            continue;
        }
        let inset: f32 = (blk.get_depth() as f32) * 10.0;
        let bx: f32 = frame_left + inset;
        let bw: f32 = (frame_right - frame_left - inset * 2.0).max(120.0);
        let by: f32 = bl.get_top_y();
        let bh: f32 = (bl.get_bottom_y() - bl.get_top_y()).max(44.0);
        let blk_col: Color = match blk.get_kind() {
            MermaidSeqBlockKind::Loop => eva.get_function(),
            MermaidSeqBlockKind::Alt => eva.get_keyword(),
            MermaidSeqBlockKind::Opt => eva.get_operator(),
            MermaidSeqBlockKind::Par => eva.get_diff_add(),
            MermaidSeqBlockKind::Critical => eva.get_diff_del(),
            MermaidSeqBlockKind::Break => palette.get_warning(),
            MermaidSeqBlockKind::Rect => eva.get_control(),
        };
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(bx, by, bw, bh),
            color: blk_col.with_alpha(18),
            radius: CornerRadius::all(6.0),
            border: Border::new(1.2, blk_col.with_alpha(160)),
        });
    }
    for (idx, _) in seq.get_participants().iter().enumerate() {
        let cx: f32 = centers[idx];
        mermaid_draw_dashed_line(
            &mut local_dl,
            Point::new(cx, top_y + header_h),
            Point::new(cx, bot_y),
            eva.get_border(),
            1.3,
        );
    }
    for (b_idx, blk) in seq.get_blocks().iter().enumerate() {
        let bl: &SeqBlockLayout = &blk_layouts[b_idx];
        if bl.get_bottom_y() <= bl.get_top_y() {
            continue;
        }
        let inset: f32 = (blk.get_depth() as f32) * 10.0;
        let bx: f32 = frame_left + inset;
        let bw: f32 = (frame_right - frame_left - inset * 2.0).max(120.0);
        let by: f32 = bl.get_top_y();
        let blk_col: Color = match blk.get_kind() {
            MermaidSeqBlockKind::Loop => eva.get_function(),
            MermaidSeqBlockKind::Alt => eva.get_keyword(),
            MermaidSeqBlockKind::Opt => eva.get_operator(),
            MermaidSeqBlockKind::Par => eva.get_diff_add(),
            MermaidSeqBlockKind::Critical => eva.get_diff_del(),
            MermaidSeqBlockKind::Break => palette.get_warning(),
            MermaidSeqBlockKind::Rect => eva.get_control(),
        };
        let kind_str: &str = match blk.get_kind() {
            MermaidSeqBlockKind::Loop => MERMAID_BLK_LOOP,
            MermaidSeqBlockKind::Alt => MERMAID_BLK_ALT,
            MermaidSeqBlockKind::Opt => MERMAID_BLK_OPT,
            MermaidSeqBlockKind::Par => MERMAID_BLK_PAR,
            MermaidSeqBlockKind::Critical => MERMAID_BLK_CRITICAL,
            MermaidSeqBlockKind::Break => MERMAID_BLK_BREAK,
            MermaidSeqBlockKind::Rect => MERMAID_BLK_RECT,
        };
        let tab_w: f32 =
            (mermaid_measure_line_width(kind_str, SEQ_BLOCK_TAB_FONT, FontWeight::Bold) + 16.0)
                .max(48.0);
        let tab_h: f32 = 20.0;
        let border_inset: f32 = 1.2;
        let divider_inset: f32 = 1.5;
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                bx + border_inset,
                by + border_inset,
                (tab_w - border_inset).max(0.0),
                (tab_h - border_inset).max(0.0),
            ),
            color: blk_col.with_alpha(205),
            radius: CornerRadius::new(6.0 - border_inset, 0.0, 6.0, 0.0),
            border: Border::default(),
        });
        let _: Rect = draw_mermaid_single_line(
            &mut local_dl,
            Rect::new(bx, by, tab_w, tab_h),
            kind_str,
            SEQ_BLOCK_TAB_FONT,
            FontWeight::Bold,
            palette.get_primary_foreground(),
            TextAlign::Center,
        );
        if !blk.get_label().is_empty() {
            let lbl_w: f32 = mermaid_measure_line_width(
                blk.get_label(),
                SEQ_BLOCK_LABEL_FONT,
                FontWeight::SemiBold,
            );
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    bx + tab_w + 4.0,
                    by + divider_inset,
                    lbl_w + 8.0,
                    (tab_h - divider_inset * 2.0).max(0.0),
                ),
                color: eva.get_background(),
                radius: CornerRadius::all(3.0),
                border: Border::default(),
            });
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(bx + tab_w + 8.0, by, (bw - tab_w - 16.0).max(20.0), tab_h),
                blk.get_label(),
                SEQ_BLOCK_LABEL_FONT,
                FontWeight::SemiBold,
                eva.get_foreground(),
                TextAlign::Left,
            );
        }
        for (d_idx, div) in blk.get_dividers().iter().enumerate() {
            let dy: f32 = bl.get_divider_ys()[d_idx];
            mermaid_draw_dashed_line(
                &mut local_dl,
                Point::new(bx + divider_inset, dy),
                Point::new(bx + bw - divider_inset, dy),
                blk_col.with_alpha(165),
                1.1,
            );
            if !div.get_label().is_empty() {
                let dl_w: f32 = mermaid_measure_line_width(
                    div.get_label(),
                    SEQ_BLOCK_TAB_FONT,
                    FontWeight::SemiBold,
                );
                local_dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(bx + 6.0, dy + 3.0, dl_w + 8.0, 18.0),
                    color: eva.get_background(),
                    radius: CornerRadius::all(3.0),
                    border: Border::default(),
                });
                let _: Rect = draw_mermaid_single_line(
                    &mut local_dl,
                    Rect::new(bx + 10.0, dy + 4.0, (bw - 20.0).max(20.0), 18.0),
                    div.get_label(),
                    SEQ_BLOCK_TAB_FONT,
                    FontWeight::SemiBold,
                    blk_col,
                    TextAlign::Left,
                );
            }
        }
    }
    for (idx, _) in seq.get_participants().iter().enumerate() {
        let cx: f32 = centers[idx];
        let bw: f32 = box_widths[idx];
        let is_actor: bool = seq.get_actor_flags().get(idx).copied().unwrap_or(false);
        for by in [top_y, bot_y].into_iter() {
            let pr: Rect = Rect::new(cx - bw * 0.5, by, bw, header_h);
            if is_actor {
                local_dl.push(DrawCommand::Circle {
                    center: Point::new(cx, by + 7.5),
                    radius: 5.5,
                    color: eva.get_keyword(),
                });
                local_dl.push(DrawCommand::Line {
                    from: Point::new(cx, by + 13.0),
                    to: Point::new(cx, by + 22.0),
                    color: eva.get_keyword(),
                    width: 1.5,
                });
                local_dl.push(DrawCommand::Line {
                    from: Point::new(cx - 8.5, by + 16.5),
                    to: Point::new(cx + 8.5, by + 16.5),
                    color: eva.get_keyword(),
                    width: 1.5,
                });
                draw_mermaid_wrapped_text(
                    &mut local_dl,
                    Rect::new(
                        pr.get_x(),
                        by + 26.0,
                        pr.get_width(),
                        (header_h - 26.0).max(16.0),
                    ),
                    &part_wrapped[idx],
                    SEQ_ACTOR_FONT,
                    FontWeight::Bold,
                    palette.get_foreground(),
                    TextAlign::Center,
                );
            } else {
                local_dl.push(DrawCommand::FillRoundedRect {
                    rect: pr,
                    color: palette.get_card(),
                    radius: CornerRadius::all(7.0),
                    border: Border::new(1.5, eva.get_link()),
                });
                draw_mermaid_wrapped_text(
                    &mut local_dl,
                    pr,
                    &part_wrapped[idx],
                    SEQ_PARTICIPANT_FONT,
                    FontWeight::Bold,
                    palette.get_foreground(),
                    TextAlign::Center,
                );
            }
        }
    }
    for act in seq.get_activations().iter() {
        if let Some(&cx) = centers.get(act.get_participant_idx())
            && let (Some(start_rl), Some(end_rl)) = (
                row_layouts.get(act.get_start_row()),
                row_layouts.get(act.get_end_row()),
            )
        {
            let ay: f32 = start_rl.get_top_y();
            let ah: f32 = (end_rl.get_bottom_y() - ay).max(20.0);
            let act_rect: Rect = Rect::new(
                cx - SEQ_ACTIVATION_HALF_W,
                ay,
                SEQ_ACTIVATION_HALF_W * 2.0,
                ah,
            );
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: act_rect,
                color: palette.get_card(),
                radius: CornerRadius::all(3.0),
                border: Border::default(),
            });
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: act_rect,
                color: eva.get_function().with_alpha(58),
                radius: CornerRadius::all(3.0),
                border: Border::new(1.2, eva.get_function()),
            });
        }
    }
    for (m_idx, msg) in seq.get_messages().iter().enumerate() {
        let rl: &SeqRowLayout = &row_layouts[m_idx];
        let from_i: usize = msg.get_from_idx().min(count - 1);
        let to_i: usize = msg.get_to_idx().min(count - 1);
        let x0: f32 = centers[from_i];
        let x1: f32 = centers[to_i];
        if msg.get_is_note() {
            let nw: f32 = rl.get_note_w();
            let nh: f32 = rl.get_note_h();
            let nr: Rect = match msg.get_note_placement() {
                MermaidSeqNotePlacement::LeftOf => {
                    Rect::new(x0 - nw - 12.0, rl.get_top_y(), nw, nh)
                }
                MermaidSeqNotePlacement::RightOf => Rect::new(x0 + 12.0, rl.get_top_y(), nw, nh),
                MermaidSeqNotePlacement::Over => {
                    let mid_x: f32 = (x0 + x1) * 0.5;
                    let span_w: f32 = ((x0 - x1).abs() + 84.0).max(nw);
                    Rect::new(mid_x - span_w * 0.5, rl.get_top_y(), span_w, nh)
                }
            };
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: nr,
                color: eva.get_header_bg(),
                radius: CornerRadius::all(6.0),
                border: Border::new(1.3, palette.get_warning()),
            });
            draw_mermaid_wrapped_text(
                &mut local_dl,
                nr,
                rl.get_wrapped(),
                SEQ_NOTE_FONT,
                FontWeight::Medium,
                palette.get_foreground(),
                TextAlign::Center,
            );
            continue;
        }
        let dashed: bool = matches!(
            msg.get_style(),
            MermaidEdgeStyle::Dashed
                | MermaidEdgeStyle::DashedOpenArrow
                | MermaidEdgeStyle::DashedAsyncArrow
                | MermaidEdgeStyle::DashedCrossArrow
        );
        let col: Color = if dashed {
            eva.get_operator()
        } else {
            eva.get_function()
        };
        let src_active: bool = seq_is_active_at(seq, from_i, m_idx);
        let dst_active: bool = seq_is_active_at(seq, to_i, m_idx);
        let src_edge_off: f32 = if src_active {
            SEQ_ACTIVATION_HALF_W + 1.0
        } else {
            1.0
        };
        let dst_edge_off: f32 = if dst_active {
            SEQ_ACTIVATION_HALF_W + MERMAID_ARROW_NODE_CLEARANCE
        } else {
            MERMAID_ARROW_NODE_CLEARANCE
        };
        if from_i == to_i {
            let y0: f32 = rl.get_anchor_y();
            let y1: f32 = rl.get_bottom_y() - 6.0;
            let start_x: f32 = x0 + src_edge_off;
            let end_x: f32 = x0 + dst_edge_off;
            let far_x: f32 = x0 + SEQ_SELF_LOOP_W;
            if dashed {
                mermaid_draw_dashed_line(
                    &mut local_dl,
                    Point::new(start_x, y0),
                    Point::new(far_x, y0),
                    col,
                    1.6,
                );
                mermaid_draw_dashed_line(
                    &mut local_dl,
                    Point::new(far_x, y0),
                    Point::new(far_x, y1),
                    col,
                    1.6,
                );
            } else {
                local_dl.push(DrawCommand::Line {
                    from: Point::new(start_x, y0),
                    to: Point::new(far_x, y0),
                    color: col,
                    width: 1.6,
                });
                local_dl.push(DrawCommand::Line {
                    from: Point::new(far_x, y0),
                    to: Point::new(far_x, y1),
                    color: col,
                    width: 1.6,
                });
            }
            draw_seq_arrow(
                &mut local_dl,
                Point::new(far_x, y1),
                Point::new(end_x, y1),
                msg.get_style(),
                col,
            );
            let lbl_w: f32 = rl.get_wrapped().get_max_line_w();
            let lbl_h: f32 = rl.get_wrapped().get_total_h();
            let pill_r: Rect = Rect::new(
                far_x + 8.0,
                (y0 + y1 - lbl_h) * 0.5 - 2.0,
                lbl_w + 8.0,
                lbl_h + 4.0,
            );
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: pill_r,
                color: eva.get_background(),
                radius: CornerRadius::all(3.0),
                border: Border::default(),
            });
            draw_mermaid_wrapped_text(
                &mut local_dl,
                Rect::new(far_x + 12.0, (y0 + y1 - lbl_h) * 0.5, lbl_w, lbl_h),
                rl.get_wrapped(),
                SEQ_MESSAGE_FONT,
                FontWeight::Medium,
                eva.get_foreground(),
                TextAlign::Left,
            );
        } else {
            let arrow_y: f32 = rl.get_anchor_y();
            let dir: f32 = if x1 > x0 { 1.0 } else { -1.0 };
            let p_from: Point = Point::new(x0 + dir * src_edge_off, arrow_y);
            let p_to: Point = Point::new(x1 - dir * dst_edge_off, arrow_y);
            draw_seq_arrow(&mut local_dl, p_from, p_to, msg.get_style(), col);
            let lbl_w: f32 = rl.get_wrapped().get_max_line_w();
            let lbl_h: f32 = rl.get_wrapped().get_total_h();
            if lbl_w > 0.0 {
                let mid_x: f32 = (x0 + x1) * 0.5;
                let text_box: Rect =
                    Rect::new(mid_x - lbl_w * 0.5, rl.get_top_y() + 1.0, lbl_w, lbl_h);
                local_dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        text_box.get_x() - 4.0,
                        text_box.get_y() - 1.0,
                        text_box.get_width() + 8.0,
                        text_box.get_height() + 2.0,
                    ),
                    color: eva.get_background(),
                    radius: CornerRadius::all(3.0),
                    border: Border::default(),
                });
                draw_mermaid_wrapped_text(
                    &mut local_dl,
                    text_box,
                    rl.get_wrapped(),
                    SEQ_MESSAGE_FONT,
                    FontWeight::Medium,
                    eva.get_foreground(),
                    TextAlign::Center,
                );
            }
        }
    }
    take(local_dl.get_mut_commands())
}
