use super::*;

/// Default empty root router initialized at `"/"` for component prop initialization.
impl Default for EuvRouter {
    /// Creates a default router starting at `"/"`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default router handle.
    fn default() -> Self {
        Self::new("/")
    }
}

/// Invocation helper for `EuvRouteBuilderFn`.
impl EuvRouteBuilderFn {
    /// Executes the underlying page builder closure against `matched`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Builder wrapper reference.
    /// - `&EuvRouteMatch` - Matched route metadata.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted page root node handle.
    #[must_use]
    pub fn build(&self, matched: &EuvRouteMatch) -> NodeId {
        let Self { func } = self;
        func(matched)
    }
}

/// History stack navigation, pattern matching, lazy page lifecycle, and system-back integration for `EuvRouter`.
impl EuvRouter {
    /// Creates a new `EuvRouter` initialized at `initial_path` with `PageRetention::Freeze` as default retention.
    ///
    /// # Arguments
    ///
    /// - `&str` - Starting route path (e.g. `"/"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized reactive router handle.
    #[must_use]
    pub fn new(initial_path: &str) -> Self {
        let start: String = initial_path.to_string();
        let inner: EuvRouterInner = EuvRouterInner {
            routes: Vec::new(),
            history: vec![start.clone()],
            cursor: 0,
            dynamic_hub: None,
            default_retention: PageRetention::Freeze,
        };
        Self {
            current_path: Signal::new(start),
            can_go_back: Signal::new(false),
            can_go_forward: Signal::new(false),
            history_len: Signal::new(1),
            frozen_count: Signal::new(0),
            alive_count: Signal::new(0),
            lifecycle_entries: Signal::new(Vec::new()),
            inner: Rc::new(RefCell::new(inner)),
            retained_layers: Rc::new(RefCell::new(RetainedLayerRegistry::default())),
        }
    }

    /// Pre-warms target-page layout nodes, glyph samples, and retained scroll layer state for `route_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&str` - Canonical target route path.
    /// - `&SceneHandle` - Active retained scene handle.
    /// - `NodeId` - Target page outer wrapper node handle.
    /// - `&[&str]` - Optional representative text labels to warm into glyph caches.
    ///
    /// # Returns
    ///
    /// - `PagePrewarmReport` - Summary of warmed nodes, glyphs, and retained scroll layer reuse.
    #[must_use]
    pub fn prewarm_page_resources(
        &self,
        route_key: &str,
        scene: &SceneHandle,
        wrapper: NodeId,
        sample_texts: &[&str],
    ) -> PagePrewarmReport {
        if let Ok(mut reg) = self.get_retained_layers().try_borrow_mut() {
            scene.with_read(
                |tree: &SceneTree| -> PagePrewarmReport {
                    reg.prewarm_page_resources(tree, route_key, wrapper, sample_texts)
                },
                PagePrewarmReport::default(),
            )
        } else {
            PagePrewarmReport::default()
        }
    }

    /// Returns a snapshot of the retained page/scroll layer tracked for `route_key`, if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&str` - Canonical route path.
    ///
    /// # Returns
    ///
    /// - `Option<RetainedScrollLayer>` - Retained scroll layer metadata snapshot.
    #[must_use]
    pub fn retained_layer(&self, route_key: &str) -> Option<RetainedScrollLayer> {
        self.get_retained_layers()
            .try_borrow()
            .ok()
            .and_then(|reg: Ref<'_, RetainedLayerRegistry>| reg.get_layer(route_key))
    }

    /// Returns the cumulative count of retained page/scroll layer reuses across route transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Total retained scroll layer reuse hits.
    #[must_use]
    pub fn retained_layer_reuse_count(&self) -> u64 {
        self.get_retained_layers()
            .try_borrow()
            .map(|reg: Ref<'_, RetainedLayerRegistry>| reg.get_total_reuse_hits())
            .unwrap_or(0)
    }

    /// Returns the cumulative count of target-page resource pre-warm passes completed by this router.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Total target-page pre-warm executions.
    #[must_use]
    pub fn retained_layer_prewarm_count(&self) -> u64 {
        self.get_retained_layers()
            .try_borrow()
            .map(|reg: Ref<'_, RetainedLayerRegistry>| reg.get_total_prewarms())
            .unwrap_or(0)
    }

    /// Configures the default `PageRetention` policy for routes whose components do not specify an override.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source router.
    /// - `PageRetention` - Default retention strategy (`Destroy`, `Freeze`, or `Alive`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated router.
    #[must_use]
    pub fn with_default_retention(self, retention: PageRetention) -> Self {
        if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            guard.set_default_retention(retention);
        }
        self
    }

    /// Registers a declarative route `pattern` (supporting `:param` segments) with a lazy page builder.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source router.
    /// - `&str` - Route pattern (e.g. `"/media"` or `"/items/:id"`).
    /// - `&str` - Human-readable page title.
    /// - `CallbackFn` - Lazy page builder receiving `&EuvRouteMatch`.
    ///
    /// # Returns
    ///
    /// - `Self` - Router with the route registered.
    #[must_use]
    pub fn route<CallbackFn>(self, pattern: &str, title: &str, builder: CallbackFn) -> Self
    where
        CallbackFn: Fn(&EuvRouteMatch) -> NodeId + 'static,
    {
        if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            guard.get_mut_routes().push(EuvRouteDef {
                pattern: pattern.to_string(),
                title: title.to_string(),
                retention: None,
                builder: Rc::new(builder),
            });
        }
        self
    }

    /// Registers a declarative route with an explicit `PageRetention` policy override (`Destroy`, `Freeze`, or `Alive`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source router.
    /// - `&str` - Route pattern.
    /// - `&str` - Human-readable page title.
    /// - `PageRetention` - Explicit retention strategy when leaving this route.
    /// - `CallbackFn` - Lazy page builder receiving `&EuvRouteMatch`.
    ///
    /// # Returns
    ///
    /// - `Self` - Router with the route registered.
    #[must_use]
    pub fn route_with_retention<CallbackFn>(
        self,
        pattern: &str,
        title: &str,
        retention: PageRetention,
        builder: CallbackFn,
    ) -> Self
    where
        CallbackFn: Fn(&EuvRouteMatch) -> NodeId + 'static,
    {
        if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            guard.get_mut_routes().push(EuvRouteDef {
                pattern: pattern.to_string(),
                title: title.to_string(),
                retention: Some(retention),
                builder: Rc::new(builder),
            });
        }
        self
    }

    /// Registers a typed `Component` page factory whose `Lifecycle::retention_policy` drives freeze/destroy/alive behavior.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source router.
    /// - `&str` - Route pattern.
    /// - `&str` - Human-readable page title.
    /// - `CallbackFn` - Lazy factory constructing a `Component` page instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Router with the typed component route registered.
    #[must_use]
    pub fn route_component<CodeValue, CallbackFn>(
        self,
        pattern: &str,
        title: &str,
        factory: CallbackFn,
    ) -> Self
    where
        CodeValue: Component,
        CallbackFn: Fn(&EuvRouteMatch) -> CodeValue + 'static,
    {
        self.route(pattern, title, move |matched: &EuvRouteMatch| {
            factory(matched).mount()
        })
    }

    /// Attaches an optional `DynamicUpdateHub` so OTA hot-updated routes seamlessly override local builders.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source router.
    /// - `DynamicUpdateHub` - Live dynamic update hub.
    ///
    /// # Returns
    ///
    /// - `Self` - Router connected to `hub`.
    #[must_use]
    pub fn with_dynamic_hub(self, hub: DynamicUpdateHub) -> Self {
        if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            guard.dynamic_hub = Some(hub);
        }
        self
    }

    /// Synchronizes reactive router signals after any history mutation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    fn sync_signals(&self) {
        let snapshot: Option<(String, bool, bool, usize)> =
            self.get_inner()
                .try_borrow()
                .ok()
                .map(|guard: Ref<'_, EuvRouterInner>| {
                    let path: String = guard
                        .get_history()
                        .get(guard.get_cursor())
                        .cloned()
                        .unwrap_or_else(|| "/".to_string());
                    let len: usize = guard.get_history().len();
                    let back: bool = guard.get_cursor() > 0;
                    let fwd: bool = guard.get_cursor() + 1 < len;
                    (path, back, fwd, len)
                });
        if let Some((path, back, fwd, len)) = snapshot {
            let will_change_path: bool =
                self.get_current_path().get_untracked().as_str() != path.as_str();
            if will_change_path {
                request_shell_chrome_reveal();
            }
            ReactiveRuntime::batch(|| {
                let _: bool = self.get_current_path().set_if_changed(path);
                let _: bool = self.get_can_go_back().set_if_changed(back);
                let _: bool = self.get_can_go_forward().set_if_changed(fwd);
                let _: bool = self.get_history_len().set_if_changed(len);
            });
        }
    }

    /// Extracts the next non-empty `/`-delimited path segment and remaining suffix without allocation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remaining path slice.
    ///
    /// # Returns
    ///
    /// - `Option<(&str, &str)>` - `(segment, rest)` when another non-empty segment exists.
    #[inline(always)]
    fn next_path_segment(mut text_value: &str) -> Option<(&str, &str)> {
        while let Some(rest) = text_value.strip_prefix('/') {
            text_value = rest;
        }
        if text_value.is_empty() {
            return None;
        }
        match text_value.find('/') {
            Some(idx) => Some((&text_value[..idx], &text_value[idx + 1..])),
            None => Some((text_value, "")),
        }
    }

    /// Compares a static route pattern against `clean_path` ignoring leading, trailing, or duplicate slashes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered static pattern without `:param` placeholders.
    /// - `&str` - Cleaned target route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both paths have identical non-empty segments.
    #[inline(always)]
    fn static_segments_equal(pattern: &str, clean_path: &str) -> bool {
        let mut pat_rem: &str = pattern;
        let mut path_rem: &str = clean_path;
        loop {
            match (
                Self::next_path_segment(pat_rem),
                Self::next_path_segment(path_rem),
            ) {
                (Some((point_val, pr)), Some((source_val, sr))) => {
                    if point_val != source_val {
                        return false;
                    }
                    pat_rem = pr;
                    path_rem = sr;
                }
                (None, None) => return true,
                _ => return false,
            }
        }
    }

    /// Matches a parameterized route pattern containing `:param` segments against `clean_path`, allocating `params` only after a full match.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered route pattern containing at least one `:`.
    /// - `&str` - Cleaned target route path.
    ///
    /// # Returns
    ///
    /// - `Option<HashMap<String, String>>` - Extracted parameter map on match, or `None` without heap allocation on mismatch.
    fn match_param_pattern(pattern: &str, clean_path: &str) -> Option<HashMap<String, String>> {
        let mut pat_rem: &str = pattern;
        let mut path_rem: &str = clean_path;
        let mut param_count: usize = 0;
        loop {
            match (
                Self::next_path_segment(pat_rem),
                Self::next_path_segment(path_rem),
            ) {
                (Some((point_val, pr)), Some((source_val, sr))) => {
                    if point_val.starts_with(':') {
                        param_count += 1;
                    } else if point_val != source_val {
                        return None;
                    }
                    pat_rem = pr;
                    path_rem = sr;
                }
                (None, None) => break,
                _ => return None,
            }
        }
        let mut params: HashMap<String, String> = HashMap::with_capacity(param_count);
        let mut pat_fill: &str = pattern;
        let mut path_fill: &str = clean_path;
        while let (Some((palette_val, pr)), Some((scale_val, sr))) = (
            Self::next_path_segment(pat_fill),
            Self::next_path_segment(path_fill),
        ) {
            if let Some(key) = palette_val.strip_prefix(':') {
                let _: Option<String> = params.insert(key.to_string(), scale_val.to_string());
            }
            pat_fill = pr;
            path_fill = sr;
        }
        Some(params)
    }

    /// Publishes live cached route lifecycle telemetry (`frozen_count`, `alive_count`, `lifecycle_entries`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&HashMap<String, EuvCachedPage>` - Active outlet page cache.
    fn publish_lifecycle_telemetry(&self, cache: &HashMap<String, EuvCachedPage>) {
        let frozen_sig: Signal<usize> = self.get_frozen_count();
        let alive_sig: Signal<usize> = self.get_alive_count();
        let entries_sig: Signal<Vec<EuvRouteLifecycleEntry>> = self.get_lifecycle_entries();
        let want_entries: bool = entries_sig.has_subscribers();
        let mut frozen: usize = 0;
        let mut alive: usize = 0;
        if want_entries {
            let mut entries: Vec<EuvRouteLifecycleEntry> = Vec::with_capacity(cache.len());
            for (path, entry) in cache.iter() {
                if entry.phase == LifecyclePhase::Frozen {
                    frozen += 1;
                } else if entry.phase == LifecyclePhase::Mounted
                    && entry.retention == PageRetention::Alive
                {
                    alive += 1;
                }
                entries.push(EuvRouteLifecycleEntry {
                    path: path.clone(),
                    retention: entry.retention,
                    phase: entry.phase,
                    activations: entry.activations,
                });
            }
            entries.sort_by(
                |alpha_val: &EuvRouteLifecycleEntry, blue_val: &EuvRouteLifecycleEntry| {
                    alpha_val.get_path().cmp(blue_val.get_path())
                },
            );
            ReactiveRuntime::batch(|| {
                let _: bool = frozen_sig.set_if_changed(frozen);
                let _: bool = alive_sig.set_if_changed(alive);
                let _: bool = entries_sig.set_if_changed(entries);
            });
            return;
        }
        for entry in cache.values() {
            if entry.phase == LifecyclePhase::Frozen {
                frozen += 1;
            } else if entry.phase == LifecyclePhase::Mounted
                && entry.retention == PageRetention::Alive
            {
                alive += 1;
            }
        }
        if frozen_sig.has_subscribers() || alive_sig.has_subscribers() {
            ReactiveRuntime::batch(|| {
                let _: bool = frozen_sig.set_if_changed(frozen);
                let _: bool = alive_sig.set_if_changed(alive);
            });
        } else {
            let _: bool = frozen_sig.set_if_changed(frozen);
            let _: bool = alive_sig.set_if_changed(alive);
        }
    }

    /// Pushes `path` onto the navigation history stack (no-op if already on `path`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&str` - Destination route path.
    pub fn push(&self, path: &str) {
        let mut changed: bool = false;
        if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            let cur_same: bool = guard
                .get_history()
                .get(guard.get_cursor())
                .map(String::as_str)
                .unwrap_or("")
                == path;
            if !cur_same {
                let next_idx: usize = guard.get_cursor() + 1;
                guard.get_mut_history().truncate(next_idx);
                guard.get_mut_history().push(path.to_string());
                guard.set_cursor(next_idx);
                changed = true;
            }
        }
        if changed {
            self.sync_signals();
        }
    }

    /// Replaces the current history entry with `path` without growing stack depth.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&str` - Replacement route path.
    pub fn replace(&self, path: &str) {
        if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            let idx: usize = guard.get_cursor();
            if let Some(slot) = guard.get_mut_history().get_mut(idx) {
                *slot = path.to_string();
            } else {
                guard.get_mut_history().push(path.to_string());
                guard.set_cursor(0);
            }
        }
        self.sync_signals();
    }

    /// Navigates one step backward in history if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if navigated back; `false` if already at root.
    pub fn back(&self) -> bool {
        let moved: bool = if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            if guard.get_cursor() > 0 {
                let prev: usize = guard.get_cursor() - 1;
                guard.set_cursor(prev);
                true
            } else {
                false
            }
        } else {
            false
        };
        if moved {
            self.sync_signals();
        }
        moved
    }

    /// Navigates one step forward in history if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if navigated forward; `false` if at head of stack.
    pub fn forward(&self) -> bool {
        let moved: bool = if let Ok(mut guard) = self.get_inner().try_borrow_mut() {
            if guard.get_cursor() + 1 < guard.get_history().len() {
                let next: usize = guard.get_cursor() + 1;
                guard.set_cursor(next);
                true
            } else {
                false
            }
        } else {
            false
        };
        if moved {
            self.sync_signals();
        }
        moved
    }

    /// Unified OS Back handler: closes topmost overlay in `EuvOverlayStack` first, then pops router history.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when consumed by an overlay or route pop; `false` when at app root.
    pub fn handle_system_back(&self) -> bool {
        if EuvOverlayStack::dismiss_top() {
            return true;
        }
        self.back()
    }

    /// Parses and matches `raw_path` against registered routes, extracting `:param`, `?query`, and optional retention override.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&str` - Raw path possibly containing `?k=v&k2=v2`.
    ///
    /// # Returns
    ///
    /// - `EuvResolvedRoute` - Match metadata, optional builder, and optional retention policy.
    #[must_use]
    pub fn resolve_with_policy(&self, raw_path: &str) -> EuvResolvedRoute {
        let (clean_path, query_part): (&str, &str) = match raw_path.split_once('?') {
            Some((point_val, query_val)) => (point_val, query_val),
            None => (raw_path, ""),
        };
        let mut query: HashMap<String, String> = HashMap::new();
        if !query_part.is_empty() {
            for pair in query_part.split('&') {
                if let Some((entry_index, item_val)) = pair.split_once('=')
                    && !entry_index.is_empty()
                {
                    let _: Option<String> =
                        query.insert(entry_index.to_string(), item_val.to_string());
                }
            }
        }
        if let Ok(guard) = self.get_inner().try_borrow() {
            for def in guard.get_routes().iter() {
                let pat: &str = def.get_pattern().as_str();
                let params_opt: Option<HashMap<String, String>> = if !pat.as_bytes().contains(&b':')
                {
                    if pat == clean_path || Self::static_segments_equal(pat, clean_path) {
                        Some(HashMap::new())
                    } else {
                        None
                    }
                } else {
                    Self::match_param_pattern(pat, clean_path)
                };
                if let Some(params) = params_opt {
                    let EuvRouteDef {
                        builder, retention, ..
                    } = def;
                    return EuvResolvedRoute {
                        matched: EuvRouteMatch {
                            path: clean_path.to_string(),
                            pattern: def.get_pattern().clone(),
                            title: def.get_title().clone(),
                            params,
                            query,
                        },
                        builder: Some(EuvRouteBuilderFn {
                            func: Rc::clone(builder),
                        }),
                        retention: *retention,
                    };
                }
            }
        }
        EuvResolvedRoute {
            matched: EuvRouteMatch {
                path: clean_path.to_string(),
                pattern: String::new(),
                title: String::new(),
                params: HashMap::new(),
                query,
            },
            builder: None,
            retention: None,
        }
    }

    /// Parses and matches `raw_path` against registered routes, extracting `:param` and `?query` values.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `&str` - Raw path possibly containing `?k=v&k2=v2`.
    ///
    /// # Returns
    ///
    /// - `(EuvRouteMatch, Option<EuvRouteBuilderFn>)` - Parsed match metadata and matched builder if found.
    #[must_use]
    pub fn resolve(&self, raw_path: &str) -> (EuvRouteMatch, Option<EuvRouteBuilderFn>) {
        let EuvResolvedRoute {
            matched, builder, ..
        } = self.resolve_with_policy(raw_path);
        (matched, builder)
    }

    /// Creates a reactive `EuvRouterOutlet` bound to this router with a fallback builder.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `CallbackFn` - Fallback page builder for unmatched paths.
    ///
    /// # Returns
    ///
    /// - `EuvRouterOutlet` - Component-backed reactive router outlet.
    #[must_use]
    pub fn outlet<CallbackFn>(&self, fallback: CallbackFn) -> EuvRouterOutlet
    where
        CallbackFn: Fn(&EuvRouteMatch) -> NodeId + 'static,
    {
        EuvRouterOutlet {
            router: self.clone(),
            fallback: Rc::new(fallback),
            theme: None,
            double_back_exit: false,
            exit_prompt: DOUBLE_BACK_EXIT_PROMPT.to_string(),
            route_order: Vec::new(),
            page_padding: None,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Builder modifiers and internal helpers for `EuvRouterOutlet`.
impl EuvRouterOutlet {
    /// Applies an optional root `Style` override onto the mounted router outlet host container.
    ///
    /// # Arguments
    ///
    /// - `Self` - Router outlet builder value.
    /// - `StyleValue` - Style or `Option<Style>` merged onto the outlet host container.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated router outlet.
    #[must_use]
    pub fn style<StyleValue>(mut self, style: StyleValue) -> Self
    where
        StyleValue: Into<Option<Style>>,
    {
        self.set_style(style.into());
        self
    }

    /// Applies per-sub-part style overrides (`EuvPartStyles`) onto the router outlet.
    ///
    /// # Arguments
    ///
    /// - `Self` - Router outlet builder value.
    /// - `EuvPartStyles` - Sub-part style map.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated router outlet.
    #[must_use]
    pub fn parts(mut self, parts: EuvPartStyles) -> Self {
        self.set_parts(parts);
        self
    }
    /// Resolves the live logical width of the outlet viewport for exact 1:1 edge-to-edge slide coupling.
    ///
    /// # Arguments
    ///
    /// - `&SceneHandle` - Active scene handle.
    /// - `NodeId` - Outlet host container handle.
    /// - `Signal<Size>` - Viewport size signal fallback.
    ///
    /// # Returns
    ///
    /// - `f32` - Exact horizontal slide span in logical pixels (`>= 320.0`).
    fn resolve_slide_width(scene: &SceneHandle, host: NodeId, vp_sig: Signal<Size>) -> f32 {
        scene
            .node_screen_bounds(host)
            .map(|rect: Rect| rect.get_width())
            .filter(|width_val: &f32| *width_val > 40.0)
            .unwrap_or_else(|| vp_sig.get_untracked().get_width().max(320.0))
    }

    /// Returns `true` when the active runtime uses the mobile coupled horizontal route slide transition.
    ///
    /// Desktop hosts retain the vertical fade even in narrow windows. Touch hosts
    /// slide; Web and platform-neutral headless hosts adapt to viewport width.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Runtime host, including an explicitly emulated platform.
    /// - `f32` - Current viewport width in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether to animate both pages edge to edge.
    #[must_use]
    fn is_mobile_transition_mode(platform: PlatformKind, viewport_width: f32) -> bool {
        match platform {
            PlatformKind::Web | PlatformKind::Headless => {
                viewport_width < DESKTOP_LAYOUT_BREAKPOINT
            }
            PlatformKind::MiniApp | PlatformKind::QuickApp | PlatformKind::Wearable => true,
            _ => platform.is_mobile_or_tablet(),
        }
    }

    /// Plays the non-mobile upward fade-glide page transition aligned 1-to-1 with `euv-agent`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Incoming page wrapper node handle.
    fn start_non_mobile_route_enter(tree: &mut SceneTree, wrapper: NodeId) {
        let dur: f32 = motion_duration(MOTION_MICRO_SECS);
        if dur <= 0.0 {
            if let Some(node) = tree.get_node_mut(wrapper) {
                let _: &mut PaintStyle = node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_opacity(1.0)
                    .set_transform(Transform2D::default());
                tree.mark_dirty(wrapper, DIRTY_PAINT);
            }
            return;
        }
        if let Some(node) = tree.get_node_mut(wrapper) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_opacity(0.0)
                .set_transform(Transform2D::new(
                    0.0,
                    ROUTER_NON_MOBILE_ENTER_Y_PX,
                    1.0,
                    1.0,
                    0.0,
                ));
            tree.mark_dirty(wrapper, DIRTY_PAINT);
        }
        let mut transition: NodeTransition = NodeTransition::for_node(wrapper);
        let _: &mut NodeTransition = transition
            .set_duration(dur.max(0.016))
            .set_from_opacity(0.0)
            .set_to_opacity(1.0)
            .set_from_tx(0.0)
            .set_from_ty(ROUTER_NON_MOBILE_ENTER_Y_PX)
            .set_to_tx(0.0)
            .set_to_ty(0.0)
            .set_easing(MOTION_EASE_ENTER);
        tree.start_transition(transition);
    }

    /// Checks in a single early-exit iterative pass whether any node inside `root`'s subtree has attached `Lifecycle` observers.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Subtree root node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one descendant holds a `Lifecycle` observer.
    #[must_use]
    fn subtree_has_lifecycle(tree: &SceneTree, root: NodeId) -> bool {
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(nid) = stack.pop() {
            if let Some(node) = tree.get_node(nid) {
                if !node.lifecycle_observers().is_empty() {
                    return true;
                }
                stack.extend(tree.children_iter(nid));
            }
        }
        false
    }

    /// Lazily mounts the double-back exit snackbar `portal` on first root Back press so zero portals exist at boot.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active build context.
    /// - `NodeId` - Router outlet host container handle.
    /// - `Signal<SafeAreaInsets>` - Active safe-area insets signal.
    /// - `&str` - Prompt message text.
    /// - `&Rc<Cell<Option<NodeId>>>` - Lazy cache cell storing the mounted portal `NodeId`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted exit toast portal handle.
    fn ensure_exit_toast(
        ctx: &Context,
        host: NodeId,
        safe_area_sig: Signal<SafeAreaInsets>,
        prompt_text: &str,
        toast_cell: &Rc<Cell<Option<NodeId>>>,
    ) -> NodeId {
        if let Some(existing) = toast_cell.get() {
            return existing;
        }
        let toast_text: String = prompt_text.to_string();
        let bottom_inset: f32 =
            EXIT_TOAST_BOTTOM_OFFSET + safe_area_sig.get_untracked().get_bottom();
        let mut ctx_local: Context = ctx.clone();
        let toast_node: NodeId = Context::with(ctx.clone(), || {
            let portal_style: Style = style! {
                Layout::Display(Display::None)
                Layout::Position(Position::Fixed)
                Space::Inset(Inset::new(None, Some(0.0), Some(bottom_inset), Some(0.0)))
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Interact::PointerEvents(PointerEvents::None)
                Layout::ZIndex(ZIndex::Layer(Z_INDEX_EXIT_TOAST))
            };
            let toast_tokens: ThemeTokens = live_tokens_untracked(ThemeTokens::default());
            let toast_palette: ThemePalette = toast_tokens.get_palette();
            let toast_geo: ThemeGeometry = toast_tokens.get_geometry();
            let row_style: Style = style! {
                Space::Padding(Edges::symmetric(10.0, 20.0))
                Paint::Background(toast_palette.get_card())
                Paint::Border(Border::new(toast_geo.get_border_width(), toast_palette.get_border()))
                Paint::Radius(Length::Number(EXIT_TOAST_RADIUS))
            };
            let text_style: Style = style! {
                Text::Size(Length::Number(13.5))
                Text::Weight(FontWeight::Medium)
                Text::Color(toast_palette.get_card_foreground())
                Text::Align(TextAlign::Center)
            };
            view! {
                portal {
                    style: portal_style
                    row {
                        style: row_style
                        text {
                            style: text_style
                            { toast_text }
                        }
                    }
                }
            }
        });
        ctx_local.append(host, toast_node);
        toast_cell.set(Some(toast_node));
        toast_node
    }

    /// Enforces `PageLifecycleController` LRU cold-page budgets, disposing evicted frozen wrappers cleanly outside borrows.
    ///
    /// # Arguments
    ///
    /// - `&Rc<RefCell<PageLifecycleController>>` - Shared page lifecycle budget controller.
    /// - `&Rc<RefCell<HashMap<String, EuvCachedPage>>>` - Cached page registry.
    /// - `&SceneHandle` - Retained scene handle.
    /// - `NodeId` - Router outlet host handle.
    /// - `&str` - Currently active route path protected from eviction.
    fn enforce_frozen_lru_budget(
        lifecycle: &Rc<RefCell<PageLifecycleController>>,
        cache: &Rc<RefCell<HashMap<String, EuvCachedPage>>>,
        scene: &SceneHandle,
        host: NodeId,
        active_path: &str,
    ) {
        let evicted_ids: Vec<u64> = lifecycle
            .try_borrow_mut()
            .ok()
            .map(|mut ctrl: RefMut<'_, PageLifecycleController>| {
                ctrl.enforce_budget().get_evicted_page_ids().clone()
            })
            .unwrap_or_default();
        if evicted_ids.is_empty() {
            return;
        }
        let mut evicted_entries: Vec<EuvCachedPage> = Vec::new();
        if let Ok(mut map) = cache.try_borrow_mut() {
            let mut drop_keys: Vec<String> = Vec::new();
            for (path, entry) in map.iter() {
                if path.as_str() != active_path
                    && entry.retention == PageRetention::Freeze
                    && entry.phase == LifecyclePhase::Frozen
                    && evicted_ids.contains(&entry.page_id)
                {
                    drop_keys.push(path.clone());
                }
            }
            for key in drop_keys.into_iter() {
                if let Some(removed) = map.remove(&key) {
                    evicted_entries.push(removed);
                }
            }
        }
        for evicted in evicted_entries.into_iter() {
            scene.remove_and_dispose_child(host, evicted.wrapper);
            evicted.scope.dispose();
        }
    }

    /// Builds a new cached page record with its own `ScrollView` wrapper and reactive ownership `Scope`.
    ///
    /// # Arguments
    ///
    /// - `&EuvOutletMountEnv` - Shared outlet mounting environment.
    /// - `&str` - Target route path to mount.
    /// - `Option<ThemeTokens>` - Active theme tokens.
    /// - `u64` - Active dynamic revision.
    /// - `Edges` - Current per-page scroll wrapper padding.
    /// - `bool` - When `true`, mounts hidden/frozen as an adjacent drag preview without counting as active yet.
    ///
    /// # Returns
    ///
    /// - `EuvCachedPage` - Newly mounted cached page record.
    fn mount_cached_page(
        env: &EuvOutletMountEnv,
        target_path: &str,
        cur_tokens: Option<ThemeTokens>,
        cur_dyn_rev: u64,
        page_pad: Edges,
        as_preview: bool,
    ) -> EuvCachedPage {
        let EuvResolvedRoute {
            matched,
            builder: builder_opt,
            retention: route_ret,
        } = env.router.resolve_with_policy(target_path);
        let fb_c: Rc<dyn Fn(&EuvRouteMatch) -> NodeId> = Rc::clone(&env.fallback);
        let hub_c: Option<DynamicUpdateHub> = env.hub_opt.clone();
        let target_p_c: String = target_path.to_string();
        let (page_scope, page_node): (Scope, NodeId) = Scope::run(|_: Scope| {
            Context::with(env.ctx.clone(), || {
                if let Some(hub) = hub_c.as_ref() {
                    let local_fb: Rc<dyn Fn() -> NodeId> = Rc::new(move || {
                        if let Some(builder) = builder_opt.as_ref() {
                            builder.build(&matched)
                        } else {
                            fb_c(&matched)
                        }
                    });
                    hub.mount_page_or_fallback(&target_p_c, &local_fb)
                } else if let Some(builder) = builder_opt {
                    builder.build(&matched)
                } else {
                    fb_c(&matched)
                }
            })
        });
        let cur_bg: Option<Color> =
            cur_tokens.map(|theme_tokens: ThemeTokens| theme_tokens.get_palette().get_background());
        let host_id: NodeId = env.host;
        let default_ret: PageRetention = env.default_ret;
        let (wrapper, resolved_ret, has_lifecycle): (NodeId, PageRetention, bool) =
            env.scene.with_write(
                |tree: &mut SceneTree| {
                    let comp_ret: Option<PageRetention> =
                        tree.get_node(page_node).and_then(|scene_node: &SceneNode| {
                            scene_node
                                .lifecycle_observers()
                                .last()
                                .map(|height_val: &Rc<dyn Lifecycle>| height_val.retention_policy())
                        });
                    let has_lc: bool = Self::subtree_has_lifecycle(tree, page_node);
                    let mut w_style: Style = Style::default();
                    let w_layout: &mut LayoutStyle = w_style.get_mut_layout();
                    w_layout
                        .set_flex_direction(FlexDirection::Column)
                        .set_width(Length::Percent(100.0))
                        .set_height(Length::Percent(100.0))
                        .set_padding(page_pad)
                        .set_align_items(AlignItems::Center)
                        .set_row_gap(SPACE_LG)
                        .set_column_gap(SPACE_LG)
                        .set_overflow(Overflow::Scroll)
                        .set_z_index(0);
                    if let Some(bg) = cur_bg {
                        w_style.get_mut_paint().set_background(Some(bg));
                    }
                    if as_preview {
                        w_style
                            .get_mut_layout()
                            .set_position(Position::Absolute)
                            .set_top(Some(0.0))
                            .set_right(Some(0.0))
                            .set_bottom(Some(0.0))
                            .set_left(Some(0.0))
                            .set_z_index(2);
                        w_style
                            .get_mut_paint()
                            .set_pointer_events(PointerEvents::None);
                    }
                    let width_val: NodeId = tree.create_scroll_view(w_style);
                    let scene_scroll_clamp: SceneHandle = env.scene.clone();
                    let clamp_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
                        scene_scroll_clamp.with_write(
                            |scene_tree: &mut SceneTree| {
                                if let Some(cur) =
                                    scene_tree
                                        .get_node(width_val)
                                        .map(|target_node: &SceneNode| {
                                            target_node.get_layout_box().get_scroll_offset()
                                        })
                                    && cur.get_x().abs() > 0.01
                                {
                                    scene_tree
                                        .set_scroll_offset(width_val, Point::new(0.0, cur.get_y()));
                                }
                            },
                            (),
                        );
                    }));
                    if let Some(wn) = tree.get_node_mut(width_val) {
                        wn.get_mut_handlers().set_on_scroll(Some(clamp_handler));
                    }
                    tree.attach_scope(width_val, page_scope);
                    tree.append_child(width_val, page_node);
                    tree.append_child(host_id, width_val);
                    (
                        width_val,
                        route_ret.or(comp_ret).unwrap_or(default_ret),
                        has_lc,
                    )
                },
                (NodeId::default(), default_ret, false),
            );
        let page_id: u64 = env
            .lifecycle
            .try_borrow_mut()
            .ok()
            .map(|mut ctrl: RefMut<'_, PageLifecycleController>| {
                let tok: PageGenerationToken = ctrl.register_page(
                    target_path.to_string(),
                    resolved_ret,
                    None,
                    ROUTER_ESTIMATED_PAGE_BYTES,
                    0,
                );
                if as_preview {
                    let _: Vec<u64> = ctrl.freeze_page(tok.get_page_id(), None);
                }
                tok.get_page_id()
            })
            .unwrap_or(0);
        let phase: LifecyclePhase = if as_preview {
            page_scope.freeze();
            LifecyclePhase::Frozen
        } else {
            LifecyclePhase::Active
        };
        EuvCachedPage {
            wrapper,
            page_node,
            scope: page_scope,
            retention: resolved_ret,
            phase,
            applied_tokens: cur_tokens.unwrap_or_default(),
            has_applied_tokens: cur_tokens.is_some(),
            dynamic_rev: cur_dyn_rev,
            activations: if as_preview { 0 } else { 1 },
            page_id,
            has_lifecycle,
            last_host_size: Size::default(),
        }
    }
}

/// Component rendering implementation for [`EuvRouterOutlet`].
impl EuvRouterOutlet {
    /// Renders the lazy lifecycle-managed router outlet into the ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router outlet reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted router outlet container handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let mut host_style: Style = Style::default();
        host_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_width(Length::Percent(100.0))
            .set_height(Length::Percent(100.0))
            .set_min_height(Length::Number(0.0))
            .set_overflow(Overflow::Hidden);
        host_style = self.get_parts().apply_root(host_style, self.get_style());
        let host: NodeId = ctx.view(host_style);
        let router: EuvRouter = self.get_router().clone();
        let route_order: Vec<String> = self.get_route_order().clone();
        let host_platform: PlatformKind = ctx.get_platform();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_area_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let swipe_drag_sig: Signal<f32> = ctx.get_swipe_drag_offset();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let fs_active_sig: Signal<bool> = use_fullscreen_active();
        let ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
        let overlay_count_sig: Signal<usize> = EuvOverlayStack::active_count_signal();
        let fallback: Rc<dyn Fn(&EuvRouteMatch) -> NodeId> = {
            let Self { fallback, .. } = self;
            Rc::clone(fallback)
        };
        let theme_opt: Option<UiThemeState> = {
            let Self { theme, .. } = self;
            theme.clone()
        };
        let page_pad_opt: Option<Signal<Edges>> = {
            let Self { page_padding, .. } = *self;
            page_padding
        };
        if let Some(theme_ref) = theme_opt.as_ref() {
            provide_theme(theme_ref.clone());
        }
        let double_back_enabled: bool = self.get_double_back_exit();
        let exit_prompt_text: String = self.get_exit_prompt().clone();
        let exit_toast_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
        let exit_toast_safe: Rc<Cell<Option<NodeId>>> = Rc::clone(&exit_toast_cell);
        let exit_toast_state: Rc<Cell<Option<NodeId>>> = Rc::clone(&exit_toast_cell);
        let exit_toast_back: Rc<Cell<Option<NodeId>>> = Rc::clone(&exit_toast_cell);
        let exit_toast_route: Rc<Cell<Option<NodeId>>> = Rc::clone(&exit_toast_cell);
        let router_back: EuvRouter = router.clone();
        let sys_back_sig: Signal<u64> = ctx.get_system_back();
        let last_back_seq: Rc<Cell<u64>> = Rc::new(Cell::new(sys_back_sig.get_untracked()));
        let armed_exit_at_ms: Rc<Cell<Option<u64>>> = Rc::new(Cell::new(None));
        let armed_exit_route: Rc<Cell<Option<u64>>> = Rc::clone(&armed_exit_at_ms);
        let armed_exit_state: Rc<Cell<Option<u64>>> = Rc::clone(&armed_exit_at_ms);
        let toast_visible: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let toast_visible_route: Rc<Cell<bool>> = Rc::clone(&toast_visible);
        let toast_visible_state: Rc<Cell<bool>> = Rc::clone(&toast_visible);
        let (hub_opt, default_ret): (Option<DynamicUpdateHub>, PageRetention) = router
            .get_inner()
            .try_borrow()
            .ok()
            .map(|green_val: Ref<'_, EuvRouterInner>| {
                (
                    green_val.dynamic_hub.clone(),
                    green_val.get_default_retention(),
                )
            })
            .unwrap_or((None, PageRetention::Freeze));
        let path_sig: Signal<String> = router.get_current_path();
        let ctx_spawn: Context = ctx.clone();
        let ctx_drag: Context = ctx.clone();
        let ctx_back: Context = ctx.clone();
        let scene: SceneHandle = ctx.get_scene().clone();
        let scene_drag: SceneHandle = scene.clone();
        let scene_pad: SceneHandle = scene.clone();
        let scene_back: SceneHandle = scene.clone();
        let cache: Rc<RefCell<HashMap<String, EuvCachedPage>>> =
            Rc::new(RefCell::new(HashMap::new()));
        let lifecycle_ctrl: Rc<RefCell<PageLifecycleController>> = Rc::new(RefCell::new(
            PageLifecycleController::with_budget(PageBudgetPolicy::new(
                ROUTER_DEFAULT_MAX_FROZEN_PAGES,
                ROUTER_MAX_RETAINED_BYTES,
                ROUTER_MAX_SNAPSHOT_BYTES,
            )),
        ));
        let active_key_cell: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let drag_preview_cell: Rc<RefCell<Option<EuvDragPreviewState>>> =
            Rc::new(RefCell::new(None));
        let released_drag_cell: Rc<RefCell<Option<EuvDragPreviewState>>> =
            Rc::new(RefCell::new(None));
        let has_stray_siblings: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let has_stray_drag: Rc<Cell<bool>> = Rc::clone(&has_stray_siblings);
        let has_stray_route: Rc<Cell<bool>> = Rc::clone(&has_stray_siblings);
        let cache_cleanup: Rc<RefCell<HashMap<String, EuvCachedPage>>> = Rc::clone(&cache);
        let cache_pad: Rc<RefCell<HashMap<String, EuvCachedPage>>> = Rc::clone(&cache);
        let cache_drag: Rc<RefCell<HashMap<String, EuvCachedPage>>> = Rc::clone(&cache);
        let active_key_drag: Rc<RefCell<Option<String>>> = Rc::clone(&active_key_cell);
        let drag_preview_route: Rc<RefCell<Option<EuvDragPreviewState>>> =
            Rc::clone(&drag_preview_cell);
        let released_drag_route: Rc<RefCell<Option<EuvDragPreviewState>>> =
            Rc::clone(&released_drag_cell);
        let lifecycle_route: Rc<RefCell<PageLifecycleController>> = Rc::clone(&lifecycle_ctrl);
        let mount_env: EuvOutletMountEnv = EuvOutletMountEnv {
            router: router.clone(),
            fallback: Rc::clone(&fallback),
            hub_opt: hub_opt.clone(),
            default_ret,
            ctx: ctx_spawn,
            scene: scene.clone(),
            host,
            lifecycle: Rc::clone(&lifecycle_ctrl),
        };
        let mount_env_drag: EuvOutletMountEnv = EuvOutletMountEnv {
            router: router.clone(),
            fallback,
            hub_opt: hub_opt.clone(),
            default_ret,
            ctx: ctx_drag,
            scene: scene_drag.clone(),
            host,
            lifecycle: lifecycle_ctrl,
        };
        let hub_drag: Option<DynamicUpdateHub> = hub_opt.clone();
        let theme_drag: Option<UiThemeState> = theme_opt.clone();
        let route_order_drag: Vec<String> = route_order.clone();
        let (outlet_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                if let Ok(mut map) = cache_cleanup.try_borrow_mut() {
                    for (_, entry) in map.drain() {
                        entry.scope.dispose();
                    }
                }
            });
            if let Some(pad_sig) = page_pad_opt {
                let _: Effect = Effect::new(move || {
                    let pad: Edges = pad_sig.get();
                    let wrappers: Vec<NodeId> = cache_pad
                        .try_borrow()
                        .ok()
                        .map(|text_value: Ref<'_, HashMap<String, EuvCachedPage>>| {
                            text_value
                                .values()
                                .map(|event_ref: &EuvCachedPage| event_ref.wrapper)
                                .collect()
                        })
                        .unwrap_or_default();
                    if wrappers.is_empty() {
                        return;
                    }
                    scene_pad.with_write(
                        |tree: &mut SceneTree| {
                            for wid in wrappers.into_iter() {
                                if let Some(node) = tree.get_node_mut(wid) {
                                    node.get_mut_style().get_mut_layout().set_padding(pad);
                                    let dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                    tree.mark_dirty(wid, dirty | DIRTY_PAINT);
                                }
                            }
                        },
                        (),
                    );
                });
            }
            if double_back_enabled {
                let scene_toast_safe: SceneHandle = scene.clone();
                let _: Effect = Effect::new(move || {
                    let safe: SafeAreaInsets = safe_area_sig.get();
                    if let Some(tid) = exit_toast_safe.get() {
                        scene_toast_safe.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(item_count) = tree.get_node_mut(tid) {
                                    item_count.get_mut_style().get_mut_layout().set_bottom(Some(
                                        EXIT_TOAST_BOTTOM_OFFSET + safe.get_bottom(),
                                    ));
                                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                    tree.mark_dirty(tid, dirty_l | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                });
                let scene_toast_state: SceneHandle = scene.clone();
                let _: Effect = Effect::new(move || {
                    if app_state_sig.get() != AppState::Active {
                        armed_exit_state.set(None);
                        if toast_visible_state.replace(false)
                            && let Some(tid) = exit_toast_state.get()
                        {
                            scene_toast_state.with_write(
                                |tree: &mut SceneTree| {
                                    tree.cancel_subtree_transitions(tid);
                                    if let Some(node_entry) = tree.get_node_mut(tid) {
                                        let computed_style: &mut Style = node_entry.get_mut_style();
                                        computed_style.get_mut_layout().set_display(Display::None);
                                        computed_style
                                            .get_mut_paint()
                                            .set_opacity(1.0)
                                            .set_transform(Transform2D::default());
                                    }
                                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                    tree.mark_dirty(tid, dirty_l | DIRTY_PAINT);
                                },
                                (),
                            );
                        }
                    }
                });
            }
            let _: Effect = Effect::new(move || {
                let raw_dx: f32 = swipe_drag_sig.get();
                let app_state: AppState = app_state_sig.get();
                let is_fullscreen: bool = fs_active_sig.get() || ctx_fs_sig.get();
                let overlay_count: usize = overlay_count_sig.get();
                if route_order_drag.is_empty()
                    || overlay_count > 0
                    || is_fullscreen
                    || app_state != AppState::Active
                {
                    let prev_drag_opt: Option<EuvDragPreviewState> =
                        drag_preview_cell.try_borrow_mut().ok().and_then(
                            |mut geometry_val: RefMut<'_, Option<EuvDragPreviewState>>| {
                                geometry_val.take()
                            },
                        );
                    let rel_drag_opt: Option<EuvDragPreviewState> = released_drag_cell
                        .try_borrow_mut()
                        .ok()
                        .and_then(|mut group_val: RefMut<'_, Option<EuvDragPreviewState>>| {
                            group_val.take()
                        });
                    let cur_path_opt: Option<String> = active_key_drag
                        .try_borrow()
                        .ok()
                        .and_then(|ak: Ref<'_, Option<String>>| ak.clone());
                    let active_w: Option<NodeId> =
                        cur_path_opt.as_ref().and_then(|label_str: &String| {
                            cache_drag.try_borrow().ok().and_then(
                                |content_text: Ref<'_, HashMap<String, EuvCachedPage>>| {
                                    content_text
                                        .get(label_str)
                                        .map(|error_val: &EuvCachedPage| error_val.wrapper)
                                },
                            )
                        });
                    let extra_wrappers: Vec<NodeId> = if app_state != AppState::Active {
                        cache_drag
                            .try_borrow()
                            .ok()
                            .map(|matrix_elems: Ref<'_, HashMap<String, EuvCachedPage>>| {
                                matrix_elems
                                    .iter()
                                    .filter(|(entry_index, _): &(&String, &EuvCachedPage)| {
                                        cur_path_opt.as_deref() != Some(entry_index.as_str())
                                    })
                                    .map(|(_, entry_ref): (&String, &EuvCachedPage)| {
                                        entry_ref.wrapper
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                    let had_drag: bool = prev_drag_opt.is_some() || rel_drag_opt.is_some();
                    if had_drag || !extra_wrappers.is_empty() {
                        scene_drag.with_write(
                            |tree: &mut SceneTree| {
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                if had_drag && let Some(aw) = active_w {
                                    tree.cancel_node_transitions(aw);
                                    if let Some(normal_vec) = tree.get_node_mut(aw) {
                                        let element_style: &mut Style = normal_vec.get_mut_style();
                                        element_style
                                            .get_mut_layout()
                                            .set_display(Display::Flex)
                                            .set_position(Position::Relative)
                                            .set_top(None)
                                            .set_right(None)
                                            .set_bottom(None)
                                            .set_left(None)
                                            .set_z_index(0);
                                        element_style
                                            .get_mut_paint()
                                            .set_pointer_events(PointerEvents::Auto)
                                            .set_opacity(1.0)
                                            .set_transform(Transform2D::default());
                                        tree.mark_dirty(aw, dirty_l | DIRTY_PAINT);
                                    }
                                }
                                for tw in prev_drag_opt
                                    .iter()
                                    .map(|delta_val: &EuvDragPreviewState| delta_val.target_wrapper)
                                    .chain(rel_drag_opt.iter().map(
                                        |distance_val: &EuvDragPreviewState| {
                                            distance_val.target_wrapper
                                        },
                                    ))
                                    .chain(extra_wrappers)
                                {
                                    if Some(tw) == active_w {
                                        continue;
                                    }
                                    tree.cancel_subtree_transitions(tw);
                                    if let Some(pn) = tree.get_node_mut(tw) {
                                        let resolved_style: &mut Style = pn.get_mut_style();
                                        resolved_style.get_mut_layout().set_display(Display::None);
                                        resolved_style
                                            .get_mut_paint()
                                            .set_pointer_events(PointerEvents::None)
                                            .set_opacity(1.0)
                                            .set_transform(Transform2D::default());
                                        tree.mark_dirty(tw, dirty_l | DIRTY_PAINT);
                                    }
                                }
                            },
                            (),
                        );
                    }
                    return;
                }
                let cur_path_opt: Option<String> = active_key_drag.try_borrow().ok().and_then(
                    |text_value_primary: Ref<'_, Option<String>>| text_value_primary.clone(),
                );
                let Some(cur_path) = cur_path_opt else {
                    return;
                };
                let cur_wrapper_opt: Option<NodeId> = cache_drag.try_borrow().ok().and_then(
                    |metric_val: Ref<'_, HashMap<String, EuvCachedPage>>| {
                        metric_val
                            .get(&cur_path)
                            .map(|edge_vec: &EuvCachedPage| edge_vec.wrapper)
                    },
                );
                let Some(active_wrapper) = cur_wrapper_opt else {
                    return;
                };
                let width_val: f32 = Self::resolve_slide_width(&scene_drag, host, vp_sig);
                if raw_dx.abs() > 1.0 {
                    let cur_idx_opt: Option<usize> = route_order_drag
                        .iter()
                        .position(|red_val: &String| red_val.as_str() == cur_path.as_str());
                    let Some(cur_idx) = cur_idx_opt else {
                        return;
                    };
                    let (dir, adj_opt, clamped_dx): (f32, Option<String>, f32) = if raw_dx < 0.0 {
                        (
                            1.0,
                            route_order_drag
                                .get(cur_idx + 1)
                                .filter(|path: &&String| !path.is_empty())
                                .cloned(),
                            raw_dx.clamp(-width_val, 0.0),
                        )
                    } else {
                        let prev_r: Option<String> =
                            cur_idx.checked_sub(1).and_then(|item_index: usize| {
                                route_order_drag
                                    .get(item_index)
                                    .filter(|path: &&String| !path.is_empty())
                                    .cloned()
                            });
                        (-1.0, prev_r, raw_dx.clamp(0.0, width_val))
                    };
                    let Some(adj_path) = adj_opt else {
                        return;
                    };
                    if let Some(old_rel) = released_drag_cell.try_borrow_mut().ok().and_then(
                        |mut green_val_primary: RefMut<'_, Option<EuvDragPreviewState>>| {
                            green_val_primary.take()
                        },
                    ) && old_rel.target_path != adj_path
                        && old_rel.target_wrapper != active_wrapper
                    {
                        let old_tw: NodeId = old_rel.target_wrapper;
                        scene_drag.with_write(
                            |tree: &mut SceneTree| {
                                tree.cancel_subtree_transitions(old_tw);
                                if let Some(total_len) = tree.get_node_mut(old_tw) {
                                    let node_style: &mut Style = total_len.get_mut_style();
                                    node_style.get_mut_layout().set_display(Display::None);
                                    node_style
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None)
                                        .set_transform(Transform2D::default());
                                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                    tree.mark_dirty(old_tw, dirty_l | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                    let prev_preview_opt: Option<EuvDragPreviewState> =
                        drag_preview_cell.try_borrow().ok().and_then(
                            |green_val_secondary: Ref<'_, Option<EuvDragPreviewState>>| {
                                green_val_secondary.clone()
                            },
                        );
                    let starting_new_drag_preview: bool = prev_preview_opt
                        .as_ref()
                        .is_none_or(|prev: &EuvDragPreviewState| prev.target_path != adj_path);
                    if starting_new_drag_preview {
                        request_shell_chrome_pre_reveal(false);
                    }
                    if let Some(old_prev) = prev_preview_opt.as_ref()
                        && old_prev.target_path != adj_path
                    {
                        let old_tw: NodeId = old_prev.target_wrapper;
                        scene_drag.with_write(
                            |tree: &mut SceneTree| {
                                tree.cancel_subtree_transitions(old_tw);
                                if let Some(item_count_primary) = tree.get_node_mut(old_tw) {
                                    let active_style: &mut Style =
                                        item_count_primary.get_mut_style();
                                    active_style.get_mut_layout().set_display(Display::None);
                                    active_style
                                        .get_mut_paint()
                                        .set_transform(Transform2D::default());
                                    tree.mark_dirty(old_tw, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                    let cur_tokens: Option<ThemeTokens> =
                        theme_drag.as_ref().map(|blend_factor: &UiThemeState| {
                            ReactiveRuntime::untracked(|| blend_factor.get_tokens().get())
                        });
                    let cur_pad: Edges = page_pad_opt
                        .map(|source_val: Signal<Edges>| source_val.get_untracked())
                        .unwrap_or_default();
                    let cur_dyn_rev: u64 = hub_drag
                        .as_ref()
                        .map(|height_val: &DynamicUpdateHub| {
                            height_val.page_revision_signal(&adj_path).get_untracked()
                        })
                        .unwrap_or(0);
                    let existing_adj: Option<(NodeId, Option<ThemeTokens>)> = cache_drag
                        .try_borrow()
                        .ok()
                        .and_then(|mid_val: Ref<'_, HashMap<String, EuvCachedPage>>| {
                            mid_val
                                .get(&adj_path)
                                .map(|event_ref_primary: &EuvCachedPage| {
                                    let prev: Option<ThemeTokens> =
                                        if event_ref_primary.has_applied_tokens {
                                            Some(event_ref_primary.applied_tokens)
                                        } else {
                                            None
                                        };
                                    (event_ref_primary.wrapper, prev)
                                })
                        });
                    let adj_wrapper: NodeId = match existing_adj {
                        Some((tw, prev_tok)) => {
                            if let (Some(old_t), Some(new_t)) = (prev_tok, cur_tokens)
                                && old_t != new_t
                            {
                                scene_drag.with_write(
                                    |tree: &mut SceneTree| {
                                        remap_subtree_theme_in_place(tree, tw, old_t, new_t);
                                    },
                                    (),
                                );
                                if let Ok(mut map) = cache_drag.try_borrow_mut()
                                    && let Some(entry) = map.get_mut(&adj_path)
                                {
                                    entry.applied_tokens = new_t;
                                    entry.has_applied_tokens = true;
                                }
                            }
                            tw
                        }
                        None => {
                            let built: EuvCachedPage = Self::mount_cached_page(
                                &mount_env_drag,
                                &adj_path,
                                cur_tokens,
                                cur_dyn_rev,
                                cur_pad,
                                true,
                            );
                            let tw: NodeId = built.wrapper;
                            if let Ok(mut map) = cache_drag.try_borrow_mut() {
                                let _: Option<EuvCachedPage> = map.insert(adj_path.clone(), built);
                            }
                            sync_shell_chrome_scroll_observers();
                            tw
                        }
                    };
                    let adj_tx: f32 = clamped_dx + dir * width_val;
                    scene_drag.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(active_wrapper);
                            tree.cancel_subtree_transitions(adj_wrapper);
                            if let Some(an) = tree.get_node_mut(active_wrapper) {
                                an.get_mut_style()
                                    .get_mut_paint()
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::new(
                                        clamped_dx, 0.0, 1.0, 1.0, 0.0,
                                    ));
                                tree.mark_dirty(active_wrapper, DIRTY_COMPOSITE);
                            }
                            if let Some(pn) = tree.get_node_mut(adj_wrapper) {
                                let state_val: &mut Style = pn.get_mut_style();
                                let was_hidden: bool =
                                    state_val.get_layout().get_display() == Display::None;
                                state_val
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_position(Position::Absolute)
                                    .set_top(Some(0.0))
                                    .set_right(Some(0.0))
                                    .set_bottom(Some(0.0))
                                    .set_left(Some(0.0))
                                    .set_z_index(2);
                                state_val
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None)
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::new(adj_tx, 0.0, 1.0, 1.0, 0.0));
                                let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                let mask: u16 = if was_hidden {
                                    layout_dirty | DIRTY_PAINT
                                } else {
                                    DIRTY_COMPOSITE
                                };
                                tree.mark_dirty(adj_wrapper, mask);
                            }
                        },
                        (),
                    );
                    if let Ok(mut slot) = drag_preview_cell.try_borrow_mut() {
                        *slot = Some(EuvDragPreviewState {
                            target_path: adj_path,
                            target_wrapper: adj_wrapper,
                            direction: dir,
                            offset_x: clamped_dx,
                            width: width_val,
                        });
                    }
                    has_stray_drag.set(true);
                } else if let Some(released) = drag_preview_cell.try_borrow_mut().ok().and_then(
                    |mut green_val_next: RefMut<'_, Option<EuvDragPreviewState>>| {
                        green_val_next.take()
                    },
                ) {
                    let frac: f32 =
                        (released.offset_x.abs() / released.width.max(1.0)).clamp(0.2, 1.0);
                    let cancel_base: f32 = motion_duration(MOTION_STANDARD_SECS);
                    let cancel_dur: f32 =
                        (cancel_base * frac).clamp(cancel_base.min(0.10), cancel_base);
                    let start_adj_x: f32 = released.offset_x + released.direction * released.width;
                    let end_adj_x: f32 = released.direction * released.width;
                    if let Ok(mut rel_slot) = released_drag_cell.try_borrow_mut() {
                        *rel_slot = Some(released.clone());
                    }
                    scene_drag.with_write(
                        |tree: &mut SceneTree| {
                            tree.start_transition(
                                *NodeTransition::slide_fade(
                                    active_wrapper,
                                    Point::new(released.offset_x, 0.0),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    cancel_dur,
                                    false,
                                )
                                .set_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                *NodeTransition::slide_fade(
                                    released.target_wrapper,
                                    Point::new(start_adj_x, 0.0),
                                    Point::new(end_adj_x, 0.0),
                                    1.0,
                                    1.0,
                                    cancel_dur,
                                    true,
                                )
                                .set_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            });
            let _: Effect = Effect::new(move || {
                let seq: u64 = sys_back_sig.get();
                if seq != last_back_seq.replace(seq) {
                    let consumed: bool = router_back.handle_system_back();
                    if consumed {
                        armed_exit_at_ms.set(None);
                        if toast_visible.replace(false)
                            && let Some(tid) = exit_toast_back.get()
                        {
                            scene_back.with_write(
                                |tree: &mut SceneTree| {
                                    if let Some(item_count_secondary) = tree.get_node_mut(tid) {
                                        item_count_secondary
                                            .get_mut_style()
                                            .get_mut_layout()
                                            .set_display(Display::None);
                                    }
                                    tree.cancel_subtree_transitions(tid);
                                    tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                                },
                                (),
                            );
                        }
                    } else if double_back_enabled {
                        let now_ms: u64 = ctx_back.elapsed_ms();
                        let second_press: bool = armed_exit_at_ms
                            .get()
                            .map(|prev: u64| {
                                now_ms.saturating_sub(prev) <= DOUBLE_BACK_EXIT_WINDOW_MS
                            })
                            .unwrap_or(false);
                        if second_press {
                            armed_exit_at_ms.set(None);
                            if toast_visible.replace(false)
                                && let Some(tid) = exit_toast_back.get()
                            {
                                scene_back.with_write(
                                    |tree: &mut SceneTree| {
                                        if let Some(item_count_next) = tree.get_node_mut(tid) {
                                            item_count_next
                                                .get_mut_style()
                                                .get_mut_layout()
                                                .set_display(Display::None);
                                        }
                                        tree.cancel_subtree_transitions(tid);
                                        tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                                    },
                                    (),
                                );
                            }
                            ctx_back.request_exit();
                        } else {
                            armed_exit_at_ms.set(Some(now_ms));
                            let handled_by_os: bool = SystemCapabilities::dispatch_native_action(
                                NATIVE_ACTION_TOAST,
                                &exit_prompt_text,
                                "",
                            );
                            if !handled_by_os {
                                let tid: NodeId = Self::ensure_exit_toast(
                                    &ctx_back,
                                    host,
                                    safe_area_sig,
                                    exit_prompt_text.as_str(),
                                    &exit_toast_back,
                                );
                                toast_visible.set(true);
                                scene_back.with_write(
                                    |tree: &mut SceneTree| {
                                        if let Some(item_count_alt) = tree.get_node_mut(tid) {
                                            let computed_style_primary: &mut Style =
                                                item_count_alt.get_mut_style();
                                            computed_style_primary
                                                .get_mut_layout()
                                                .set_display(Display::Flex);
                                            computed_style_primary.get_mut_paint().set_opacity(1.0);
                                        }
                                        tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                                        let mut fade_tr: NodeTransition = NodeTransition::fade(
                                            tid,
                                            1.0,
                                            0.0,
                                            motion_duration(MOTION_STANDARD_SECS),
                                            true,
                                        );
                                        let _: &mut NodeTransition = fade_tr
                                            .set_delay(DOUBLE_BACK_TOAST_HOLD_SECS)
                                            .set_easing(MOTION_EASE_EXIT);
                                        tree.start_transition(fade_tr);
                                    },
                                    (),
                                );
                            }
                        }
                    }
                }
            });
            Effect::new(move || {
                let active_path: String = path_sig.get();
                let cur_tokens: Option<ThemeTokens> = theme_opt
                    .as_ref()
                    .map(|time_step: &UiThemeState| time_step.get_tokens().get());
                let cur_dyn_rev: u64 = hub_opt
                    .as_ref()
                    .map(|span_height: &DynamicUpdateHub| {
                        let _routes_rev: u64 = span_height.routes_signal().get();
                        span_height.page_revision_signal(&active_path).get()
                    })
                    .unwrap_or(0);
                let (route_changed, prev_path_opt): (bool, Option<String>) = active_key_cell
                    .try_borrow()
                    .ok()
                    .map(|text_value_secondary: Ref<'_, Option<String>>| {
                        let changed: bool =
                            text_value_secondary.as_deref() != Some(active_path.as_str());
                        if changed {
                            (true, text_value_secondary.clone())
                        } else {
                            (false, None)
                        }
                    })
                    .unwrap_or((true, None));
                let active_drag_opt: Option<EuvDragPreviewState> = drag_preview_route
                    .try_borrow_mut()
                    .ok()
                    .and_then(
                        |mut green_val_alt: RefMut<'_, Option<EuvDragPreviewState>>| {
                            green_val_alt.take()
                        },
                    )
                    .or_else(|| {
                        released_drag_route.try_borrow_mut().ok().and_then(
                            |mut green_val_inner: RefMut<'_, Option<EuvDragPreviewState>>| {
                                green_val_inner.take()
                            },
                        )
                    });
                if route_changed {
                    if prev_path_opt.is_some() {
                        request_shell_chrome_pre_reveal(true);
                        let _: usize = EuvOverlayStack::dismiss_all();
                    }
                    armed_exit_route.set(None);
                    if toast_visible_route.replace(false)
                        && let Some(tid) = exit_toast_route.get()
                    {
                        scene.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(item_count_inner) = tree.get_node_mut(tid)
                                    && item_count_inner.style_ref().get_layout().get_display()
                                        != Display::None
                                {
                                    item_count_inner
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(Display::None);
                                    tree.cancel_subtree_transitions(tid);
                                    tree.mark_dirty(tid, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                }
                let slide_dir: f32 = if route_changed && let Some(prev_p) = prev_path_opt.as_deref()
                {
                    let from_idx: Option<usize> = route_order
                        .iter()
                        .position(|radius_val: &String| radius_val.as_str() == prev_p);
                    let to_idx: Option<usize> = route_order
                        .iter()
                        .position(|rect_val: &String| rect_val.as_str() == active_path.as_str());
                    match (from_idx, to_idx) {
                        (Some(alpha_val), Some(blue_val)) if blue_val > alpha_val => 1.0,
                        (Some(first_val), Some(byte_val)) if byte_val < first_val => -1.0,
                        _ => {
                            let reg_dir: Option<f32> = router
                                .get_inner()
                                .try_borrow()
                                .ok()
                                .and_then(|green_val_local: Ref<'_, EuvRouterInner>| {
                                    let pa: Option<usize> = green_val_local
                                        .get_routes()
                                        .iter()
                                        .position(|depth_val: &EuvRouteDef| {
                                            depth_val.get_pattern() == prev_p
                                        });
                                    let pb: Option<usize> = green_val_local
                                        .get_routes()
                                        .iter()
                                        .position(|datum_val: &EuvRouteDef| {
                                            datum_val.get_pattern().as_str() == active_path.as_str()
                                        });
                                    match (pa, pb) {
                                        (Some(area_val), Some(bounds_val))
                                            if bounds_val > area_val =>
                                        {
                                            Some(1.0)
                                        }
                                        (Some(alpha_val_primary), Some(second_val))
                                            if second_val < alpha_val_primary =>
                                        {
                                            Some(-1.0)
                                        }
                                        _ => None,
                                    }
                                });
                            reg_dir.unwrap_or(1.0)
                        }
                    }
                } else {
                    0.0
                };
                let (leave_entry, cached_hit): (Option<EuvCachedPage>, Option<EuvCachedPage>) =
                    cache
                        .try_borrow_mut()
                        .ok()
                        .map(|mut map: RefMut<'_, HashMap<String, EuvCachedPage>>| {
                            let leave: Option<EuvCachedPage> = if route_changed
                                && let Some(prev_path) = prev_path_opt.as_deref()
                            {
                                let ret: PageRetention = map
                                    .get(prev_path)
                                    .map(|event_ref_secondary: &EuvCachedPage| {
                                        event_ref_secondary.retention
                                    })
                                    .unwrap_or(default_ret);
                                if ret == PageRetention::Destroy {
                                    map.remove(prev_path)
                                } else if let Some(entry) = map.get_mut(prev_path) {
                                    entry.phase = if ret == PageRetention::Freeze {
                                        LifecyclePhase::Frozen
                                    } else {
                                        LifecyclePhase::Mounted
                                    };
                                    Some(entry.clone())
                                } else {
                                    None
                                }
                            } else {
                                None
                            };
                            let hit: Option<EuvCachedPage> = map.get(&active_path).cloned();
                            (leave, hit)
                        })
                        .unwrap_or((None, None));
                let reusable: bool = cached_hit
                    .as_ref()
                    .map(|event_ref_next: &EuvCachedPage| event_ref_next.dynamic_rev == cur_dyn_rev)
                    .unwrap_or(false);
                let use_mobile_slide: bool = active_drag_opt.is_some()
                    || Self::is_mobile_transition_mode(
                        host_platform,
                        vp_sig.get_untracked().get_width(),
                    );
                let fast_fused_swap: bool = route_changed
                    && reusable
                    && cached_hit.is_some()
                    && matches!(
                        leave_entry
                            .as_ref()
                            .map(|event_ref_alt: &EuvCachedPage| event_ref_alt.retention),
                        Some(PageRetention::Freeze | PageRetention::Alive)
                    );
                if fast_fused_swap
                    && let (Some(prev_entry), Some(hit)) =
                        (leave_entry.as_ref(), cached_hit.as_ref())
                {
                    let prev_tok_opt: Option<ThemeTokens> = if hit.has_applied_tokens {
                        Some(hit.applied_tokens)
                    } else {
                        None
                    };
                    let theme_changed: bool = prev_tok_opt != cur_tokens;
                    let has_sys_hooks: bool = SystemEventSubscription::has_any_hooks();
                    if prev_entry.has_lifecycle || has_sys_hooks {
                        mount_env.ctx.emit_subtree_disappear(prev_entry.wrapper);
                    }
                    if prev_entry.retention == PageRetention::Freeze {
                        prev_entry.scope.freeze();
                    }
                    let EuvFusedSwapState {
                        prev_obs,
                        page_obs,
                        prev_scroll,
                        host_size,
                    } = scene.with_write(
                        |tree: &mut SceneTree| {
                            let has_trans: bool = tree.has_active_transitions();
                            let prev_off: Point = tree
                                .get_node(prev_entry.wrapper)
                                .map(|scene_node: &SceneNode| {
                                    scene_node.get_layout_box().get_scroll_offset()
                                })
                                .unwrap_or_default();
                            let cur_slide_w: f32 = if slide_dir.abs() > 0.01 {
                                tree.node_screen_bounds(host)
                                    .map(|rect: Rect| rect.get_width())
                                    .filter(|span_width: &f32| *span_width > 40.0)
                                    .unwrap_or_else(|| {
                                        vp_sig.get_untracked().get_width().max(320.0)
                                    })
                            } else {
                                0.0
                            };
                            let (slide_w, start_exit_tx, start_enter_tx, slide_dur): (
                                f32,
                                f32,
                                f32,
                                f32,
                            ) = if slide_dir.abs() > 0.01 {
                                if let Some(drag) = active_drag_opt.as_ref()
                                    && drag.target_path == active_path
                                    && (drag.direction - slide_dir).abs() < 0.01
                                {
                                    let w_used: f32 = drag.width.max(cur_slide_w);
                                    let rem: f32 = (1.0 - (drag.offset_x.abs() / w_used.max(1.0)))
                                        .clamp(0.15, 1.0);
                                    let slide_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                                    let dur: f32 =
                                        (slide_base * rem).clamp(slide_base.min(0.10), slide_base);
                                    (
                                        cur_slide_w,
                                        drag.offset_x,
                                        drag.offset_x + slide_dir * w_used,
                                        dur,
                                    )
                                } else {
                                    if let Some(stray) = active_drag_opt.as_ref()
                                        && stray.target_path != active_path
                                    {
                                        let node_id: NodeId = stray.target_wrapper;
                                        if has_trans {
                                            tree.cancel_subtree_transitions(node_id);
                                        }
                                        if let Some(item_count_local) = tree.get_node_mut(node_id) {
                                            let computed_style_secondary: &mut Style =
                                                item_count_local.get_mut_style();
                                            computed_style_secondary
                                                .get_mut_layout()
                                                .set_display(Display::None)
                                                .set_z_index(0);
                                            computed_style_secondary
                                                .get_mut_paint()
                                                .set_transform(Transform2D::default());
                                            tree.mark_dirty(node_id, DIRTY_LAYOUT | DIRTY_PAINT);
                                        }
                                    }
                                    let slide_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                                    (cur_slide_w, 0.0, slide_dir * cur_slide_w, slide_base)
                                }
                            } else {
                                let slide_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                                (0.0, 0.0, 0.0, slide_base)
                            };
                            let mut coupled_exit: NodeTransition = NodeTransition::slide_fade(
                                prev_entry.wrapper,
                                Point::new(start_exit_tx, 0.0),
                                Point::new(-slide_dir * slide_w, 0.0),
                                1.0,
                                1.0,
                                slide_dur,
                                true,
                            );
                            let _: &mut NodeTransition = coupled_exit.set_easing(MOTION_EASE_EXIT);
                            let leaving_obs: Vec<(NodeId, Rc<dyn Lifecycle>)> =
                                if prev_entry.retention == PageRetention::Freeze {
                                    let obs: Vec<(NodeId, Rc<dyn Lifecycle>)> =
                                        if prev_entry.has_lifecycle {
                                            tree.collect_subtree_lifecycles(prev_entry.wrapper)
                                        } else {
                                            Vec::new()
                                        };
                                    if let Some(prev_key) = prev_path_opt.as_deref()
                                        && let Ok(mut reg) =
                                            router.get_retained_layers().try_borrow_mut()
                                    {
                                        let _: RetainedScrollLayer = reg.capture_page_state(
                                            tree,
                                            prev_key,
                                            prev_entry.wrapper,
                                            0.0,
                                        );
                                    }
                                    if has_trans {
                                        tree.cancel_node_transitions(prev_entry.wrapper);
                                    }
                                    if use_mobile_slide {
                                        if let Some(item_count_cur) =
                                            tree.get_node_mut(prev_entry.wrapper)
                                        {
                                            let computed_style_next: &mut Style =
                                                item_count_cur.get_mut_style();
                                            computed_style_next
                                                .get_mut_layout()
                                                .set_position(Position::Absolute)
                                                .set_top(Some(0.0))
                                                .set_right(Some(0.0))
                                                .set_bottom(Some(0.0))
                                                .set_left(Some(0.0))
                                                .set_z_index(0);
                                            computed_style_next
                                                .get_mut_paint()
                                                .set_pointer_events(PointerEvents::None);
                                        }
                                        let mut hide_exit: NodeTransition = coupled_exit;
                                        let _: &mut NodeTransition =
                                            hide_exit.set_hide_on_complete(true);
                                        tree.start_transition(hide_exit);
                                    } else if let Some(item_count_cur) =
                                        tree.get_node_mut(prev_entry.wrapper)
                                    {
                                        let computed_style_next: &mut Style =
                                            item_count_cur.get_mut_style();
                                        computed_style_next
                                            .get_mut_layout()
                                            .set_display(Display::None)
                                            .set_position(Position::Relative)
                                            .set_top(None)
                                            .set_right(None)
                                            .set_bottom(None)
                                            .set_left(None)
                                            .set_z_index(0);
                                        computed_style_next
                                            .get_mut_paint()
                                            .set_pointer_events(PointerEvents::None)
                                            .set_opacity(1.0)
                                            .set_transform(Transform2D::default());
                                    }
                                    tree.mark_dirty(prev_entry.wrapper, DIRTY_LAYOUT | DIRTY_PAINT);
                                    obs
                                } else {
                                    if has_trans {
                                        tree.cancel_node_transitions(prev_entry.wrapper);
                                    }
                                    if use_mobile_slide {
                                        if let Some(item_count_slot) =
                                            tree.get_node_mut(prev_entry.wrapper)
                                        {
                                            let computed_style_alt: &mut Style =
                                                item_count_slot.get_mut_style();
                                            computed_style_alt
                                                .get_mut_layout()
                                                .set_position(Position::Absolute)
                                                .set_top(Some(0.0))
                                                .set_right(Some(0.0))
                                                .set_bottom(Some(0.0))
                                                .set_left(Some(0.0))
                                                .set_z_index(0);
                                            computed_style_alt
                                                .get_mut_paint()
                                                .set_pointer_events(PointerEvents::None)
                                                .set_opacity(1.0);
                                        }
                                        tree.start_transition(coupled_exit);
                                    } else if let Some(item_count_slot) =
                                        tree.get_node_mut(prev_entry.wrapper)
                                    {
                                        let computed_style_alt: &mut Style =
                                            item_count_slot.get_mut_style();
                                        computed_style_alt
                                            .get_mut_layout()
                                            .set_display(Display::None)
                                            .set_position(Position::Relative)
                                            .set_top(None)
                                            .set_right(None)
                                            .set_bottom(None)
                                            .set_left(None)
                                            .set_z_index(0);
                                        computed_style_alt
                                            .get_mut_paint()
                                            .set_pointer_events(PointerEvents::None)
                                            .set_opacity(1.0)
                                            .set_transform(Transform2D::default());
                                    }
                                    tree.mark_dirty(prev_entry.wrapper, DIRTY_LAYOUT | DIRTY_PAINT);
                                    Vec::new()
                                };
                            let prev_had_focus: bool = tree.get_focus().focused_node().is_some();
                            if let Some(focused_id) = tree.get_focus().focused_node() {
                                tree.get_mut_focus().set_focused(None);
                                if let Some(node_ref) = tree.get_node_mut(focused_id) {
                                    node_ref.get_mut_interaction().set_focused(false);
                                }
                                tree.mark_dirty(focused_id, DIRTY_PAINT);
                            }
                            let _: bool = tree.set_keyboard_inset(false, 0.0, 0.0, 0.0);
                            if has_trans {
                                Context::request_cancel_scroll_inertia();
                                tree.cancel_node_transitions(hit.wrapper);
                            }
                            if let Some(item_count_2) = tree.get_node_mut(hit.wrapper) {
                                let computed_style_inner: &mut Style = item_count_2.get_mut_style();
                                computed_style_inner
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_position(Position::Relative)
                                    .set_top(None)
                                    .set_right(None)
                                    .set_bottom(None)
                                    .set_left(None)
                                    .set_z_index(0);
                                computed_style_inner
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::default());
                            }
                            let _: bool = theme_changed;
                            if has_stray_route.get()
                                || active_drag_opt.is_some()
                                || use_mobile_slide
                            {
                                let mut cur_sib: Option<NodeId> = tree.first_child(host);
                                while let Some(sib_id) = cur_sib {
                                    let next_sib: Option<NodeId> = tree.next_sibling(sib_id);
                                    if sib_id != hit.wrapper && sib_id != prev_entry.wrapper {
                                        if has_trans {
                                            tree.cancel_subtree_transitions(sib_id);
                                        }
                                        if let Some(sib_node) = tree.get_node_mut(sib_id) {
                                            let st: &mut Style = sib_node.get_mut_style();
                                            if st.get_layout().get_display() != Display::None {
                                                st.get_mut_layout()
                                                    .set_display(Display::None)
                                                    .set_position(Position::Relative)
                                                    .set_top(None)
                                                    .set_right(None)
                                                    .set_bottom(None)
                                                    .set_left(None)
                                                    .set_z_index(0);
                                                st.get_mut_paint()
                                                    .set_pointer_events(PointerEvents::None)
                                                    .set_opacity(1.0)
                                                    .set_transform(Transform2D::default());
                                                tree.mark_dirty(sib_id, DIRTY_LAYOUT | DIRTY_PAINT);
                                            }
                                        }
                                    }
                                    cur_sib = next_sib;
                                }
                                has_stray_route.set(use_mobile_slide);
                            }
                            let cur_host_size: Size = tree
                                .get_node(host)
                                .map(|host_node: &SceneNode| {
                                    let b: Rect = host_node.get_layout_box().get_bounds();
                                    Size::new(b.get_width(), b.get_height())
                                })
                                .unwrap_or_default();
                            let hit_same_size: bool = !theme_changed
                                && hit.last_host_size == cur_host_size
                                && cur_host_size.get_width() > 0.0
                                && cur_host_size.get_height() > 0.0;
                            let hit_dirty: u16 = if hit_same_size {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            } else {
                                (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT
                            };
                            tree.mark_dirty(hit.wrapper, hit_dirty);
                            if let Ok(mut reg) = router.get_retained_layers().try_borrow_mut() {
                                let _: Option<RetainedScrollLayer> =
                                    reg.restore_page_state(tree, &active_path);
                                let _: PagePrewarmReport = reg.prewarm_page_resources(
                                    tree,
                                    &active_path,
                                    hit.wrapper,
                                    &[],
                                );
                            }
                            let post_swap_unfocused: bool =
                                tree.get_focus().focused_node().is_none();
                            if post_swap_unfocused
                                && (prev_had_focus
                                    || mount_env.ctx.get_keyboard_visible().get_untracked())
                            {
                                let _: bool = SystemCapabilities::dispatch_native_action(
                                    NATIVE_ACTION_IME,
                                    ROUTER_IME_ACTION_HIDE,
                                    "",
                                );
                            }
                            if theme_changed
                                && let (Some(old_t), Some(new_t)) = (prev_tok_opt, cur_tokens)
                            {
                                remap_subtree_theme_in_place(tree, hit.wrapper, old_t, new_t);
                            }
                            if !use_mobile_slide {
                                Self::start_non_mobile_route_enter(tree, hit.wrapper);
                            } else {
                                let transform_val: NodeTransition = if slide_dir.abs() > 0.01 {
                                    *NodeTransition::slide_fade(
                                        hit.wrapper,
                                        Point::new(start_enter_tx, 0.0),
                                        Point::new(0.0, 0.0),
                                        1.0,
                                        1.0,
                                        slide_dur,
                                        false,
                                    )
                                    .set_easing(MOTION_EASE_EXIT)
                                } else {
                                    let mut enter_tr: NodeTransition =
                                        NodeTransition::route_enter(hit.wrapper);
                                    let _: &mut NodeTransition = enter_tr
                                        .set_duration(
                                            motion_duration(MOTION_EMPHASIZED_SECS).max(0.016),
                                        )
                                        .set_easing(MOTION_EASE_ENTER);
                                    enter_tr
                                };
                                tree.start_transition(transform_val);
                            }
                            let entering_obs: Vec<(NodeId, Rc<dyn Lifecycle>)> =
                                if hit.has_lifecycle {
                                    tree.collect_subtree_lifecycles(hit.page_node)
                                } else {
                                    Vec::new()
                                };
                            EuvFusedSwapState {
                                prev_obs: leaving_obs,
                                page_obs: entering_obs,
                                prev_scroll: prev_off,
                                host_size: cur_host_size,
                            }
                        },
                        EuvFusedSwapState::default(),
                    );
                    if prev_entry.retention == PageRetention::Freeze
                        && prev_entry.page_id != 0
                        && let Ok(mut ctrl) = lifecycle_route.try_borrow_mut()
                    {
                        let snap: PageSnapshot = PageSnapshot::capture(
                            prev_path_opt.clone().unwrap_or_default(),
                            1,
                            prev_scroll,
                            None,
                            String::new(),
                            (false, false),
                            1,
                        );
                        let _: Vec<u64> = ctrl.freeze_page(prev_entry.page_id, Some(snap));
                    }
                    if hit.page_id != 0
                        && let Ok(mut ctrl) = lifecycle_route.try_borrow_mut()
                    {
                        let _: Option<(PageGenerationToken, Option<PageSnapshot>, bool)> =
                            ctrl.resume_page(hit.page_id, 1);
                    }
                    if !prev_obs.is_empty() {
                        PageLifecycleEntry::dispatch_freeze(&prev_obs);
                    }
                    if hit.phase == LifecyclePhase::Frozen {
                        if !page_obs.is_empty() {
                            PageLifecycleEntry::dispatch_resume(&page_obs);
                        }
                        hit.scope.resume();
                    }
                    if let Ok(mut map) = cache.try_borrow_mut()
                        && let Some(entry) = map.get_mut(&active_path)
                    {
                        if let Some(new_t) = cur_tokens {
                            entry.applied_tokens = new_t;
                            entry.has_applied_tokens = true;
                        }
                        if host_size.get_width() > 0.0 && host_size.get_height() > 0.0 {
                            entry.last_host_size = host_size;
                        }
                        entry.phase = LifecyclePhase::Active;
                        entry.activations = entry.activations.saturating_add(1);
                    }
                    Self::enforce_frozen_lru_budget(
                        &lifecycle_route,
                        &cache,
                        &scene,
                        host,
                        active_path.as_str(),
                    );
                    if !page_obs.is_empty() {
                        PageLifecycleEntry::dispatch_activate(&page_obs);
                    }
                    if hit.has_lifecycle || has_sys_hooks {
                        mount_env.ctx.emit_subtree_appear(hit.wrapper);
                    }
                    if let Ok(mut active_slot) = active_key_cell.try_borrow_mut() {
                        *active_slot = Some(active_path);
                    }
                    sync_shell_chrome_scroll_observers();
                    if let Ok(map) = cache.try_borrow() {
                        router.publish_lifecycle_telemetry(&map);
                    }
                    return;
                }
                let (slide_w, start_exit_tx, start_enter_tx, slide_dur): (f32, f32, f32, f32) =
                    if route_changed && slide_dir.abs() > 0.01 {
                        let cur_slide_w: f32 = Self::resolve_slide_width(&scene, host, vp_sig);
                        if let Some(drag) = active_drag_opt.as_ref()
                            && drag.target_path == active_path
                            && (drag.direction - slide_dir).abs() < 0.01
                        {
                            let w_used: f32 = drag.width.max(cur_slide_w);
                            let rem: f32 =
                                (1.0 - (drag.offset_x.abs() / w_used.max(1.0))).clamp(0.15, 1.0);
                            let slide_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                            let dur: f32 =
                                (slide_base * rem).clamp(slide_base.min(0.10), slide_base);
                            (
                                cur_slide_w,
                                drag.offset_x,
                                drag.offset_x + slide_dir * w_used,
                                dur,
                            )
                        } else {
                            if let Some(stray) = active_drag_opt.as_ref()
                                && stray.target_path != active_path
                            {
                                let target_node_id: NodeId = stray.target_wrapper;
                                scene.with_write(
                                    |tree: &mut SceneTree| {
                                        tree.cancel_subtree_transitions(target_node_id);
                                        if let Some(item_count_3) =
                                            tree.get_node_mut(target_node_id)
                                        {
                                            let computed_style_local: &mut Style =
                                                item_count_3.get_mut_style();
                                            computed_style_local
                                                .get_mut_layout()
                                                .set_display(Display::None);
                                            computed_style_local
                                                .get_mut_paint()
                                                .set_transform(Transform2D::default());
                                            tree.mark_dirty(
                                                target_node_id,
                                                DIRTY_LAYOUT | DIRTY_PAINT,
                                            );
                                        }
                                    },
                                    (),
                                );
                            }
                            let slide_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                            (cur_slide_w, 0.0, slide_dir * cur_slide_w, slide_base)
                        }
                    } else {
                        let slide_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                        (0.0, 0.0, 0.0, slide_base)
                    };
                if let Some(prev_entry) = leave_entry {
                    let blurred_input_before_capture: bool = scene.with_write(
                        |tree: &mut SceneTree| {
                            let focused_opt: Option<NodeId> = tree.get_focus().focused_node();
                            let is_input_focused: bool = focused_opt.is_some_and(|fid: NodeId| {
                                tree.get_node(fid).is_some_and(|node_ref: &SceneNode| {
                                    matches!(node_ref.get_kind(), NodeKind::Input(_))
                                })
                            });
                            if is_input_focused && let Some(focused_id) = focused_opt {
                                tree.get_mut_focus().set_focused(None);
                                if let Some(node_ref) = tree.get_node_mut(focused_id) {
                                    node_ref.get_mut_interaction().set_focused(false);
                                }
                                tree.mark_dirty(focused_id, DIRTY_PAINT);
                            }
                            let _: bool = tree.set_keyboard_inset(false, 0.0, 0.0, 0.0);
                            is_input_focused
                        },
                        false,
                    );
                    mount_env.ctx.emit_subtree_disappear(prev_entry.wrapper);
                    let mut coupled_exit: NodeTransition = NodeTransition::slide_fade(
                        prev_entry.wrapper,
                        Point::new(start_exit_tx, 0.0),
                        Point::new(-slide_dir * slide_w, 0.0),
                        1.0,
                        1.0,
                        slide_dur,
                        true,
                    );
                    let _: &mut NodeTransition = coupled_exit.set_easing(MOTION_EASE_EXIT);
                    match prev_entry.retention {
                        PageRetention::Destroy => {
                            if let Some(prev_key) = prev_path_opt.as_deref()
                                && let Ok(mut reg) = router.get_retained_layers().try_borrow_mut()
                            {
                                let _: bool = reg.remove_layer(prev_key);
                            }
                            if prev_entry.page_id != 0
                                && let Ok(mut ctrl) = lifecycle_route.try_borrow_mut()
                            {
                                let _: Vec<PageGenerationToken> =
                                    ctrl.destroy_page(prev_entry.page_id);
                            }
                            scene.remove_and_dispose_child(host, prev_entry.wrapper);
                            prev_entry.scope.dispose();
                        }
                        PageRetention::Freeze => {
                            let captured_layer: Option<RetainedScrollLayer> =
                                if let Some(prev_key) = prev_path_opt.as_deref() {
                                    scene.with_write(
                                        |tree: &mut SceneTree| -> Option<RetainedScrollLayer> {
                                            router.get_retained_layers().try_borrow_mut().ok().map(
                                                |mut reg: RefMut<'_, RetainedLayerRegistry>| {
                                                    reg.capture_page_state(
                                                        tree,
                                                        prev_key,
                                                        prev_entry.wrapper,
                                                        0.0,
                                                    )
                                                },
                                            )
                                        },
                                        None,
                                    )
                                } else {
                                    None
                                };
                            if prev_entry.page_id != 0
                                && let Ok(mut ctrl) = lifecycle_route.try_borrow_mut()
                            {
                                let scroll_off: Point = captured_layer
                                    .as_ref()
                                    .map(|line_item: &RetainedScrollLayer| {
                                        line_item.get_scroll_offset()
                                    })
                                    .unwrap_or_default();
                                let snap: PageSnapshot = PageSnapshot::capture(
                                    prev_path_opt.clone().unwrap_or_default(),
                                    1,
                                    scroll_off,
                                    None,
                                    String::new(),
                                    (false, false),
                                    1,
                                );
                                let _: Vec<u64> = ctrl.freeze_page(prev_entry.page_id, Some(snap));
                            }
                            prev_entry.scope.freeze();
                            if use_mobile_slide {
                                scene.freeze_subtree_animated(prev_entry.wrapper, coupled_exit);
                            } else {
                                scene.freeze_subtree(prev_entry.wrapper);
                            }
                        }
                        PageRetention::Alive => {
                            scene.with_write(
                                |tree: &mut SceneTree| {
                                    tree.cancel_subtree_transitions(prev_entry.wrapper);
                                    if use_mobile_slide {
                                        if let Some(item_count_4) =
                                            tree.get_node_mut(prev_entry.wrapper)
                                        {
                                            let computed_style_cur: &mut Style =
                                                item_count_4.get_mut_style();
                                            computed_style_cur
                                                .get_mut_layout()
                                                .set_position(Position::Absolute)
                                                .set_top(Some(0.0))
                                                .set_right(Some(0.0))
                                                .set_bottom(Some(0.0))
                                                .set_left(Some(0.0))
                                                .set_z_index(0);
                                            computed_style_cur
                                                .get_mut_paint()
                                                .set_pointer_events(PointerEvents::None)
                                                .set_opacity(1.0);
                                        }
                                        tree.start_transition(coupled_exit);
                                    } else if let Some(item_count_4) =
                                        tree.get_node_mut(prev_entry.wrapper)
                                    {
                                        let computed_style_cur: &mut Style =
                                            item_count_4.get_mut_style();
                                        computed_style_cur
                                            .get_mut_layout()
                                            .set_display(Display::None)
                                            .set_position(Position::Relative)
                                            .set_top(None)
                                            .set_right(None)
                                            .set_bottom(None)
                                            .set_left(None)
                                            .set_z_index(0);
                                        computed_style_cur
                                            .get_mut_paint()
                                            .set_pointer_events(PointerEvents::None)
                                            .set_opacity(1.0)
                                            .set_transform(Transform2D::default());
                                    }
                                    tree.mark_dirty(prev_entry.wrapper, DIRTY_LAYOUT | DIRTY_PAINT);
                                },
                                (),
                            );
                        }
                    }
                    let blurred_prev_focus: bool = scene.with_write(
                        |tree: &mut SceneTree| {
                            let focused_opt: Option<NodeId> = tree.get_focus().focused_node();
                            if let Some(focused_id) = focused_opt {
                                tree.get_mut_focus().set_focused(None);
                                if let Some(node_ref) = tree.get_node_mut(focused_id) {
                                    node_ref.get_mut_interaction().set_focused(false);
                                }
                                tree.mark_dirty(focused_id, DIRTY_PAINT);
                            }
                            focused_opt.is_some()
                        },
                        false,
                    );
                    if blurred_input_before_capture
                        || blurred_prev_focus
                        || mount_env.ctx.get_keyboard_visible().get_untracked()
                    {
                        let _: bool = SystemCapabilities::dispatch_native_action(
                            NATIVE_ACTION_IME,
                            ROUTER_IME_ACTION_HIDE,
                            "",
                        );
                    }
                }
                if reusable && let Some(hit) = cached_hit {
                    let prev_tok_opt: Option<ThemeTokens> = if hit.has_applied_tokens {
                        Some(hit.applied_tokens)
                    } else {
                        None
                    };
                    let theme_changed: bool = prev_tok_opt != cur_tokens;
                    let page_obs: Vec<(NodeId, Rc<dyn Lifecycle>)> = scene.with_write(
                        |tree: &mut SceneTree| {
                            if route_changed {
                                Context::request_cancel_scroll_inertia();
                                tree.cancel_node_transitions(hit.wrapper);
                                if let Some(item_count_5) = tree.get_node_mut(hit.wrapper) {
                                    let computed_style_slot: &mut Style =
                                        item_count_5.get_mut_style();
                                    computed_style_slot
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_position(Position::Relative)
                                        .set_top(None)
                                        .set_right(None)
                                        .set_bottom(None)
                                        .set_left(None)
                                        .set_z_index(0);
                                    computed_style_slot
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::Auto)
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(hit.wrapper, dirty_l | DIRTY_PAINT);
                                if let Ok(mut reg) = router.get_retained_layers().try_borrow_mut() {
                                    let _: Option<RetainedScrollLayer> =
                                        reg.restore_page_state(tree, &active_path);
                                    let _: PagePrewarmReport = reg.prewarm_page_resources(
                                        tree,
                                        &active_path,
                                        hit.wrapper,
                                        &[],
                                    );
                                }
                            }
                            if theme_changed
                                && let (Some(old_t), Some(new_t)) = (prev_tok_opt, cur_tokens)
                            {
                                remap_subtree_theme_in_place(tree, hit.wrapper, old_t, new_t);
                            }
                            if route_changed {
                                if !use_mobile_slide {
                                    Self::start_non_mobile_route_enter(tree, hit.wrapper);
                                } else {
                                    let object_transform: NodeTransition = if slide_dir.abs() > 0.01
                                    {
                                        *NodeTransition::slide_fade(
                                            hit.wrapper,
                                            Point::new(start_enter_tx, 0.0),
                                            Point::new(0.0, 0.0),
                                            1.0,
                                            1.0,
                                            slide_dur,
                                            false,
                                        )
                                        .set_easing(MOTION_EASE_EXIT)
                                    } else {
                                        let mut enter_tr: NodeTransition =
                                            NodeTransition::route_enter(hit.wrapper);
                                        let _: &mut NodeTransition = enter_tr
                                            .set_duration(
                                                motion_duration(MOTION_EMPHASIZED_SECS).max(0.016),
                                            )
                                            .set_easing(MOTION_EASE_ENTER);
                                        enter_tr
                                    };
                                    tree.start_transition(object_transform);
                                }
                                if hit.has_lifecycle {
                                    tree.collect_subtree_lifecycles(hit.page_node)
                                } else {
                                    Vec::new()
                                }
                            } else {
                                Vec::new()
                            }
                        },
                        Vec::new(),
                    );
                    if route_changed && hit.phase == LifecyclePhase::Frozen {
                        if !page_obs.is_empty() {
                            PageLifecycleEntry::dispatch_resume(&page_obs);
                        }
                        hit.scope.resume();
                    }
                    if let Ok(mut map) = cache.try_borrow_mut()
                        && let Some(entry) = map.get_mut(&active_path)
                    {
                        if let Some(new_t) = cur_tokens {
                            entry.applied_tokens = new_t;
                            entry.has_applied_tokens = true;
                        }
                        if route_changed {
                            entry.phase = LifecyclePhase::Active;
                            entry.activations = entry.activations.saturating_add(1);
                        }
                    }
                    if route_changed {
                        if hit.page_id != 0
                            && let Ok(mut ctrl) = lifecycle_route.try_borrow_mut()
                        {
                            let _: Option<(PageGenerationToken, Option<PageSnapshot>, bool)> =
                                ctrl.resume_page(hit.page_id, 1);
                        }
                        if !page_obs.is_empty() {
                            PageLifecycleEntry::dispatch_activate(&page_obs);
                        }
                        mount_env.ctx.emit_subtree_appear(hit.wrapper);
                    }
                } else {
                    if let Some(stale) = cached_hit {
                        if stale.page_id != 0
                            && let Ok(mut ctrl) = lifecycle_route.try_borrow_mut()
                        {
                            let _: Vec<PageGenerationToken> = ctrl.destroy_page(stale.page_id);
                        }
                        if let Ok(mut map) = cache.try_borrow_mut() {
                            let _: Option<EuvCachedPage> = map.remove(&active_path);
                        }
                        scene.remove_and_dispose_child(host, stale.wrapper);
                        stale.scope.dispose();
                    }
                    let cur_pad: Edges = page_pad_opt
                        .map(|scale_val: Signal<Edges>| scale_val.get_untracked())
                        .unwrap_or_default();
                    let mounted: EuvCachedPage = Self::mount_cached_page(
                        &mount_env,
                        &active_path,
                        cur_tokens,
                        cur_dyn_rev,
                        cur_pad,
                        false,
                    );
                    let wrapper: NodeId = mounted.wrapper;
                    let page_node: NodeId = mounted.page_node;
                    let has_lc: bool = mounted.has_lifecycle;
                    let _: PagePrewarmReport =
                        router.prewarm_page_resources(&active_path, &scene, wrapper, &[]);
                    if let Ok(mut map) = cache.try_borrow_mut() {
                        let _: Option<EuvCachedPage> = map.insert(active_path.clone(), mounted);
                    }
                    if has_lc {
                        scene.activate_subtree(page_node);
                    }
                    mount_env.ctx.emit_subtree_appear(wrapper);
                    let is_initial: bool = active_key_cell
                        .try_borrow()
                        .ok()
                        .map(|text_value_next: Ref<'_, Option<String>>| text_value_next.is_none())
                        .unwrap_or(true);
                    if !is_initial {
                        if !use_mobile_slide {
                            scene.with_write(
                                |tree: &mut SceneTree| {
                                    Self::start_non_mobile_route_enter(tree, wrapper);
                                },
                                (),
                            );
                        } else {
                            let transform_val_primary: NodeTransition = if slide_dir.abs() > 0.01 {
                                *NodeTransition::slide_fade(
                                    wrapper,
                                    Point::new(start_enter_tx, 0.0),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    slide_dur,
                                    false,
                                )
                                .set_easing(MOTION_EASE_EXIT)
                            } else {
                                let mut enter_tr: NodeTransition =
                                    NodeTransition::route_enter(wrapper);
                                let _: &mut NodeTransition = enter_tr
                                    .set_duration(
                                        motion_duration(MOTION_EMPHASIZED_SECS).max(0.016),
                                    )
                                    .set_easing(MOTION_EASE_ENTER);
                                enter_tr
                            };
                            scene.start_transition(transform_val_primary);
                        }
                    }
                }
                if route_changed {
                    Self::enforce_frozen_lru_budget(
                        &lifecycle_route,
                        &cache,
                        &scene,
                        host,
                        active_path.as_str(),
                    );
                }
                if let Ok(mut active_slot) = active_key_cell.try_borrow_mut() {
                    *active_slot = Some(active_path);
                }
                if route_changed {
                    sync_shell_chrome_scroll_observers();
                }
                if let Ok(map) = cache.try_borrow() {
                    router.publish_lifecycle_telemetry(&map);
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(host, outlet_scope);
            },
            (),
        );
        host
    }
}

/// Component rendering implementation for [`EuvLink`].
impl EuvLink {
    /// Renders a clickable link button that pushes `to` onto `router`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Link component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted link node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = self.get_tokens();
        let to: String = self.get_to().clone();
        let label: String = self.get_label().clone();
        let router: EuvRouter = self.get_router().clone();
        let on_link_click = move |_: &Event| {
            router.push(&to);
        };
        let mut button: EuvButton = EuvButton::new(label, tokens)
            .ghost()
            .small()
            .on_click(on_link_click);
        let link_parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = link_parts.root_override(self.get_style());
        if let Some(ov) = root_ov {
            button = button.style(ov);
        }
        let mut forwarded_parts: EuvPartStyles = link_parts.clone();
        if let Some(link_st) = link_parts.get(EuvUiPart::Link) {
            let _: &mut EuvPartStyles = forwarded_parts.set(EuvUiPart::Label, link_st);
        }
        button.parts(forwarded_parts).mount()
    }
}
