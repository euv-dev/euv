use super::*;

/// Disposes a batch of detached virtual-list rows through one recyclable fragment.
///
/// # Arguments
///
/// - `&mut SceneTree` - Scene owning the detached row subtrees.
/// - `&mut Vec<NodeId>` - Reusable row-node buffer drained by this operation.
pub(crate) fn dispose_virtual_list_nodes(tree: &mut SceneTree, nodes: &mut Vec<NodeId>) {
    if nodes.is_empty() {
        return;
    }
    let recycle_bin: NodeId = tree.create_fragment();
    let mut parent: NodeId = recycle_bin;
    for &node in nodes.iter() {
        tree.append_child(parent, node);
        parent = node;
    }
    tree.dispose_subtree(recycle_bin);
    nodes.clear();
}

/// Disposes fully built virtual-list rows after an aborted synchronization attempt.
///
/// # Arguments
///
/// - `&SceneHandle` - Scene owning the row subtrees.
/// - `&mut Vec<(usize, Scope, NodeId)>` - Scratch row entries to drain and dispose.
pub(crate) fn dispose_virtual_list_rows(
    scene: &SceneHandle,
    rows: &mut Vec<(usize, Scope, NodeId)>,
) {
    for (_, row_scope, row_node) in rows.drain(..) {
        row_scope.dispose();
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.dispose_subtree(row_node);
            },
            (),
        );
    }
}

/// Schedules one deferred virtual-list synchronization retry after transient borrow contention.
///
/// # Arguments
///
/// - `&Context` - Context owning the retry timer.
/// - `&Rc<Cell<bool>>` - Guard preventing multiple pending retries.
/// - `Signal<u64>` - Reactive retry trigger observed by the list synchronization effect.
pub(crate) fn schedule_virtual_list_sync_retry(
    ctx: &Context,
    pending: &Rc<Cell<bool>>,
    retry: Signal<u64>,
) {
    if pending.replace(true) {
        return;
    }
    let retry_signal: Signal<u64> = retry;
    let retry_context: Context = ctx.clone();
    let pending_for_retry: Rc<Cell<bool>> = Rc::clone(pending);
    let _: u64 = retry_context.schedule_timeout(1, move || {
        pending_for_retry.set(false);
        let next: u64 = retry_signal.get_untracked().wrapping_add(1);
        let _: bool = retry_signal.set_if_changed(next);
    });
}

/// Estimates the rendered horizontal width of `text` in logical pixels so table columns size dynamically without ellipsis truncation.
///
/// # Arguments
///
/// - `&str` - Cell or header text content.
/// - `f32` - Text font size in logical pixels.
/// - `bool` - Whether the text uses bold or semi-bold weight.
///
/// # Returns
///
/// - `f32` - Estimated maximum single-line text width in logical pixels.
#[must_use]
pub(crate) fn estimate_table_text_width(text: &str, font_size: f32, is_bold: bool) -> f32 {
    let weight_scale: f32 = if is_bold { 1.08 } else { 1.0 };
    let mut best_line_w: f32 = 0.0;
    for line in text.split('\n') {
        let mut line_w: f32 = 0.0;
        for ch in line.chars() {
            let factor: f32 = if !ch.is_ascii() {
                1.15
            } else if matches!(
                ch,
                'i' | 'l' | 'I' | '1' | '.' | ',' | ':' | ';' | '|' | '!' | '\'' | ' '
            ) {
                0.38
            } else if ch.is_ascii_uppercase() || matches!(ch, 'w' | 'm' | '@' | '%' | '#' | '&') {
                0.76
            } else {
                0.60
            };
            line_w += font_size * factor * weight_scale;
        }
        if line_w > best_line_w {
            best_line_w = line_w;
        }
    }
    best_line_w
}

/// Computes dynamic per-column widths and total natural table width with caller-specified font sizes and `(padding, min_w, max_w)` bounds.
///
/// # Arguments
///
/// - `&[String]` - Column header labels.
/// - `&[Vec<String>]` - Table row matrix.
/// - `(f32, f32)` - `(header_font, body_font)` sizes in logical pixels.
/// - `(f32, f32, f32)` - `(pad_allowance, min_col_width, max_col_width)` bounds in logical pixels.
///
/// # Returns
///
/// - `(Vec<f32>, f32)` - Per-column pixel widths and their sum.
#[must_use]
pub(crate) fn compute_table_column_widths_bounded(
    headers: &[String],
    rows: &[Vec<String>],
    fonts: (f32, f32),
    bounds: (f32, f32, f32),
) -> (Vec<f32>, f32) {
    let (header_font, body_font): (f32, f32) = fonts;
    let (pad_allowance, min_w, max_w): (f32, f32, f32) = bounds;
    let mut col_count: usize = headers.len();
    for row in rows.iter() {
        if row.len() > col_count {
            col_count = row.len();
        }
    }
    if col_count == 0 {
        return (Vec::new(), 0.0);
    }
    let mut widths: Vec<f32> = Vec::with_capacity(col_count);
    let mut total: f32 = 0.0;
    for ci in 0..col_count {
        let mut max_text_w: f32 = headers
            .get(ci)
            .map(|height_val: &String| {
                estimate_table_text_width(height_val.as_str(), header_font, true)
            })
            .unwrap_or(0.0);
        for row in rows.iter() {
            if let Some(cell) = row.get(ci) {
                let cell_w: f32 = estimate_table_text_width(cell.as_str(), body_font, false);
                if cell_w > max_text_w {
                    max_text_w = cell_w;
                }
            }
        }
        let col_w: f32 = (max_text_w + pad_allowance).clamp(min_w, max_w);
        widths.push(col_w);
        total += col_w;
    }
    (widths, total)
}

/// Computes dynamic per-column widths and total natural table width from headers and all row cells.
///
/// # Arguments
///
/// - `&[String]` - Column header labels.
/// - `&[Vec<String>]` - Table row matrix.
/// - `f32` - Header font size in logical pixels.
/// - `f32` - Body cell font size in logical pixels.
///
/// # Returns
///
/// - `(Vec<f32>, f32)` - Per-column pixel widths and their sum.
#[must_use]
pub(crate) fn compute_table_column_widths(
    headers: &[String],
    rows: &[Vec<String>],
    header_font: f32,
    body_font: f32,
) -> (Vec<f32>, f32) {
    compute_table_column_widths_bounded(
        headers,
        rows,
        (header_font, body_font),
        (
            TABLE_CELL_H_PAD_ALLOWANCE,
            TABLE_COL_MIN_WIDTH,
            TABLE_COL_MAX_WIDTH,
        ),
    )
}
