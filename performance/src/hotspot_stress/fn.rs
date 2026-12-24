use super::*;

/// Computes the nearest-rank percentile from an ascending-sorted microsecond sample slice.
///
/// # Arguments
///
/// - `&[f64]` - Sorted sample slice in microseconds.
/// - `f64` - Target quantile in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f64` - Nearest-rank sample value in microseconds.
#[must_use]
fn hotspot_percentile(sorted: &[f64], quantile: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let clamped: f64 = quantile.clamp(0.0, 1.0);
    let rank: usize = ((sorted.len() as f64) * clamped).ceil() as usize;
    let idx: usize = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted[idx]
}

/// Builds a `HotspotStressEntry` from raw per-iteration durations and heap allocation counters.
///
/// # Arguments
///
/// - `&str` - Canonical benchmark identifier.
/// - `&str` - Subsystem category label.
/// - `&[f64]` - Per-iteration wall-time samples in microseconds.
/// - `AllocationSnapshot` - Cumulative heap allocation snapshot over the measured iterations.
/// - `String` - Deterministic verification checksum or quality summary.
///
/// # Returns
///
/// - `HotspotStressEntry` - Summarized latency, throughput, allocation, and verification entry.
#[must_use]
fn build_hotspot_entry(
    name: &str,
    subsystem: &str,
    samples_us: &[f64],
    alloc_snap: AllocationSnapshot,
    detail: String,
) -> HotspotStressEntry {
    let iterations: usize = samples_us.len();
    if iterations == 0 {
        return HotspotStressEntry {
            name: name.to_string(),
            subsystem: subsystem.to_string(),
            detail,
            ..HotspotStressEntry::default()
        };
    }
    let mut sorted: Vec<f64> = samples_us.to_vec();
    sorted.sort_by(f64::total_cmp);
    let p50_us: f64 = hotspot_percentile(&sorted, 0.50);
    let p95_us: f64 = hotspot_percentile(&sorted, 0.95);
    let p99_us: f64 = hotspot_percentile(&sorted, 0.99);
    let max_us: f64 = *sorted.last().unwrap_or(&0.0);
    let mut sum_us: f64 = 0.0;
    for &sample in samples_us.iter() {
        sum_us += sample;
    }
    let denom: f64 = iterations as f64;
    let mean_us: f64 = sum_us / denom;
    let effective_fps: f64 = if mean_us > 1e-6 {
        1_000_000.0 / mean_us
    } else {
        0.0
    };
    let allocs_per_op: f64 = (alloc_snap.get_alloc_count() as f64) / denom;
    let bytes_per_op: f64 = (alloc_snap.get_bytes_allocated() as f64) / denom;
    HotspotStressEntry {
        name: name.to_string(),
        subsystem: subsystem.to_string(),
        iterations,
        p50_us,
        p95_us,
        p99_us,
        max_us,
        mean_us,
        effective_fps,
        allocs_per_op,
        bytes_per_op,
        peak_live_bytes: alloc_snap.get_peak_live_bytes(),
        detail,
    }
}

/// Computes Rec.709 luminance for pixel `idx` inside an RGBA8 pixel buffer.
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed RGBA8 pixel slice.
/// - `usize` - Zero-based pixel index.
///
/// # Returns
///
/// - `f64` - Pixel luminance in `[0.0, 255.0]`.
#[must_use]
fn pixel_luma(pixels: &[u8], idx: usize) -> f64 {
    let base: usize = idx * 4;
    0.2126 * (pixels[base] as f64)
        + 0.7152 * (pixels[base + 1] as f64)
        + 0.0722 * (pixels[base + 2] as f64)
}

/// Computes normalized Sobel edge-gradient sharpness score on an RGBA8 `Framebuffer`.
///
/// # Arguments
///
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
///
/// # Returns
///
/// - `f64` - Non-negative Sobel edge sharpness score.
#[must_use]
fn compute_sobel_sharpness(fb: &Framebuffer) -> f64 {
    let width: usize = fb.get_width() as usize;
    let height: usize = fb.get_height() as usize;
    let pixels: &[u8] = fb.get_pixels();
    let too_small: bool = width < 3 || height < 3;
    if too_small || pixels.len() < width * height * 4 {
        return 0.0;
    }
    let mut grad_sum: f64 = 0.0;
    let mut active_edges: usize = 0;
    for row_y in 1..(height - 1) {
        let row_prev: usize = (row_y - 1) * width;
        let row_curr: usize = row_y * width;
        let row_next: usize = (row_y + 1) * width;
        for col_x in 1..(width - 1) {
            let tl: f64 = pixel_luma(pixels, row_prev + col_x - 1);
            let tc: f64 = pixel_luma(pixels, row_prev + col_x);
            let tr: f64 = pixel_luma(pixels, row_prev + col_x + 1);
            let ml: f64 = pixel_luma(pixels, row_curr + col_x - 1);
            let mr: f64 = pixel_luma(pixels, row_curr + col_x + 1);
            let bl: f64 = pixel_luma(pixels, row_next + col_x - 1);
            let bc: f64 = pixel_luma(pixels, row_next + col_x);
            let br: f64 = pixel_luma(pixels, row_next + col_x + 1);
            let gx: f64 = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
            let gy: f64 = -tl - 2.0 * tc - tr + bl + 2.0 * bc + br;
            let mag: f64 = (gx * gx + gy * gy).sqrt();
            if mag > 8.0 {
                grad_sum += mag;
                active_edges += 1;
            }
        }
    }
    if active_edges == 0 {
        0.0
    } else {
        grad_sum / (active_edges as f64)
    }
}

/// Computes the fraction of edge-transition pixels exhibiting smooth anti-aliased intermediate luminance steps.
///
/// # Arguments
///
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
///
/// # Returns
///
/// - `f64` - Smooth anti-aliased edge ratio in `[0.0, 1.0]`.
#[must_use]
fn compute_aa_edge_smoothness(fb: &Framebuffer) -> f64 {
    let width: usize = fb.get_width() as usize;
    let height: usize = fb.get_height() as usize;
    let pixels: &[u8] = fb.get_pixels();
    let too_small: bool = width < 3 || height < 3;
    if too_small || pixels.len() < width * height * 4 {
        return 0.0;
    }
    let mut edge_total: usize = 0;
    let mut smooth_edges: usize = 0;
    for row_y in 1..(height - 1) {
        let row_base: usize = row_y * width;
        for col_x in 1..(width - 1) {
            let center: f64 = pixel_luma(pixels, row_base + col_x);
            let left: f64 = pixel_luma(pixels, row_base + col_x - 1);
            let right: f64 = pixel_luma(pixels, row_base + col_x + 1);
            let diff: f64 = (right - left).abs();
            if diff > 24.0 {
                edge_total += 1;
                let lo: f64 = left.min(right);
                let hi: f64 = left.max(right);
                let margin: f64 = diff * 0.05;
                if center > lo + margin && center < hi - margin {
                    smooth_edges += 1;
                }
            }
        }
    }
    if edge_total == 0 {
        0.0
    } else {
        (smooth_edges as f64) / (edge_total as f64)
    }
}

/// Computes global luminance SSIM and RGB PSNR (dB) between two identically sized RGBA8 pixel buffers.
///
/// # Arguments
///
/// - `&[u8]` - Candidate RGBA8 pixels.
/// - `&[u8]` - Reference RGBA8 pixels.
///
/// # Returns
///
/// - `(f64, f64)` - Tuple `(ssim, psnr_db)`.
#[must_use]
fn compute_buffer_ssim_psnr(candidate: &[u8], reference: &[u8]) -> (f64, f64) {
    let pixel_count: usize = candidate.len().min(reference.len()) / 4;
    if pixel_count == 0 {
        return (0.0, 0.0);
    }
    let count_f: f64 = pixel_count as f64;
    let mut sum_x: f64 = 0.0;
    let mut sum_y: f64 = 0.0;
    let mut sq_err: f64 = 0.0;
    for idx in 0..pixel_count {
        let base: usize = idx * 4;
        let dr: f64 = (candidate[base] as f64) - (reference[base] as f64);
        let dg: f64 = (candidate[base + 1] as f64) - (reference[base + 1] as f64);
        let db: f64 = (candidate[base + 2] as f64) - (reference[base + 2] as f64);
        sq_err += dr * dr + dg * dg + db * db;
        let lx: f64 = 0.2126 * (candidate[base] as f64)
            + 0.7152 * (candidate[base + 1] as f64)
            + 0.0722 * (candidate[base + 2] as f64);
        let ly: f64 = 0.2126 * (reference[base] as f64)
            + 0.7152 * (reference[base + 1] as f64)
            + 0.0722 * (reference[base + 2] as f64);
        sum_x += lx;
        sum_y += ly;
    }
    let mu_x: f64 = sum_x / count_f;
    let mu_y: f64 = sum_y / count_f;
    let mut var_x: f64 = 0.0;
    let mut var_y: f64 = 0.0;
    let mut cov_xy: f64 = 0.0;
    for idx in 0..pixel_count {
        let base: usize = idx * 4;
        let lx: f64 = 0.2126 * (candidate[base] as f64)
            + 0.7152 * (candidate[base + 1] as f64)
            + 0.0722 * (candidate[base + 2] as f64);
        let ly: f64 = 0.2126 * (reference[base] as f64)
            + 0.7152 * (reference[base + 1] as f64)
            + 0.0722 * (reference[base + 2] as f64);
        let dx: f64 = lx - mu_x;
        let dy: f64 = ly - mu_y;
        var_x += dx * dx;
        var_y += dy * dy;
        cov_xy += dx * dy;
    }
    var_x /= count_f;
    var_y /= count_f;
    cov_xy /= count_f;
    let c1: f64 = (0.01 * 255.0) * (0.01 * 255.0);
    let c2: f64 = (0.03 * 255.0) * (0.03 * 255.0);
    let num: f64 = (2.0 * mu_x * mu_y + c1) * (2.0 * cov_xy + c2);
    let den: f64 = (mu_x * mu_x + mu_y * mu_y + c1) * (var_x + var_y + c2);
    let ssim: f64 = if den > 0.0 {
        (num / den).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let mse: f64 = sq_err / (count_f * 3.0);
    let psnr_db: f64 = if mse <= 1.0e-12 {
        100.0
    } else {
        10.0 * ((255.0 * 255.0) / mse).log10()
    };
    (ssim, psnr_db)
}

/// Benchmarks incremental single-leaf dirty-subtree relayout on a 10,000-node retained scene tree.
///
/// # Arguments
///
/// - `usize` - Number of measured dirty-leaf layout passes.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, and computed/skipped counts.
#[must_use]
pub(crate) fn hotspot_layout_dirty_subtree_10k(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default().column();
    root_style
        .get_mut_layout()
        .set_width(Length::Number(1280.0));
    root_style.get_mut_layout().set_row_gap(4.0);
    tree.set_style(root, root_style);
    let mut row_style: Style = Style::default().row();
    row_style.get_mut_layout().set_width(Length::Percent(100.0));
    row_style.get_mut_layout().set_height(Length::Number(24.0));
    let mut text_style: Style = Style::default();
    text_style.get_mut_text().set_font_size(12.0);
    let mut targets: Vec<NodeId> = Vec::with_capacity(200);
    for row_idx in 0..5_000usize {
        let row_node: NodeId = tree.create_view(row_style);
        tree.append_child(root, row_node);
        let label: NodeId = tree.create_text(format!("{HOTSPOT_ROW_PREFIX} {row_idx}"), text_style);
        tree.append_child(row_node, label);
        if row_idx % 25 == 0 {
            targets.push(label);
        }
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(1280.0, 800.0);
    let init_stats: LayoutStats = engine.compute(&mut tree, viewport);
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut total_computed: usize = 0;
    let mut total_skipped: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let target: NodeId = targets[step % targets.len()];
        let next_w: f32 = if step % 2 == 0 { 160.0 } else { 220.0 };
        let start: Instant = Instant::now();
        let _: bool = tree.mutate_style(target, |style: &mut Style| {
            let _: &mut LayoutStyle = style.get_mut_layout().set_width(Length::Number(next_w));
        });
        let stats: LayoutStats = engine.compute(&mut tree, viewport);
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        total_computed += stats.get_nodes_computed();
        total_skipped += stats.get_subtrees_skipped();
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_LAYOUT_DIRTY_10K,
        HOTSPOT_SUBSYSTEM_LAYOUT,
        &samples_us,
        alloc_snap,
        format!(
            "total_nodes={} avg_computed={} avg_skipped={}",
            init_stats.get_nodes_computed(),
            total_computed / count,
            total_skipped / count
        ),
    )
}

/// Benchmarks a deeply nested 20-level branching flex tree with `FlexGrow`, percentages, and wrapping text under width reflow.
///
/// # Arguments
///
/// - `usize` - Number of measured deep-flex layout reflow passes.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, and node computation telemetry.
#[must_use]
pub(crate) fn hotspot_layout_deep_flex_tree(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default().column();
    root_style
        .get_mut_layout()
        .set_width(Length::Number(1200.0));
    root_style
        .get_mut_layout()
        .set_height(Length::Number(900.0));
    tree.set_style(root, root_style);
    let mut branch_row: Style = Style::default().row();
    branch_row.get_mut_layout().set_flex_grow(1.0);
    branch_row.get_mut_layout().set_flex_shrink(1.0);
    branch_row
        .get_mut_layout()
        .set_width(Length::Percent(100.0));
    branch_row.get_mut_layout().set_padding(Edges::all(2.0));
    let mut branch_col: Style = Style::default().column();
    branch_col.get_mut_layout().set_flex_grow(1.0);
    branch_col.get_mut_layout().set_flex_shrink(1.0);
    branch_col
        .get_mut_layout()
        .set_width(Length::Percent(100.0));
    branch_col.get_mut_layout().set_padding(Edges::all(2.0));
    let mut side_style: Style = Style::default();
    side_style.get_mut_layout().set_width(Length::Number(80.0));
    side_style.get_mut_layout().set_height(Length::Number(24.0));
    let mut leaf_style: Style = Style::default();
    leaf_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0));
    leaf_style.get_mut_text().set_font_size(12.0);
    leaf_style.get_mut_text().set_overflow(TextOverflow::Wrap);
    let mut spine: NodeId = root;
    for depth in 0..20usize {
        let next_style: Style = if depth % 2 == 0 {
            branch_row
        } else {
            branch_col
        };
        let next_box: NodeId = tree.create_view(next_style);
        let sibling: NodeId = tree.create_view(side_style);
        let sibling_txt: NodeId =
            tree.create_text(format!("{HOTSPOT_ROW_PREFIX} d{depth}"), leaf_style);
        tree.append_child(sibling, sibling_txt);
        tree.append_child(spine, sibling);
        tree.append_child(spine, next_box);
        spine = next_box;
    }
    let deep_leaf: NodeId = tree.create_text(HOTSPOT_CARD_BODY.to_string(), leaf_style);
    tree.append_child(spine, deep_leaf);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(1200.0, 900.0));
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut total_computed: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let width: f32 = if step % 2 == 0 { 1120.0 } else { 1200.0 };
        let start: Instant = Instant::now();
        let _: bool = tree.mutate_style(root, |style: &mut Style| {
            let _: &mut LayoutStyle = style.get_mut_layout().set_width(Length::Number(width));
        });
        let stats: LayoutStats = engine.compute(&mut tree, Size::new(width, 900.0));
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        total_computed += stats.get_nodes_computed();
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_LAYOUT_DEEP_FLEX,
        HOTSPOT_SUBSYSTEM_LAYOUT,
        &samples_us,
        alloc_snap,
        format!("depth=20 avg_computed={}", total_computed / count),
    )
}

/// Benchmarks 10,000-node responsive reflow comparing `LayoutEngine::compute_parallel` and `sync_layout_soa` against `compute_serial`.
///
/// # Arguments
///
/// - `usize` - Number of measured width-oscillation reflow iterations.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured parallel SoA latency, serial comparison, and allocations.
#[must_use]
pub(crate) fn hotspot_layout_parallel_soa_10k(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default().column();
    root_style
        .get_mut_layout()
        .set_width(Length::Number(1280.0));
    root_style.get_mut_layout().set_row_gap(4.0);
    tree.set_style(root, root_style);
    let mut card_style: Style = Style::default().column();
    card_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0));
    card_style.get_mut_layout().set_padding(Edges::all(6.0));
    let mut body_style: Style = Style::default();
    body_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0));
    body_style.get_mut_text().set_font_size(12.0);
    body_style.get_mut_text().set_overflow(TextOverflow::Wrap);
    for idx in 0..3_333usize {
        let card: NodeId = tree.create_view(card_style);
        tree.append_child(root, card);
        let title: NodeId = tree.create_text(format!("{HOTSPOT_CARD_TITLE} #{idx}"), body_style);
        let body: NodeId = tree.create_text(HOTSPOT_MIXED_PARA_1.to_string(), body_style);
        tree.append_child(card, title);
        tree.append_child(card, body);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute_serial(&mut tree, Size::new(1280.0, 900.0));
    let serial_start: Instant = Instant::now();
    let _: bool = tree.mutate_style(root, |style: &mut Style| {
        let _: &mut LayoutStyle = style.get_mut_layout().set_width(Length::Number(1024.0));
    });
    let serial_stats: LayoutStats = engine.compute_serial(&mut tree, Size::new(1024.0, 900.0));
    let serial_us: f64 = serial_start.elapsed().as_secs_f64() * 1_000_000.0;
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut last_soa_len: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let next_w: f32 = if step % 2 == 0 { 1280.0 } else { 1024.0 };
        let start: Instant = Instant::now();
        let _: bool = tree.mutate_style(root, |style: &mut Style| {
            let _: &mut LayoutStyle = style.get_mut_layout().set_width(Length::Number(next_w));
        });
        let _: LayoutStats = engine.compute_parallel(&mut tree, Size::new(next_w, 900.0));
        let soa: &SceneLayoutSoa = engine.sync_layout_soa(&tree);
        last_soa_len = soa.get_node_ids().len();
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_LAYOUT_PARALLEL_SOA_10K,
        HOTSPOT_SUBSYSTEM_LAYOUT,
        &samples_us,
        alloc_snap,
        format!(
            "nodes={} soa_len={} serial_ref_us={serial_us:.1}",
            serial_stats.get_nodes_computed(),
            last_soa_len
        ),
    )
}

/// Benchmarks repeated mixed ASCII+CJK paragraph wrapping and measurement throughput across responsive widths.
///
/// # Arguments
///
/// - `usize` - Number of 500-paragraph burst iterations to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, and deterministic width checksum.
#[must_use]
pub(crate) fn hotspot_layout_text_measure_cache(iterations: usize) -> HotspotStressEntry {
    let count: usize = iterations.max(1);
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let mut style: TextStyle = TextStyle::default();
    style.set_font_size(13.0).set_overflow(TextOverflow::Wrap);
    let widths: [f32; 4] = [240.0, 320.0, 480.0, 640.0];
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut checksum: f64 = 0.0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let start: Instant = Instant::now();
        for item_idx in 0..500usize {
            let text: &str = if (item_idx + step) % 2 == 0 {
                HOTSPOT_MIXED_PARA_1
            } else {
                HOTSPOT_MIXED_PARA_2
            };
            let max_w: f32 = widths[item_idx % widths.len()];
            let sz: Size = measurer.measure_size(text, style, Some(max_w));
            checksum += (sz.get_width() as f64) + (sz.get_height() as f64);
        }
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_LAYOUT_TEXT_MEASURE_CACHE,
        HOTSPOT_SUBSYSTEM_LAYOUT,
        &samples_us,
        alloc_snap,
        format!("paragraphs_per_iter=500 checksum={checksum:.0}"),
    )
}

/// Benchmarks hit-testing at the top of a 10,000-row `ScrollView` (exposing O(N) reverse linear child scanning).
///
/// # Arguments
///
/// - `usize` - Number of top-of-viewport hit-test queries to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, visited-node count, and hit count.
#[must_use]
pub(crate) fn hotspot_scene_hittest_10k_scroll_top(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut scroll_style: Style = Style::default().column();
    scroll_style
        .get_mut_layout()
        .set_width(Length::Number(800.0));
    scroll_style
        .get_mut_layout()
        .set_height(Length::Number(600.0));
    scroll_style.get_mut_layout().set_overflow(Overflow::Scroll);
    let scroll_id: NodeId = tree.create_scroll_view(scroll_style);
    tree.append_child(root, scroll_id);
    let mut row_style: Style = Style::default().row();
    row_style.get_mut_layout().set_width(Length::Percent(100.0));
    row_style.get_mut_layout().set_height(Length::Number(28.0));
    let mut text_style: Style = Style::default();
    text_style.get_mut_text().set_font_size(12.0);
    for idx in 0..10_000usize {
        let row_node: NodeId = tree.create_view(row_style);
        let label: NodeId = tree.create_text(format!("{HOTSPOT_ROW_PREFIX} #{idx}"), text_style);
        tree.append_child(row_node, label);
        tree.append_child(scroll_id, row_node);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(800.0, 600.0));
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut hits: usize = 0;
    let mut total_visited: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let query_y: f32 = 14.0 + ((step % 16) as f32) * 28.0;
        let query_pt: Point = Point::new(120.0, query_y);
        let start: Instant = Instant::now();
        let (hit_opt, visited): (Option<NodeId>, usize) =
            engine.hit_test_with_visited(&tree, query_pt);
        let raw_hit: Option<NodeId> = LayoutEngine::hit_test_tree(&tree, query_pt);
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        total_visited += visited;
        if hit_opt.is_some() && raw_hit.is_some() {
            hits += 1;
        }
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_SCENE_HITTEST_10K_TOP,
        HOTSPOT_SUBSYSTEM_SCENE,
        &samples_us,
        alloc_snap,
        format!(
            "rows=10000 hits={hits}/{count} avg_visited_engine={}",
            total_visited / count
        ),
    )
}

/// Benchmarks end-to-end `App::dispatch_window_event(PointerMove)` hover routing across 5,000 interactive rows.
///
/// # Arguments
///
/// - `usize` - Number of pointer-move events to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured pointer routing latency, allocations, and hover transitions.
#[must_use]
pub(crate) fn hotspot_scene_pointer_move_5k(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::hardware());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    run_headless_bench_app(
        cfg,
        build_hotspot_entry(
            HOTSPOT_SCENE_POINTER_ROUTE_5K,
            HOTSPOT_SUBSYSTEM_SCENE,
            &[],
            AllocationSnapshot::default(),
            HOTSPOT_INIT_FAILED.to_string(),
        ),
        move |mut app: App| {
            let _: NodeId = app.mount(|| {
                let scroll_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(28.0))
                    Interact::Cursor(CursorIcon::Pointer)
                };
                view! {
                    scroll {
                        style: scroll_style
                        for idx in 0..5_000usize {
                            row {
                                style: row_style
                                text {
                                    { format!("{HOTSPOT_ROW_PREFIX} #{idx}") }
                                }
                            }
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let mut samples_us: Vec<f64> = Vec::with_capacity(count);
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            for step in 0..count {
                let pos_y: f32 = 14.0 + ((step % 18) as f32) * 28.0;
                let start: Instant = Instant::now();
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(200.0, pos_y),
                ));
                samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
            }
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            build_hotspot_entry(
                HOTSPOT_SCENE_POINTER_ROUTE_5K,
                HOTSPOT_SUBSYSTEM_SCENE,
                &samples_us,
                alloc_snap,
                format!("rows=5000 moves={count}"),
            )
        },
    )
}

/// Benchmarks wheel scroll dispatch and composite-only frame stepping on a 10,000-row `ScrollView`.
///
/// # Arguments
///
/// - `usize` - Number of scroll-wheel + frame-step iterations to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured scroll dispatch latency, allocations, and final scroll offset.
#[must_use]
pub(crate) fn hotspot_scene_scroll_dispatch_10k(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::hardware());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    run_headless_bench_app(
        cfg,
        build_hotspot_entry(
            HOTSPOT_SCENE_SCROLL_DISPATCH_10K,
            HOTSPOT_SUBSYSTEM_SCENE,
            &[],
            AllocationSnapshot::default(),
            HOTSPOT_INIT_FAILED.to_string(),
        ),
        move |mut app: App| {
            let mut scroll_id: NodeId = NodeId::default();
            let _: NodeId = app.mount(|| {
                let scroll_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(28.0))
                };
                view! {
                    scroll {
                        node_ref: scroll_id
                        style: scroll_style
                        for idx in 0..10_000usize {
                            row {
                                style: row_style
                                text {
                                    { format!("{HOTSPOT_ROW_PREFIX} #{idx}") }
                                }
                            }
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(200.0, 200.0),
            ));
            let mut samples_us: Vec<f64> = Vec::with_capacity(count);
            let mut layout_nodes: usize = 0;
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            for _ in 0..count {
                let start: Instant = Instant::now();
                app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 48.0)));
                layout_nodes += app
                    .step_frame()
                    .map_or(0, |stats: FrameStats| stats.get_layout_nodes());
                samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
            }
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let final_y: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id).map_or(0.0, |node: &SceneNode| {
                        node.get_layout_box().get_scroll_offset().get_y()
                    })
                },
                0.0,
            );
            build_hotspot_entry(
                HOTSPOT_SCENE_SCROLL_DISPATCH_10K,
                HOTSPOT_SUBSYSTEM_SCENE,
                &samples_us,
                alloc_snap,
                format!("rows=10000 final_scroll_y={final_y:.1} layout_nodes={layout_nodes}"),
            )
        },
    )
}

/// Benchmarks scene dirty-flag propagation (`mark_dirty` / `mutate_style`) across a 10,000-node tree.
///
/// # Arguments
///
/// - `usize` - Number of 100-mutation burst iterations to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured dirty-flag propagation latency, allocations, and final revision.
#[must_use]
pub(crate) fn hotspot_scene_dirty_propagation_10k(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let view_style: Style = Style::default().column();
    let mut leaves: Vec<NodeId> = Vec::with_capacity(10_000);
    for grp in 0..100usize {
        let parent: NodeId = tree.create_view(view_style);
        tree.append_child(root, parent);
        let sub: NodeId = tree.create_view(view_style);
        tree.append_child(parent, sub);
        for _ in 0..100usize {
            let leaf: NodeId = tree.create_view(view_style);
            tree.append_child(sub, leaf);
            leaves.push(leaf);
        }
        let _: usize = grp;
    }
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let start: Instant = Instant::now();
        for offset in 0..100usize {
            let idx: usize = (step * 100 + offset) % leaves.len();
            let leaf: NodeId = leaves[idx];
            tree.mark_dirty(leaf, DIRTY_PAINT);
            let _: bool = tree.mutate_style(leaf, |style: &mut Style| {
                let next_op: f32 = if (step + offset) % 2 == 0 { 0.9 } else { 1.0 };
                let _: &mut PaintStyle = style.get_mut_paint().set_opacity(next_op);
            });
        }
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_SCENE_DIRTY_PROP_10K,
        HOTSPOT_SUBSYSTEM_SCENE,
        &samples_us,
        alloc_snap,
        format!(
            "leaves={} muts_per_iter=100 final_rev={}",
            leaves.len(),
            tree.get_revision()
        ),
    )
}

/// Benchmarks `PaintPass::build_retained` display-list compilation on a 10,000-row `ScrollView` with only ~22 rows visible.
///
/// # Arguments
///
/// - `usize` - Number of display-list build passes under incremental scroll offsets to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured paint-pass latency, allocations, and emitted command count.
#[must_use]
pub(crate) fn hotspot_render_display_list_10k_scroll(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut scroll_style: Style = Style::default().column();
    scroll_style
        .get_mut_layout()
        .set_width(Length::Number(800.0));
    scroll_style
        .get_mut_layout()
        .set_height(Length::Number(600.0));
    scroll_style.get_mut_layout().set_overflow(Overflow::Scroll);
    let scroll_id: NodeId = tree.create_scroll_view(scroll_style);
    tree.append_child(root, scroll_id);
    let mut row_style: Style = Style::default().row();
    row_style.get_mut_layout().set_width(Length::Percent(100.0));
    row_style.get_mut_layout().set_height(Length::Number(28.0));
    row_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(28, 34, 48)));
    let mut text_style: Style = Style::default();
    text_style.get_mut_text().set_font_size(12.0);
    for idx in 0..10_000usize {
        let row_node: NodeId = tree.create_view(row_style);
        let label: NodeId = tree.create_text(format!("{HOTSPOT_ROW_PREFIX} #{idx}"), text_style);
        tree.append_child(row_node, label);
        tree.append_child(scroll_id, row_node);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(800.0, 600.0);
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    let mut display_list: DisplayList = DisplayList::default();
    let mut frag_cache: PaintFragmentCache = PaintFragmentCache::default();
    PaintPass::build_retained(
        &tree,
        viewport,
        2.0,
        Color::rgb(12, 16, 24),
        true,
        &mut display_list,
        &mut frag_cache,
    );
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut last_cmds: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 1..=count {
        let scroll_y: f32 = ((step as f32) * 32.0) % 240_000.0;
        let start: Instant = Instant::now();
        tree.set_scroll_offset(scroll_id, Point::new(0.0, scroll_y));
        PaintPass::build_retained(
            &tree,
            viewport,
            2.0,
            Color::rgb(12, 16, 24),
            false,
            &mut display_list,
            &mut frag_cache,
        );
        last_cmds = display_list.len();
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_RENDER_DL_10K_SCROLL,
        HOTSPOT_SUBSYSTEM_RENDER,
        &samples_us,
        alloc_snap,
        format!("rows=10000 visible_cmds={last_cmds}"),
    )
}

/// Benchmarks `SoftwareRenderer` at `1920x1080` with multi-rect `DamageRegion` updates against a full redraw reference.
///
/// # Arguments
///
/// - `usize` - Number of multi-rect dirty-damage software frames to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, pixels shaded, and full-redraw comparison.
#[must_use]
pub(crate) fn hotspot_render_software_1080p_multi_rect(iterations: usize) -> HotspotStressEntry {
    let count: usize = iterations.max(1);
    let viewport: Size = Size::new(1920.0, 1080.0);
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(viewport, 1.0);
    display_list.push(DrawCommand::Clear(Color::rgb(14, 18, 28)));
    let mut text_style: TextStyle = TextStyle::default();
    text_style
        .set_font_size(14.0)
        .set_color(Color::rgb(235, 240, 250));
    for row in 0..10usize {
        for col in 0..12usize {
            let x: f32 = 16.0 + (col as f32) * 158.0;
            let y: f32 = 16.0 + (row as f32) * 105.0;
            let rect: Rect = Rect::new(x, y, 146.0, 92.0);
            display_list.push(DrawCommand::FillRoundedRect {
                rect,
                color: Color::rgb(28 + ((row * 7) as u8), 36 + ((col * 5) as u8), 54),
                radius: CornerRadius::all(10.0),
                border: Border::new(1.0, Color::rgb(72, 86, 114)),
            });
            display_list.push(DrawCommand::TextRun {
                rect: Rect::new(x + 10.0, y + 12.0, 126.0, 24.0),
                text: format!("{HOTSPOT_CARD_TITLE} {row}:{col}"),
                style: text_style,
            });
        }
    }
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(1920, 1080, RenderConfig::software());
    let full_start: Instant = Instant::now();
    let (_, full_pixels): (usize, usize) = renderer.render(&display_list, DamageRegion::full());
    let full_us: f64 = full_start.elapsed().as_secs_f64() * 1_000_000.0;
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut last_shaded: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let mut damage: DamageRegion = DamageRegion::default();
        for slot in 0..4usize {
            let idx: usize = (step + slot * 17) % 120;
            let row: usize = idx / 12;
            let col: usize = idx % 12;
            let x: f32 = 16.0 + (col as f32) * 158.0;
            let y: f32 = 16.0 + (row as f32) * 105.0;
            damage.add_rect(Rect::new(x, y, 146.0, 92.0));
        }
        let start: Instant = Instant::now();
        let (_, shaded): (usize, usize) = renderer.render(&display_list, damage);
        last_shaded = shaded;
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_RENDER_SW_1080P_MULTI_RECT,
        HOTSPOT_SUBSYSTEM_RENDER,
        &samples_us,
        alloc_snap,
        format!(
            "cards=120 rects=4 shaded={last_shaded} full_ref_us={full_us:.1} full_pixels={full_pixels}"
        ),
    )
}

/// Benchmarks `HardwareRenderer` batching, offscreen culling, and per-glyph text lowering over 5,000 primitives.
///
/// # Arguments
///
/// - `usize` - Number of hardware frame batching submissions to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, culled count, and uploaded instances.
#[must_use]
pub(crate) fn hotspot_render_hardware_5k_cull_text(iterations: usize) -> HotspotStressEntry {
    let count: usize = iterations.max(1);
    let viewport: Size = Size::new(1280.0, 720.0);
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(viewport, 2.0);
    display_list.push(DrawCommand::Clear(Color::rgb(12, 16, 26)));
    let mut text_style: TextStyle = TextStyle::default();
    text_style
        .set_font_size(13.0)
        .set_color(Color::rgb(240, 244, 255));
    for idx in 0..2_500usize {
        let y: f32 = if idx < 250 {
            (idx as f32) * 2.8
        } else {
            1000.0 + ((idx - 250) as f32) * 30.0
        };
        let x: f32 = ((idx % 10) as f32) * 124.0;
        let rect: Rect = Rect::new(x, y, 118.0, 24.0);
        display_list.push(DrawCommand::FillRoundedRect {
            rect,
            color: Color::rgb(32, 42, 64),
            radius: CornerRadius::all(6.0),
            border: Border::new(1.0, Color::rgb(64, 82, 118)),
        });
        display_list.push(DrawCommand::TextRun {
            rect: Rect::new(x + 6.0, y + 4.0, 106.0, 18.0),
            text: format!("{HOTSPOT_ROW_PREFIX} #{idx}"),
            style: text_style,
        });
    }
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        2560,
        1440,
        RenderConfig::hardware(),
        false,
    );
    let _: Result<(usize, usize), PlatformError> = hw.render(&display_list, DamageRegion::full());
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut last_telemetry: (usize, usize, usize, usize, usize) = (0, 0, 0, 0, 0);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for _ in 0..count {
        let start: Instant = Instant::now();
        let _: Result<(usize, usize), PlatformError> =
            hw.render(&display_list, DamageRegion::full());
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
        last_telemetry = hw.last_frame_telemetry();
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_RENDER_HW_5K_CULL_TEXT,
        HOTSPOT_SUBSYSTEM_RENDER,
        &samples_us,
        alloc_snap,
        format!(
            "cmds={} batches={} merges={} culled={} uploaded={} bytes={}",
            display_list.len(),
            last_telemetry.0,
            last_telemetry.1,
            last_telemetry.2,
            last_telemetry.3,
            last_telemetry.4
        ),
    )
}

/// Benchmarks mixed ASCII+CJK glyph atlas rasterization, shelf packing, and `TextShapingKey` cache lookup across 500 glyphs.
///
/// # Arguments
///
/// - `usize` - Number of glyph-atlas + shaping iterations to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, and packed glyph count.
#[must_use]
pub(crate) fn hotspot_render_glyph_atlas_shaping_500(iterations: usize) -> HotspotStressEntry {
    let count: usize = iterations.max(1);
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    let chars: Vec<char> = HOTSPOT_GLYPH_CORPUS.chars().collect();
    let sizes: [u16; 4] = [120, 140, 160, 200];
    let mut keys: Vec<GlyphKey> = Vec::with_capacity(500);
    for &size_val in sizes.iter() {
        for &ch in chars.iter() {
            if keys.len() >= 500 {
                break;
            }
            keys.push(GlyphKey::new(ch, size_val, false));
        }
    }
    let mut warm_atlas: GlyphAtlas = GlyphAtlas::default();
    for &key in keys.iter() {
        let _: &RasterizedGlyph = warm_atlas.get_or_rasterize_with(key, &provider);
    }
    let mut text_style: TextStyle = TextStyle::default();
    text_style.set_font_size(14.0);
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut packed_count: usize = 0;
    let mut checksum: u64 = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for _ in 0..count {
        let start: Instant = Instant::now();
        for &key in keys.iter() {
            let glyph: &RasterizedGlyph = warm_atlas.get_or_rasterize_with(key, &provider);
            checksum = checksum.wrapping_add(glyph.get_advance() as u64);
        }
        let shape_key: TextShapingKey = TextShapingKey::from_text(
            HOTSPOT_MIXED_PARA_1,
            text_style,
            HOTSPOT_LOCALE_ZH,
            false,
            1,
        );
        checksum = checksum.wrapping_add(shape_key.fast_hash());
        let packed: PackedGlyphAtlas = warm_atlas.pack_rgba_atlas();
        packed_count = packed.get_regions().len();
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_RENDER_GLYPH_SHAPING_500,
        HOTSPOT_SUBSYSTEM_RENDER,
        &samples_us,
        alloc_snap,
        format!(
            "keys={} packed_regions={packed_count} hit_rate={:.3} checksum={checksum}",
            keys.len(),
            warm_atlas.hit_rate()
        ),
    )
}

/// Benchmarks 1-to-1000 reactive `Signal` fan-out propagation across 1,000 `Memo`s and 1,000 `Effect`s.
///
/// # Arguments
///
/// - `usize` - Number of root signal writes and effect flushes to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, and total effect executions.
#[must_use]
pub(crate) fn hotspot_reactive_fanout_1000(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let root_sig: Signal<u64> = Signal::new(0);
    let fired: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let mut memos: Vec<Memo<u64>> = Vec::with_capacity(1_000);
    let mut effects: Vec<Effect> = Vec::with_capacity(1_000);
    for idx in 0..1_000u64 {
        let derived: Memo<u64> = Memo::new(move || root_sig.get().wrapping_add(idx));
        let counter: Rc<Cell<u64>> = Rc::clone(&fired);
        let eff: Effect = Effect::new(move || {
            let val: u64 = derived.get();
            counter.set(counter.get().wrapping_add(val & 1));
        });
        memos.push(derived);
        effects.push(eff);
    }
    ReactiveRuntime::flush_effects();
    let _: usize = memos.len() + effects.len();
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 1..=(count as u64) {
        let start: Instant = Instant::now();
        ReactiveRuntime::batch(|| {
            for inner in 0..16u64 {
                let _: bool = root_sig.set(step.wrapping_mul(32).wrapping_add(inner));
            }
        });
        ReactiveRuntime::flush_effects();
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_REACTIVE_FANOUT_1K,
        HOTSPOT_SUBSYSTEM_REACTIVE,
        &samples_us,
        alloc_snap,
        format!("subscribers=1000 acc={}", fired.get()),
    )
}

/// Benchmarks glitch-free propagation across a 32-level reactive diamond DAG (64 memos + 1 sink effect).
///
/// # Arguments
///
/// - `usize` - Number of root signal updates to propagate through all 32 diamond layers.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured latency distribution, allocations, and exact sink evaluation count.
#[must_use]
pub(crate) fn hotspot_reactive_deep_diamond_32(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let root_sig: Signal<u64> = Signal::new(0);
    let mut left: Memo<u64> = Memo::new(move || root_sig.get().wrapping_add(1));
    let mut right: Memo<u64> = Memo::new(move || root_sig.get().wrapping_add(2));
    for _ in 0..31usize {
        let prev_l: Memo<u64> = left;
        let prev_r: Memo<u64> = right;
        left = Memo::new(move || prev_l.get().wrapping_add(prev_r.get()));
        right = Memo::new(move || prev_l.get().wrapping_mul(3).wrapping_add(prev_r.get()));
    }
    let sink_runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let sink_val: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let runs_clone: Rc<Cell<usize>> = Rc::clone(&sink_runs);
    let val_clone: Rc<Cell<u64>> = Rc::clone(&sink_val);
    let _sink: Effect = Effect::new(move || {
        let combined: u64 = left.get().wrapping_add(right.get());
        runs_clone.set(runs_clone.get() + 1);
        val_clone.set(combined);
    });
    ReactiveRuntime::flush_effects();
    sink_runs.set(0);
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 1..=(count as u64) {
        let start: Instant = Instant::now();
        let _: bool = root_sig.set(step);
        ReactiveRuntime::flush_effects();
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    build_hotspot_entry(
        HOTSPOT_REACTIVE_DIAMOND_32,
        HOTSPOT_SUBSYSTEM_REACTIVE,
        &samples_us,
        alloc_snap,
        format!(
            "depth=32 memos=64 sink_runs={}/{count} checksum={}",
            sink_runs.get(),
            sink_val.get()
        ),
    )
}

/// Builds the canonical 9-card visual quality display list at the requested `scale` factor.
///
/// # Arguments
///
/// - `Size` - Logical viewport size.
/// - `f32` - Physical DPI scale factor.
///
/// # Returns
///
/// - `DisplayList` - Deterministic scene containing rounded cards, shadows, borders, and wrapped text.
#[must_use]
fn build_visual_quality_scene_dl(viewport: Size, scale: f32) -> DisplayList {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(viewport, scale);
    dl.push(DrawCommand::Clear(Color::rgb(15, 20, 32)));
    let mut heading: TextStyle = TextStyle::default();
    heading
        .set_font_size(18.0)
        .set_weight(FontWeight::SemiBold)
        .set_color(Color::rgb(244, 247, 255));
    let mut body: TextStyle = TextStyle::default();
    body.set_font_size(13.0)
        .set_color(Color::rgb(198, 208, 226))
        .set_overflow(TextOverflow::Wrap);
    for row in 0..3usize {
        for col in 0..3usize {
            let x: f32 = 24.0 + (col as f32) * 256.0;
            let y: f32 = 24.0 + (row as f32) * 184.0;
            let rect: Rect = Rect::new(x, y, 240.0, 168.0);
            dl.push(DrawCommand::BoxShadow {
                rect,
                radius: CornerRadius::all(14.0),
                shadow: Shadow::new(0.0, 6.0, 14.0, 0.0, Color::rgba(0, 0, 0, 92)),
            });
            dl.push(DrawCommand::FillRoundedRect {
                rect,
                color: Color::rgb(28, 36, 52),
                radius: CornerRadius::all(14.0),
                border: Border::new(1.0, Color::rgb(82, 98, 128)),
            });
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(x + 16.0, y + 14.0, 208.0, 26.0),
                text: format!("{HOTSPOT_CARD_TITLE} {row}-{col}"),
                style: heading,
            });
            dl.push(DrawCommand::TextRun {
                rect: Rect::new(x + 16.0, y + 48.0, 208.0, 96.0),
                text: HOTSPOT_CARD_BODY.to_string(),
                style: body,
            });
        }
    }
    dl
}

/// Evaluates canonical HiDPI 1x vs 2x visual quality (Sobel sharpness, AA edge smoothness, partial-vs-full SSIM/PSNR, and memory).
///
/// # Arguments
///
/// - `usize` - Number of rendered quality-check frames to measure.
///
/// # Returns
///
/// - `(HotspotStressEntry, VisualQualityMetrics)` - Timing/allocation entry paired with computed framebuffer quality metrics.
#[must_use]
pub(crate) fn hotspot_visual_hidpi_quality(
    iterations: usize,
) -> (HotspotStressEntry, VisualQualityMetrics) {
    let count: usize = iterations.max(1);
    let viewport: Size = Size::new(800.0, 600.0);
    let dl_1x: DisplayList = build_visual_quality_scene_dl(viewport, 1.0);
    let dl_2x: DisplayList = build_visual_quality_scene_dl(viewport, 2.0);
    let mut sw_1x: SoftwareRenderer =
        SoftwareRenderer::with_config(800, 600, RenderConfig::software());
    let (_, _): (usize, usize) = sw_1x.render(&dl_1x, DamageRegion::full());
    let sharpness_1x: f64 = compute_sobel_sharpness(sw_1x.get_framebuffer());
    let mut sw_2x_ref: SoftwareRenderer =
        SoftwareRenderer::with_config(1600, 1200, RenderConfig::software());
    let (_, _): (usize, usize) = sw_2x_ref.render(&dl_2x, DamageRegion::full());
    let ref_pixels: Vec<u8> = sw_2x_ref.get_framebuffer().get_pixels().to_vec();
    let mut sw_2x_cand: SoftwareRenderer =
        SoftwareRenderer::with_config(1600, 1200, RenderConfig::software());
    let (_, _): (usize, usize) = sw_2x_cand.render(&dl_2x, DamageRegion::full());
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for _ in 0..count {
        let mut partial: DamageRegion = DamageRegion::default();
        partial.add_rect(Rect::new(48.0, 48.0, 480.0, 336.0));
        let start: Instant = Instant::now();
        let (_, _): (usize, usize) = sw_2x_cand.render(&dl_2x, partial);
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let cand_fb: &Framebuffer = sw_2x_cand.get_framebuffer();
    let sharpness_2x: f64 = compute_sobel_sharpness(cand_fb);
    let aa_edge_smoothness: f64 = compute_aa_edge_smoothness(cand_fb);
    let (ssim, psnr_db): (f64, f64) = compute_buffer_ssim_psnr(cand_fb.get_pixels(), &ref_pixels);
    let fb_bytes_2x: usize = cand_fb.get_pixels().len();
    let metrics: VisualQualityMetrics = VisualQualityMetrics::new(
        sharpness_1x,
        sharpness_2x,
        aa_edge_smoothness,
        ssim,
        psnr_db,
        fb_bytes_2x,
    );
    let entry: HotspotStressEntry = build_hotspot_entry(
        HOTSPOT_VISUAL_HIDPI_QUALITY,
        HOTSPOT_SUBSYSTEM_VISUAL,
        &samples_us,
        alloc_snap,
        format!(
            "sharp1x={sharpness_1x:.2} sharp2x={sharpness_2x:.2} aa_smooth={aa_edge_smoothness:.3} ssim={ssim:.4} psnr={psnr_db:.2}dB fb2x={}KiB",
            fb_bytes_2x / 1024
        ),
    );
    (entry, metrics)
}

/// Benchmarks steady-state per-frame dispatch overhead across Software, Hardware, and Terminal backends on the same 40-row UI scene.
///
/// # Arguments
///
/// - `usize` - Number of steady-state frames per backend to measure.
///
/// # Returns
///
/// - `HotspotStressEntry` - Measured combined latency distribution and per-backend microsecond breakdown.
#[must_use]
pub(crate) fn hotspot_visual_backend_dispatch_overhead(iterations: usize) -> HotspotStressEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default().column();
    root_style
        .get_mut_layout()
        .set_width(Length::Number(1024.0));
    root_style
        .get_mut_layout()
        .set_height(Length::Number(640.0));
    root_style.get_mut_layout().set_row_gap(4.0);
    tree.set_style(root, root_style);
    let mut row_style: Style = Style::default().row();
    row_style.get_mut_layout().set_width(Length::Percent(100.0));
    row_style.get_mut_layout().set_height(Length::Number(28.0));
    row_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(26, 32, 46)));
    let mut text_style: Style = Style::default();
    text_style.get_mut_text().set_font_size(12.0);
    let mut mut_target: NodeId = root;
    for idx in 0..40usize {
        let row_node: NodeId = tree.create_view(row_style);
        let label: NodeId = tree.create_text(format!("{HOTSPOT_TUI_PREFIX} #{idx}"), text_style);
        tree.append_child(row_node, label);
        tree.append_child(root, row_node);
        if idx == 0 {
            mut_target = label;
        }
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(1024.0, 640.0);
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    let mut dl: DisplayList = DisplayList::default();
    PaintPass::build(&tree, viewport, 1.0, Color::rgb(12, 16, 24), &mut dl);
    let mut sw: SoftwareRenderer =
        SoftwareRenderer::with_config(1024, 640, RenderConfig::software());
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Metal,
        1024,
        640,
        RenderConfig::hardware(),
        false,
    );
    let mut tui: TerminalRenderer = TerminalRenderer::with_sync_output(false);
    let (_, _): (usize, usize) = sw.render(&dl, DamageRegion::full());
    let _: Result<(usize, usize), PlatformError> = hw.render(&dl, DamageRegion::full());
    let (_, _): (String, TerminalDiffStats) =
        tui.render_tree(&tree, 120, 40, TerminalRenderMode::InteractiveTui);
    let mut sw_total_us: f64 = 0.0;
    let mut hw_total_us: f64 = 0.0;
    let mut tui_total_us: f64 = 0.0;
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let sw_t0: Instant = Instant::now();
        let (_, _): (usize, usize) = sw.render(&dl, DamageRegion::full());
        let sw_us: f64 = sw_t0.elapsed().as_secs_f64() * 1_000_000.0;
        let hw_t0: Instant = Instant::now();
        let _: Result<(usize, usize), PlatformError> = hw.render(&dl, DamageRegion::full());
        let hw_us: f64 = hw_t0.elapsed().as_secs_f64() * 1_000_000.0;
        tree.set_text(mut_target, format!("{HOTSPOT_TUI_PREFIX} #{step}"));
        let tui_t0: Instant = Instant::now();
        let (_, _): (String, TerminalDiffStats) =
            tui.render_tree(&tree, 120, 40, TerminalRenderMode::InteractiveTui);
        let tui_us: f64 = tui_t0.elapsed().as_secs_f64() * 1_000_000.0;
        sw_total_us += sw_us;
        hw_total_us += hw_us;
        tui_total_us += tui_us;
        samples_us.push(sw_us + hw_us + tui_us);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let denom: f64 = count as f64;
    build_hotspot_entry(
        HOTSPOT_VISUAL_BACKEND_OVERHEAD,
        HOTSPOT_SUBSYSTEM_VISUAL,
        &samples_us,
        alloc_snap,
        format!(
            "sw_mean={:.1}us hw_mean={:.1}us tui_mean={:.1}us",
            sw_total_us / denom,
            hw_total_us / denom,
            tui_total_us / denom
        ),
    )
}

/// Computes horizontal-seam luminance discontinuity, tilted-horizon stair-step jaggedness, and near-field sharpness on an RGBA8 water frame.
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed RGBA8 pixel buffer.
/// - `usize` - Frame width in pixels.
/// - `usize` - Frame height in pixels.
/// - `usize` - Center horizon row index.
///
/// # Returns
///
/// - `(f64, f64, f64)` - Tuple `(seam_max_jump, seam_mean_jump, near_sharpness)`.
#[must_use]
fn analyze_level_water_horizon(
    pixels: &[u8],
    width: usize,
    height: usize,
    horizon_y: usize,
) -> (f64, f64, f64) {
    let band_y0: usize = horizon_y.saturating_sub(4).max(1);
    let band_y1: usize = (horizon_y + 4).min(height.saturating_sub(2));
    let mut max_jump: f64 = 0.0;
    let mut sum_col_max: f64 = 0.0;
    let mut col_count: usize = 0;
    for col_x in 4..width.saturating_sub(4) {
        let mut col_max: f64 = 0.0;
        for row_y in band_y0..band_y1 {
            let l0: f64 = pixel_luma(pixels, row_y * width + col_x);
            let l1: f64 = pixel_luma(pixels, (row_y + 1) * width + col_x);
            let jump: f64 = (l1 - l0).abs();
            if jump > col_max {
                col_max = jump;
            }
        }
        if col_max > max_jump {
            max_jump = col_max;
        }
        sum_col_max += col_max;
        col_count += 1;
    }
    let mean_jump: f64 = if col_count > 0 {
        sum_col_max / (col_count as f64)
    } else {
        0.0
    };
    let near_y0: usize = (horizon_y + 48).min(height.saturating_sub(2));
    let near_y1: usize = height.saturating_sub(2);
    let mut grad_sum: f64 = 0.0;
    let mut active_edges: usize = 0;
    for row_y in near_y0..near_y1 {
        let rp: usize = (row_y - 1) * width;
        let rc: usize = row_y * width;
        let rn: usize = (row_y + 1) * width;
        for col_x in 1..width.saturating_sub(1) {
            let tl: f64 = pixel_luma(pixels, rp + col_x - 1);
            let tc: f64 = pixel_luma(pixels, rp + col_x);
            let tr: f64 = pixel_luma(pixels, rp + col_x + 1);
            let ml: f64 = pixel_luma(pixels, rc + col_x - 1);
            let mr: f64 = pixel_luma(pixels, rc + col_x + 1);
            let bl: f64 = pixel_luma(pixels, rn + col_x - 1);
            let bc: f64 = pixel_luma(pixels, rn + col_x);
            let br: f64 = pixel_luma(pixels, rn + col_x + 1);
            let gx: f64 = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
            let gy: f64 = -tl - 2.0 * tc - tr + bl + 2.0 * bc + br;
            let mag: f64 = (gx * gx + gy * gy).sqrt();
            if mag > 8.0 {
                grad_sum += mag;
                active_edges += 1;
            }
        }
    }
    let near_sharpness: f64 = if active_edges > 0 {
        grad_sum / (active_edges as f64)
    } else {
        0.0
    };
    (max_jump, mean_jump, near_sharpness)
}

/// Measures stair-step aliasing spikes and second-derivative horizontal jaggedness along a tilted (`roll != 0`) horizon edge.
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed RGBA8 pixel buffer rendered with camera roll.
/// - `usize` - Frame width in pixels.
/// - `usize` - Frame height in pixels.
/// - `usize` - Center horizon row index.
///
/// # Returns
///
/// - `(f64, usize)` - Tuple `(jaggedness_energy, unantialiased_step_spikes)`.
#[must_use]
fn analyze_tilted_water_horizon(
    pixels: &[u8],
    width: usize,
    height: usize,
    horizon_y: usize,
) -> (f64, usize) {
    let band_y0: usize = horizon_y.saturating_sub(56).max(2);
    let band_y1: usize = (horizon_y + 56).min(height.saturating_sub(3));
    let mut lap_sum: f64 = 0.0;
    let mut lap_samples: usize = 0;
    let mut step_spikes: usize = 0;
    for col_x in 2..width.saturating_sub(2) {
        let mut best_y: usize = band_y0;
        let mut best_jump: f64 = 0.0;
        for row_y in band_y0..band_y1 {
            let l_above: f64 = pixel_luma(pixels, row_y * width + col_x);
            let l_below: f64 = pixel_luma(pixels, (row_y + 1) * width + col_x);
            let jump: f64 = (l_below - l_above).abs();
            if jump > best_jump {
                best_jump = jump;
                best_y = row_y;
            }
        }
        let l_left: f64 = pixel_luma(pixels, best_y * width + col_x - 1);
        let l_mid: f64 = pixel_luma(pixels, best_y * width + col_x);
        let l_right: f64 = pixel_luma(pixels, best_y * width + col_x + 1);
        let lap_h: f64 = (l_left - 2.0 * l_mid + l_right).abs();
        lap_sum += lap_h;
        lap_samples += 1;
        if best_jump > 14.0 {
            let l_prev: f64 = pixel_luma(pixels, (best_y - 1) * width + col_x);
            let l_curr: f64 = l_mid;
            let l_next: f64 = pixel_luma(pixels, (best_y + 1) * width + col_x);
            let l_next2: f64 = pixel_luma(pixels, (best_y + 2) * width + col_x);
            let prev_step: f64 = (l_curr - l_prev).abs();
            let next_step: f64 = (l_next2 - l_next).abs();
            if prev_step < best_jump * 0.20 && next_step < best_jump * 0.20 {
                step_spikes += 1;
            }
        }
    }
    let jaggedness: f64 = if lap_samples > 0 {
        lap_sum / (lap_samples as f64)
    } else {
        0.0
    };
    (jaggedness, step_spikes)
}

/// Benchmarks 3D `/water` ocean rendering throughput, GPU pass preparation, and quantitative far-horizon edge aliasing/flicker quality.
///
/// # Arguments
///
/// - `usize` - Number of `960x540` CPU optical water frames to time.
///
/// # Returns
///
/// - `(HotspotStressEntry, Water3dHorizonMetrics)` - Timing/allocation entry paired with quantitative horizon aliasing and quality metrics.
#[must_use]
pub(crate) fn hotspot_visual_water3d_horizon(
    iterations: usize,
) -> (HotspotStressEntry, Water3dHorizonMetrics) {
    let count: usize = iterations.max(1);
    let width: u32 = 960;
    let height: u32 = 540;
    let width_u: usize = width as usize;
    let height_u: usize = height as usize;
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    for _ in 0..30usize {
        sim.step(1.0 / 60.0);
    }
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    sim.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut frame_buf: Vec<u8> = Vec::with_capacity(width_u * height_u * 4);
    let mut gpu_pass: GpuOceanScenePass = GpuOceanScenePass::default();
    let (_, _): (u32, u32) =
        renderer.render_snapshot_into_vec(&snap, width, height, &mut frame_buf);
    renderer.build_gpu_ocean_pass_into(&snap, width, height, &mut gpu_pass);
    let horizon_y: usize = ((height_u as f32) * 0.56) as usize;
    let (level_seam_max_jump, level_seam_mean_jump, near_water_sharpness): (f64, f64, f64) =
        analyze_level_water_horizon(&frame_buf, width_u, height_u, horizon_y);
    let mut tilted_snap: FluidSimSnapshot = snap.clone();
    tilted_snap.set_gravity_x(1.37).set_gravity_y(9.71);
    let mut tilted_renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut tilted_buf: Vec<u8> = Vec::with_capacity(width_u * height_u * 4);
    let (_, _): (u32, u32) =
        tilted_renderer.render_snapshot_into_vec(&tilted_snap, width, height, &mut tilted_buf);
    let (tilted_jaggedness, tilted_step_spikes): (f64, usize) =
        analyze_tilted_water_horizon(&tilted_buf, width_u, height_u, horizon_y);
    let mut prev_buf: Vec<u8> = frame_buf.clone();
    let sky_y1: usize = horizon_y.saturating_sub(4);
    let far_y0: usize = horizon_y;
    let far_y1: usize = (horizon_y + 24).min(height_u.saturating_sub(1));
    let mid_y1: usize = (horizon_y + 120).min(height_u.saturating_sub(1));
    let tile_w: usize = (width_u / WATER3D_TILE_COLS).max(1);
    let tile_h: usize = (height_u / WATER3D_TILE_ROWS).max(1);
    let tile_total: usize = WATER3D_TILE_COLS * WATER3D_TILE_ROWS;
    let mut tile_sums: Vec<f64> = vec![0.0; tile_total];
    let mut tile_counts: Vec<usize> = vec![0; tile_total];
    let mut full_sum: f64 = 0.0;
    let mut full_count: usize = 0;
    let mut full_frame_max_flicker: f64 = 0.0;
    let mut spike_count: usize = 0;
    let mut sky_sum: f64 = 0.0;
    let mut sky_count: usize = 0;
    let mut sky_max_flicker: f64 = 0.0;
    let mut peak_step_sky_flicker: f64 = 0.0;
    let mut far_sum: f64 = 0.0;
    let mut far_count: usize = 0;
    let mut far_water_max_flicker: f64 = 0.0;
    let mut mid_sum: f64 = 0.0;
    let mut mid_count: usize = 0;
    let mut mid_water_max_flicker: f64 = 0.0;
    let mut near_sum: f64 = 0.0;
    let mut near_count: usize = 0;
    let mut near_water_max_flicker: f64 = 0.0;
    let flicker_ticks: usize = count.clamp(2, 18);
    for _ in 0..flicker_ticks {
        sim.step(1.0 / 60.0);
        sim.capture_snapshot_into(&mut snap);
        let (_, _): (u32, u32) =
            renderer.render_snapshot_into_vec(&snap, width, height, &mut frame_buf);
        let mut step_sky_sum: f64 = 0.0;
        let mut step_sky_count: usize = 0;
        for row_y in 2..height_u.saturating_sub(2) {
            let ty: usize = (row_y / tile_h).min(WATER3D_TILE_ROWS - 1);
            let row_off: usize = row_y * width_u;
            for col_x in 4..width_u.saturating_sub(4) {
                let idx: usize = row_off + col_x;
                let diff: f64 = (pixel_luma(&frame_buf, idx) - pixel_luma(&prev_buf, idx)).abs();
                full_sum += diff;
                full_count += 1;
                full_frame_max_flicker = full_frame_max_flicker.max(diff);
                spike_count += usize::from(diff > WATER3D_FLICKER_SPIKE_LUMA);
                let tx: usize = (col_x / tile_w).min(WATER3D_TILE_COLS - 1);
                let tile_idx: usize = ty * WATER3D_TILE_COLS + tx;
                tile_sums[tile_idx] += diff;
                tile_counts[tile_idx] += 1;
                if row_y < sky_y1 {
                    sky_sum += diff;
                    sky_count += 1;
                    step_sky_sum += diff;
                    step_sky_count += 1;
                    sky_max_flicker = sky_max_flicker.max(diff);
                } else if row_y >= far_y0 && row_y < far_y1 {
                    far_sum += diff;
                    far_count += 1;
                    far_water_max_flicker = far_water_max_flicker.max(diff);
                } else if row_y >= far_y1 && row_y < mid_y1 {
                    mid_sum += diff;
                    mid_count += 1;
                    mid_water_max_flicker = mid_water_max_flicker.max(diff);
                } else if row_y >= mid_y1 {
                    near_sum += diff;
                    near_count += 1;
                    near_water_max_flicker = near_water_max_flicker.max(diff);
                }
            }
        }
        let step_sky_mean: f64 = step_sky_sum / (step_sky_count.max(1) as f64);
        peak_step_sky_flicker = peak_step_sky_flicker.max(step_sky_mean);
        prev_buf.copy_from_slice(&frame_buf);
    }
    let full_denom: f64 = full_count.max(1) as f64;
    let full_frame_temporal_flicker: f64 = full_sum / full_denom;
    let full_frame_spike_ratio: f64 = (spike_count as f64) / full_denom;
    let sky_temporal_flicker: f64 = sky_sum / (sky_count.max(1) as f64);
    let far_water_temporal_flicker: f64 = far_sum / (far_count.max(1) as f64);
    let mid_water_temporal_flicker: f64 = mid_sum / (mid_count.max(1) as f64);
    let near_water_temporal_flicker: f64 = near_sum / (near_count.max(1) as f64);
    let mut worst_tile_flicker: f64 = 0.0;
    let mut worst_tile_x: usize = 0;
    let mut worst_tile_y: usize = 0;
    for ty in 0..WATER3D_TILE_ROWS {
        for tx in 0..WATER3D_TILE_COLS {
            let tile_idx: usize = ty * WATER3D_TILE_COLS + tx;
            let mean_tile: f64 = tile_sums[tile_idx] / (tile_counts[tile_idx].max(1) as f64);
            if mean_tile > worst_tile_flicker {
                worst_tile_flicker = mean_tile;
                worst_tile_x = tx;
                worst_tile_y = ty;
            }
        }
    }
    let mut samples_us: Vec<f64> = Vec::with_capacity(count);
    let mut gpu_prep_sum_us: f64 = 0.0;
    let mut gpu_boat_verts: usize = 0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for _ in 0..count {
        sim.step(1.0 / 60.0);
        sim.capture_snapshot_into(&mut snap);
        let t_gpu: Instant = Instant::now();
        renderer.build_gpu_ocean_pass_into(&snap, width, height, &mut gpu_pass);
        gpu_prep_sum_us += t_gpu.elapsed().as_secs_f64() * 1_000_000.0;
        gpu_boat_verts = gpu_pass.get_boat_vertices().len();
        let start: Instant = Instant::now();
        let (_, _): (u32, u32) =
            renderer.render_snapshot_into_vec(&snap, width, height, &mut frame_buf);
        samples_us.push(start.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let gpu_pass_prep_us: f64 = gpu_prep_sum_us / (count as f64);
    let metrics: Water3dHorizonMetrics = Water3dHorizonMetrics {
        level_seam_max_jump,
        level_seam_mean_jump,
        tilted_jaggedness,
        tilted_step_spikes,
        far_water_temporal_flicker,
        far_water_max_flicker,
        full_frame_temporal_flicker,
        full_frame_max_flicker,
        full_frame_spike_ratio,
        sky_temporal_flicker,
        sky_max_flicker,
        peak_step_sky_flicker,
        mid_water_temporal_flicker,
        mid_water_max_flicker,
        near_water_temporal_flicker,
        near_water_max_flicker,
        worst_tile_flicker,
        worst_tile_x,
        worst_tile_y,
        near_water_sharpness,
        gpu_pass_prep_us,
        gpu_boat_verts,
    };
    let entry: HotspotStressEntry = build_hotspot_entry(
        HOTSPOT_VISUAL_WATER3D_HORIZON,
        HOTSPOT_SUBSYSTEM_VISUAL,
        &samples_us,
        alloc_snap,
        format!(
            "960x540 gpu_prep={gpu_pass_prep_us:.1}us seam_max={level_seam_max_jump:.2} tilt_jagg={tilted_jaggedness:.2} tilt_spikes={tilted_step_spikes} full_flk={full_frame_temporal_flicker:.3}(max={full_frame_max_flicker:.1},spk={:.2}%) sky_flk={sky_temporal_flicker:.3}(peak_step={peak_step_sky_flicker:.3},max={sky_max_flicker:.1}) far_flk={far_water_temporal_flicker:.3}(max={far_water_max_flicker:.1}) mid_flk={mid_water_temporal_flicker:.3}(max={mid_water_max_flicker:.1}) near_flk={near_water_temporal_flicker:.3}(max={near_water_max_flicker:.1}) worst_tile={worst_tile_flicker:.3}@({worst_tile_x},{worst_tile_y}) near_sharp={near_water_sharpness:.2} boat_verts={gpu_boat_verts}",
            full_frame_spike_ratio * 100.0
        ),
    );
    (entry, metrics)
}

/// Returns `true` when `name` matches optional substring `filter`.
///
/// # Arguments
///
/// - `&str` - Canonical hotspot benchmark identifier.
/// - `Option<&str>` - Optional substring filter.
///
/// # Returns
///
/// - `bool` - Whether the benchmark should run.
#[must_use]
fn matches_hotspot_filter(name: &str, filter: Option<&str>) -> bool {
    match filter {
        Some(pattern) if !pattern.is_empty() => name.contains(pattern),
        _ => true,
    }
}

/// Runs all 16 deterministic 5-subsystem hotspot stress benchmarks matching optional substring `filter`.
///
/// # Arguments
///
/// - `Option<&str>` - Optional substring filter (`None` runs all 16 scenarios).
///
/// # Returns
///
/// - `HotspotStressReport` - Completed report with latency percentiles, throughput, allocations, and quality metadata.
#[must_use]
pub(crate) fn run_filtered_hotspot_stress_suite(filter: Option<&str>) -> HotspotStressReport {
    let mut entries: Vec<HotspotStressEntry> = Vec::with_capacity(17);
    if matches_hotspot_filter(HOTSPOT_LAYOUT_DIRTY_10K, filter) {
        entries.push(hotspot_layout_dirty_subtree_10k(
            HOTSPOT_DEFAULT_ITERS_LAYOUT_10K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_LAYOUT_DEEP_FLEX, filter) {
        entries.push(hotspot_layout_deep_flex_tree(
            HOTSPOT_DEFAULT_ITERS_DEEP_FLEX,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_LAYOUT_PARALLEL_SOA_10K, filter) {
        entries.push(hotspot_layout_parallel_soa_10k(
            HOTSPOT_DEFAULT_ITERS_SOA_10K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_LAYOUT_TEXT_MEASURE_CACHE, filter) {
        entries.push(hotspot_layout_text_measure_cache(
            HOTSPOT_DEFAULT_ITERS_TEXT_CACHE,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_SCENE_HITTEST_10K_TOP, filter) {
        entries.push(hotspot_scene_hittest_10k_scroll_top(
            HOTSPOT_DEFAULT_ITERS_HITTEST_10K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_SCENE_POINTER_ROUTE_5K, filter) {
        entries.push(hotspot_scene_pointer_move_5k(
            HOTSPOT_DEFAULT_ITERS_POINTER_5K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_SCENE_SCROLL_DISPATCH_10K, filter) {
        entries.push(hotspot_scene_scroll_dispatch_10k(
            HOTSPOT_DEFAULT_ITERS_SCROLL_10K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_SCENE_DIRTY_PROP_10K, filter) {
        entries.push(hotspot_scene_dirty_propagation_10k(
            HOTSPOT_DEFAULT_ITERS_DIRTY_10K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_RENDER_DL_10K_SCROLL, filter) {
        entries.push(hotspot_render_display_list_10k_scroll(
            HOTSPOT_DEFAULT_ITERS_DL_10K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_RENDER_SW_1080P_MULTI_RECT, filter) {
        entries.push(hotspot_render_software_1080p_multi_rect(
            HOTSPOT_DEFAULT_ITERS_SW_1080P,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_RENDER_HW_5K_CULL_TEXT, filter) {
        entries.push(hotspot_render_hardware_5k_cull_text(
            HOTSPOT_DEFAULT_ITERS_HW_5K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_RENDER_GLYPH_SHAPING_500, filter) {
        entries.push(hotspot_render_glyph_atlas_shaping_500(
            HOTSPOT_DEFAULT_ITERS_GLYPH_500,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_REACTIVE_FANOUT_1K, filter) {
        entries.push(hotspot_reactive_fanout_1000(
            HOTSPOT_DEFAULT_ITERS_FANOUT_1K,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_REACTIVE_DIAMOND_32, filter) {
        entries.push(hotspot_reactive_deep_diamond_32(
            HOTSPOT_DEFAULT_ITERS_DIAMOND_32,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_VISUAL_HIDPI_QUALITY, filter) {
        let (entry, _): (HotspotStressEntry, VisualQualityMetrics) =
            hotspot_visual_hidpi_quality(HOTSPOT_DEFAULT_ITERS_VISUAL_QA);
        entries.push(entry);
    }
    if matches_hotspot_filter(HOTSPOT_VISUAL_BACKEND_OVERHEAD, filter) {
        entries.push(hotspot_visual_backend_dispatch_overhead(
            HOTSPOT_DEFAULT_ITERS_BACKEND_OVH,
        ));
    }
    if matches_hotspot_filter(HOTSPOT_VISUAL_WATER3D_HORIZON, filter) {
        let (entry, _): (HotspotStressEntry, Water3dHorizonMetrics) =
            hotspot_visual_water3d_horizon(HOTSPOT_DEFAULT_ITERS_WATER3D);
        entries.push(entry);
    }
    HotspotStressReport::new(allocation_tracking_active(), entries)
}

/// Formats a `HotspotStressReport` into an aligned human-readable terminal table.
///
/// # Arguments
///
/// - `&HotspotStressReport` - Completed hotspot stress report.
///
/// # Returns
///
/// - `String` - Aligned summary table.
#[must_use]
pub(crate) fn format_hotspot_stress_report(report: &HotspotStressReport) -> String {
    let mut out: String = String::from(HOTSPOT_REPORT_HEADER);
    for entry in report.get_entries().iter() {
        let _: fmt::Result = writeln!(
            out,
            "[{:<8}] {:<40} n={:4} p50={:9.1}us p95={:9.1}us p99={:9.1}us max={:9.1}us fps={:10.1} allocs={:6.1}/op ({:8.0}B/op) peak={:8}B  {}",
            entry.get_subsystem(),
            entry.get_name(),
            entry.get_iterations(),
            entry.get_p50_us(),
            entry.get_p95_us(),
            entry.get_p99_us(),
            entry.get_max_us(),
            entry.get_effective_fps(),
            entry.get_allocs_per_op(),
            entry.get_bytes_per_op(),
            entry.get_peak_live_bytes(),
            entry.get_detail(),
        );
    }
    out
}

/// Serializes a `HotspotStressReport` to pretty-printed JSON.
///
/// # Arguments
///
/// - `&HotspotStressReport` - Completed hotspot stress report.
///
/// # Returns
///
/// - `String` - Pretty-printed JSON payload.
#[must_use]
pub(crate) fn hotspot_stress_to_json(report: &HotspotStressReport) -> String {
    to_string_pretty(report).unwrap_or_default()
}
