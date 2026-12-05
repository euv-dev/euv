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

/// Deferred Cartesian series annotation batch rendered after all sibling series polylines and mark areas are recorded.
#[derive(Clone, Data, Debug)]
pub(crate) struct DeferredCartesianAnnotation {
    /// Series mark annotations (`MarkPoint` and `MarkLine` overlays).
    pub(crate) annotations: EuvChartAnnotations,
    /// Observed `(x, y)` series coordinates used for `Min`, `Max`, and `Average` evaluation.
    pub(crate) samples: Vec<(f32, f32)>,
    /// Default series color.
    #[get(type(copy))]
    pub(crate) series_color: Color,
    /// Active plot rectangle in logical pixels.
    #[get(type(copy))]
    pub(crate) plot_rect: Rect,
    /// Visible plot clip rectangle for mark pills and lines.
    #[get(type(copy))]
    pub(crate) visible_clip: Rect,
    /// X axis scale bound to this series.
    pub(crate) x_scale: EuvChartAxisScale,
    /// Y axis scale bound to this series.
    pub(crate) y_scale: EuvChartAxisScale,
    /// Deferred `MarkArea` caption boxes collected during background tint rendering.
    pub(crate) area_labels: Vec<(Rect, String, Color)>,
}

/// Shared per-frame Cartesian overlay display lists and geometry obstacles collected across all series.
#[derive(Data, Debug, Default)]
pub(crate) struct CartesianOverlayBuffers {
    /// Unclipped foreground symbol display list drawn above bars and line strokes with symbol-radius clip headroom.
    pub(crate) symbol_overlay: RefCell<DisplayList>,
    /// Deferred foreground display list collecting `MarkLine`, `MarkPoint`, and `MarkArea` label overlays above all series.
    pub(crate) annotation_overlay: RefCell<DisplayList>,
    /// Plotted screen-space polylines across all Cartesian series for annotation overlap avoidance.
    pub(crate) series_polylines: RefCell<Vec<Vec<Point>>>,
    /// Plotted screen-space symbol bounding boxes across all Cartesian series for annotation overlap avoidance.
    pub(crate) series_symbol_rects: RefCell<Vec<Rect>>,
    /// Plotted `MarkArea` rectangles for `MarkPoint` and `MarkLine` badge avoidance.
    pub(crate) mark_area_rects: RefCell<Vec<Rect>>,
    /// Deferred annotation batches evaluated after every sibling series has recorded its geometry.
    pub(crate) deferred_annotations: RefCell<Vec<DeferredCartesianAnnotation>>,
}

/// Shared rendering context passed into Cartesian series painters.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct CartesianRenderContext<'a> {
    /// Active plot rectangle in logical pixels.
    #[get(type(copy))]
    pub(crate) plot_rect: Rect,
    /// Visible horizontal/vertical plot clip intersected with pinned Y-axis margins during scroll.
    #[get(type(copy))]
    pub(crate) visible_clip: Rect,
    /// Maximum safe clip rectangle (`sub_bounds ∩ visible_viewport`) for unclipped axis-boundary series markers.
    #[get(type(copy))]
    pub(crate) symbol_clip: Rect,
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
    /// Shared overlay display lists and recorded series geometry for collision-free markers and annotations.
    #[get(type(copy))]
    pub(crate) overlays: &'a CartesianOverlayBuffers,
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

/// Bundled Cartesian series curves, mark lines, symbols, and mark areas avoided during annotation pill placement.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct AnnotationObstacles<'a> {
    /// Plotted screen-space polylines across all Cartesian series.
    #[get(type(copy))]
    pub(crate) series_polylines: &'a [Vec<Point>],
    /// Precomputed screen-space `MarkLine` segments across all deferred annotations.
    #[get(type(copy))]
    pub(crate) mark_line_polylines: &'a [Vec<Point>],
    /// Plotted screen-space symbol bounding boxes across all Cartesian series.
    #[get(type(copy))]
    pub(crate) series_symbol_rects: &'a [Rect],
    /// Plotted `MarkArea` rectangles across all Cartesian series.
    #[get(type(copy))]
    pub(crate) mark_area_rects: &'a [Rect],
}
