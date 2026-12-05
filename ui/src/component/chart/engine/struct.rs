use super::*;

/// Global 2D bounding-box collision registry preventing text-vs-text, text-vs-chrome, and text-vs-shape overlaps across all chart renderers.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct OccupiedLabels {
    /// Committed label and obstacle rectangles in logical canvas coordinates.
    pub(crate) rects: Vec<Rect>,
    /// Safe outer containment rectangle (`>= 8px` inset from canvas edges).
    #[get(type(copy))]
    pub(crate) canvas_bounds: Rect,
}

/// Measured and collision-safe title and subtitle block resolved by `ChartRegionSolver`.
#[derive(Clone, Data, Debug)]
pub(crate) struct ResolvedTitleBlock {
    /// Truncation-safe primary title text.
    pub(crate) title_text: String,
    /// Tight bounding rectangle for the primary title text run.
    #[get(type(copy))]
    pub(crate) title_rect: Rect,
    /// Truncation-safe secondary subtitle text.
    pub(crate) subtext: String,
    /// Tight bounding rectangle for the secondary subtitle text run.
    #[get(type(copy))]
    pub(crate) subtext_rect: Rect,
    /// Resolved horizontal text alignment.
    #[get(type(copy))]
    pub(crate) align: TextAlign,
    /// Overall reserved header block rectangle.
    #[get(type(copy))]
    pub(crate) block_rect: Rect,
}

/// Single measured interactive legend chip positioned by `ChartRegionSolver`.
#[derive(Clone, Data, Debug)]
pub(crate) struct ResolvedLegendChip {
    /// Owning series index (`usize::MAX` for multi-item slices/categories).
    #[get(type(copy))]
    pub(crate) series_index: usize,
    /// Full canonical legend entry name used for interactive toggle matching.
    pub(crate) name: String,
    /// Fitted display string guaranteed to fit inside `text_rect`.
    pub(crate) display_text: String,
    /// Resolved swatch color.
    #[get(type(copy))]
    pub(crate) color: Color,
    /// Whether the entry is currently toggled visible.
    #[get(type(copy))]
    pub(crate) visible: bool,
    /// Clickable chip bounds.
    #[get(type(copy))]
    pub(crate) chip_rect: Rect,
    /// Swatch indicator rectangle.
    #[get(type(copy))]
    pub(crate) swatch_rect: Rect,
    /// Tight text run bounding rectangle.
    #[get(type(copy))]
    pub(crate) text_rect: Rect,
}

/// Complete multi-row or vertical-column legend layout resolved before plot allocation.
#[derive(Clone, Data, Debug)]
pub(crate) struct ResolvedLegendLayout {
    /// Ordered non-overlapping legend chips strictly contained inside the reserved legend dock.
    pub(crate) chips: Vec<ResolvedLegendChip>,
}

/// Intermediate staged horizontal legend chip before final vertical row placement.
#[derive(Clone, Data, Debug)]
pub(crate) struct LegendChipDraft {
    /// Target series index.
    #[get(type(copy))]
    pub(crate) series_index: usize,
    /// Full canonical series name.
    pub(crate) name: String,
    /// Fitted caption string.
    pub(crate) display_text: String,
    /// Swatch color.
    #[get(type(copy))]
    pub(crate) color: Color,
    /// Active visibility state.
    #[get(type(copy))]
    pub(crate) visible: bool,
    /// Horizontal left X coordinate in logical pixels.
    #[get(type(copy))]
    pub(crate) row_x: f32,
    /// Zero-based wrapped row index.
    #[get(type(copy))]
    pub(crate) row_idx: usize,
    /// Measured total chip width in logical pixels.
    #[get(type(copy))]
    pub(crate) chip_w: f32,
}

/// Single measured piecewise visual-map legend chip positioned by `ChartRegionSolver`.
#[derive(Clone, Data, Debug)]
pub(crate) struct ResolvedVisualPieceChip {
    /// Fitted piece caption string.
    pub(crate) text: String,
    /// Bucket swatch color.
    #[get(type(copy))]
    pub(crate) color: Color,
    /// Swatch rectangle.
    #[get(type(copy))]
    pub(crate) swatch_rect: Rect,
    /// Tight text run bounding rectangle.
    #[get(type(copy))]
    pub(crate) text_rect: Rect,
}

/// Measured continuous or piecewise visual-map chrome layout resolved strictly outside `content_rect`.
#[derive(Clone, Data, Debug)]
pub(crate) struct ResolvedVisualMapLayout {
    /// Visual-map mode (`Continuous` or `Piecewise`).
    #[get(type(copy))]
    pub(crate) kind: EuvChartVisualMapKind,
    /// Whether continuous bar renders vertically (`Left`/`Right` dock).
    #[get(type(copy))]
    pub(crate) vertical: bool,
    /// Continuous gradient bar rectangle (empty for piecewise).
    #[get(type(copy))]
    pub(crate) bar_rect: Rect,
    /// Continuous minimum value text.
    pub(crate) min_text: String,
    /// Continuous minimum value text bounding box.
    #[get(type(copy))]
    pub(crate) min_rect: Rect,
    /// Continuous maximum value text.
    pub(crate) max_text: String,
    /// Continuous maximum value text bounding box.
    #[get(type(copy))]
    pub(crate) max_rect: Rect,
    /// Ordered piecewise bucket chips (empty for continuous).
    pub(crate) pieces: Vec<ResolvedVisualPieceChip>,
}

/// Complete constraint-driven outer region budget produced by `ChartRegionSolver::solve`.
#[derive(Clone, Data, Debug)]
pub(crate) struct ChartRegionLayout {
    /// Optional measured title and subtitle layout.
    #[get(skip)]
    pub(crate) title: Option<ResolvedTitleBlock>,
    /// Optional measured multi-row or vertical legend layout.
    #[get(skip)]
    pub(crate) legend: Option<ResolvedLegendLayout>,
    /// Optional measured visual-map bar or piecewise strip layout.
    #[get(skip)]
    pub(crate) visual_map: Option<ResolvedVisualMapLayout>,
    /// Optional bottom interactive `DataZoom::Slider` bounds.
    #[get(skip)]
    pub(crate) slider_rect: Option<Rect>,
    /// Remaining inner content rectangle strictly disjoint from all outer chrome.
    #[get(type(copy))]
    pub(crate) content_rect: Rect,
}

/// Zero-sized namespace implementing two-pass constraint-driven chart chrome region budgeting.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ChartRegionSolver;

/// Shared frame-level rendering context passed to coordinate and series renderers.
#[derive(Clone, Copy, Data, Debug, New)]
pub(crate) struct ChartDrawFrame<'a> {
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Resolved categorical color palette.
    #[get(type(copy))]
    pub(crate) palette: &'a [Color],
    /// Optional visual-map color evaluator.
    pub(crate) visual_eval: Option<&'a EuvChartVisualEvaluator>,
    /// Optional shared tabular dataset.
    pub(crate) dataset: Option<&'a EuvChartDataset>,
    /// Optional active pointer position in logical canvas coordinates.
    pub(crate) hover_pos: Option<Point>,
    /// Optional interactively popped-out pie slice index.
    pub(crate) selected_pie_slice: Option<usize>,
    /// Global 2D label and obstacle collision registry shared across chrome, axes, and series.
    #[get(type(copy))]
    pub(crate) occupied: &'a RefCell<OccupiedLabels>,
}

/// Lightweight per-series metadata passed into individual series painters.
#[derive(Clone, Copy, Data, Debug, New)]
pub(crate) struct SeriesMeta<'a> {
    /// Zero-based index inside `EuvChartOption::series`.
    #[get(type(copy))]
    pub(crate) index: usize,
    /// Series legend and tooltip name.
    #[get(type(copy))]
    pub(crate) name: &'a str,
    /// Resolved base series color.
    #[get(type(copy))]
    pub(crate) color: Color,
}

/// Hit-testable plotted datum emitted by every chart series for hover tooltips and click callbacks.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct EuvChartDatumHit {
    /// Zero-based index of the owning series.
    #[get(type(copy))]
    pub(crate) series_index: usize,
    /// Display name of the owning series.
    pub(crate) series_name: String,
    /// Zero-based index of the datum inside the series.
    #[get(type(copy))]
    pub(crate) data_index: usize,
    /// Category label or datum caption.
    pub(crate) category_label: String,
    /// Primary numeric scalar value.
    #[get(type(copy))]
    pub(crate) value: f32,
    /// Formatted detail string shown in tooltips.
    pub(crate) detail: String,
    /// Rendered series or datum swatch color.
    #[get(type(copy))]
    pub(crate) color: Color,
    /// Logical canvas anchor point for tooltip placement and distance testing.
    #[get(type(copy))]
    pub(crate) anchor: Point,
    /// Circular hit radius in logical pixels when `hit_rect` is absent.
    #[get(type(copy))]
    pub(crate) hit_radius: f32,
    /// Optional bounding box for rectangular datums (bars, cells, treemap tiles, candles).
    #[get(skip)]
    pub(crate) hit_rect: Option<Rect>,
}

/// Interactive hit box for a single rendered legend chip.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct EuvChartLegendHit {
    /// Owning series index (`usize::MAX` for multi-item slices/categories).
    #[get(type(copy))]
    pub(crate) series_index: usize,
    /// Legend entry name matching `EuvChartSeries::name`.
    pub(crate) name: String,
    /// Swatch indicator color.
    #[get(type(copy))]
    pub(crate) color: Color,
    /// Current visibility state.
    #[get(type(copy))]
    pub(crate) visible: bool,
    /// Clickable chip bounds in logical canvas coordinates.
    #[get(type(copy))]
    pub(crate) rect: Rect,
}

/// Logical geometry of the bottom interactive `DataZoom::Slider` scrubber.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct EuvChartSliderRects {
    /// Full scrubber track rectangle.
    #[get(type(copy))]
    pub(crate) track_rect: Rect,
    /// Active selected percentage range rectangle.
    #[get(type(copy))]
    pub(crate) window_rect: Rect,
    /// Left draggable start handle rectangle.
    #[get(type(copy))]
    pub(crate) left_handle: Rect,
    /// Right draggable end handle rectangle.
    #[get(type(copy))]
    pub(crate) right_handle: Rect,
}

/// Tabular snapshot generated for the interactive `DataView` toolbox mode.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct EuvChartDataViewTable {
    /// Column header titles.
    pub(crate) headers: Vec<String>,
    /// Ordered tabular string rows.
    pub(crate) rows: Vec<Vec<String>>,
}

/// Mutable interactive runtime state governing legend toggles, zoom window, magic-type, data-view, pie pop-out, and hover pointer.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct EuvChartState {
    /// Series names currently hidden via interactive legend toggles.
    pub(crate) hidden_series: Vec<String>,
    /// Active data-zoom lower window percentage in `[0.0, 100.0]`.
    #[get(type(copy))]
    pub(crate) zoom_start_pct: f32,
    /// Active data-zoom upper window percentage in `[0.0, 100.0]`.
    #[get(type(copy))]
    pub(crate) zoom_end_pct: f32,
    /// Active toolbox MagicType override (`Default`, `Line`, `Bar`, `Stack`).
    #[get(type(copy))]
    pub(crate) magic_type: EuvChartMagicType,
    /// Whether the tabular `DataView` overlay panel is currently open.
    #[get(type(copy))]
    pub(crate) data_view_open: bool,
    /// Optional interactively clicked pie slice index popped outward.
    #[get(skip)]
    pub(crate) selected_pie_slice: Option<usize>,
    /// Optional active pointer coordinate in logical canvas space.
    #[get(skip)]
    pub(crate) hover_pos: Option<Point>,
}

/// Complete deterministic layout and hit-testing output returned by `render_echart_to_display_list`.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct EuvChartRenderResult {
    /// Primary plot area rectangle inside canvas bounds.
    #[get(type(copy))]
    pub(crate) plot_rect: Rect,
    /// All hit-testable plotted datums emitted during this frame.
    pub(crate) hits: Vec<EuvChartDatumHit>,
    /// All clickable legend chip boxes emitted during this frame.
    pub(crate) legend_hits: Vec<EuvChartLegendHit>,
    /// Optional bottom `DataZoom::Slider` interactive geometry.
    #[get(skip)]
    pub(crate) slider_rects: Option<EuvChartSliderRects>,
    /// Active datums snapped by the current hover pointer for tooltip rendering.
    pub(crate) active_tooltip_hits: Vec<EuvChartDatumHit>,
    /// Computed X axis scales for Cartesian subplots.
    pub(crate) x_scales: Vec<EuvChartAxisScale>,
    /// Computed Y axis scales for Cartesian subplots.
    pub(crate) y_scales: Vec<EuvChartAxisScale>,
    /// Whether any 2D Cartesian subplot was rendered into the base display list.
    #[get(type(copy))]
    pub(crate) cartesian_rendered: bool,
}

/// Bundled Cartesian subplot inputs passed into `render_cartesian_subplots`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SubplotRenderInput<'a> {
    /// Declarative chart option.
    pub(crate) option: &'a EuvChartOption,
    /// Active interactive chart state.
    pub(crate) state: &'a EuvChartState,
    /// Effective transformed chart series slice.
    pub(crate) series: &'a [EuvChartSeries],
    /// Series visibility flags aligned with `series`.
    pub(crate) visible: &'a [bool],
    /// Visible scroll viewport in logical canvas coordinates.
    pub(crate) visible_viewport: Rect,
    /// Resolved opaque chart background color for pinned Y-axis backing plates.
    pub(crate) backing_bg: Color,
}

/// Deferred per-subplot foreground axes state painted strictly after all Cartesian series.
#[derive(Clone, Debug)]
pub(crate) struct DeferredSubplotAxes {
    /// Plot rectangle for this subplot.
    pub(crate) plot_rect: Rect,
    /// Upper vertical ceiling in canvas coordinates reserved for this subplot below top chrome.
    pub(crate) subplot_top: f32,
    /// Lower vertical floor in canvas coordinates reserved for this subplot above bottom chrome.
    pub(crate) subplot_bottom: f32,
    /// Measured left axis strip width in logical pixels for pinned-axis scroll geometry.
    pub(crate) left_axis_w: f32,
    /// Measured right axis strip width in logical pixels for pinned-axis scroll geometry.
    pub(crate) right_axis_w: f32,
    /// Pre-planned non-overlapping axis tick and axis title labels.
    pub(crate) planned_labels: Vec<PlannedAxisLabel>,
    /// Configured X axes assigned to this subplot.
    pub(crate) x_axes: Vec<EuvChartAxis>,
    /// Computed X axis scales for this subplot.
    pub(crate) x_scales: Vec<EuvChartAxisScale>,
    /// Configured Y axes assigned to this subplot.
    pub(crate) y_axes: Vec<EuvChartAxis>,
    /// Computed Y axis scales for this subplot.
    pub(crate) y_scales: Vec<EuvChartAxisScale>,
    /// Whether to draw an outer border box around the plot rect.
    pub(crate) show_border: bool,
}
