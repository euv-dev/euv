use super::*;

/// Declarative production-grade error boundary component isolating mount, effect, event, and canvas paint panics.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvErrorBoundary {
    /// Logical boundary identifier shown in diagnostics and fault telemetry.
    pub(crate) name: String,
    /// Active theme token bundle for the built-in WCAG-compliant adaptive fallback card.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Maximum consecutive panics tolerated before tripping the circuit breaker (`0` defaults to `DEFAULT_MAX_CONSECUTIVE_FAULTS`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) max_retries: u32,
    /// Maximum recent fault records retained in boundary ring history (`0` defaults to `DEFAULT_FAULT_HISTORY_LIMIT`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) history_limit: usize,
    /// Optional external reactive key whose changes automatically recover a faulted boundary.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) reset_key: Option<Signal<u64>>,
    /// Optional telemetry or logging callback invoked inside panic isolation whenever a fault occurs.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_error: Option<ErrorBoundaryNoticeFn>,
    /// Lazy subtree builder executed inside the error boundary isolation domain.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) content: Option<EuvErrorBoundaryContentFn>,
    /// Optional custom fallback UI builder overriding the built-in WCAG adaptive fallback card.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) fallback: Option<EuvErrorBoundaryFallbackFn>,
    /// Optional custom padding applied inside the built-in fallback card body.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) fallback_padding: Option<Edges>,
    /// Optional style overrides merged onto the boundary host container.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
