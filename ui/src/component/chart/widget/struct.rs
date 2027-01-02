use super::*;

/// Full-featured native vector Apache ECharts component supporting all 20 series types, multi-axis grids, interactive legends, tooltips, DataZoom, VisualMap, and compact icon-only Toolbox.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct EuvEChart {
    /// Static declarative chart option document.
    #[prop(custom)]
    pub(crate) option: EuvChartOption,
    /// Optional reactive chart option signal overriding `option` when provided.
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) option_signal: Option<Signal<EuvChartOption>>,
    /// Optional lazy chart option factory invoked once on first visible paint or interactive query.
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) option_loader: Option<EuvChartOptionLoader>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides controlling chart width/height and container appearance (defaults to `width: Length::Percent(100.0)` and `height: Length::Number(340.0)`).
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Whether hover tooltip, legend toggle, data-zoom, and click interaction are active (defaults to `true`).
    #[get(type(copy))]
    #[prop(custom, default = true)]
    pub(crate) interactive: bool,
    /// Optional callback invoked when a plotted datum or slice is clicked.
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_point_click: Option<EuvChartHitCallback>,
    /// Optional callback invoked when a legend item toggles `(series_name, now_visible)`.
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_legend_change: Option<EuvChartLegendCallback>,
    /// Optional callback invoked when DataZoom adjusts `(start_pct, end_pct)`.
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_zoom_change: Option<Rc<dyn Fn(f32, f32)>>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}

/// Bundled shared handles used to attach pointer, click, drag, and wheel listeners to `EuvEChart`.
#[derive(Clone, CustomDebug, Data, New)]
pub(crate) struct ChartPointerWiring {
    /// Mounted chart canvas node handle.
    #[get(type(copy))]
    pub(crate) canvas_node: NodeId,
    /// Reactive structural interactive chart state signal (excludes pointer hover).
    #[get(type(copy))]
    pub(crate) state_sig: Signal<EuvChartState>,
    /// Reactive pointer hover position signal isolated from structural chart state.
    #[get(type(copy))]
    pub(crate) hover_pos_sig: Signal<Option<Point>>,
    /// Latest painted chart hit-testing snapshot.
    pub(crate) last_render: Rc<RefCell<EuvChartRenderResult>>,
    /// Latest painted logical canvas rect.
    pub(crate) last_bounds: Rc<RefCell<Rect>>,
    /// Active drag gesture cell `(target, start_x, orig_start_pct, orig_end_pct)`.
    pub(crate) drag_state: Rc<Cell<(ChartDragTarget, f32, f32, f32)>>,
    /// Static or lazy declarative chart option holder.
    pub(crate) static_opt: Rc<LazyChartOption>,
    /// Optional reactive option signal.
    #[debug(skip)]
    #[new(skip)]
    pub(crate) opt_sig: Option<Signal<EuvChartOption>>,
    /// Optional datum click callback.
    #[debug(skip)]
    #[new(skip)]
    pub(crate) on_point_click: Option<EuvChartHitCallback>,
    /// Optional legend change callback.
    #[debug(skip)]
    #[new(skip)]
    pub(crate) on_legend_change: Option<EuvChartLegendCallback>,
    /// Optional data-zoom change callback.
    #[debug(skip)]
    #[new(skip)]
    pub(crate) on_zoom_change: Option<Rc<dyn Fn(f32, f32)>>,
    /// Whether `PointerDown` drag handlers should be attached (enabled only when DataZoom is active).
    #[get(type(copy))]
    #[new(skip)]
    pub(crate) enable_drag: bool,
}

/// Cached static base-layer `DrawCommand` snapshot normalized to local origin `(0, 0)` for scroll-invariant reuse.
#[derive(Clone, Data, Debug)]
pub(crate) struct ChartPaintCache {
    /// Local-origin logical bounds `(0, 0, width, height)` associated with this cached display list.
    #[get(type(copy))]
    pub(crate) local_bounds: Rect,
    /// Local-origin visible scroll viewport relative to `bounds` origin.
    #[get(type(copy))]
    pub(crate) local_visible_viewport: Rect,
    /// Last world-space canvas origin `(bounds.x, bounds.y)` applied to the external render result snapshot.
    #[get(type(copy))]
    pub(crate) last_origin: Point,
    /// Theme tokens active when cached.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Hover-independent chart state active when cached.
    pub(crate) base_state: EuvChartState,
    /// Monotonic reactive option revision when cached.
    #[get(type(copy))]
    pub(crate) rev: u64,
    /// IEEE-754 bit pattern of the physical DPI `scale_factor` active when cached.
    #[get(type(copy))]
    pub(crate) scale_bits: u32,
    /// Cached static base-layer vector drawing commands in local `(0, 0)` coordinates.
    pub(crate) base_commands: Vec<DrawCommand>,
    /// Cached static base-layer render result holding datum and legend hit boxes in local `(0, 0)` coordinates.
    pub(crate) base_result: EuvChartRenderResult,
}

/// Shared declarative chart option holder supporting deferred on-demand materialization for off-screen cards.
#[derive(Clone, CustomDebug)]
pub(crate) struct LazyChartOption {
    /// Static shell or fallback option available immediately on mount without allocating series data.
    pub(crate) fallback: EuvChartOption,
    /// Optional deferred builder invoked at most once when the chart enters the viewport or is inspected.
    #[debug(skip)]
    pub(crate) loader: Option<EuvChartOptionLoader>,
    /// Lazily materialized full option cache populated on first demand.
    pub(crate) materialized: Rc<RefCell<Option<EuvChartOption>>>,
}
