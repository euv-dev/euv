use super::*;

/// Fluent configuration methods for `EuvErrorBoundary`.
impl EuvErrorBoundary {
    /// Sets the lazy protected subtree builder executed inside the error boundary isolation domain.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `ContentFn` - Subtree builder closure invoked on initial mount and retries.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn content<ContentFn>(mut self, builder: ContentFn) -> Self
    where
        ContentFn: FnMut() -> NodeId + 'static,
    {
        let Self { content, .. } = &mut self;
        *content = Some(Rc::new(RefCell::new(builder)));
        self
    }

    /// Sets the consecutive-fault threshold before the boundary trips its circuit breaker.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `u32` - Maximum consecutive panics tolerated before entering `Tripped` state (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.set_max_retries(max_retries.max(1));
        self
    }

    /// Sets the maximum recent fault records retained in the boundary ring history.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `usize` - Ring history capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn history_limit(mut self, limit: usize) -> Self {
        self.set_history_limit(limit);
        self
    }

    /// Attaches an external reactive reset key that automatically clears faults when changed.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `Signal<u64>` - Reactive reset key signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn reset_key(mut self, reset_key: Signal<u64>) -> Self {
        self.set_reset_key(Some(reset_key));
        self
    }

    /// Attaches a telemetry or diagnostics callback invoked inside panic isolation whenever a fault occurs.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `NoticeFn` - Callback receiving `(&FaultRecord, ErrorBoundaryTelemetry)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn on_error<NoticeFn>(mut self, on_error: NoticeFn) -> Self
    where
        NoticeFn: Fn(&FaultRecord, ErrorBoundaryTelemetry) + 'static,
    {
        let Self { on_error: slot, .. } = &mut self;
        *slot = Some(Rc::new(on_error));
        self
    }

    /// Overrides the built-in WCAG adaptive fallback card with a custom fallback builder.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `FallbackFn` - Custom fallback builder closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn fallback<FallbackFn>(mut self, fallback: FallbackFn) -> Self
    where
        FallbackFn: FnMut(&FaultRecord, ErrorBoundaryTelemetry, ErrorBoundaryRetryHandle) -> NodeId
            + 'static,
    {
        let Self { fallback: slot, .. } = &mut self;
        *slot = Some(Rc::new(RefCell::new(fallback)));
        self
    }

    /// Overrides the inner padding applied inside the built-in fallback card body.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder value.
    /// - `PaddingValue` - Custom padding edges or `Option<Edges>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated error boundary component.
    #[must_use]
    pub fn fallback_padding<PaddingValue>(mut self, padding: PaddingValue) -> Self
    where
        PaddingValue: Into<Option<Edges>>,
    {
        self.set_fallback_padding(padding.into());
        self
    }

    /// Mounts the error boundary into the active ambient `Context` and returns its host `NodeId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Configured error boundary component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted error boundary host node.
    #[must_use]
    pub fn render(&self) -> NodeId {
        self.clone().mount()
    }

    /// Consumes and mounts the error boundary into the active ambient `Context`, returning its host `NodeId`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configured error boundary component.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted error boundary host node.
    #[must_use]
    pub fn mount(self) -> NodeId {
        let mut ctx: Context = Context::current();
        let Self {
            name,
            tokens,
            max_retries,
            history_limit,
            reset_key,
            on_error,
            content,
            fallback,
            fallback_padding,
            style,
            parts,
        } = self;
        let resolved_max: u32 = if max_retries == 0 {
            DEFAULT_MAX_CONSECUTIVE_FAULTS
        } else {
            max_retries
        };
        let resolved_history: usize = if history_limit == 0 {
            DEFAULT_FAULT_HISTORY_LIMIT
        } else {
            history_limit
        };
        let mut cfg: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named(name);
        let _: &mut SceneErrorBoundaryConfig = cfg
            .set_max_consecutive_faults(resolved_max.max(1))
            .set_history_limit(resolved_history);
        let root_ov: Option<Style> = parts.root_override(style);
        if let Some(style_override) = root_ov {
            let _: &mut SceneErrorBoundaryConfig = cfg.set_style(Some(style_override));
        }
        if let Some(key_sig) = reset_key {
            let _: &mut SceneErrorBoundaryConfig = cfg.set_reset_key(Some(key_sig));
        }
        if let Some(notice_cb) = on_error {
            let _: &mut SceneErrorBoundaryConfig = cfg.set_on_error(Some(notice_cb));
        }
        ctx.mount_error_boundary(
            cfg,
            move || match content.as_ref() {
                Some(builder_rc) => match builder_rc.try_borrow_mut() {
                    Ok(mut builder) => builder(),
                    Err(_) => {
                        let mut fallback_ctx: Context = Context::current();
                        fallback_ctx
                            .text(ERROR_BOUNDARY_EMPTY_CONTENT.to_string(), Style::default())
                    }
                },
                None => {
                    let mut fallback_ctx: Context = Context::current();
                    fallback_ctx.text(ERROR_BOUNDARY_EMPTY_CONTENT.to_string(), Style::default())
                }
            },
            move |record: &FaultRecord,
                  telemetry: ErrorBoundaryTelemetry,
                  retry: ErrorBoundaryRetryHandle| {
                if let Some(custom_rc) = fallback.as_ref()
                    && let Ok(mut custom_builder) = custom_rc.try_borrow_mut()
                {
                    return custom_builder(record, telemetry, retry);
                }
                render_default_error_boundary_fallback(
                    record,
                    telemetry,
                    retry,
                    tokens,
                    fallback_padding,
                    &parts,
                )
            },
        )
    }
}
