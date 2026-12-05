use super::*;

/// Precomputed group slot layout for grouped and stacked bar series.
#[derive(Clone, Data, Debug, Default, New)]
pub(crate) struct BarSlotLayout {
    /// Ordered unique bar slot keys (stack key or individual series index key).
    pub(crate) slot_keys: Vec<String>,
    /// Positive stacked baseline accumulators keyed by `(slot_key, category_idx)`.
    pub(crate) pos_acc: HashMap<(String, usize), f32>,
    /// Negative stacked baseline accumulators keyed by `(slot_key, category_idx)`.
    pub(crate) neg_acc: HashMap<(String, usize), f32>,
    /// Outermost non-negative series index per `(slot_key, category_idx)` receiving top/right cap rounding.
    pub(crate) last_pos_series: HashMap<(String, usize), usize>,
    /// Outermost negative series index per `(slot_key, category_idx)` receiving bottom/left cap rounding.
    pub(crate) last_neg_series: HashMap<(String, usize), usize>,
    /// Tracks whether the background track for `(slot_key, category_idx)` has already been painted.
    pub(crate) bg_drawn: HashMap<(String, usize), bool>,
}

/// Shared rendering context passed into Cartesian series painters.
#[derive(Clone, Copy, Data, Debug, New)]
pub(crate) struct CartesianRenderContext<'a> {
    /// Active plot rectangle in logical pixels.
    #[get(type(copy))]
    pub(crate) plot_rect: Rect,
    /// Visible horizontal/vertical plot clip intersected with pinned Y-axis margins during scroll.
    #[get(type(copy))]
    pub(crate) visible_clip: Rect,
    /// Active X axis scale.
    #[get(type(copy))]
    pub(crate) x_scale: &'a EuvChartAxisScale,
    /// Active Y axis scale.
    #[get(type(copy))]
    pub(crate) y_scale: &'a EuvChartAxisScale,
    /// Active data-zoom index slice window.
    #[get(type(copy))]
    pub(crate) zoom: EuvChartZoomSlice,
    /// Shared chart frame context.
    #[get(type(copy))]
    pub(crate) frame: &'a ChartDrawFrame<'a>,
    /// Deferred foreground display list collecting `MarkLine`/`MarkPoint` overlays above all series.
    #[get(type(copy))]
    pub(crate) annotation_overlay: &'a RefCell<DisplayList>,
}

/// Bundled Cartesian axes configuration and computed scales for grid rendering.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CartesianAxesBundle<'a> {
    /// Configured X axes.
    pub(crate) x_axes: &'a [EuvChartAxis],
    /// Computed X axis scales.
    pub(crate) x_scales: &'a [EuvChartAxisScale],
    /// Configured Y axes.
    pub(crate) y_axes: &'a [EuvChartAxis],
    /// Computed Y axis scales.
    pub(crate) y_scales: &'a [EuvChartAxisScale],
    /// Whether to draw an outer border box around the plot rect.
    pub(crate) show_border: bool,
}

/// Projected vertex entry inside a contiguous line series segment run.
#[derive(Clone, Debug)]
pub(crate) struct LineRunPoint {
    /// Upper plotted point in logical pixels.
    pub(crate) top: Point,
    /// Lower stacked or zero-baseline point in logical pixels.
    pub(crate) bot: Point,
    /// Zero-based visible datum index.
    pub(crate) idx: usize,
    /// Formatted category or X caption.
    pub(crate) cat: String,
    /// Original unstacked numeric datum value.
    pub(crate) val: f32,
}

/// Computed extrema and mean summary for Cartesian mark annotations.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SampleExtrema {
    /// Coordinates `(x, y)` of the minimum Y sample.
    pub(crate) min_pt: (f32, f32),
    /// Coordinates `(x, y)` of the maximum Y sample.
    pub(crate) max_pt: (f32, f32),
    /// Arithmetic mean across all Y samples.
    pub(crate) mean_y: f32,
}

/// Pre-planned non-overlapping Cartesian axis tick or axis name label deferred until foreground paint.
#[derive(Clone, Data, Debug)]
pub(crate) struct PlannedAxisLabel {
    /// Tight non-overlapping label bounding rectangle in logical canvas coordinates.
    #[get(type(copy))]
    pub(crate) rect: Rect,
    /// Fitted display caption string.
    pub(crate) text: String,
    /// Font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Typography weight.
    #[get(type(copy))]
    pub(crate) weight: FontWeight,
    /// Horizontal text alignment.
    #[get(type(copy))]
    pub(crate) align: TextAlign,
}
