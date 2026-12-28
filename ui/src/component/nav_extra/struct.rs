use super::*;

/// Horizontal breadcrumb trail separated by `/` with optional reactive active segment selection.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvBreadcrumb {
    /// Ordered trail labels.
    pub(crate) segments: Vec<String>,
    /// Optional reactive active segment index updated when clicking breadcrumb items.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) active: Option<Signal<usize>>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Interactive page navigation bar bound to `Signal<usize>`.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvPagination {
    /// Current 1-based page number signal.
    #[get(type(copy))]
    pub(crate) current: Signal<usize>,
    /// Total number of pages.
    #[get(type(copy))]
    pub(crate) total_pages: usize,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Multi-step progress indicator bound to `Signal<usize>`.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvSteps {
    /// Step titles.
    pub(crate) labels: Vec<String>,
    /// Current 0-based step index signal.
    #[get(type(copy))]
    pub(crate) active: Signal<usize>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Single collapsible item inside `EuvAccordion`.
#[derive(Clone, Debug, Eq, Getter, New, PartialEq)]
pub struct EuvAccordionItem {
    /// Collapsible section title.
    pub(crate) title: String,
    /// Collapsible body text.
    pub(crate) content: String,
}

/// Reactive accordion expanding one active section at a time.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvAccordion {
    /// Accordion entries.
    pub(crate) items: Vec<EuvAccordionItem>,
    /// Currently expanded index (`None` when all collapsed).
    #[get(type(copy))]
    pub(crate) open_index: Signal<Option<usize>>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Table-of-contents outline panel with active anchor selection.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvToc {
    /// Ordered section heading labels.
    pub(crate) headings: Vec<String>,
    /// Active heading index signal.
    #[get(type(copy))]
    pub(crate) active: Signal<usize>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
