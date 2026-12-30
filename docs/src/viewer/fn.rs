use super::*;

/// Computes the clamped viewport height available to the desktop right-rail TOC before sticky pinning engages.
///
/// # Arguments
///
/// - `f32` - Bottom Y coordinate of the article scroll viewport.
/// - `f32` - Sticky pin Y coordinate below the top navigation bar.
/// - `Option<f32>` - Current screen Y coordinate of the wide content row, if laid out.
/// - `f32` - Safe-area bottom inset in logical pixels.
///
/// # Returns
///
/// - `f32` - Available right-rail TOC height clamped to a minimum of `160.0` logical pixels.
#[must_use]
pub(crate) fn compute_right_toc_avail_height(
    scroll_bottom: f32,
    pin_screen_y: f32,
    wide_top: Option<f32>,
    safe_bottom: f32,
) -> f32 {
    let toc_top_screen_y: f32 = match wide_top {
        Some(top) => top.max(pin_screen_y),
        None => pin_screen_y,
    };
    (scroll_bottom - toc_top_screen_y - safe_bottom - SPACE_LG).max(160.0)
}

/// Returns whether a catalog artifact name segment contains only lowercase ASCII letters, digits, or interior hyphens.
///
/// # Arguments
///
/// - `&str` - Candidate artifact path segment.
///
/// # Returns
///
/// - `bool` - `true` when safe to interpolate into `/pages/<name>/`.
fn is_safe_catalog_segment(seg: &str) -> bool {
    !seg.is_empty()
        && !seg.starts_with('-')
        && !seg.ends_with('-')
        && seg.bytes().all(|blue_val: u8| {
            blue_val.is_ascii_lowercase() || blue_val.is_ascii_digit() || blue_val == DOCS_BYTE_DASH
        })
}

/// Validates a published artifact name (`name` or `org/repo`) against path traversal and unsafe characters.
///
/// # Arguments
///
/// - `&str` - Artifact name string from `/api/page-artifacts`.
///
/// # Returns
///
/// - `bool` - `true` when the name is a valid bare or qualified artifact identifier.
fn is_safe_catalog_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 63 {
        return false;
    }
    let parts: Vec<&str> = name.split('/').collect();
    if parts.len() > 2 {
        return false;
    }
    parts.iter().all(|seg: &&str| is_safe_catalog_segment(seg))
}

/// Parses and validates a `/api/page-artifacts` JSON response into `DocsCatalogArtifact` entries.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 JSON body returned by `/api/page-artifacts`.
///
/// # Returns
///
/// - `Result<Vec<DocsCatalogArtifact>, String>` - Validated catalog artifacts or shape error message.
pub(crate) fn parse_catalog_artifacts_json(raw: &str) -> Result<Vec<DocsCatalogArtifact>, String> {
    let val: Value = serde_json::from_str(raw).map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    if val.get(DOCS_CATALOG_FIELD_SUCCESS).and_then(Value::as_bool) == Some(false) {
        return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
    }
    let container: &Value = val
        .get(DOCS_CATALOG_FIELD_DATA)
        .filter(|item_val: &&Value| item_val.is_object())
        .unwrap_or(&val);
    let expected_count: Option<u64> = container
        .get(DOCS_CATALOG_FIELD_COUNT)
        .or_else(|| val.get(DOCS_CATALOG_FIELD_COUNT))
        .and_then(Value::as_u64);
    let arr: &[Value] = if let Some(list) = val.as_array() {
        list.as_slice()
    } else if let Some(list) = container
        .get(DOCS_CATALOG_FIELD_ARTIFACTS)
        .and_then(Value::as_array)
    {
        list.as_slice()
    } else if let Some(list) = container
        .get(DOCS_CATALOG_FIELD_ITEMS)
        .and_then(Value::as_array)
    {
        list.as_slice()
    } else if let Some(list) = val.get(DOCS_CATALOG_FIELD_DATA).and_then(Value::as_array) {
        list.as_slice()
    } else {
        return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
    };
    let mut parsed: Vec<DocsCatalogArtifact> = Vec::with_capacity(arr.len());
    for entry in arr.iter() {
        let name: String = entry
            .get(DOCS_CATALOG_FIELD_NAME)
            .and_then(Value::as_str)
            .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?
            .to_string();
        if !is_safe_catalog_name(&name) {
            return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
        }
        let file_count: u64 = entry
            .get(DOCS_CATALOG_FIELD_FILES)
            .or_else(|| entry.get(DOCS_CATALOG_FIELD_FILES_SNAKE))
            .and_then(Value::as_u64)
            .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?;
        let total_bytes: u64 = entry
            .get(DOCS_CATALOG_FIELD_BYTES)
            .or_else(|| entry.get(DOCS_CATALOG_FIELD_BYTES_SNAKE))
            .and_then(Value::as_u64)
            .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?;
        let sha256: String = entry
            .get(DOCS_CATALOG_FIELD_SHA)
            .and_then(Value::as_str)
            .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?
            .to_string();
        if !DynamicCrypto::is_valid_sha256_hex(&sha256) {
            return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
        }
        let updated_at: i64 = entry
            .get(DOCS_CATALOG_FIELD_UPDATED)
            .or_else(|| entry.get(DOCS_CATALOG_FIELD_UPDATED_SNAKE))
            .and_then(Value::as_i64)
            .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?;
        parsed.push(DocsCatalogArtifact::new(
            name,
            file_count,
            total_bytes,
            sha256,
            updated_at,
        ));
    }
    if let Some(count) = expected_count
        && (count as usize) != parsed.len()
    {
        return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
    }
    Ok(parsed)
}

/// Formats a byte count into a human-readable size string paired with raw bytes for tooltip inspection.
///
/// # Arguments
///
/// - `u64` - Total payload size in bytes.
///
/// # Returns
///
/// - `String` - Formatted size string (for example `"1.42 MB (1488976 B)"`).
#[must_use]
pub(crate) fn format_catalog_bytes(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        let mb: f64 = (bytes as f64) / 1_048_576.0;
        format!("{mb:.2} MB ({bytes} B)")
    } else if bytes >= 1024 {
        let kb: f64 = (bytes as f64) / 1024.0;
        format!("{kb:.1} KB ({bytes} B)")
    } else {
        format!("{bytes} B")
    }
}

/// Formats a Unix epoch second timestamp into an ISO-8601 UTC string (`YYYY-MM-DD HH:MM:SS UTC`).
///
/// # Arguments
///
/// - `i64` - Unix timestamp in seconds.
///
/// # Returns
///
/// - `String` - Formatted UTC timestamp string.
#[must_use]
pub(crate) fn format_catalog_utc(timestamp: i64) -> String {
    DateTime::from_timestamp(timestamp, 0)
        .map(|dt: DateTime<Utc>| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
        .unwrap_or_else(|| format!("{timestamp} UTC"))
}

/// Resolves localized UI strings for the `/api/page-artifacts` catalog from `lang`.
///
/// # Arguments
///
/// - `&str` - Active BCP 47 language code (for example `"zh-CN"`, `"en-US"`, `"ja-JP"`, `"ko-KR"`).
///
/// # Returns
///
/// - `[&'static str; 7]` - `[title, loading, error, retry, files, size, updated]` labels.
fn catalog_locale_labels(lang: &str) -> [&'static str; 7] {
    let lower: String = lang.to_ascii_lowercase();
    if lower.starts_with(DOCS_LANG_PREFIX_ZH) {
        [
            DOCS_CATALOG_TITLE_ZH,
            DOCS_CATALOG_LOADING_ZH,
            DOCS_CATALOG_ERROR_ZH,
            DOCS_CATALOG_RETRY_ZH,
            DOCS_CATALOG_FILES_ZH,
            DOCS_CATALOG_SIZE_ZH,
            DOCS_CATALOG_UPDATED_ZH,
        ]
    } else if lower.starts_with(DOCS_LANG_PREFIX_JA) {
        [
            DOCS_CATALOG_TITLE_JA,
            DOCS_CATALOG_LOADING_JA,
            DOCS_CATALOG_ERROR_JA,
            DOCS_CATALOG_RETRY_JA,
            DOCS_CATALOG_FILES_JA,
            DOCS_CATALOG_SIZE_JA,
            DOCS_CATALOG_UPDATED_JA,
        ]
    } else if lower.starts_with(DOCS_LANG_PREFIX_KO) {
        [
            DOCS_CATALOG_TITLE_KO,
            DOCS_CATALOG_LOADING_KO,
            DOCS_CATALOG_ERROR_KO,
            DOCS_CATALOG_RETRY_KO,
            DOCS_CATALOG_FILES_KO,
            DOCS_CATALOG_SIZE_KO,
            DOCS_CATALOG_UPDATED_KO,
        ]
    } else {
        [
            DOCS_CATALOG_TITLE_EN,
            DOCS_CATALOG_LOADING_EN,
            DOCS_CATALOG_ERROR_EN,
            DOCS_CATALOG_RETRY_EN,
            DOCS_CATALOG_FILES_EN,
            DOCS_CATALOG_SIZE_EN,
            DOCS_CATALOG_UPDATED_EN,
        ]
    }
}

/// Opens an external URL or site-relative path in the host browser when running on WebAssembly.
///
/// # Arguments
///
/// - `&str` - Destination URL or path.
/// - `bool` - When `true`, opens in a new browser tab; otherwise navigates the current tab.
#[cfg(target_arch = "wasm32")]
fn open_browser_url(url: &str, new_tab: bool) {
    let Some(win) = window() else {
        return;
    };
    if new_tab {
        if let Ok(open_val) = Reflect::get(&win, &JsValue::from_str(WEB_JS_OPEN))
            && let Ok(open_fn) = open_val.dyn_into::<Function>()
        {
            let _: Result<JsValue, JsValue> = open_fn.call3(
                &win,
                &JsValue::from_str(url),
                &JsValue::from_str(WEB_JS_BLANK),
                &JsValue::from_str(WEB_JS_NOOPENER),
            );
        }
    } else {
        let _: Result<(), JsValue> = win.location().set_href(url);
    }
}

/// Mounts homogeneous card nodes in balanced equal-width, equal-height horizontal rows adapting to live viewport breakpoints.
///
/// Each card cell uses `FlexGrow(1.0) + FlexShrink(1.0) + FlexBasis(0.0) + MinWidth(0.0)` inside an
/// `AlignItems::Stretch` row so sibling cards match width (`|w_i - w_j| <= 1px`) and row height,
/// filling a single row when `count <= max_cols` and splitting evenly for even counts exceeding `max_cols`.
///
/// # Arguments
///
/// - `Vec<NodeId>` - Mounted card child node handles.
/// - `usize` - Maximum columns at `Breakpoint::Compact`.
/// - `usize` - Maximum columns at `Breakpoint::Medium`.
/// - `usize` - Maximum columns at `Breakpoint::Expanded`.
/// - `f32` - Uniform row and column gap in logical pixels.
///
/// # Returns
///
/// - `NodeId` - Mounted responsive balanced card grid container handle.
fn mount_docs_balanced_card_grid(
    children: Vec<NodeId>,
    cols_compact: usize,
    cols_medium: usize,
    cols_expanded: usize,
    gap: f32,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let bp_sig: Signal<Breakpoint> = EuvHooks::use_breakpoint();
    let gap_val: f32 = gap.max(0.0);
    let child_count: usize = children.len();
    let handle: SceneHandle = ctx.get_scene().clone();
    let cell_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Stretch)
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for &child_id in children.iter() {
                if let Some(child_node) = tree.get_node_mut(child_id) {
                    let lay: &mut LayoutStyle = child_node.get_mut_style().get_mut_layout();
                    let _: &mut LayoutStyle = lay
                        .set_min_width(Length::Number(0.0))
                        .set_align_self(AlignSelf::Stretch);
                    if matches!(lay.get_height(), Length::Auto) {
                        let _: &mut LayoutStyle = lay.set_flex_grow(1.0);
                    }
                    tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
                }
            }
        },
        (),
    );
    let cell_nodes: Vec<NodeId> = children
        .into_iter()
        .map(|child_id: NodeId| {
            view! {
                column {
                    style: cell_style
                    { child_id }
                }
            }
        })
        .collect();
    let rows_compact: Vec<usize> = DocSite::balanced_row_sizes(child_count, cols_compact);
    let rows_medium: Vec<usize> = DocSite::balanced_row_sizes(child_count, cols_medium);
    let rows_expanded: Vec<usize> = DocSite::balanced_row_sizes(child_count, cols_expanded);
    let resolve_cap = move |bp: Breakpoint| -> usize {
        match bp {
            Breakpoint::Compact => cols_compact,
            Breakpoint::Medium => cols_medium,
            Breakpoint::Expanded => cols_expanded,
        }
    };
    let init_cap: usize = resolve_cap(bp_sig.get_untracked());
    let init_rows: Vec<usize> = DocSite::balanced_row_sizes(child_count, init_cap);
    let max_rows: usize = rows_compact
        .len()
        .max(rows_medium.len())
        .max(rows_expanded.len());
    let mut row_nodes: Vec<NodeId> = Vec::with_capacity(max_rows);
    let mut remaining: &[NodeId] = &cell_nodes;
    for row_idx in 0..max_rows {
        let take_count: usize = init_rows.get(row_idx).copied().unwrap_or(0);
        let (row_items, rest): (&[NodeId], &[NodeId]) =
            remaining.split_at(take_count.min(remaining.len()));
        remaining = rest;
        let visible_row: bool = !row_items.is_empty();
        let row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(gap_val))
            Layout::Display(if visible_row { Display::Flex } else { Display::None })
        };
        let row_id: NodeId = view! {
            row {
                style: row_style
            }
        };
        ctx.append_many(row_id, row_items);
        row_nodes.push(row_id);
    }
    let grid_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(gap_val))
    };
    let root: NodeId = view! {
        column {
            style: grid_style
            role: A11yRole::Group
            a11y_label: DOCS_BALANCED_GRID_A11Y.to_string()
        }
    };
    ctx.append_many(root, &row_nodes);
    if rows_compact == rows_medium && rows_medium == rows_expanded {
        return root;
    }
    let prev_rows: RefCell<Vec<usize>> = RefCell::new(init_rows);
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_cap: usize = resolve_cap(bp_sig.get());
            let next_rows: Vec<usize> = DocSite::balanced_row_sizes(child_count, next_cap);
            let unchanged: bool = prev_rows
                .try_borrow_mut()
                .map(|mut prev: RefMut<'_, Vec<usize>>| {
                    if *prev == next_rows {
                        true
                    } else {
                        *prev = next_rows.clone();
                        false
                    }
                })
                .unwrap_or(true);
            if unchanged {
                return;
            }
            handle.with_write(
                |tree: &mut SceneTree| {
                    let mut slice: &[NodeId] = &cell_nodes;
                    for (row_idx, &row_id) in row_nodes.iter().enumerate() {
                        let take_count: usize = next_rows.get(row_idx).copied().unwrap_or(0);
                        let (cells, rest): (&[NodeId], &[NodeId]) =
                            slice.split_at(take_count.min(slice.len()));
                        slice = rest;
                        let active_row: bool = !cells.is_empty();
                        if let Some(node) = tree.get_node_mut(row_id) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if active_row {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                        }
                        for &cell_id in cells {
                            tree.append_child(row_id, cell_id);
                        }
                        tree.mark_dirty(row_id, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, scope);
        },
        (),
    );
    root
}

/// Builds a canonical interactive card `Style` with hover-invariant border, radius, and foreground across all 34 themes.
///
/// # Arguments
///
/// - `ThemeTokens` - Live resolved design tokens.
/// - `bool` - Whether the card is interactive/clickable.
/// - `bool` - Whether the pointer currently hovers the card.
/// - `Option<f32>` - Optional minimum uniform height in logical pixels.
///
/// # Returns
///
/// - `Style` - Card surface style applied directly to the clickable card root with zero outer halo.
#[must_use]
fn docs_interactive_card_style(
    tokens: ThemeTokens,
    clickable: bool,
    hovered: bool,
    min_height: Option<f32>,
) -> Style {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let surface: SurfaceColors = palette.interaction_colors(
        InteractionRole::OutlineSurface,
        false,
        clickable && hovered,
        false,
    );
    let mut card_st: Style = tokens.card_style();
    let _: &mut LayoutStyle = card_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Percent(100.0))
        .set_min_width(Length::Number(0.0))
        .set_row_gap(SPACE_SM)
        .set_column_gap(SPACE_SM)
        .set_overflow(Overflow::Hidden);
    if let Some(h_px) = min_height {
        let _: &mut LayoutStyle = card_st
            .get_mut_layout()
            .set_min_height(Length::Number(h_px))
            .set_flex_grow(1.0);
    }
    let _: &mut PaintStyle = card_st
        .get_mut_paint()
        .set_background(Some(surface.get_bg()))
        .set_border(Border::new(
            geometry.get_border_width(),
            surface.get_border(),
        ))
        .set_radius(CornerRadius::all(geometry.get_radius_lg()))
        .set_cursor(if clickable {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        });
    let _: &mut TextStyle = card_st.get_mut_text().set_color(surface.get_fg());
    card_st
}

/// Builds a canonical interactive row `Style` shared across right TOC, left sidebar, and directory rows.
///
/// # Arguments
///
/// - `ThemeTokens` - Live resolved design tokens.
/// - `Option<Color>` - Active selection background override, or `None` when inactive.
/// - `bool` - Whether the row is clickable.
/// - `bool` - Whether the pointer currently hovers the row.
/// - `f32` - Minimum row height in logical pixels.
/// - `Edges` - Inner row padding edges.
///
/// # Returns
///
/// - `Style` - Row surface style with centered vertical alignment and canonical `GhostSurface` hover tint.
#[must_use]
fn docs_interactive_row_style(
    tokens: ThemeTokens,
    active_bg: Option<Color>,
    clickable: bool,
    hovered: bool,
    min_height: f32,
    padding: Edges,
) -> Style {
    let lp: ThemePalette = tokens.get_palette();
    let lg: ThemeGeometry = tokens.get_geometry();
    let bg: Color = active_bg.unwrap_or_else(|| {
        lp.interaction_colors(
            InteractionRole::GhostSurface,
            false,
            clickable && hovered,
            false,
        )
        .get_bg()
    });
    style! {
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Number(min_height))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
        Space::Padding(padding)
        Paint::Background(bg)
        Paint::Radius(Length::Number(lg.get_radius_sm()))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(if clickable {
            CursorIcon::Pointer
            } else {
                CursorIcon::Default
        })
    }
}

/// Normalizes a link against an optional configured `site_url` origin into a portable absolute path (`"/..."`).
///
/// # Arguments
///
/// - `&str` - Raw clicked link target.
/// - `&str` - Optional configured canonical site URL (`DocSite::url`).
///
/// # Returns
///
/// - `String` - Portable absolute path when `href` matches the configured site origin, otherwise trimmed `href`.
#[must_use]
pub(crate) fn normalize_docs_portable_href(href: &str, site_url: &str) -> String {
    let trimmed: &str = href.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let origin_raw: &str = site_url.trim().trim_end_matches('/');
    if origin_raw.is_empty() {
        return trimmed.to_string();
    }
    let scheme_len: usize = if origin_raw
        .get(..DOCS_URL_SCHEME_HTTPS.len())
        .is_some_and(|pfx: &str| pfx.eq_ignore_ascii_case(DOCS_URL_SCHEME_HTTPS))
    {
        DOCS_URL_SCHEME_HTTPS.len()
    } else if origin_raw
        .get(..DOCS_URL_SCHEME_HTTP.len())
        .is_some_and(|pfx: &str| pfx.eq_ignore_ascii_case(DOCS_URL_SCHEME_HTTP))
    {
        DOCS_URL_SCHEME_HTTP.len()
    } else {
        return trimmed.to_string();
    };
    let rest: &str = origin_raw.get(scheme_len..).unwrap_or_default();
    let host_end: usize = rest.find('/').unwrap_or(rest.len());
    let origin: &str = SafeSync::utf8_prefix(origin_raw, scheme_len + host_end);
    if trimmed.len() >= origin.len()
        && trimmed
            .get(..origin.len())
            .is_some_and(|pfx: &str| pfx.eq_ignore_ascii_case(origin))
    {
        let tail: &str = trimmed.get(origin.len()..).unwrap_or_default();
        if tail.is_empty() {
            return "/".to_string();
        }
        if tail.starts_with('/') || tail.starts_with('?') || tail.starts_with('#') {
            return if tail.starts_with('/') {
                tail.to_string()
            } else {
                format!("/{tail}")
            };
        }
    }
    trimmed.to_string()
}

/// Opens an external documentation URL via browser navigation on WebAssembly or `SystemCapabilities` on desktop without spawning browser tabs during unit tests.
///
/// # Arguments
///
/// - `&str` - Destination URL or non-doc path.
/// - `bool` - Whether browser targets should prefer opening a new tab.
pub(crate) fn open_docs_external_url(url: &str, new_tab: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        open_browser_url(url, new_tab);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _: bool = new_tab;
        #[cfg(not(test))]
        {
            let _: bool = SystemCapabilities::open_external_url(url);
        }
        #[cfg(test)]
        {
            if env::var_os(DOCS_ENV_HEADLESS).is_some() {
                let _: bool = SystemCapabilities::open_external_url(url);
            } else if SystemCapabilities::is_valid_external_url(url) {
                let _: bool = SystemCapabilities::dispatch_native_action(
                    NATIVE_ACTION_OPEN_URL,
                    url.trim(),
                    "",
                );
            }
        }
    }
}

/// Navigates to an internal documentation route, in-page heading anchor, portable host-absolute path, or external URL using shared viewer state.
///
/// # Arguments
///
/// - `&str` - Clicked Markdown link or button destination.
/// - `&DocsViewerState` - Shared documentation viewer state.
pub(crate) fn navigate_doc_href_in_state(href: &str, state: &DocsViewerState) {
    let normalized: String = normalize_docs_portable_href(href, state.get_site().get_url());
    let trimmed: &str = normalized.trim();
    if trimmed.is_empty() {
        return;
    }
    if let Some(raw_anchor) = trimmed.strip_prefix('#') {
        let anchor: String = DocSite::decode_percent_utf8(raw_anchor);
        if !anchor.is_empty() {
            queue_docs_anchor_scroll(state, anchor);
        }
        return;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with(DOCS_URL_SCHEME_HTTP)
        || lower.starts_with(DOCS_URL_SCHEME_HTTPS)
        || lower.starts_with(DOCS_URL_SCHEME_MAILTO)
    {
        let _: bool = state
            .get_last_opened_url()
            .set_if_changed(trimmed.to_string());
        open_docs_external_url(trimmed, true);
        return;
    }
    let prev_route: String = state.get_active_route().get_untracked();
    let (route_part, anchor_part): (&str, Option<String>) = match trimmed.split_once('#') {
        Some((head, tail)) if !tail.trim().is_empty() => {
            (head, Some(DocSite::decode_percent_utf8(tail.trim())))
        }
        _ => (trimmed, None),
    };
    let prev_pending_anchor: Option<String> = state.get_pending_anchor_scroll().get_untracked();
    if anchor_part.is_some() {
        let _: bool = state
            .get_pending_anchor_scroll()
            .set_if_changed(anchor_part.clone());
    }
    let resolved_internal: bool = navigate_doc_href_resolved(
        route_part,
        state.get_site(),
        state.get_active_route(),
        state.get_active_toc_slug(),
    );
    if !resolved_internal {
        let _: bool = state
            .get_pending_anchor_scroll()
            .set_if_changed(prev_pending_anchor);
        let _: bool = state
            .get_last_opened_url()
            .set_if_changed(trimmed.to_string());
        open_docs_external_url(trimmed, false);
        return;
    }
    let next_route: String = state.get_active_route().get_untracked();
    if next_route != prev_route {
        if let Ok(mut guard) = state.get_toc_click_lock().try_borrow_mut() {
            *guard = None;
        }
        let _: bool = state.get_pending_scroll_restore().set_if_changed(None);
        let _: bool = state
            .get_pending_anchor_scroll()
            .set_if_changed(anchor_part);
        state.get_pending_post_layout_sync().set(true);
    } else if let Some(anchor) = anchor_part {
        queue_docs_anchor_scroll(state, anchor);
    }
}

/// Clears any active TOC click lock, updates the active heading anchor, queues anchor scrolling, and wakes rendering.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `String` - Decoded target heading anchor slug.
fn queue_docs_anchor_scroll(state: &DocsViewerState, anchor: String) {
    if let Ok(mut guard) = state.get_toc_click_lock().try_borrow_mut() {
        *guard = None;
    }
    let _: bool = state.get_active_toc_slug().set_if_changed(anchor.clone());
    let _: bool = state
        .get_pending_anchor_scroll()
        .set_if_changed(Some(anchor));
    let _: bool = if let Some(updated_value) = state.get_scroll_tick().try_get_untracked() {
        state.get_scroll_tick().set(updated_value.wrapping_add(1))
    } else {
        false
    };
    EuvFullscreenContext::request_shell_chrome_reveal();
    Context::notify_frame_needed();
}

/// Resolves an internal documentation route or anchor on `site`, returning `true` when matched in-app.
///
/// # Arguments
///
/// - `&str` - Clicked Markdown link or button destination.
/// - `&DocSite` - Loaded documentation site for internal route resolution.
/// - `Signal<String>` - Active route signal.
/// - `Signal<String>` - Active TOC anchor slug signal.
///
/// # Returns
///
/// - `bool` - `true` when handled as an internal documentation route or anchor; `false` for non-doc paths.
fn navigate_doc_href_resolved(
    href: &str,
    site: &DocSite,
    active_route: Signal<String>,
    active_toc_slug: Signal<String>,
) -> bool {
    let trimmed: &str = href.trim();
    if trimmed.is_empty() {
        return true;
    }
    if let Some(raw_anchor) = trimmed.strip_prefix('#') {
        let anchor: String = DocSite::decode_percent_utf8(raw_anchor);
        if !anchor.is_empty() {
            let _: bool = active_toc_slug.set_if_changed(anchor);
            EuvFullscreenContext::request_shell_chrome_reveal();
        }
        return true;
    }
    let clean: &str = trimmed
        .split('#')
        .next()
        .unwrap_or(trimmed)
        .split('?')
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches(".md")
        .trim_end_matches(".html")
        .trim_end_matches('/');
    if clean == DOCS_DIRECTORY_ROUTE {
        let _: bool = active_route.set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
        let _: bool = active_toc_slug.set_if_changed(String::new());
        EuvFullscreenContext::request_shell_chrome_reveal();
        return true;
    }
    let current_route: String = active_route.get_untracked();
    if let Some(page) = site.resolve_doc_link(current_route.as_str(), trimmed) {
        let _: bool = active_route.set_if_changed(page.get_route().clone());
        let _: bool = active_toc_slug.set_if_changed(String::new());
        EuvFullscreenContext::request_shell_chrome_reveal();
        true
    } else {
        false
    }
}

/// Classifies an HTTP response from `/api/page-artifacts` so absent static hosts (`404`/HTML fallback) silently omit the optional DevHub catalog while real DevHub JSON responses populate or surface explicit errors.
///
/// # Arguments
///
/// - `u16` - HTTP response status code.
/// - `Option<&str>` - Optional HTTP `Content-Type` header value.
/// - `&str` - Response body text.
///
/// # Returns
///
/// - `DocsCatalogProbeOutcome` - Typed probe classification (`Available`, `NotHosted`, or `Error`).
#[cfg(any(target_arch = "wasm32", test))]
#[must_use]
pub(crate) fn classify_catalog_response(
    status: u16,
    content_type: Option<&str>,
    body: &str,
) -> DocsCatalogProbeOutcome {
    if [404_u16, 405_u16, 501_u16].contains(&status) {
        return DocsCatalogProbeOutcome::NotHosted;
    }
    let trimmed: &str = body.trim_start();
    let is_json_ct: bool = content_type
        .is_some_and(|ct: &str| ct.to_ascii_lowercase().contains(DOCS_CATALOG_JSON_TOKEN));
    if trimmed.starts_with(DOCS_CATALOG_HTML_PREFIX)
        || (!is_json_ct && !trimmed.starts_with('{') && !trimmed.starts_with('['))
    {
        return DocsCatalogProbeOutcome::NotHosted;
    }
    if !(200..300).contains(&status) {
        return if is_json_ct {
            DocsCatalogProbeOutcome::Error(DOCS_CATALOG_ERR_SHAPE.to_string())
        } else {
            DocsCatalogProbeOutcome::NotHosted
        };
    }
    match parse_catalog_artifacts_json(body) {
        Ok(list) => DocsCatalogProbeOutcome::Available(list),
        Err(msg) => DocsCatalogProbeOutcome::Error(msg),
    }
}

/// Triggers an asynchronous browser `fetch("/api/page-artifacts")` request populating `state` catalog signals on WebAssembly without showing bogus warnings on static non-DevHub hosts.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state receiving parsed artifacts or error status.
/// - `bool` - Whether to display loading/error feedback (true for explicit retry, false for silent boot probe).
#[cfg(target_arch = "wasm32")]
fn trigger_wasm_catalog_fetch(state: &DocsViewerState, show_loading: bool) {
    let items_sig: Signal<Vec<DocsCatalogArtifact>> = state.get_catalog_items();
    let loading_sig: Signal<bool> = state.get_catalog_loading();
    let error_sig: Signal<bool> = state.get_catalog_error();
    if show_loading {
        let _: bool = loading_sig.set_if_changed(true);
    }
    let _: bool = error_sig.set_if_changed(false);
    spawn_local(async move {
        let outcome: DocsCatalogProbeOutcome = fetch_catalog_wasm(show_loading).await;
        let _: bool = loading_sig.set_if_changed(false);
        match outcome {
            DocsCatalogProbeOutcome::Available(list) => {
                let _: bool = items_sig.set(list);
                let _: bool = error_sig.set_if_changed(false);
            }
            DocsCatalogProbeOutcome::NotHosted => {
                let _: bool = error_sig.set_if_changed(false);
            }
            DocsCatalogProbeOutcome::Error(_) => {
                let _: bool = error_sig.set_if_changed(true);
            }
        }
        web_docs_wake_raf();
    });
}

/// Maps a network/fetch rejection to either an explicit error (on user retry) or silent `NotHosted` (on initial boot probe).
///
/// # Arguments
///
/// - `bool` - Whether network errors should be surfaced to the user.
///
/// # Returns
///
/// - `DocsCatalogProbeOutcome` - `Error` when `report_network_error` is `true`, otherwise `NotHosted`.
#[cfg(target_arch = "wasm32")]
fn catalog_network_failure_outcome(report_network_error: bool) -> DocsCatalogProbeOutcome {
    if report_network_error {
        DocsCatalogProbeOutcome::Error(DOCS_CATALOG_ERR_SHAPE.to_string())
    } else {
        DocsCatalogProbeOutcome::NotHosted
    }
}

/// Fetches `/api/page-artifacts` via `window.fetch` using `js_sys::Reflect` so zero extra `web-sys` features are required.
///
/// # Arguments
///
/// - `bool` - Whether network rejections should surface as an explicit error instead of silent `NotHosted`.
///
/// # Returns
///
/// - `DocsCatalogProbeOutcome` - Typed probe result distinguishing DevHub JSON from static origins.
#[cfg(target_arch = "wasm32")]
async fn fetch_catalog_wasm(report_network_error: bool) -> DocsCatalogProbeOutcome {
    let Some(win) = window() else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(fetch_val) = Reflect::get(&win, &JsValue::from_str(WEB_JS_FETCH)) else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(fetch_fn) = fetch_val.dyn_into::<Function>() else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(promise_val) = fetch_fn.call1(&win, &JsValue::from_str(DOCS_CATALOG_API_PATH)) else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(promise) = promise_val.dyn_into::<Promise>() else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(resp) = JsFuture::from(promise).await else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let status: u16 = Reflect::get(&resp, &JsValue::from_str(WEB_PROP_STATUS))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .map(|num: f64| num.clamp(0.0, f64::from(u16::MAX)) as u16)
        .unwrap_or(0);
    if [404_u16, 405_u16, 501_u16].contains(&status) {
        return DocsCatalogProbeOutcome::NotHosted;
    }
    let content_type: Option<String> = Reflect::get(&resp, &JsValue::from_str(WEB_PROP_HEADERS))
        .ok()
        .and_then(|hdrs: JsValue| {
            let get_fn: Function = Reflect::get(&hdrs, &JsValue::from_str(WEB_JS_HEADERS_GET))
                .ok()?
                .dyn_into::<Function>()
                .ok()?;
            get_fn
                .call1(&hdrs, &JsValue::from_str(WEB_HEADER_CONTENT_TYPE))
                .ok()?
                .as_string()
        });
    let Ok(text_val) = Reflect::get(&resp, &JsValue::from_str(WEB_JS_TEXT)) else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(text_fn) = text_val.dyn_into::<Function>() else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(text_promise_val) = text_fn.call0(&resp) else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(text_promise) = text_promise_val.dyn_into::<Promise>() else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let Ok(body_val) = JsFuture::from(text_promise).await else {
        return catalog_network_failure_outcome(report_network_error);
    };
    let body_str: String = body_val.as_string().unwrap_or_default();
    classify_catalog_response(status, content_type.as_deref(), &body_str)
}

/// Renders the compiled Rust `/api/page-artifacts` public catalog section with loading, localized error/retry, and expandable SHA-256 cards.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared reactive viewer state carrying catalog signals.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted catalog section container node.
pub(crate) fn mount_docs_catalog(state: &DocsViewerState, tokens: ThemeTokens) -> NodeId {
    let lang: String = state.get_site().resolved_lang().to_string();
    let [
        title_lbl,
        loading_lbl,
        err_lbl,
        retry_lbl,
        files_lbl,
        size_lbl,
        updated_lbl,
    ]: [&'static str; 7] = catalog_locale_labels(&lang);
    let state_body: DocsViewerState = state.clone();
    let build_catalog_children = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let palette: ThemePalette = live_tok.get_palette();
        let is_loading: bool = state_body.get_catalog_loading().get();
        let is_error: bool = state_body.get_catalog_error().get();
        let items: Vec<DocsCatalogArtifact> = state_body.get_catalog_items().get();
        if is_loading {
            return vec![view! {
                EuvAlert {
                    title: title_lbl.to_string()
                    description: loading_lbl.to_string()
                    tone: EuvTone::Primary
                    tokens: live_tok
                }
            }];
        }
        if is_error {
            let retry_state: DocsViewerState = state_body.clone();
            let on_retry = move |_: &Event| {
                #[cfg(target_arch = "wasm32")]
                trigger_wasm_catalog_fetch(&retry_state, true);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _: bool = retry_state.get_catalog_error().set_if_changed(false);
                }
            };
            return vec![{
                let column_group_zeta_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: column_group_zeta_style
                        EuvAlert {
                            title: title_lbl.to_string()
                            description: err_lbl.to_string()
                            tone: EuvTone::Warning
                            tokens: live_tok
                        }
                        EuvButton {
                            label: retry_lbl.to_string()
                            tokens: live_tok
                            on_click: on_retry
                        }
                    }
                }
            }];
        }
        if items.is_empty() {
            return Vec::new();
        }
        let mut cards: Vec<NodeId> = Vec::with_capacity(items.len());
        for art in items.into_iter() {
            let art_name: String = art.get_name().clone();
            let page_href: String = format!("/pages/{art_name}/");
            let files_tag: String = format!("{files_lbl}: {}", art.get_file_count());
            let size_tag: String = format!(
                "{size_lbl}: {}",
                format_catalog_bytes(art.get_total_bytes())
            );
            let updated_tag: String = format!(
                "{updated_lbl}: {}",
                format_catalog_utc(art.get_updated_at())
            );
            let sha_full: String = art.get_sha256().clone();
            let sha_copy_val: String = sha_full.clone();
            let copied_sig: Signal<bool> = Signal::new(false);
            let copy_hov_sig: Signal<bool> = Signal::new(false);
            let copy_press_sig: Signal<bool> = Signal::new(false);
            let copy_timer_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
            let copy_timer_click: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
            let sha_copy_ctx: Context = Context::current();
            let ctx_for_copy: Context = sha_copy_ctx.clone();
            let sha_open_sig: Signal<bool> = Signal::new(false);
            let on_copy_sha = move |_: &Event| {
                let _: bool = ctx_for_copy.copy_to_clipboard(&sha_copy_val);
                let _: bool = copied_sig.set_if_changed(true);
                EuvFullscreenButton::schedule_copy_feedback_reset(
                    &ctx_for_copy,
                    &copy_timer_click,
                    move || {
                        let _: bool = copied_sig.set_if_changed(false);
                    },
                );
            };
            let on_copy_enter = move |_: &Event| {
                let _: bool = copy_hov_sig.set_if_changed(true);
            };
            let on_copy_leave = move |_: &Event| {
                let _: bool = copy_hov_sig.set_if_changed(false);
                let _: bool = copy_press_sig.set_if_changed(false);
            };
            let on_copy_down = move |_: &Event| {
                let _: bool = copy_press_sig.set_if_changed(true);
            };
            let on_copy_up = move |_: &Event| {
                let _: bool = copy_press_sig.set_if_changed(false);
            };
            let copy_btn_style = move || -> Style {
                let live_tokens: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let mut button_style: Style = EuvFullscreenButton::toolbar_action_button_style(
                    live_tokens,
                    false,
                    copy_hov_sig.get(),
                    copy_press_sig.get(),
                );
                let _: &mut LayoutStyle = button_style
                    .get_mut_layout()
                    .set_width(Length::FitContent)
                    .set_column_gap(SPACE_XS);
                button_style
            };
            let copy_lbl_style = move || -> Style {
                let live_palette: ThemePalette =
                    UiThemeState::use_live_tokens(tokens).get_palette();
                let surf: SurfaceColors =
                    EuvFullscreenButton::resolve_toolbar_action_surface(live_palette, false, false);
                style! {
                    Text::Size(Length::Number(DOCS_FONT_XS))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(surf.get_fg())
                }
            };
            let copy_lbl_fn = move || -> String {
                if copied_sig.get() {
                    DOCS_CATALOG_SHA_COPIED.to_string()
                } else {
                    DOCS_CATALOG_SHA_COPY.to_string()
                }
            };
            let open_href: String = page_href.clone();
            let opened_sig: Signal<String> = state_body.get_last_opened_url();
            let on_open_art = move |_: &Event| {
                let _: bool = opened_sig.set_if_changed(open_href.clone());
                open_docs_external_url(&open_href, true);
            };
            let column_group_epsilon_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let text_eighth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Family(FontFamily::Monospace)
                Text::Color(palette.get_muted_foreground())
                Text::Selectable(Toggle::On)
            };
            let copy_timer_cleanup: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
            let sha_cleanup_ctx: Context = sha_copy_ctx.clone();
            let (copy_cleanup_scope, _): (Scope, ()) = Scope::run(|_: Scope| {
                ReactiveRuntime::on_cleanup(move || {
                    let pending_id: u64 = copy_timer_cleanup.replace(0);
                    sha_cleanup_ctx.cancel_timeout(pending_id);
                });
            });
            let sha_body: NodeId = view! {
                column {
                    style: column_group_epsilon_style
                    text {
                        style: text_eighth_style
                        { sha_full }
                    }
                    row {
                        bind_style: copy_btn_style
                        role: A11yRole::Button
                        a11y_label: DOCS_CATALOG_SHA_COPY.to_string()
                        on_pointer_enter: on_copy_enter
                        on_pointer_leave: on_copy_leave
                        on_pointer_down: on_copy_down
                        on_pointer_up: on_copy_up
                        on_click: on_copy_sha
                        text {
                            bind_style: copy_lbl_style
                            { copy_lbl_fn }
                        }
                    }
                }
            };
            Context::current().get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(sha_body, copy_cleanup_scope);
                },
                (),
            );
            let card_hov: Signal<bool> = Signal::new(false);
            let on_card_enter = move |_: &Event| {
                let _: bool = card_hov.set_if_changed(true);
            };
            let on_card_leave = move |_: &Event| {
                let _: bool = card_hov.set_if_changed(false);
            };
            let card_wrap_style = move || -> Style {
                let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                docs_interactive_card_style(tok, true, card_hov.get(), None)
            };
            let art_title_style = move || -> Style {
                let live_tok_now: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let lp: ThemePalette = live_tok_now.get_palette();
                let lg: ThemeGeometry = live_tok_now.get_geometry();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(lg.get_font_heading()))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(lp.surface(SurfaceRole::Card).get_fg())
                }
            };
            let art_sub_style = move || -> Style {
                let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(DOCS_FONT_MD))
                    Text::Color(lp.get_muted_foreground())
                }
            };
            let row_fifteenth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Wrap(FlexWrap::Wrap)
                Space::Gap(Length::Number(SPACE_XS))
                Flex::AlignItems(AlignItems::Center)
            };
            let column_group_delta_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Interact::StopEvent(Toggle::On)
            };
            let card_node: NodeId = view! {
                column {
                    bind_style: card_wrap_style
                    role: A11yRole::Link
                    a11y_label: art_name.clone()
                    on_click: on_open_art
                    on_pointer_enter: on_card_enter
                    on_pointer_leave: on_card_leave
                    text {
                        bind_style: art_title_style
                        { art_name }
                    }
                    text {
                        bind_style: art_sub_style
                        { updated_tag }
                    }
                    row {
                        style: row_fifteenth_style
                        role: A11yRole::Group
                        a11y_label: DOCS_CATALOG_CARD_CLASS.to_string()
                        EuvTag {
                            label: files_tag
                            tokens: live_tok
                        }
                        EuvTag {
                            label: size_tag
                            tokens: live_tok
                        }
                    }
                    column {
                        style: column_group_delta_style
                        EuvCollapsible {
                            open: sha_open_sig
                            title: "SHA-256".to_string()
                            content: sha_body
                            tokens: live_tok
                        }
                    }
                }
            };
            cards.push(card_node);
        }
        vec![mount_docs_balanced_card_grid(cards, 1, 2, 3, SPACE_SM)]
    };
    let state_vis: DocsViewerState = state.clone();
    let catalog_outer_style = move || -> Style {
        let visible: bool = state_vis.get_catalog_loading().get()
            || state_vis.get_catalog_error().get()
            || !state_vis.get_catalog_items().get().is_empty();
        style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Display(if visible { Display::Flex } else { Display::None })
        }
    };
    let column_group_gamma_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    view! {
        column {
            bind_style: catalog_outer_style
            role: A11yRole::Region
            a11y_label: DOCS_CATALOG_CARD_CLASS.to_string()
            EuvHeader {
                title: title_lbl.to_string()
                subtitle: DOCS_CATALOG_API_PATH.to_string()
                tokens: tokens
            }
            column {
                style: column_group_gamma_style
                bind_children: build_catalog_children
            }
        }
    }
}

/// Computes the relative site-root asset base prefix (`"./"` for root locale `"/"`, `"../"` for `"/en/"`, etc.) working under both root and subpath deployments.
///
/// # Arguments
///
/// - `&str` - Active locale prefix (for example `"/"`, `"/en/"`, `"/ja/"`).
///
/// # Returns
///
/// - `String` - Relative URL prefix reaching the built site root (`"./"`, `"../"`, ...).
#[must_use]
pub(crate) fn asset_base_for_locale_prefix(locale_prefix: &str) -> String {
    let depth: usize = locale_prefix
        .trim()
        .split('/')
        .filter(|seg: &&str| !seg.is_empty())
        .count();
    if depth == 0 {
        "./".to_string()
    } else {
        "../".repeat(depth)
    }
}

/// Resolves a portable relative locale-switch URL from `active_locale_prefix` to `target_locale_prefix` working under both `/` and `/pages/docs/`.
///
/// # Arguments
///
/// - `&str` - Currently active locale prefix (for example `"/"` or `"/en/"`).
/// - `&str` - Destination locale prefix (for example `"/"`, `"/en/"`, `"/ja/"`).
///
/// # Returns
///
/// - `String` - Relative navigation href targeting the destination locale directory.
#[must_use]
pub(crate) fn resolve_locale_switch_href(
    active_locale_prefix: &str,
    target_locale_prefix: &str,
) -> String {
    let base: String = asset_base_for_locale_prefix(active_locale_prefix);
    let target_rel: &str = target_locale_prefix.trim().trim_start_matches('/');
    if target_rel.is_empty() {
        base
    } else if target_rel.ends_with('/') {
        format!("{base}{target_rel}")
    } else {
        format!("{base}{target_rel}/")
    }
}

/// Builds a locale-switch navigation URL combining `base_url` and `target_locale_prefix` while preserving `active_route` and optional `active_anchor` in the hash fragment.
///
/// # Arguments
///
/// - `&str` - Base site URL or relative site-root prefix (for example `"/pages/docs/"`, `"./"`, or `"../"`).
/// - `&str` - Destination locale prefix (for example `"/"`, `"/en/"`, or `"/ja/"`).
/// - `&str` - Currently active documentation route path (for example `"/euv/ui/component/button"`).
/// - `Option<&str>` - Optional active TOC heading anchor slug (for example `Some("props")`).
///
/// # Returns
///
/// - `String` - Locale-switch URL preserving the current page route and optional `#anchor`.
#[must_use]
pub(crate) fn build_locale_switch_url(
    base_url: &str,
    target_locale_prefix: &str,
    active_route: &str,
    active_anchor: Option<&str>,
) -> String {
    let trimmed_base: &str = base_url.trim();
    let normalized_base: String = if trimmed_base.is_empty() {
        "./".to_string()
    } else if trimmed_base.ends_with('/') {
        trimmed_base.to_string()
    } else {
        format!("{trimmed_base}/")
    };
    let target_rel: &str = target_locale_prefix.trim().trim_start_matches('/');
    let dir_url: String = if target_rel.is_empty() {
        normalized_base
    } else if target_rel.ends_with('/') {
        format!("{normalized_base}{target_rel}")
    } else {
        format!("{normalized_base}{target_rel}/")
    };
    let route_trim: &str = active_route.trim().trim_start_matches('#').trim();
    let norm_route: String = if route_trim.is_empty() || route_trim == "/" {
        "/".to_string()
    } else if route_trim.starts_with('/') {
        route_trim.to_string()
    } else {
        format!("/{route_trim}")
    };
    let clean_anchor: Option<&str> = active_anchor
        .map(|text_value: &str| text_value.trim().trim_start_matches('#').trim())
        .filter(|alpha_val: &&str| !alpha_val.is_empty());
    match (norm_route.as_str(), clean_anchor) {
        ("/", None) => dir_url,
        ("/", Some(anchor)) => format!("{dir_url}#/#{anchor}"),
        (route, None) => format!("{dir_url}#{route}"),
        (route, Some(anchor)) => format!("{dir_url}#{route}#{anchor}"),
    }
}

/// Derives the site-root URL directory from `pathname` and `active_locale_prefix`, tolerating missing trailing slashes and `index.html`.
///
/// # Arguments
///
/// - `&str` - Browser `window.location.pathname` (for example `"/pages/docs/en"` or `"/pages/docs/en/index.html"`).
/// - `&str` - Active locale prefix (for example `"/"` or `"/en/"`).
///
/// # Returns
///
/// - `String` - Normalized site-root directory path ending in `'/'` (for example `"/pages/docs/"`).
#[must_use]
pub(crate) fn resolve_site_root_from_pathname(
    pathname: &str,
    active_locale_prefix: &str,
) -> String {
    let mut trimmed: &str = pathname.trim();
    if trimmed.is_empty() {
        return asset_base_for_locale_prefix(active_locale_prefix);
    }
    if trimmed.ends_with(DOCS_HTML_FILE_SUFFIX)
        && let Some((dir, _)) = trimmed.rsplit_once('/')
    {
        trimmed = dir;
    }
    let clean_path: String = format!("/{}/", trimmed.trim_matches('/')).replace("//", "/");
    let loc_trimmed: &str = active_locale_prefix.trim().trim_matches('/');
    if loc_trimmed.is_empty() {
        return clean_path;
    }
    let loc_seg: String = format!("/{loc_trimmed}/");
    if let Some(pos) = clean_path.rfind(loc_seg.as_str()) {
        let root_prefix: &str = &clean_path[..pos];
        if root_prefix.is_empty() {
            "/".to_string()
        } else {
            format!("{root_prefix}/")
        }
    } else {
        asset_base_for_locale_prefix(active_locale_prefix)
    }
}

/// Resolves the deployment site-root prefix from `pathname` for `site`, peeling off both active locale segments and known site routes on subpath deployments.
///
/// # Arguments
///
/// - `&DocSite` - Active loaded documentation site.
/// - `&str` - Browser `window.location.pathname`.
///
/// # Returns
///
/// - `String` - Normalized deployment root ending in `'/'` (for example `"/"`, `"/euv/"`, or `"/pages/docs/"`).
#[cfg(any(target_arch = "wasm32", test))]
#[must_use]
pub(crate) fn resolve_site_root_for_site(site: &DocSite, pathname: &str) -> String {
    let active_locale_prefix: &str = site.get_locale_prefix().as_str();
    if !active_locale_prefix.trim().trim_matches('/').is_empty() {
        return resolve_site_root_from_pathname(pathname, active_locale_prefix);
    }
    let decoded: String = DocSite::decode_percent_utf8(pathname.trim());
    let without_query: &str = decoded.split(['?', '#']).next().unwrap_or("").trim();
    let mut segments: Vec<String> = without_query
        .split('/')
        .filter(|seg: &&str| !seg.is_empty())
        .map(str::to_string)
        .collect();
    if segments
        .last()
        .is_some_and(|last: &String| last.eq_ignore_ascii_case(DOCS_SUFFIX_INDEX_HTML))
    {
        let _: Option<String> = segments.pop();
    }
    if let Some(last) = segments.last_mut()
        && let Some(stem) = last.strip_suffix(DOCS_SUFFIX_HTML)
    {
        *last = stem.to_string();
    }
    segments.retain(|seg: &String| !seg.is_empty());
    for split_idx in 0..=segments.len() {
        let tail: &[String] = &segments[split_idx..];
        let cand: String = if tail.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", tail.join("/"))
        };
        let is_match: bool = cand == DOCS_DIRECTORY_ROUTE
            || (cand != "/" && site.resolve_readable_route(&cand).is_some())
            || (cand == "/" && split_idx == segments.len());
        if is_match {
            let prefix: &[String] = &segments[..split_idx];
            return if prefix.is_empty() {
                "/".to_string()
            } else {
                format!("/{}/", prefix.join("/"))
            };
        }
    }
    "/".to_string()
}

/// Formats a compact `(route, scroll_y, active_slug)` session-storage payload for scroll-position restoration across refreshes.
///
/// # Arguments
///
/// - `&str` - Active canonical route path.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `&str` - Active TOC heading anchor slug (may be empty).
///
/// # Returns
///
/// - `String` - Pipe-delimited serialized snapshot string.
#[cfg(any(target_arch = "wasm32", test))]
#[must_use]
pub(crate) fn format_docs_scroll_snapshot(route: &str, scroll_y: f32, active_slug: &str) -> String {
    format!("{:.2}|{route}|{active_slug}", scroll_y.max(0.0))
}

/// Parses a serialized `DOCS_SCROLL_STORAGE_KEY` snapshot matching `expected_route`.
///
/// # Arguments
///
/// - `&str` - Raw `sessionStorage` string payload.
/// - `&str` - Expected canonical route path.
///
/// # Returns
///
/// - `Option<(f32, Option<String>)>` - Restored `(scroll_y, optional_slug)` when `expected_route` matches.
#[cfg(any(target_arch = "wasm32", test))]
#[must_use]
pub(crate) fn parse_docs_scroll_snapshot(
    raw: &str,
    expected_route: &str,
) -> Option<(f32, Option<String>)> {
    let mut parts: SplitN<'_, char> = raw.splitn(3, '|');
    let y_str: &str = parts.next()?.trim();
    let route_str: &str = parts.next()?.trim();
    let slug_str: &str = parts.next().unwrap_or("").trim();
    if route_str != expected_route {
        return None;
    }
    let scroll_y: f32 = y_str.parse::<f32>().ok()?.max(0.0);
    let slug_opt: Option<String> = (!slug_str.is_empty()).then(|| slug_str.to_string());
    Some((scroll_y, slug_opt))
}

/// Computes normalized 24×24 viewbox origin, unit scale, and Lucide-grade stroke width centered inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
///
/// # Returns
///
/// - `(f32, f32, f32, f32)` - Tuple `(ox, oy, u, stroke_width)`.
fn docs_icon_basis(bounds: Rect) -> (f32, f32, f32, f32) {
    let width_val: f32 = bounds.get_width().max(8.0);
    let height_val: f32 = bounds.get_height().max(8.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let tex_u: f32 = side / 24.0;
    let stroke_width: f32 = (1.75 * tex_u).clamp(1.2, 2.0);
    (ox, oy, tex_u, stroke_width)
}

/// Emits a line segment with precision rounded endcaps into `dl`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
fn docs_rounded_stroke(
    display_list: &mut DisplayList,
    from: Point,
    to: Point,
    color: Color,
    width: f32,
) {
    display_list.push(DrawCommand::Line {
        from,
        to,
        color,
        width,
    });
}

/// Returns the human-readable display label for a built-in `DesignScheme`.
///
/// # Arguments
///
/// - `DesignScheme` - Target design scheme variant.
///
/// # Returns
///
/// - `&'static str` - Clean display title shown in theme dropdown menus.
#[must_use]
pub(crate) fn docs_scheme_display_label(scheme: DesignScheme) -> &'static str {
    scheme.display_label()
}

/// Draws a Lucide-grade 24×24 `ListTree` / directory hierarchy vector icon into `display_list`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_directory_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, unit, stroke_width): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let dot_size: f32 = (stroke_width * 1.15).max(2.0);
    for (row_pos, line_start) in [
        (6.0_f32, 9.0_f32),
        (12.0_f32, 11.5_f32),
        (18.0_f32, 11.5_f32),
    ] {
        let dot_pos: f32 = if row_pos < 8.0 {
            ox + 4.0 * unit
        } else {
            ox + 6.5 * unit
        };
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                dot_pos - dot_size * 0.5,
                oy + row_pos * unit - dot_size * 0.5,
                dot_size,
                dot_size,
            ),
            color,
            radius: CornerRadius::all(RADIUS_PILL),
            border: Border::default(),
        });
        docs_rounded_stroke(
            display_list,
            Point::new(ox + line_start * unit, oy + row_pos * unit),
            Point::new(ox + 20.0 * unit, oy + row_pos * unit),
            color,
            stroke_width,
        );
    }
    docs_rounded_stroke(
        display_list,
        Point::new(ox + 4.0 * unit, oy + 8.5 * unit),
        Point::new(ox + 4.0 * unit, oy + 18.0 * unit),
        color,
        (stroke_width * 0.85).max(1.2),
    );
}

/// Draws a Lucide-grade 24×24 `Globe` multi-language vector icon (outer circle, equator, and dual meridian arcs) into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_globe_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * tex_u;
    let cy: f32 = oy + 12.0 * tex_u;
    let red_val: f32 = 9.0 * tex_u;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - red_val, cy - red_val, red_val * 2.0, red_val * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(stroke_width, color),
    });
    display_list.push(DrawCommand::Line {
        from: Point::new(cx - red_val + stroke_width * 0.4, cy),
        to: Point::new(cx + red_val - stroke_width * 0.4, cy),
        color,
        width: stroke_width,
    });
    let rx: f32 = 4.2 * tex_u;
    let steps: usize = 16;
    for sign in [-1.0_f32, 1.0_f32].into_iter() {
        let mut prev: Point = Point::new(cx, cy - red_val);
        for source_val in 1..=steps {
            let blend_factor: f32 = (source_val as f32) / (steps as f32);
            let ang: f32 = -FRAC_PI_2 + blend_factor * PI;
            let px: f32 = cx + sign * rx * ang.cos();
            let py: f32 = cy + red_val * ang.sin();
            let cur: Point = Point::new(px, py);
            display_list.push(DrawCommand::Line {
                from: prev,
                to: cur,
                color,
                width: stroke_width,
            });
            prev = cur;
        }
    }
}

/// Builds ordered footer segments `(label, target_url, is_icp, icon_path, alt)` with non-ICP repo links first and ICP / `footer_items` strictly last.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site containing footer text, link, and `footer_items`.
///
/// # Returns
///
/// - `Vec<(String, String, bool, String, String)>` - Non-empty ordered footer segments ready for symmetrical `|` rendering.
#[must_use]
pub(crate) fn build_docs_footer_segments(
    site: &DocSite,
) -> Vec<(String, String, bool, String, String)> {
    let non_icp_url: String = if site.get_footer_link().trim().is_empty() {
        DOCS_DEFAULT_REPO_URL.to_string()
    } else {
        site.get_footer_link().trim().to_string()
    };
    let raw_footer: &str = if site.get_footer().trim().is_empty() {
        DOCS_DEFAULT_FOOTER
    } else {
        site.get_footer().trim()
    };
    let mut segments: Vec<(String, String, bool, String, String)> =
        Vec::with_capacity(site.get_footer_items().len() + 4);
    for piece in raw_footer.split(['|', '｜', '·']) {
        let trimmed: &str = piece.trim();
        if !trimmed.is_empty() {
            segments.push((
                trimmed.to_string(),
                non_icp_url.clone(),
                false,
                String::new(),
                String::new(),
            ));
        }
    }
    let release_str: &str = EUV_DOCS_RELEASE_MARKER.trim();
    if !release_str.is_empty() {
        segments.push((
            release_str.to_string(),
            non_icp_url,
            false,
            String::new(),
            String::new(),
        ));
    }
    for item in site.get_footer_items().iter() {
        let label: String = item.get_text().trim().to_string();
        if label.is_empty() {
            continue;
        }
        let target_url: String = item.get_link().trim().to_string();
        let icon_url: String = item.get_icon().trim().to_string();
        let alt_txt: String = item.get_alt().trim().to_string();
        segments.push((label, target_url, true, icon_url, alt_txt));
    }
    segments
}

/// Renders the centered site footer row with non-ICP segments linking to the repository first, ICP / `footer_items` strictly last, and symmetrical `|` separators only between adjacent non-empty segments.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site containing footer text and `footer_items`.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted centered footer container handle.
pub(crate) fn mount_docs_footer(site: &DocSite, tokens: ThemeTokens) -> NodeId {
    mount_docs_footer_with_recorder(site, tokens, None)
}

/// Renders the centered site footer row while optionally recording clicked external URLs into `opened_url_sig`.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site containing footer text and `footer_items`.
/// - `ThemeTokens` - Active design tokens.
/// - `Option<Signal<String>>` - Optional URL recorder signal for deterministic click verification.
///
/// # Returns
///
/// - `NodeId` - Mounted centered footer container handle.
fn mount_docs_footer_with_recorder(
    site: &DocSite,
    tokens: ThemeTokens,
    opened_url_sig: Option<Signal<String>>,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let asset_base: String = asset_base_for_locale_prefix(site.get_locale_prefix().as_str());
    let segments: Vec<(String, String, bool, String, String)> = build_docs_footer_segments(site);
    let mut row_children: Vec<NodeId> = Vec::with_capacity(segments.len().saturating_mul(2));
    for (idx, (label, target_url, _, icon_url, alt_txt)) in segments.into_iter().enumerate() {
        if idx > 0 {
            row_children.push({
                let text_seventh_style: Style = style! {
                    Text::Size(Length::Number(DOCS_FONT_XS))
                    Text::Color(palette.get_muted_foreground())
                    Text::Align(TextAlign::Center)
                };
                view! {
                    text {
                        style: text_seventh_style
                        { DOCS_FOOTER_SEP }
                    }
                }
            });
        }
        let a11y_txt: String = if alt_txt.is_empty() {
            label.clone()
        } else {
            format!("{label} ({alt_txt})")
        };
        let icon_node_opt: Option<NodeId> = if !icon_url.is_empty() {
            let resolved_icon: String =
                EuvMarkdown::resolve_asset_url(icon_url.as_str(), asset_base.as_str());
            if let Some(buf) = Context::cached_network_image(&resolved_icon) {
                let ctx: Context = Context::current();
                Some(ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let computed_style: Style = style! {
                            Width::Size(Length::Number(DOCS_ICON_BASE))
                            Height::Size(Length::Number(DOCS_ICON_BASE))
                            Flex::Shrink(FlexFactor::None)
                        };
                        tree.create_image(buf, computed_style)
                    },
                    NodeId::default(),
                ))
            } else {
                None
            }
        } else {
            None
        };
        let click_url: String = target_url.clone();
        let has_link: bool = !click_url.is_empty();
        let seg_hov: Signal<bool> = Signal::new(false);
        let on_seg_enter = move |_: &Event| {
            if has_link {
                let _: bool = seg_hov.set_if_changed(true);
            }
        };
        let on_seg_leave = move |_: &Event| {
            let _: bool = seg_hov.set_if_changed(false);
        };
        let on_click_seg = move |_: &Event| {
            if !click_url.is_empty() {
                if let Some(sig) = opened_url_sig {
                    let _: bool = sig.set_if_changed(click_url.clone());
                }
                open_docs_external_url(&click_url, true);
            }
        };
        let seg_row_style = move || -> Style {
            let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            let lg: ThemeGeometry = tok.get_geometry();
            let hovered: bool = has_link && seg_hov.get();
            let bg: Color = if hovered {
                lp.interaction_colors(InteractionRole::GhostSurface, false, true, false)
                    .get_bg()
            } else {
                COLOR_TRANSPARENT
            };
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Paint::Background(bg)
                Space::Gap(Length::Number(SPACE_XS))
                Interact::Cursor(if has_link {
                    CursorIcon::Pointer
                    } else {
                        CursorIcon::Default
                })
            }
        };
        let text_color: Color = palette.get_muted_foreground();
        row_children.push({
            let text_sixth_style: Style = style! {
                Text::Size(Length::Number(DOCS_FONT_XS))
                Text::Weight(FontWeight::Normal)
                Text::Color(text_color)
                Text::Align(TextAlign::Center)
                Text::Selectable(Toggle::On)
            };
            view! {
                row {
                    bind_style: seg_row_style
                    role: if has_link { A11yRole::Link } else { A11yRole::Group }
                    a11y_label: a11y_txt
                    on_click: on_click_seg
                    on_pointer_enter: on_seg_enter
                    on_pointer_leave: on_seg_leave
                    if let Some(ic) = icon_node_opt {
                        { ic }
                    }
                    text {
                        style: text_sixth_style
                        { label }
                    }
                }
            }
        });
    }
    let column_group_beta_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::new(SPACE_MD, SPACE_MD, SPACE_SM, SPACE_MD))
    };
    let row_thirteenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Wrap(FlexWrap::Wrap)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(DOCS_FOOTER_SEP_GAP))
        Space::Padding(Edges::symmetric(0.0, SPACE_SM))
    };
    view! {
        column {
            style: column_group_beta_style
            EuvDivider {
                tokens: tokens
            }
            row {
                style: row_thirteenth_style
                ..row_children
            }
        }
    }
}

/// Recursively converts `DocCatalogNode` slices into `EuvTreeNode` items for the Docs home directory tree.
///
/// # Arguments
///
/// - `&[DocCatalogNode]` - Source catalog tree nodes.
/// - `&str` - Resolved documentation home route skipped at root depth when not a directory.
/// - `usize` - Current tree depth (`0` for level-1 entries).
///
/// # Returns
///
/// - `Vec<EuvTreeNode>` - Hierarchical `EuvTreeNode` items carrying route IDs on navigable leaf entries.
fn build_home_catalog_tree_nodes(
    nodes: &[DocCatalogNode],
    home_path: &str,
    depth: usize,
) -> Vec<EuvTreeNode> {
    let mut out: Vec<EuvTreeNode> = Vec::with_capacity(nodes.len());
    for node in nodes.iter() {
        if depth == 0 && !node.get_is_dir() && node.try_get_route().as_deref() == Some(home_path) {
            continue;
        }
        let mut children: Vec<EuvTreeNode> =
            build_home_catalog_tree_nodes(node.get_children(), home_path, depth + 1);
        if node.get_is_dir() {
            if children.is_empty() {
                let target_route: Option<&str> =
                    if node.get_has_own_content() && !node.get_index_disabled() {
                        node.try_get_route()
                            .as_deref()
                            .or_else(|| node.try_get_first_child_route().as_deref())
                    } else {
                        node.try_get_first_child_route()
                            .as_deref()
                            .or_else(|| node.try_get_route().as_deref())
                    };
                let mut leaf: EuvTreeNode = EuvTreeNode::new(node.get_title().clone(), Vec::new());
                if let Some(route) = target_route {
                    let _: &mut EuvTreeNode = leaf.set_id(Some(route.to_string()));
                }
                out.push(leaf);
            } else {
                if node.get_has_own_content()
                    && !node.get_index_disabled()
                    && let Some(own_route) = node.try_get_route().as_deref()
                    && !children
                        .iter()
                        .any(|child: &EuvTreeNode| child.node_id() == Some(own_route))
                {
                    children.insert(0, {
                        let mut item_val: EuvTreeNode =
                            EuvTreeNode::new(node.get_title().clone(), Vec::new());
                        let _: &mut EuvTreeNode = item_val.set_id(Some((own_route).into()));
                        item_val
                    });
                }
                out.push(EuvTreeNode::new(node.get_title().clone(), children));
            }
        } else {
            let mut leaf: EuvTreeNode = EuvTreeNode::new(node.get_title().clone(), Vec::new());
            if let Some(route) = node.try_get_route().as_deref() {
                let _: &mut EuvTreeNode = leaf.set_id(Some(route.to_string()));
            }
            out.push(leaf);
        }
    }
    out
}

/// Renders a `home: true` landing page with hero banner, CTA buttons, stat KPI grid, feature cards, Markdown body, and `/api/page-artifacts` catalog.
///
/// # Arguments
///
/// - `&DocPage` - Home page carrying hero, actions, stats, features, and body Markdown.
/// - `&DocsViewerState` - Shared reactive viewer state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted landing page container node.
fn mount_doc_home_page(page: &DocPage, state: &DocsViewerState, tokens: ThemeTokens) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let hero_title: String = page
        .try_get_hero_text()
        .clone()
        .filter(|text_value: &String| !text_value.trim().is_empty())
        .unwrap_or_else(|| page.get_title().clone());
    let hero_sub: String = if !page.get_summary().trim().is_empty() {
        page.get_summary().clone()
    } else {
        state.get_site().get_tagline().clone()
    };
    let mut action_buttons: Vec<NodeId> = page
        .get_actions()
        .iter()
        .map(|act: &DocHomeAction| {
            let link_url: String = act.get_link().clone();
            let state_act: DocsViewerState = state.clone();
            let on_act = move |_: &Event| {
                navigate_doc_href_in_state(&link_url, &state_act);
            };
            let variant: EuvButtonVariant = if act
                .get_kind()
                .eq_ignore_ascii_case(DOCS_HOME_ACTION_PRIMARY)
            {
                EuvButtonVariant::Primary
            } else {
                EuvButtonVariant::Outline
            };
            view! {
                EuvButton {
                    label: act.get_text().clone()
                    variant: variant
                    tokens: tokens
                    on_click: on_act
                }
            }
        })
        .collect();
    if action_buttons.is_empty() {
        let dir_route_sig: Signal<String> = state.get_active_route();
        let on_browse_dir = move |_: &Event| {
            let _: bool = dir_route_sig.set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
            EuvFullscreenContext::request_shell_chrome_reveal();
        };
        action_buttons.push(view! {
            EuvButton {
                label: state.directory_button_label().to_string()
                variant: EuvButtonVariant::Primary
                tokens: tokens
                on_click: on_browse_dir
            }
        });
    }
    let project_dirs: Vec<&DocCatalogNode> = state
        .get_catalog_tree()
        .iter()
        .filter(|node: &&DocCatalogNode| node.get_is_dir())
        .collect();
    let total_readable: usize = state.get_ordered_routes_cache().len();
    let stat_cards: Vec<NodeId> = if !page.get_stats().is_empty() {
        page.get_stats()
            .iter()
            .map(|stat_item: &DocHomeStat| {
                let label_str: String = if stat_item.get_icon().is_empty() {
                    stat_item.get_label().clone()
                } else {
                    format!("{} {}", stat_item.get_icon(), stat_item.get_label())
                };
                view! {
                    EuvStatCard {
                        label: label_str
                        value: stat_item.get_value().clone()
                        caption: String::new()
                        tokens: tokens
                    }
                }
            })
            .collect()
    } else if total_readable >= 2 {
        let [proj_lbl, pages_lbl, loc_lbl]: [&'static str; 3] = state.home_stat_labels();
        let locale_count: usize = state.get_site().get_locales().len().max(1);
        let mut auto_stats: Vec<NodeId> = Vec::with_capacity(3);
        if !project_dirs.is_empty() {
            auto_stats.push(view! {
                EuvStatCard {
                    label: proj_lbl.to_string()
                    value: project_dirs.len().to_string()
                    caption: String::new()
                    tokens: tokens
                }
            });
        }
        auto_stats.push(view! {
            EuvStatCard {
                label: pages_lbl.to_string()
                value: total_readable.to_string()
                caption: String::new()
                tokens: tokens
            }
        });
        auto_stats.push(view! {
            EuvStatCard {
                label: loc_lbl.to_string()
                value: locale_count.to_string()
                caption: String::new()
                tokens: tokens
            }
        });
        auto_stats
    } else {
        Vec::new()
    };
    let feature_cards: Vec<NodeId> = page
        .get_features()
        .iter()
        .map(|feat: &DocHomeFeature| {
            let link_url: String =
                normalize_docs_portable_href(feat.get_link(), state.get_site().get_url());
            let has_link: bool = !link_url.is_empty();
            let lower_link: String = link_url.to_ascii_lowercase();
            let is_external: bool = lower_link.starts_with(DOCS_URL_SCHEME_HTTP)
                || lower_link.starts_with(DOCS_URL_SCHEME_HTTPS)
                || lower_link.starts_with(DOCS_URL_SCHEME_MAILTO);
            let opened_sig: Signal<String> = state.get_last_opened_url();
            let state_feat: DocsViewerState = state.clone();
            let feat_title: String = feat.get_title().clone();
            let card_hov: Signal<bool> = Signal::new(false);
            let on_feat_enter = move |_: &Event| {
                if has_link {
                    let _: bool = card_hov.set_if_changed(true);
                }
            };
            let on_feat_leave = move |_: &Event| {
                let _: bool = card_hov.set_if_changed(false);
            };
            let on_open_feat = move |_: &Event| {
                if !has_link {
                    return;
                }
                if is_external {
                    let _: bool = opened_sig.set_if_changed(link_url.clone());
                    open_docs_external_url(&link_url, true);
                } else {
                    navigate_doc_href_in_state(&link_url, &state_feat);
                }
            };
            let feat_card_style = move || -> Style {
                let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                docs_interactive_card_style(
                    tok,
                    has_link,
                    card_hov.get(),
                    Some(DOCS_HOME_FEATURE_CARD_HEIGHT),
                )
            };
            let feat_title_style = move || -> Style {
                let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let lp: ThemePalette = tok.get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(DOCS_FONT_LG))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(lp.surface(SurfaceRole::Card).get_fg())
                    Text::Overflow(TextOverflow::Wrap)
                }
            };
            let feat_detail_style = move || -> Style {
                let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
                let mut detail_st: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(DOCS_FONT_MD))
                    Text::Color(lp.get_muted_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                    Text::Selectable(Toggle::On)
                };
                detail_st.get_mut_text().set_line_height(1.38);
                detail_st
            };
            view! {
                column {
                    bind_style: feat_card_style
                    role: if has_link { A11yRole::Link } else { A11yRole::Group }
                    a11y_label: feat_title.clone()
                    focusable: has_link
                    on_click: on_open_feat
                    on_pointer_enter: on_feat_enter
                    on_pointer_leave: on_feat_leave
                    text {
                        bind_style: feat_title_style
                        { feat_title }
                    }
                    text {
                        bind_style: feat_detail_style
                        { feat.get_details().clone() }
                    }
                }
            }
        })
        .collect();
    let active_route_hub: Signal<String> = state.get_active_route();
    let home_path: String = state.home_route();
    let home_tree_roots: Vec<EuvTreeNode> =
        build_home_catalog_tree_nodes(state.get_catalog_tree(), &home_path, 0);
    let home_tree_node: Option<NodeId> = if !home_tree_roots.is_empty() {
        let home_tree_sel: Signal<Option<String>> = Signal::new(None);
        let tree_id: NodeId = EuvTree::new(home_tree_roots, tokens)
            .default_expanded(false)
            .selected(home_tree_sel)
            .mount();
        let ctx_tree: Context = Context::current();
        let (nav_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                if let Some(dest) = home_tree_sel.get()
                    && dest.starts_with('/')
                {
                    let _: bool = home_tree_sel.set_if_changed(None);
                    let _: bool = active_route_hub.set_if_changed(dest);
                    EuvFullscreenContext::request_shell_chrome_reveal();
                }
            })
        });
        ctx_tree.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(tree_id, nav_scope);
            },
            (),
        );
        Some(tree_id)
    } else {
        None
    };
    let asset_base: String = state.asset_base();
    let md_body: NodeId = mount_docs_markdown_body(page, Some(state), &asset_base, false, tokens);
    let catalog_node: NodeId = mount_docs_catalog(state, tokens);
    let footer_node: NodeId = mount_docs_footer_with_recorder(
        state.get_site(),
        tokens,
        Some(state.get_last_opened_url()),
    );
    let mut action_row: EuvActionRow = EuvActionRow::new();
    for button_node in action_buttons.into_iter() {
        action_row = action_row.child(button_node);
    }
    let action_bar: NodeId = action_row.mount();
    let has_stats: bool = !stat_cards.is_empty();
    let stat_grid: NodeId = mount_docs_balanced_card_grid(stat_cards, 1, 3, 4, SPACE_MD);
    let hero_brand_logo: ImageBuffer = EuvBrandLogo::image();
    let home_outer_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
    };
    let column_eighteenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(DOCS_HOME_MAX_WIDTH))
        Space::Gap(Length::Number(SPACE_LG))
    };
    let row_eleventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_MD))
    };
    let row_twelfth_style: Style = style! {
        Width::Size(Length::Number(52.0))
        Height::Size(Length::Number(52.0))
        Flex::Shrink(FlexFactor::None)
        Paint::Radius(Length::Number(geometry.get_radius_lg()))
        Paint::Background(palette.get_background())
        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Hidden)
    };
    let image_style: Style = style! {
        Width::Size(Length::Number(44.0))
        Height::Size(Length::Number(44.0))
    };
    let column_nineteenth_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_XS))
    };
    let hero_eyebrow_row: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let vp_home: Signal<Size> = Context::current().get_viewport_size();
    let text_tertiary_style = move || -> Style {
        let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let compact: bool = vp_home.get().get_width() < DOCS_COMPACT_SEARCH_BREAKPOINT;
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(if compact { 22.0 } else { 28.0 }))
            Text::Weight(FontWeight::Bold)
            Text::Color(live_p.get_foreground())
        }
    };
    let text_quaternary_style = move || -> Style {
        let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let compact: bool = vp_home.get().get_width() < DOCS_COMPACT_SEARCH_BREAKPOINT;
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(if compact { 13.5 } else { 14.5 }))
            Text::Weight(FontWeight::Normal)
            Text::Color(live_p.get_muted_foreground())
        }
    };
    let column_twentieth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let feature_grid_node: Option<NodeId> = if !feature_cards.is_empty() {
        Some(mount_docs_balanced_card_grid(
            feature_cards,
            1,
            2,
            4,
            SPACE_SM,
        ))
    } else {
        None
    };
    let site_badge_lbl: String = state.get_site().get_title().clone();
    let features_heading: String = state.home_features_title().to_string();
    let projects_heading: String = state.home_projects_title().to_string();
    view! {
        column {
            style: home_outer_style
            column {
                style: column_eighteenth_style
                EuvCard {
                    title: String::new()
                    tokens: tokens
                    row {
                        style: row_eleventh_style
                        row {
                            style: row_twelfth_style
                            image {
                                source: hero_brand_logo
                                style: image_style
                            }
                        }
                        column {
                            style: column_nineteenth_style
                            row {
                                style: hero_eyebrow_row
                                EuvBadge {
                                    label: site_badge_lbl
                                    tone: EuvTone::Primary
                                    tokens: tokens
                                }
                            }
                            text {
                                bind_style: text_tertiary_style
                                { hero_title }
                            }
                            if !hero_sub.trim().is_empty() {
                                text {
                                    bind_style: text_quaternary_style
                                    { hero_sub }
                                }
                            }
                        }
                    }
                    { action_bar }
                }
                if has_stats {
                    { stat_grid }
                }
                if let Some(feat_grid) = feature_grid_node {
                    column {
                        style: column_twentieth_style
                        EuvHeader {
                            title: features_heading
                            subtitle: String::new()
                            tokens: tokens
                        }
                        { feat_grid }
                    }
                }
                if let Some(dir_tree) = home_tree_node {
                    column {
                        style: column_twentieth_style
                        EuvHeader {
                            title: projects_heading
                            subtitle: String::new()
                            tokens: tokens
                        }
                        { dir_tree }
                    }
                }
                { md_body }
                { catalog_node }
                { footer_node }
            }
        }
    }
}

/// Finds the nearest enclosing `ScrollView` ancestor of `node_id` in `tree`.
///
/// # Arguments
///
/// - `&SceneTree` - Active scene graph.
/// - `NodeId` - Starting descendant node.
///
/// # Returns
///
/// - `Option<NodeId>` - Enclosing scroll container handle when present.
fn find_enclosing_scroll_view(tree: &SceneTree, node_id: NodeId) -> Option<NodeId> {
    let mut cur: Option<NodeId> = tree.get_node(node_id).and_then(SceneNode::parent_id);
    while let Some(pid) = cur {
        if let Some(item_count) = tree.get_node(pid) {
            if matches!(item_count.get_kind(), NodeKind::ScrollView) {
                return Some(pid);
            }
            cur = item_count.parent_id();
        } else {
            break;
        }
    }
    None
}

/// Resets vertical scroll offset to `0.0` on the active visible scroll view inside `root`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Subtree root to search.
fn reset_active_scroll_in_subtree(tree: &mut SceneTree, root: NodeId) {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        if matches!(node.get_kind(), NodeKind::ScrollView) {
            let cur: Point = node.get_layout_box().get_scroll_offset();
            if cur.get_y().abs() > 0.5 || cur.get_x().abs() > 0.5 {
                tree.set_scroll_offset(nid, Point::new(0.0, 0.0));
                tree.mark_dirty(nid, DIRTY_PAINT);
            }
        }
        for child in tree.children_vec(nid).into_iter() {
            stack.push(child);
        }
    }
}

/// Normalizes a heading title for resilient TOC-to-scene matching (case-insensitive, stripped of inline code ticks and collapsed whitespace).
///
/// # Arguments
///
/// - `&str` - Raw heading title string.
///
/// # Returns
///
/// - `String` - Normalized lowercase heading comparison key.
#[must_use]
fn normalize_heading_match_key(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut prev_space: bool = true;
    for ch in raw.chars() {
        if ch == '`' {
            continue;
        }
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            for low in ch.to_lowercase() {
                out.push(low);
            }
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        let _: Option<char> = out.pop();
    }
    out
}

/// Strips `:shortcode:` emoji aliases and non-alphanumeric symbols from a heading string so TOC titles match rendered emoji headings reliably.
///
/// # Arguments
///
/// - `&str` - Raw heading or TOC title string.
///
/// # Returns
///
/// - `String` - Lowercased alphanumeric word key stripped of emoji shortcodes and symbols.
#[must_use]
fn strip_heading_shortcodes_and_symbols(raw: &str) -> String {
    let mut no_codes: String = String::with_capacity(raw.len());
    let mut rest: &str = raw;
    while let Some(open_idx) = rest.find(':') {
        no_codes.push_str(&rest[..open_idx]);
        let after_open: &str = &rest[open_idx + 1..];
        if let Some(close_idx) = after_open.find(':') {
            let token: &str = &after_open[..close_idx];
            let valid_shortcode: bool = !token.is_empty()
                && token
                    .bytes()
                    .all(|b: u8| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'+'));
            if valid_shortcode {
                no_codes.push(' ');
                rest = &after_open[close_idx + 1..];
                continue;
            }
        }
        no_codes.push(':');
        rest = after_open;
    }
    no_codes.push_str(rest);
    let mut out: String = String::with_capacity(no_codes.len());
    let mut prev_space: bool = true;
    for ch in no_codes.chars() {
        if ch.is_alphanumeric() {
            for low in ch.to_lowercase() {
                out.push(low);
            }
            prev_space = false;
        } else if !prev_space {
            out.push(' ');
            prev_space = true;
        }
    }
    if out.ends_with(' ') {
        let _: Option<char> = out.pop();
    }
    out
}

/// Resolves and matches rendered heading scene node handles inside `body_root` once against `toc_items` for O(log H) zero-allocation ScrollSpy updates.
///
/// # Arguments
///
/// - `&SceneTree` - Laid-out scene graph.
/// - `NodeId` - Mounted Markdown document body root handle.
/// - `&[DocTocItem]` - Ordered page table-of-contents heading descriptors.
///
/// # Returns
///
/// - `Vec<(String, NodeId)>` - Matched `(slug, heading_node_id)` pairs in canonical document order.
fn resolve_toc_heading_nodes(
    tree: &SceneTree,
    body_root: NodeId,
    toc_items: &[DocTocItem],
) -> Vec<(String, NodeId)> {
    if toc_items.is_empty() {
        return Vec::new();
    }
    let mut rendered_headings: Vec<(String, String, NodeId)> = Vec::new();
    let mut stack: Vec<NodeId> = vec![body_root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        if let Some(a11y) = node.a11y_props_ref()
            && a11y.get_role() == A11yRole::Heading
            && let Some(bounds) = tree.node_screen_bounds(nid)
            && bounds.get_height() > 1.0
        {
            let lbl: &str = a11y.get_label().as_str();
            rendered_headings.push((
                normalize_heading_match_key(lbl),
                strip_heading_shortcodes_and_symbols(lbl),
                nid,
            ));
            continue;
        }
        if let NodeKind::Text(txt) = node.get_kind()
            && node.style_ref().get_text().get_font_size() >= 15.0
            && let Some(bounds) = tree.node_screen_bounds(nid)
            && bounds.get_height() > 1.0
        {
            rendered_headings.push((
                normalize_heading_match_key(txt.as_str()),
                strip_heading_shortcodes_and_symbols(txt.as_str()),
                nid,
            ));
        }
        let children: Vec<NodeId> = tree.children_vec(nid);
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    let mut matched: Vec<(String, NodeId)> = Vec::with_capacity(toc_items.len());
    let mut search_from: usize = 0;
    for (item_idx, item) in toc_items.iter().enumerate() {
        let title_str: &str = item.get_title().as_str();
        let needle: String = normalize_heading_match_key(title_str);
        let needle_stripped: String = strip_heading_shortcodes_and_symbols(title_str);
        if needle.is_empty() && needle_stripped.is_empty() {
            continue;
        }
        let mut found_pos: Option<(usize, NodeId)> = None;
        for (idx, (txt, _, nid)) in rendered_headings.iter().enumerate().skip(search_from) {
            if !needle.is_empty() && txt == &needle {
                found_pos = Some((idx, *nid));
                break;
            }
        }
        if found_pos.is_none() && !needle.is_empty() {
            for (idx, (txt, _, nid)) in rendered_headings.iter().enumerate().skip(search_from) {
                if !txt.is_empty() && (txt.contains(&needle) || needle.contains(txt.as_str())) {
                    found_pos = Some((idx, *nid));
                    break;
                }
            }
        }
        if found_pos.is_none() && !needle_stripped.is_empty() {
            for (idx, (_, stripped, nid)) in rendered_headings.iter().enumerate().skip(search_from)
            {
                if !stripped.is_empty()
                    && (stripped == &needle_stripped
                        || stripped.contains(&needle_stripped)
                        || needle_stripped.contains(stripped.as_str()))
                {
                    found_pos = Some((idx, *nid));
                    break;
                }
            }
        }
        if found_pos.is_none()
            && toc_items.len() == rendered_headings.len()
            && search_from <= item_idx
            && let Some((_, _, nid)) = rendered_headings.get(item_idx)
        {
            found_pos = Some((item_idx, *nid));
        }
        if let Some((idx, nid)) = found_pos {
            search_from = idx + 1;
            matched.push((item.get_slug().clone(), nid));
        }
    }
    matched
}

/// Ensures `cached_nodes` contains valid laid-out heading `NodeId` pairs for `body_root`, rebuilding lazily only once after layout or invalidation.
///
/// # Arguments
///
/// - `&SceneTree` - Laid-out scene graph.
/// - `NodeId` - Mounted Markdown document body root handle.
/// - `&[DocTocItem]` - Ordered page table-of-contents heading descriptors.
/// - `&Rc<RefCell<Vec<(String, NodeId)>>>` - Per-page heading handle cache.
fn ensure_cached_toc_heading_nodes(
    tree: &SceneTree,
    body_root: NodeId,
    toc_items: &[DocTocItem],
    cached_nodes: &Rc<RefCell<Vec<(String, NodeId)>>>,
) {
    if toc_items.is_empty() {
        return;
    }
    let needs_build: bool = cached_nodes
        .try_borrow()
        .ok()
        .map(|list: Ref<'_, Vec<(String, NodeId)>>| {
            list.is_empty()
                || list
                    .iter()
                    .any(|(_, nid): &(String, NodeId)| tree.get_node(*nid).is_none())
        })
        .unwrap_or(true);
    if needs_build {
        let resolved: Vec<(String, NodeId)> = resolve_toc_heading_nodes(tree, body_root, toc_items);
        if !resolved.is_empty()
            && let Ok(mut guard) = cached_nodes.try_borrow_mut()
        {
            *guard = resolved;
        }
    }
}

/// Scrolls the enclosing `ScrollView` to `target_slug` using the O(H) cached heading node table, returning the applied clamped scroll Y.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Mounted document body root.
/// - `NodeId` - Enclosing page `NodeKind::ScrollView` handle.
/// - `&[DocTocItem]` - Ordered page table-of-contents descriptors.
/// - `&Rc<RefCell<Vec<(String, NodeId)>>>` - Per-page cached heading `(slug, NodeId)` table.
/// - `&str` - Target TOC heading anchor slug.
/// - `f32` - Upward layout shift in logical pixels when an inline collapsible TOC above the article is collapsing on the same click.
///
/// # Returns
///
/// - `Option<f32>` - Applied clamped `scroll_y` offset when the heading resolved in layout.
fn scroll_doc_to_toc_slug_cached(
    tree: &mut SceneTree,
    body_root: NodeId,
    scroll_id: NodeId,
    toc_items: &[DocTocItem],
    cached_nodes: &Rc<RefCell<Vec<(String, NodeId)>>>,
    target_slug: &str,
    collapse_shift_y: f32,
) -> Option<f32> {
    let scroll_bounds: Rect = tree.node_screen_bounds(scroll_id)?;
    if scroll_bounds.get_height() < 2.0 {
        return None;
    }
    ensure_cached_toc_heading_nodes(tree, body_root, toc_items, cached_nodes);
    let target_nid: NodeId =
        cached_nodes
            .try_borrow()
            .ok()
            .and_then(|list: Ref<'_, Vec<(String, NodeId)>>| {
                list.iter()
                    .find(|(slug, _): &&(String, NodeId)| slug == target_slug)
                    .map(|(_, nid): &(String, NodeId)| *nid)
            })?;
    let heading_bounds: Rect = tree.node_screen_bounds(target_nid)?;
    let (cur_scroll, content_h, inner_top_pad, scroll_view_h): (Point, f32, f32, f32) = tree
        .get_node(scroll_id)
        .map(|scene_node: &SceneNode| {
            let layout_box: LayoutBox = scene_node.get_layout_box();
            let outer_bounds: Rect = layout_box.get_bounds();
            let inner_bounds: Rect = layout_box.get_content_bounds();
            let top_pad: f32 = (inner_bounds.get_y() - outer_bounds.get_y()).max(0.0);
            let inner_h: f32 = inner_bounds.get_height();
            let resolved_h: f32 = if inner_h > 1.0 {
                inner_h
            } else {
                scroll_bounds.get_height()
            };
            (
                layout_box.get_scroll_offset(),
                layout_box.get_content_size().get_height(),
                top_pad,
                resolved_h,
            )
        })
        .unwrap_or((Point::default(), 0.0, 0.0, scroll_bounds.get_height()));
    let scroll_content_top: f32 = scroll_bounds.get_y() + inner_top_pad;
    let shift: f32 = collapse_shift_y.max(0.0);
    let content_y: f32 = (heading_bounds.get_y() - shift - scroll_content_top
        + cur_scroll.get_y().max(0.0))
    .max(0.0);
    let effective_content_h: f32 = (content_h - shift).max(0.0);
    let max_scroll: f32 = (effective_content_h - scroll_view_h).max(0.0);
    let target_y: f32 = SafeSync::clamp_f32(content_y - 16.0, 0.0, max_scroll);
    tree.set_scroll_offset(scroll_id, Point::new(cur_scroll.get_x(), target_y));
    tree.mark_dirty(scroll_id, DIRTY_PAINT);
    Some(target_y)
}

/// Ensures `target_id` sits comfortably inside the visible viewport of `scroll_id`, scrolling only when outside the inset band.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph with computed layout bounds.
/// - `NodeId` - Enclosing `NodeKind::ScrollView` handle.
/// - `NodeId` - Descendant item handle to bring into view.
/// - `f32` - Minimum vertical breathing margin in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` when layout bounds were valid and visibility was verified or adjusted.
fn scroll_node_into_scroll_view(
    tree: &mut SceneTree,
    scroll_id: NodeId,
    target_id: NodeId,
    margin: f32,
) -> bool {
    if !tree.is_node_visible(scroll_id) || !tree.is_node_visible(target_id) {
        return false;
    }
    let Some(scroll_rect) = tree.node_screen_bounds(scroll_id) else {
        return false;
    };
    let Some(target_rect) = tree.node_screen_bounds(target_id) else {
        return false;
    };
    let item_h: f32 = target_rect.get_height();
    let (cur_off, content_h, inner_top_pad, view_h): (Point, f32, f32, f32) =
        match tree.get_node(scroll_id) {
            Some(scroll_node) => {
                let layout_box: LayoutBox = scroll_node.get_layout_box();
                let outer_bounds: Rect = layout_box.get_bounds();
                let inner_bounds: Rect = layout_box.get_content_bounds();
                let top_pad: f32 = (inner_bounds.get_y() - outer_bounds.get_y()).max(0.0);
                let resolved_h: f32 = if inner_bounds.get_height() > 1.0 {
                    inner_bounds.get_height()
                } else {
                    scroll_rect.get_height()
                };
                (
                    layout_box.get_scroll_offset(),
                    layout_box.get_content_size().get_height(),
                    top_pad,
                    resolved_h,
                )
            }
            None => return false,
        };
    if view_h < 2.0 || item_h < 1.0 {
        return false;
    }
    let max_scroll: f32 = (content_h - view_h).max(0.0);
    if max_scroll <= 0.5 {
        return true;
    }
    let view_top: f32 = scroll_rect.get_y() + inner_top_pad;
    let eff_margin: f32 = margin.min((view_h - item_h).max(0.0) * 0.4);
    let safe_top: f32 = view_top + eff_margin;
    let safe_bottom: f32 = view_top + view_h - eff_margin;
    let item_top: f32 = target_rect.get_y();
    let item_bottom: f32 = item_top + item_h;
    if item_top >= safe_top && item_bottom <= safe_bottom {
        return true;
    }
    let rel_top: f32 = cur_off.get_y() + (item_top - view_top);
    let centered: f32 = SafeSync::clamp_f32(rel_top - (view_h - item_h) * 0.5, 0.0, max_scroll);
    if (centered - cur_off.get_y()).abs() > 0.5 {
        tree.set_scroll_offset(scroll_id, Point::new(cur_off.get_x(), centered));
        tree.mark_dirty(scroll_id, DIRTY_PAINT);
    }
    true
}

/// Computes the currently active TOC heading slug in O(log H) binary search with zero heap allocations using cached heading `NodeId` handles.
///
/// # Arguments
///
/// - `&SceneTree` - Laid-out scene graph.
/// - `NodeId` - Mounted document Markdown body root handle.
/// - `NodeId` - Enclosing page `NodeKind::ScrollView` handle.
/// - `&[DocTocItem]` - Ordered page table-of-contents heading descriptors.
/// - `&Rc<RefCell<Vec<(String, NodeId)>>>` - Per-page cached heading `(slug, NodeId)` table.
///
/// # Returns
///
/// - `Option<String>` - Active heading slug closest to the reading viewport top.
fn compute_active_toc_slug_cached(
    tree: &SceneTree,
    body_root: NodeId,
    scroll_id: NodeId,
    toc_items: &[DocTocItem],
    cached_nodes: &Rc<RefCell<Vec<(String, NodeId)>>>,
) -> Option<String> {
    if toc_items.is_empty() {
        return None;
    }
    let scroll_rect: Rect = tree.node_screen_bounds(scroll_id)?;
    if scroll_rect.get_height() < 2.0 {
        return toc_items
            .first()
            .map(|it: &DocTocItem| it.get_slug().clone());
    }
    let (cur_y, content_h, inner_top_pad, scroll_view_h): (f32, f32, f32, f32) = tree
        .get_node(scroll_id)
        .map(|scene_node: &SceneNode| {
            let layout_box: LayoutBox = scene_node.get_layout_box();
            let outer_bounds: Rect = layout_box.get_bounds();
            let inner_bounds: Rect = layout_box.get_content_bounds();
            let top_pad: f32 = (inner_bounds.get_y() - outer_bounds.get_y()).max(0.0);
            let inner_h: f32 = inner_bounds.get_height();
            let resolved_h: f32 = if inner_h > 1.0 {
                inner_h
            } else {
                scroll_rect.get_height()
            };
            (
                layout_box.get_scroll_offset().get_y().max(0.0),
                layout_box.get_content_size().get_height(),
                top_pad,
                resolved_h,
            )
        })
        .unwrap_or((0.0, 0.0, 0.0, scroll_rect.get_height()));
    let max_scroll: f32 = (content_h - scroll_view_h).max(0.0);
    if max_scroll > 8.0 && cur_y >= max_scroll - 4.0 {
        return toc_items
            .last()
            .map(|it: &DocTocItem| it.get_slug().clone());
    }
    ensure_cached_toc_heading_nodes(tree, body_root, toc_items, cached_nodes);
    let threshold_screen_y: f32 = scroll_rect.get_y() + inner_top_pad + 24.0;
    if let Ok(list) = cached_nodes.try_borrow()
        && !list.is_empty()
    {
        let idx_past: usize = list.partition_point(|(_, nid): &(String, NodeId)| {
            tree.node_screen_bounds(*nid)
                .map(|b: Rect| b.get_y() <= threshold_screen_y)
                .unwrap_or(true)
        });
        if idx_past > 0 {
            return Some(list[idx_past - 1].0.clone());
        }
        return Some(list[0].0.clone());
    }
    toc_items
        .first()
        .map(|it: &DocTocItem| it.get_slug().clone())
}

/// Ensures a single `NodeKind::ScrollView` handle has a non-destructive scroll observer pulsing `scroll_tick`, pruning stale node handles automatically.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Target `NodeKind::ScrollView` handle.
/// - `&Rc<RefCell<Vec<NodeId>>>` - Registry of already-hooked page scroll view handles.
/// - `Signal<u64>` - Monotonic scroll tick signal pulsed on every scroll event.
fn ensure_page_scroll_hooked(
    tree: &mut SceneTree,
    scroll_id: NodeId,
    hooked: &Rc<RefCell<Vec<NodeId>>>,
    scroll_tick: Signal<u64>,
) {
    if scroll_id == NodeId::default() {
        return;
    }
    let is_scroll: bool = tree
        .get_node(scroll_id)
        .map(|scene_node: &SceneNode| matches!(scene_node.get_kind(), NodeKind::ScrollView))
        .unwrap_or(false);
    if !is_scroll {
        return;
    }
    if let Ok(mut list) = hooked.try_borrow_mut() {
        list.retain(|nid: &NodeId| tree.get_node(*nid).is_some());
        if list.contains(&scroll_id) {
            return;
        }
        if let Some(wn) = tree.get_node_mut(scroll_id) {
            let prev_handler: Option<EventHandler> = wn
                .get_handlers()
                .handler_for(&EventKind::Scroll(Point::default()));
            let wrapped: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
                if let Some(prev) = prev_handler.as_ref()
                    && let Ok(mut factor_val) = prev.try_borrow_mut()
                {
                    factor_val(ui_event);
                }
                let _: bool = {
                    if let Some(mut updated_value) = scroll_tick.try_get_untracked() {
                        updated_value = updated_value.wrapping_add(1);
                        scroll_tick.set(updated_value)
                    } else {
                        false
                    }
                };
            }));
            wn.get_mut_handlers().set_on_scroll(Some(wrapped));
            list.push(scroll_id);
        }
    }
}

/// Attaches a non-destructive scroll observer to every child `NodeKind::ScrollView` inside `outlet_host` so page scrolling pulses `scroll_tick`.
///
/// # Arguments
///
/// - `&SceneHandle` - Shared scene handle.
/// - `NodeId` - Mounted `EuvRouterOutlet` root container handle.
/// - `&Rc<RefCell<Vec<NodeId>>>` - Registry of already-hooked page scroll view handles.
/// - `Signal<u64>` - Monotonic scroll tick signal pulsed on every page scroll event.
fn hook_outlet_page_scrolls(
    scene: &SceneHandle,
    outlet_host: NodeId,
    hooked: &Rc<RefCell<Vec<NodeId>>>,
    scroll_tick: Signal<u64>,
) {
    if outlet_host == NodeId::default() {
        return;
    }
    scene.with_write(
        |tree: &mut SceneTree| {
            let kids: Vec<NodeId> = tree.children_vec(outlet_host);
            for kid in kids.into_iter() {
                ensure_page_scroll_hooked(tree, kid, hooked, scroll_tick);
            }
        },
        (),
    );
}

/// Aligns the left-sidebar active catalog row into viewport bounds and refreshes sticky TOC / ScrollSpy after layout completes.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `&SceneHandle` - Laid-out scene graph handle.
pub(crate) fn sync_docs_post_layout_positions(state: &DocsViewerState, scene: &SceneHandle) {
    hook_outlet_page_scrolls(
        scene,
        state.get_outlet_root().get(),
        state.get_hooked_page_scrolls(),
        state.get_scroll_tick(),
    );
    let cur_route: String = state.get_active_route().get_untracked();
    let target_row_opt: Option<NodeId> = state.get_catalog_row_nodes().try_borrow().ok().and_then(
        |map: Ref<'_, HashMap<String, NodeId>>| {
            if let Some(&nid) = map.get(&cur_route) {
                return Some(nid);
            }
            let mut prefix: &str = cur_route.as_str();
            while let Some((head, _)) = prefix.rsplit_once('/') {
                if head.is_empty() {
                    break;
                }
                if let Some(&nid) = map.get(head) {
                    return Some(nid);
                }
                prefix = head;
            }
            None
        },
    );
    if let Some(row_id) = target_row_opt {
        scene.with_write(
            |tree: &mut SceneTree| {
                if let Some(scroll_id) = find_enclosing_scroll_view(tree, row_id) {
                    let _: bool = scroll_node_into_scroll_view(tree, scroll_id, row_id, 24.0);
                }
            },
            (),
        );
    }
    let is_no_toc_route: bool = cur_route == DOCS_DIRECTORY_ROUTE
        || state
            .find_page_fast(&cur_route)
            .is_none_or(|p: &DocPage| p.get_is_home() || p.get_toc().is_empty());
    if is_no_toc_route
        && let Some((saved_y, _)) = state.get_pending_scroll_restore().get_untracked()
    {
        let outlet_id: NodeId = state.get_outlet_root().get();
        let consumed: bool = scene.with_write(
            |tree: &mut SceneTree| {
                let mut active_scroll: Option<NodeId> = None;
                for child_id in tree.children_vec(outlet_id) {
                    if tree.is_node_visible(child_id)
                        && tree.get_node(child_id).is_some_and(|n: &SceneNode| {
                            matches!(n.get_kind(), NodeKind::ScrollView)
                        })
                    {
                        active_scroll = Some(child_id);
                        break;
                    }
                }
                let Some(scroll_id) = active_scroll else {
                    return false;
                };
                let Some(scroll_rect) = tree.node_screen_bounds(scroll_id) else {
                    return false;
                };
                if scroll_rect.get_height() < 2.0 {
                    return false;
                }
                let (cur_x, content_h, view_h): (f32, f32, f32) = tree
                    .get_node(scroll_id)
                    .map(|scene_node: &SceneNode| {
                        let lb: LayoutBox = scene_node.get_layout_box();
                        let ih: f32 = lb.get_content_bounds().get_height();
                        (
                            lb.get_scroll_offset().get_x(),
                            lb.get_content_size().get_height(),
                            if ih > 1.0 {
                                ih
                            } else {
                                scroll_rect.get_height()
                            },
                        )
                    })
                    .unwrap_or((0.0, 0.0, scroll_rect.get_height()));
                let max_scroll: f32 = (content_h - view_h).max(0.0);
                let clamped_y: f32 = SafeSync::clamp_f32(saved_y, 0.0, max_scroll);
                tree.set_scroll_offset(scroll_id, Point::new(cur_x, clamped_y));
                tree.mark_dirty(scroll_id, DIRTY_PAINT);
                true
            },
            false,
        );
        if consumed {
            let _: bool = state.get_pending_scroll_restore().set_if_changed(None);
        }
    }
    let _: bool = {
        if let Some(mut updated_value) = (state.get_scroll_tick()).try_get_untracked() {
            updated_value = updated_value.wrapping_add(1);
            (state.get_scroll_tick()).set(updated_value)
        } else {
            false
        }
    };
}

/// Builds the shared ellipsized single-line label `Style` used by TOC, sidebar catalog, and directory rows.
///
/// # Arguments
///
/// - `f32` - Font size in logical pixels.
/// - `bool` - Whether the label renders with medium active emphasis weight.
/// - `Color` - Foreground text color.
/// - `f32` - Line-height multiplier.
/// - `bool` - Whether to center the text node vertically via `AlignSelf::Center`.
///
/// # Returns
///
/// - `Style` - Flex-shrinking ellipsized text style.
#[must_use]
fn docs_tree_label_style(
    font_size: f32,
    is_active: bool,
    color: Color,
    line_height: f32,
    center_self: bool,
) -> Style {
    let mut computed_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(font_size))
        Text::Weight(if is_active {
            FontWeight::Medium
            } else {
                FontWeight::Normal
        })
        Text::Color(color)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    if center_self {
        let _: &mut LayoutStyle = computed_style
            .get_mut_layout()
            .set_align_self(AlignSelf::Center);
    }
    let _: &mut TextStyle = computed_style.get_mut_text().set_line_height(line_height);
    computed_style
}

/// Builds the nested child column `Style` placed beside a tree guide hairline inside collapsible branches.
///
/// # Arguments
///
/// - `f32` - Vertical gap in logical pixels between sibling child nodes.
///
/// # Returns
///
/// - `Style` - Flex-growing column style for tree branch children.
#[must_use]
fn docs_tree_children_col_style(gap_px: f32) -> Style {
    style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(gap_px))
    }
}

/// Mounts a shared collapsible documentation tree branch with hover wiring, chevron repaint tracking, and vertical guide hairline.
///
/// # Arguments
///
/// - `DocsTreeBranchSpec` - Layout, signal, and slot specification for the branch.
/// - `RowStyleFn` - Reactive style closure for the interactive branch row.
/// - `TxtStyleFn` - Reactive style closure for the branch title text.
/// - `ClickFn` - Click handler attached to the interactive branch row.
/// - `ChevClickFn` - Click handler attached to the disclosure chevron toggle.
/// - `ChevColorFn` - Resolver computing the disclosure chevron color from the live palette.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Pair `(branch_root_node, interactive_row_node)`.
fn mount_docs_tree_branch<RowStyleFn, TxtStyleFn, ClickFn, ChevClickFn, ChevColorFn>(
    spec: DocsTreeBranchSpec,
    row_style: RowStyleFn,
    txt_style: TxtStyleFn,
    on_row_click: ClickFn,
    on_chev_click: ChevClickFn,
    chev_color: ChevColorFn,
) -> (NodeId, NodeId)
where
    RowStyleFn: Fn() -> Style + 'static,
    TxtStyleFn: Fn() -> Style + 'static,
    ClickFn: Fn(&Event) + 'static,
    ChevClickFn: Fn(&Event) + 'static,
    ChevColorFn: Fn(ThemePalette) -> Color + 'static,
{
    let DocsTreeBranchSpec {
        title,
        role,
        hovered_sig,
        expanded_sig,
        chevron_before_label,
        chevron_box_px,
        branch_gap_px,
        indent_left_px,
        leading_node,
        trailing_node,
        children_node,
        chevron_dirty_route,
        tokens,
    } = spec;
    let has_children: bool = children_node.is_some();
    let on_row_enter = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_row_leave = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
    };
    let (chev_btn_opt, chev_canvas): (Option<NodeId>, NodeId) = if has_children {
        let mut chev_id: NodeId = NodeId::default();
        let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
            let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
            EuvIcon::draw_disclosure_chevron(
                expanded_sig.get_untracked(),
                bounds,
                display_list,
                chev_color(lp),
            );
        };
        let chev_btn_style: Style = style! {
            Width::Size(Length::Number(chevron_box_px))
            Height::Size(Length::Number(chevron_box_px))
            Space::Padding(Edges::all(SPACE_XS))
            Paint::Radius(Length::Number(tokens.get_geometry().get_radius_sm()))
            Flex::AlignSelf(AlignSelf::Center)
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Interact::Cursor(CursorIcon::Pointer)
            Interact::StopEvent(Toggle::On)
        };
        let chev_canvas_style: Style = style! {
            Width::Size(Length::Number(10.0))
            Height::Size(Length::Number(10.0))
        };
        let btn: NodeId = view! {
            row {
                style: chev_btn_style
                on_click: on_chev_click
                canvas {
                    node_ref: chev_id
                    style: chev_canvas_style
                    painter: paint_chev
                }
            }
        };
        (Some(btn), chev_id)
    } else {
        (None, NodeId::default())
    };
    let (chev_before, chev_after): (Option<NodeId>, Option<NodeId>) = if chevron_before_label {
        (chev_btn_opt, None)
    } else {
        (None, chev_btn_opt)
    };
    let child_wrap_style = move || -> Style {
        let is_open: bool = expanded_sig.get();
        style! {
            Flex::Direction(FlexDirection::Row)
            Layout::Display(if is_open { Display::Flex } else { Display::None })
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(2.0, 0.0, 2.0, indent_left_px))
            Space::Gap(Length::Number(SPACE_SM))
            Flex::AlignItems(AlignItems::Stretch)
        }
    };
    let guide_line_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Width::Size(Length::Number(1.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(lp.get_border())
        }
    };
    let branch_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(branch_gap_px))
    };
    let mut row_node: NodeId = NodeId::default();
    let branch_node: NodeId = view! {
        column {
            style: branch_style
            row {
                node_ref: row_node
                bind_style: row_style
                role: role
                a11y_label: title.clone()
                on_click: on_row_click
                on_pointer_enter: on_row_enter
                on_pointer_leave: on_row_leave
                if let Some(lead) = leading_node {
                    { lead }
                }
                if let Some(chev) = chev_before {
                    { chev }
                }
                text {
                    bind_style: txt_style
                    { title }
                }
                if let Some(chev) = chev_after {
                    { chev }
                }
                if let Some(trail) = trailing_node {
                    { trail }
                }
            }
            if let Some(children_list) = children_node {
                row {
                    bind_style: child_wrap_style
                    view {
                        bind_style: guide_line_style
                    }
                    { children_list }
                }
            }
        }
    };
    if has_children {
        let ctx: Context = Context::current();
        let scene: SceneHandle = ctx.get_scene().clone();
        let (chev_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let _: bool = expanded_sig.get();
                if let Some(route_sig) = chevron_dirty_route {
                    let _: String = route_sig.get();
                }
                let _: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                scene.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(chev_canvas, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(branch_node, chev_scope);
            },
            (),
        );
    }
    (branch_node, row_node)
}

/// Recursively mounts one nested tree-structured TOC branch with vertical guide hairlines, collapsible sub-branches, and active heading accent.
///
/// # Arguments
///
/// - `&DocTocTreeNode` - Tree heading node.
/// - `usize` - Zero-based nesting depth inside the TOC tree.
/// - `Signal<String>` - Active heading anchor slug signal.
/// - `DocTocPickCallback` - Callback invoked with `(slug, title)` when a heading entry is clicked.
/// - `Option<&Rc<RefCell<HashMap<String, NodeId>>>>` - Optional registry recording `(slug -> row_id)` for auto-scrolling the active TOC entry into view.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted TOC tree branch node.
fn mount_docs_toc_tree_branch(
    node: &DocTocTreeNode,
    depth: usize,
    active_slug: Signal<String>,
    on_pick: DocTocPickCallback,
    row_registry: Option<&Rc<RefCell<HashMap<String, NodeId>>>>,
    tokens: ThemeTokens,
) -> NodeId {
    let has_children: bool = !node.get_children().is_empty();
    let slug_owned: String = node.get_item().get_slug().clone();
    let title_owned: String = node.get_item().get_title().clone();
    let expanded_sig: Signal<bool> = Signal::new(true);
    let hovered_sig: Signal<bool> = Signal::new(false);
    let slug_for_style: String = slug_owned.clone();
    let row_style = move || -> Style {
        let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let is_active: bool = active_slug.get() == slug_for_style;
        let active_bg: Option<Color> = is_active.then(|| lp.get_primary().multiply_alpha(0.10));
        let mut st: Style = docs_interactive_row_style(
            tok,
            active_bg,
            true,
            hovered_sig.get(),
            30.0,
            Edges::symmetric(5.0, SPACE_SM),
        );
        let _: &mut LayoutStyle = st.get_mut_layout().set_column_gap(SPACE_SM);
        st
    };
    let slug_for_bar: String = slug_owned.clone();
    let bar_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let is_active: bool = active_slug.get() == slug_for_bar;
        let bar_bg: Color = if is_active {
            lp.get_primary()
        } else if hovered_sig.get() {
            lp.get_primary().multiply_alpha(0.35)
        } else if depth == 0 {
            lp.get_border().multiply_alpha(0.6)
        } else {
            COLOR_TRANSPARENT
        };
        style! {
            Width::Size(Length::Number(2.5))
            Height::Size(Length::Number(if is_active { 16.0 } else { 14.0 }))
            Flex::AlignSelf(AlignSelf::Center)
            Flex::Shrink(FlexFactor::None)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(bar_bg)
        }
    };
    let bar_node: NodeId = view! {
        view {
            bind_style: bar_style
        }
    };
    let slug_for_txt: String = slug_owned.clone();
    let txt_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let is_active: bool = active_slug.get() == slug_for_txt;
        let fg: Color = if is_active {
            lp.get_primary()
        } else if hovered_sig.get() || depth == 0 {
            lp.get_foreground()
        } else {
            lp.get_muted_foreground()
        };
        let font_sz: f32 = if depth == 0 {
            DOCS_FONT_MD
        } else {
            DOCS_FONT_SM
        };
        docs_tree_label_style(font_sz, is_active, fg, 1.35, true)
    };
    let slug_for_click: String = slug_owned.clone();
    let title_for_click: String = title_owned.clone();
    let pick_cb: DocTocPickCallback = Rc::clone(&on_pick);
    let on_row_click = move |_: &Event| {
        let _: bool = active_slug.set_if_changed(slug_for_click.clone());
        pick_cb(&slug_for_click, &title_for_click);
    };
    let on_toggle_branch = move |_: &Event| {
        let _: bool = expanded_sig.set(!expanded_sig.get_untracked());
    };
    let children_node: Option<NodeId> = has_children.then(|| {
        let child_nodes: Vec<NodeId> = node
            .get_children()
            .iter()
            .map(|child: &DocTocTreeNode| {
                mount_docs_toc_tree_branch(
                    child,
                    depth + 1,
                    active_slug,
                    Rc::clone(&on_pick),
                    row_registry,
                    tokens,
                )
            })
            .collect();
        let list_style: Style = docs_tree_children_col_style(1.0);
        view! {
            column {
                style: list_style
                ..child_nodes
            }
        }
    });
    let (branch, row_node): (NodeId, NodeId) = mount_docs_tree_branch(
        DocsTreeBranchSpec {
            title: title_owned,
            role: A11yRole::Link,
            hovered_sig,
            expanded_sig,
            chevron_before_label: false,
            chevron_box_px: 22.0,
            branch_gap_px: 1.0,
            indent_left_px: 8.0,
            leading_node: Some(bar_node),
            trailing_node: None,
            children_node,
            chevron_dirty_route: None,
            tokens,
        },
        row_style,
        txt_style,
        on_row_click,
        on_toggle_branch,
        |lp: ThemePalette| lp.get_muted_foreground(),
    );
    if let Some(reg) = row_registry
        && let Ok(mut map) = reg.try_borrow_mut()
    {
        let _: Option<NodeId> = map.insert(slug_owned, row_node);
    }
    branch
}

/// Mounts the tree-structured document TOC widget (`On This Page` localized heading) with nested heading branches and optional collapsible header for compact viewports.
///
/// # Arguments
///
/// - `&[DocTocItem]` - Flat page heading items.
/// - `&str` - Localized TOC heading title.
/// - `Signal<String>` - Reactive active heading slug signal.
/// - `DocTocPickCallback` - Callback invoked with `(slug, title)` when a heading is clicked.
/// - `Option<&Rc<RefCell<HashMap<String, NodeId>>>>` - Optional registry recording `(slug -> row_id)` for auto-scrolling the active TOC entry into view.
/// - `ThemeTokens` - Base design tokens.
/// - `bool` - When `true`, renders with an interactive collapsed-by-default disclosure toggle for narrow screens.
///
/// # Returns
///
/// - `NodeId` - Mounted tree-structured TOC container.
fn mount_docs_tree_toc(
    items: &[DocTocItem],
    title: &str,
    active_slug: Signal<String>,
    on_pick: DocTocPickCallback,
    row_registry: Option<&Rc<RefCell<HashMap<String, NodeId>>>>,
    tokens: ThemeTokens,
    collapsible_card: bool,
) -> NodeId {
    let roots: Vec<DocTocTreeNode> = DocTocTreeNode::from_flat(items);
    let item_count_lbl: String = items.len().to_string();
    let open_sig: Signal<bool> = Signal::new(!collapsible_card);
    let pick_for_branches: DocTocPickCallback = if collapsible_card {
        let inner_pick: DocTocPickCallback = Rc::clone(&on_pick);
        Rc::new(move |slug: &str, label_txt: &str| {
            let _: bool = open_sig.set_if_changed(false);
            inner_pick(slug, label_txt);
        })
    } else {
        on_pick
    };
    let branches: Vec<NodeId> = roots
        .iter()
        .map(|node: &DocTocTreeNode| {
            mount_docs_toc_tree_branch(
                node,
                0,
                active_slug,
                Rc::clone(&pick_for_branches),
                row_registry,
                tokens,
            )
        })
        .collect();
    let title_owned: String = title.to_string();
    let container_style = move || -> Style {
        let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let lg: ThemeGeometry = tok.get_geometry();
        let card_s: SurfaceColors = lp.surface(SurfaceRole::Card);
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(if collapsible_card { Edges::symmetric(SPACE_SM, SPACE_MD) } else { Edges::all(SPACE_MD) })
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(lg.get_border_width(), card_s.get_border()))
            Paint::Radius(Length::Number(lg.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let header_txt_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignSelf(AlignSelf::Center)
            Text::Size(Length::Number(DOCS_FONT_XS))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(lp.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let count_pill_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Height::Size(Length::Number(18.0))
            Space::Padding(Edges::symmetric(0.0, 6.0))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(lp.get_muted())
        }
    };
    let count_txt_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Flex::AlignSelf(AlignSelf::Center)
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.get_muted_foreground())
        }
    };
    let hdr_divider_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let is_open: bool = open_sig.get();
        style! {
            Layout::Display(if is_open { Display::Flex } else { Display::None })
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Paint::Background(lp.get_border().multiply_alpha(0.6))
        }
    };
    let paint_toc_icon = move |bounds: Rect, display_list: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        EuvIcon::draw(
            EuvIconName::Menu,
            bounds,
            display_list,
            lp.get_muted_foreground(),
        );
    };
    let body_style = move || -> Style {
        let is_open: bool = open_sig.get();
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(if is_open {
                Display::Flex
                } else {
                    Display::None
            })
            Width::Size(Length::Percent(100.0))
            if collapsible_card { Height::Max(Length::Number(DOCS_INLINE_TOC_MAX_HEIGHT)) } else { Height::Max(Length::Auto) }
            Layout::Overflow(if collapsible_card {
                Overflow::Scroll
                } else {
                    Overflow::Visible
            })
            Space::Gap(Length::Number(2.0))
        }
    };
    let on_toggle_card = move |_: &Event| {
        if collapsible_card {
            let _: bool = open_sig.set(!open_sig.get_untracked());
        }
    };
    let paint_hdr_chev = move |bounds: Rect, display_list: &mut DisplayList| {
        let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        EuvIcon::draw_disclosure_chevron(
            open_sig.get_untracked(),
            bounds,
            display_list,
            lp.get_muted_foreground(),
        );
    };
    let mut hdr_chev: NodeId = NodeId::default();
    let row_ninth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Number(if collapsible_card { 32.0 } else { 22.0 }))
        if collapsible_card { Space::Padding(Edges::symmetric(SPACE_XS, 2.0)) } else { Space::Padding(Edges::all(0.0)) }
        Paint::Radius(Length::Number(tokens.get_geometry().get_radius_sm()))
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
        Interact::Cursor(if collapsible_card { CursorIcon::Pointer } else { CursorIcon::Default })
    };
    let toc_icon_style: Style = style! {
        Width::Size(Length::Number(DOCS_ICON_MD))
        Height::Size(Length::Number(DOCS_ICON_MD))
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let canvas_seventh_style: Style = style! {
        Width::Size(Length::Number(DOCS_ICON_SM))
        Height::Size(Length::Number(DOCS_ICON_SM))
        Flex::AlignSelf(AlignSelf::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let toc_node: NodeId = view! {
        column {
            bind_style: container_style
            role: if collapsible_card { A11yRole::Navigation } else { A11yRole::Group }
            a11y_label: title_owned.clone()
            row {
                style: row_ninth_style
                role: if collapsible_card { A11yRole::Button } else { A11yRole::Group }
                a11y_label: title_owned.clone()
                focusable: collapsible_card
                on_click: on_toggle_card
                canvas {
                    style: toc_icon_style
                    painter: paint_toc_icon
                }
                text {
                    bind_style: header_txt_style
                    { title_owned }
                }
                if collapsible_card {
                    row {
                        bind_style: count_pill_style
                        text {
                            bind_style: count_txt_style
                            { item_count_lbl }
                        }
                    }
                    canvas {
                        node_ref: hdr_chev
                        style: canvas_seventh_style
                        painter: paint_hdr_chev
                    }
                }
            }
            view {
                bind_style: hdr_divider_style
            }
            column {
                bind_style: body_style
                ..branches
            }
        }
    };
    if collapsible_card {
        let ctx: Context = Context::current();
        let scale_factor: SceneHandle = ctx.get_scene().clone();
        let (hdr_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let _: bool = open_sig.get();
                let _: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                scale_factor.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(hdr_chev, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(toc_node, hdr_scope);
            },
            (),
        );
    }
    toc_node
}

/// Mounts a centered password unlock gate card for a password-protected documentation page or section.
///
/// # Arguments
///
/// - `&DocPage` - Protected documentation page.
/// - `&DocsViewerState` - Shared viewer state managing unlocked password secrets.
/// - `&str` - Required password string.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted centered password unlock card.
fn mount_docs_password_gate(
    page: &DocPage,
    state: &DocsViewerState,
    secret: &str,
    tokens: ThemeTokens,
) -> NodeId {
    let lang_lower: String = state.get_site().resolved_lang().to_ascii_lowercase();
    let (lock_title_lbl, desc_str, placeholder_str, btn_str, err_str): (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ) = if lang_lower.starts_with(DOCS_LANG_PREFIX_ZH) {
        (
            DOCS_LOCK_TITLE_ZH,
            DOCS_LOCK_DESC_ZH,
            DOCS_LOCK_PLACEHOLDER_ZH,
            DOCS_LOCK_BTN_ZH,
            DOCS_LOCK_ERR_ZH,
        )
    } else if lang_lower.starts_with(DOCS_LANG_PREFIX_JA) {
        (
            DOCS_LOCK_TITLE_JA,
            DOCS_LOCK_DESC_JA,
            DOCS_LOCK_PLACEHOLDER_JA,
            DOCS_LOCK_BTN_JA,
            DOCS_LOCK_ERR_JA,
        )
    } else if lang_lower.starts_with(DOCS_LANG_PREFIX_KO) {
        (
            DOCS_LOCK_TITLE_KO,
            DOCS_LOCK_DESC_KO,
            DOCS_LOCK_PLACEHOLDER_KO,
            DOCS_LOCK_BTN_KO,
            DOCS_LOCK_ERR_KO,
        )
    } else {
        (
            DOCS_LOCK_TITLE_EN,
            DOCS_LOCK_DESC_EN,
            DOCS_LOCK_PLACEHOLDER_EN,
            DOCS_LOCK_BTN_EN,
            DOCS_LOCK_ERR_EN,
        )
    };
    let title_str: String = format!("{lock_title_lbl} · {}", page.get_title());
    let input_sig: Signal<String> = Signal::new(String::new());
    let wrong_sig: Signal<bool> = Signal::new(false);
    let secret_owned: String = secret.trim().to_string();
    let st_unlock: DocsViewerState = state.clone();
    let secret_key: String = secret_owned.clone();
    let st_unlock_key: DocsViewerState = state.clone();
    let on_unlock = move |_: &Event| {
        let attempt: String = input_sig.get_untracked();
        if st_unlock.try_unlock_password(&secret_owned, &attempt) {
            let _: bool = wrong_sig.set_if_changed(false);
        } else {
            let _: bool = wrong_sig.set_if_changed(true);
        }
    };
    let err_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Layout::Display(if wrong_sig.get() {
                Display::Flex
                } else {
                    Display::None
            })
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(DOCS_FONT_XS))
            Text::Color(lp.readable_foreground_with(lp.get_destructive(), lp.get_card()))
        }
    };
    let unlock_btn: NodeId = EuvButton::new(btn_str.to_string(), tokens)
        .variant(EuvButtonVariant::Primary)
        .small()
        .on_click(on_unlock)
        .mount();
    let password_input: NodeId = EuvInput::new(input_sig, placeholder_str.to_string(), tokens)
        .password(true)
        .trailing(unlock_btn)
        .mount();
    let mut pw_ctx: Context = Context::current();
    let inner_input_opt: Option<NodeId> = pw_ctx.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![password_input];
            while let Some(nid) = stack.pop() {
                if tree
                    .get_node(nid)
                    .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Input(_)))
                {
                    return Some(nid);
                }
                stack.extend(tree.children_vec(nid));
            }
            None
        },
        None,
    );
    if let Some(inner_input) = inner_input_opt {
        pw_ctx.on_key(inner_input, move |ui_event: &Event| {
            if matches!(ui_event.get_kind(), EventKind::KeyDown(KeyCode::Enter, _)) {
                let attempt: String = input_sig.get_untracked();
                if st_unlock_key.try_unlock_password(&secret_key, &attempt) {
                    let _: bool = wrong_sig.set_if_changed(false);
                } else {
                    let _: bool = wrong_sig.set_if_changed(true);
                }
            }
        });
    }
    let column_fourteenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(Edges::symmetric(SPACE_2XL, SPACE_MD))
    };
    let column_fifteenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(420.0))
    };
    view! {
        column {
            style: column_fourteenth_style
            column {
                style: column_fifteenth_style
                EuvCard {
                    title: title_str
                    subtitle: desc_str
                    tokens: tokens
                    { password_input }
                    text {
                        bind_style: err_style
                        { err_str }
                    }
                }
            }
        }
    }
}

/// Mounts the shared `EuvDocMetaBar` metadata strip for a documentation article or standalone page.
///
/// # Arguments
///
/// - `&DocPage` - Documentation page supplying section, reading metrics, route, and optional updated date.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted metadata bar node handle.
fn mount_docs_meta_bar(page: &DocPage, tokens: ThemeTokens) -> NodeId {
    let mut meta_bar: EuvDocMetaBar = EuvDocMetaBar::new(
        page.get_section().clone(),
        page.reading_minutes(),
        page.word_count(),
        tokens,
    )
    .source_path(page.get_route().clone());
    if let Some(updated) = page.try_get_updated().as_deref() {
        meta_bar = meta_bar.updated(updated);
    }
    meta_bar.mount()
}

/// Mounts the shared `EuvEmpty` placeholder view used when no documentation page matches the route.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted empty-state node handle.
fn mount_docs_empty_page(tokens: ThemeTokens) -> NodeId {
    view! {
        EuvEmpty {
            title: EMPTY_PAGE_TITLE.to_string()
            description: EMPTY_PAGE_MSG.to_string()
            tokens: tokens
        }
    }
}

/// Mounts a page's `EuvMarkdown` body (or optional fallback document blocks) isolated inside `EuvErrorBoundary`.
///
/// # Arguments
///
/// - `&DocPage` - Documentation page providing Markdown source and fallback blocks.
/// - `Option<&DocsViewerState>` - Optional viewer state enabling in-app link navigation.
/// - `&str` - Base URL or path used to resolve relative Markdown assets.
/// - `bool` - When `true`, mounts `mount_fallback_doc_blocks` if the Markdown body is blank; otherwise returns an empty full-width column.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted error-boundary-isolated document body node handle.
fn mount_docs_markdown_body(
    page: &DocPage,
    state: Option<&DocsViewerState>,
    asset_base: &str,
    use_fallback_blocks: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let has_markdown: bool = !page.get_markdown_body().trim().is_empty();
    if !has_markdown && !use_fallback_blocks {
        let empty_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        return view! {
            column {
                style: empty_style
            }
        };
    }
    let scope_name: String = format!("{DOCS_BOUNDARY_MARKDOWN_PREFIX}{}", page.get_route());
    let markdown_owned: Option<String> = has_markdown.then(|| page.get_markdown_body().clone());
    let fallback_page: Option<DocPage> = (!has_markdown).then(|| page.clone());
    let state_owned: Option<DocsViewerState> = state.cloned();
    let asset_owned: String = asset_base.to_string();
    EuvErrorBoundary::new(scope_name, tokens)
        .content(move || {
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
            if let Some(md_text) = markdown_owned.as_ref() {
                let mut md: EuvMarkdown = EuvMarkdown::new(md_text.clone(), live_tok)
                    .style(style! {
                        Text::SelectMode(TextSelectMode::SelectAndCopy)
                    })
                    .asset_base(asset_owned.clone());
                if let Some(st_ref) = state_owned.as_ref() {
                    let state_for_link: DocsViewerState = st_ref.clone();
                    md = md.on_link(move |url: &str| {
                        navigate_doc_href_in_state(url, &state_for_link);
                    });
                }
                md.mount()
            } else if let Some(page_ref) = fallback_page.as_ref() {
                mount_fallback_doc_blocks(page_ref, &asset_owned, live_tok)
            } else {
                let empty_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                };
                view! {
                    column {
                        style: empty_style
                    }
                }
            }
        })
        .mount()
}

/// Wraps a documentation route view inside `EuvErrorBoundary`, automatically recovering when navigating back after a fault while preserving `PageRetention::Freeze` for healthy pages.
///
/// # Arguments
///
/// - `&str` - Canonical route path used to label the boundary scope and detect return navigation.
/// - `Signal<String>` - Active canonical viewer route signal.
/// - `ThemeTokens` - Active design tokens.
/// - `BuilderFn` - Lazy route subtree builder executed inside the error boundary.
///
/// # Returns
///
/// - `NodeId` - Mounted error-boundary host node wrapping the route subtree.
fn mount_docs_route_boundary<BuilderFn>(
    route_path: &str,
    active_route: Signal<String>,
    tokens: ThemeTokens,
    builder: BuilderFn,
) -> NodeId
where
    BuilderFn: FnMut() -> NodeId + 'static,
{
    let scope_name: String = format!("{DOCS_BOUNDARY_ROUTE_PREFIX}{route_path}");
    let own_route: String = route_path.to_string();
    let reset_sig: Signal<u64> = Signal::new(0);
    let faulted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let faulted_on_err: Rc<Cell<bool>> = Rc::clone(&faulted);
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
    };
    let mut boundary: EuvErrorBoundary = EuvErrorBoundary::new(scope_name, tokens)
        .reset_key(reset_sig)
        .on_error(move |_: &FaultRecord, _: ErrorBoundaryTelemetry| {
            faulted_on_err.set(true);
        })
        .content(builder);
    let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
    let host: NodeId = boundary.mount();
    let prev_route: Rc<RefCell<String>> = Rc::new(RefCell::new(active_route.get_untracked()));
    let (watch_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let cur_route: String = active_route.get();
            let changed: bool = prev_route
                .try_borrow_mut()
                .ok()
                .map(|mut prev: RefMut<'_, String>| {
                    if *prev != cur_route {
                        *prev = cur_route.clone();
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            if changed && cur_route == own_route && faulted.replace(false) {
                let next_rev: u64 = reset_sig.get_untracked().wrapping_add(1);
                let _: bool = reset_sig.set_if_changed(next_rev);
            }
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            let child_layout: Option<(Length, AlignSelf)> = tree
                .first_child(host)
                .and_then(|cid: NodeId| tree.get_node(cid))
                .map(|cnode: &SceneNode| {
                    let lay: LayoutStyle = cnode.style_ref().get_layout();
                    (lay.get_max_width(), lay.get_align_self())
                });
            if let Some((child_max_w, child_align_self)) = child_layout
                && let Some(host_node) = tree.get_node_mut(host)
            {
                let host_lay: &mut LayoutStyle = host_node.get_mut_style().get_mut_layout();
                let _: &mut LayoutStyle = host_lay
                    .set_max_width(child_max_w)
                    .set_align_self(child_align_self);
                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                tree.mark_dirty(host, dirty_l | DIRTY_PAINT);
            }
            tree.attach_scope(host, watch_scope);
        },
        (),
    );
    host
}

/// Renders a standard documentation article page purely from `euv-ui` components (`EuvBreadcrumb`, `EuvDocMetaBar`, `EuvHeader`, tree-structured sticky right `TOC`, `EuvMarkdown`, `EuvDivider`, `EuvDocPager`, centered `mount_docs_footer`), honoring password gates when configured.
///
/// # Arguments
///
/// - `&DocPage` - Documentation page to render.
/// - `&DocsViewerState` - Shared reactive viewer state for route, TOC, password unlock, and pager interactivity.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted article page container node.
pub(crate) fn mount_doc_page_with_context(
    page: &DocPage,
    state: &DocsViewerState,
    tokens: ThemeTokens,
) -> NodeId {
    if page.get_is_home() {
        return mount_doc_home_page(page, state, tokens);
    }
    if let Some(secret) = page.try_get_password().as_deref()
        && !secret.trim().is_empty()
    {
        let page_owned: DocPage = page.clone();
        let state_owned: DocsViewerState = state.clone();
        let secret_owned: String = secret.trim().to_string();
        let build_gated = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
            let unlocked: bool = state_owned.is_password_unlocked(&secret_owned);
            if unlocked {
                vec![mount_unlocked_doc_article(
                    &page_owned,
                    &state_owned,
                    live_tok,
                )]
            } else {
                vec![mount_docs_password_gate(
                    &page_owned,
                    &state_owned,
                    &secret_owned,
                    live_tok,
                )]
            }
        };
        let column_thirteenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        return view! {
            column {
                style: column_thirteenth_style
                bind_children: build_gated
            }
        };
    }
    mount_unlocked_doc_article(page, state, tokens)
}

/// Mounts a responsive 2-column child navigation grid on directory index (`README.md`) pages so section landing pages surface all sub-documents cleanly.
///
/// # Arguments
///
/// - `&DocPage` - Active directory index page.
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `Option<NodeId>` - Mounted section child-card grid when `page` owns catalog children.
fn mount_section_index_child_grid(
    page: &DocPage,
    state: &DocsViewerState,
    tokens: ThemeTokens,
) -> Option<NodeId> {
    if !page.get_is_dir_index() {
        return None;
    }
    let dir_node: &DocCatalogNode = state
        .get_catalog_tree()
        .iter()
        .find_map(|root: &DocCatalogNode| root.find_by_route_or_key(page.get_route()))?;
    if !dir_node.get_is_dir() || dir_node.get_children().is_empty() {
        return None;
    }
    let [_, pages_lbl, _, _]: [&'static str; 4] = state.directory_meta_labels();
    let active_route: Signal<String> = state.get_active_route();
    let mut cards: Vec<NodeId> = Vec::with_capacity(dir_node.get_children().len());
    for child in dir_node.get_children().iter() {
        let target_route: Option<String> = if !child.get_is_dir()
            || (child.get_has_own_content() && !child.get_index_disabled())
        {
            child
                .try_get_route()
                .clone()
                .or_else(|| child.try_get_first_child_route().clone())
        } else {
            child
                .try_get_first_child_route()
                .clone()
                .or_else(|| child.try_get_route().clone())
        };
        let Some(dest_route) = target_route else {
            continue;
        };
        let child_title: String = child.get_title().clone();
        let child_badge: Option<String> = if child.get_is_dir() {
            let cnt: usize = count_catalog_readable_pages(child);
            if cnt > 0 {
                Some(format!("{cnt} {pages_lbl}"))
            } else {
                None
            }
        } else {
            None
        };
        let child_page_opt: Option<&DocPage> = state.find_page_fast(&dest_route);
        let child_secret: Option<String> = child_page_opt
            .and_then(|p: &DocPage| p.try_get_password().as_deref())
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string);
        let child_summary: String = child_page_opt
            .map(|p: &DocPage| p.get_summary().trim().to_string())
            .filter(|s: &String| !s.is_empty() && !s.eq_ignore_ascii_case(&child_title))
            .unwrap_or_default();
        let hov_sig: Signal<bool> = Signal::new(false);
        let on_enter = move |_: &Event| {
            let _: bool = hov_sig.set_if_changed(true);
        };
        let on_leave = move |_: &Event| {
            let _: bool = hov_sig.set_if_changed(false);
        };
        let on_click_card = move |_: &Event| {
            let _: bool = active_route.set_if_changed(dest_route.clone());
            EuvFullscreenContext::request_shell_chrome_reveal();
        };
        let wrap_style = move || -> Style {
            let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            docs_interactive_card_style(
                tok,
                true,
                hov_sig.get(),
                Some(DOCS_SECTION_INDEX_CARD_HEIGHT),
            )
        };
        let head_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let title_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(DOCS_FONT_BASE))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.surface(SurfaceRole::Card).get_fg())
                Text::Overflow(TextOverflow::Wrap)
            }
        };
        let state_for_sum_style: DocsViewerState = state.clone();
        let secret_for_sum_style: Option<String> = child_secret.clone();
        let sum_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            let visible: bool = secret_for_sum_style
                .as_deref()
                .is_none_or(|sec: &str| state_for_sum_style.is_password_unlocked(sec));
            let mut st: Style = style! {
                Layout::Display(if visible { Display::Flex } else { Display::None })
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(DOCS_FONT_SM))
                Text::Color(lp.get_muted_foreground())
                Text::Overflow(TextOverflow::Wrap)
            };
            st.get_mut_text().set_line_height(1.38);
            st
        };
        let state_for_lock: DocsViewerState = state.clone();
        let child_lock_dot: Option<NodeId> = child_secret.clone().map(|sec: String| {
            let dot_style = move || -> Style {
                let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
                let show: bool = !state_for_lock.is_password_unlocked(&sec);
                style! {
                    Layout::Display(if show { Display::Flex } else { Display::None })
                    Width::Size(Length::Number(6.0))
                    Height::Size(Length::Number(6.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(lp.get_warning())
                }
            };
            view! {
                view {
                    bind_style: dot_style
                }
            }
        });
        let state_for_sum_txt: DocsViewerState = state.clone();
        let secret_for_sum_txt: Option<String> = child_secret;
        let has_summary: bool = !child_summary.is_empty();
        let card: NodeId = view! {
            column {
                bind_style: wrap_style
                role: A11yRole::Link
                a11y_label: child_title.clone()
                focusable: true
                on_pointer_enter: on_enter
                on_pointer_leave: on_leave
                on_click: on_click_card
                row {
                    style: head_style
                    text {
                        bind_style: title_style
                        { child_title }
                    }
                    if let Some(dot) = child_lock_dot {
                        { dot }
                    }
                    if let Some(badge_txt) = child_badge {
                        EuvBadge {
                            label: badge_txt
                            tone: EuvTone::Neutral
                            tokens: tokens
                        }
                    }
                }
                if has_summary {
                    text {
                        bind_style: sum_style
                        { move || {
                            if secret_for_sum_txt
                            .as_deref()
                            .is_none_or(|sec: &str| state_for_sum_txt.is_password_unlocked(sec))
                            {
                                child_summary.clone()
                            } else {
                                String::new()
                            }
                        } }
                    }
                }
            }
        };
        cards.push(card);
    }
    if cards.is_empty() {
        return None;
    }
    let section_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let heading_lbl: String = state.section_index_title().to_string();
    let section_grid: NodeId = mount_docs_balanced_card_grid(cards, 1, 2, 3, SPACE_SM);
    Some(view! {
        column {
            style: section_col_style
            EuvHeader {
                title: heading_lbl
                subtitle: String::new()
                tokens: tokens
            }
            { section_grid }
        }
    })
}

/// Resolves the responsive horizontal page padding for a viewport width.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
///
/// # Returns
///
/// - `f32` - `SPACE_SM`, `SPACE_MD`, or `SPACE_LG` padding for compact, medium, or expanded layouts.
#[must_use]
pub(crate) fn docs_page_padding(width: f32) -> f32 {
    if !width.is_finite() {
        return SPACE_LG;
    }
    if width < 480.0 {
        SPACE_SM
    } else if width < 768.0 {
        SPACE_MD
    } else {
        SPACE_LG
    }
}

/// Resolves the adaptive Previous/Next pager column count.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
///
/// # Returns
///
/// - `u16` - One column below `DOCS_PAGER_STACK_BREAKPOINT`, otherwise two columns.
#[cfg(test)]
#[must_use]
pub(crate) fn docs_pager_columns(width: f32) -> u16 {
    if width.is_finite() && width >= DOCS_PAGER_STACK_BREAKPOINT {
        2
    } else {
        1
    }
}

/// Resolves the optional readable prose maximum width for the current viewport.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
///
/// # Returns
///
/// - `Option<f32>` - The prose cap on desktop layouts, or `None` for full-width mobile prose.
#[must_use]
pub(crate) fn docs_prose_max_width(width: f32) -> Option<f32> {
    if width.is_finite() && width >= DESKTOP_LAYOUT_BREAKPOINT {
        Some(DOCS_ARTICLE_PROSE_MAX_WIDTH)
    } else {
        None
    }
}

/// Reports whether the right-hand TOC rail fits the current viewport.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` when the wide three-column shell can display the right TOC rail.
#[must_use]
pub(crate) fn docs_show_right_toc(width: f32) -> bool {
    width.is_finite() && width >= DOCS_WIDE_TOC_BREAKPOINT
}

/// Resolves search modal width, top offset, dialog height, and result-list height.
///
/// # Arguments
///
/// - `Size` - Current viewport size in logical pixels.
/// - `SafeAreaInsets` - Current safe-area insets in logical pixels.
///
/// # Returns
///
/// - `(f32, f32, f32, f32)` - Finite non-negative modal width, top offset, maximum dialog height, and maximum result-list height.
#[must_use]
pub(crate) fn docs_search_modal_metrics(
    viewport: Size,
    safe: SafeAreaInsets,
) -> (f32, f32, f32, f32) {
    let width: f32 = SafeSync::clamp_f32(viewport.get_width(), 0.0, f32::MAX);
    let height: f32 = SafeSync::clamp_f32(viewport.get_height(), 0.0, f32::MAX);
    let safe_left: f32 = safe.get_left().max(0.0);
    let safe_right: f32 = safe.get_right().max(0.0);
    let safe_top: f32 = safe.get_top().max(0.0);
    let safe_bottom: f32 = safe.get_bottom().max(0.0);
    let margin: f32 = if width < 480.0 { SPACE_SM } else { SPACE_MD };
    let available_width: f32 = (width - safe_left - safe_right - margin * 2.0).max(0.0);
    let modal_width: f32 = available_width.min(DOCS_SEARCH_MODAL_MAX_WIDTH);
    let top: f32 = SafeSync::clamp_f32(height * 0.08, SPACE_SM, DOCS_SEARCH_MODAL_MAX_TOP);
    let available_height: f32 = (height - safe_top - safe_bottom - top * 2.0).max(0.0);
    let max_height: f32 = available_height.min(DOCS_SEARCH_MODAL_MAX_HEIGHT);
    let list_height: f32 = (max_height - DOCS_SEARCH_MODAL_CHROME_HEIGHT).max(0.0);
    (modal_width, top, max_height, list_height)
}

/// Applies viewport-aware geometry to the mounted documentation search modal.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Search modal root node.
/// - `Size` - Current viewport size in logical pixels.
/// - `SafeAreaInsets` - Current safe-area insets in logical pixels.
///
/// # Returns
///
/// - `()` - Updates modal geometry in place and marks affected nodes dirty.
pub(crate) fn apply_docs_search_modal_metrics(
    tree: &mut SceneTree,
    modal_root: NodeId,
    viewport: Size,
    safe: SafeAreaInsets,
) {
    let (modal_width, top, max_height, list_height): (f32, f32, f32, f32) =
        docs_search_modal_metrics(viewport, safe);
    let margin: f32 = if viewport.get_width() < 480.0 {
        SPACE_SM
    } else {
        SPACE_MD
    };
    let mut stack: Vec<NodeId> = vec![modal_root];
    let mut dialog: Option<NodeId> = None;
    let mut scroll: Option<NodeId> = None;
    while let Some(node_id) = stack.pop() {
        if let Some(node) = tree.get_node(node_id) {
            if node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                a11y.get_role() == A11yRole::Dialog && a11y.get_label() == CMD_MODAL_TITLE
            }) {
                dialog = Some(node_id);
            }
            if matches!(node.get_kind(), NodeKind::ScrollView) {
                scroll = Some(node_id);
            }
        }
        stack.extend(tree.children_vec(node_id));
    }
    let Some(dialog_id) = dialog else {
        return;
    };
    let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
    if let Some(portal_id) = tree.get_node(dialog_id).and_then(SceneNode::parent_id)
        && let Some(portal) = tree.get_node_mut(portal_id)
    {
        portal
            .get_mut_style()
            .get_mut_layout()
            .set_justify_content(JustifyContent::Start)
            .set_padding(Edges::new(
                safe.get_top().max(0.0) + top,
                safe.get_right().max(0.0) + margin,
                safe.get_bottom().max(0.0) + margin,
                safe.get_left().max(0.0) + margin,
            ));
        tree.mark_dirty(portal_id, dirty_mask);
    }
    if let Some(dialog_node) = tree.get_node_mut(dialog_id) {
        dialog_node
            .get_mut_style()
            .get_mut_layout()
            .set_width(Length::Number(modal_width))
            .set_max_width(Length::Number(modal_width))
            .set_max_height(Length::Number(max_height))
            .set_padding(Edges::all(if viewport.get_width() < 480.0 {
                SPACE_MD
            } else {
                SPACE_XL
            }))
            .set_row_gap(SPACE_SM)
            .set_column_gap(SPACE_SM);
        tree.mark_dirty(dialog_id, dirty_mask);
    }
    if let Some(scroll_id) = scroll
        && let Some(scroll_node) = tree.get_node_mut(scroll_id)
    {
        scroll_node
            .get_mut_style()
            .get_mut_layout()
            .set_max_height(Length::Number(list_height));
        tree.mark_dirty(scroll_id, dirty_mask);
    }
}

/// Returns command result indices matching a query without UTF-8 slicing.
///
/// # Arguments
///
/// - `&[String]` - Full command item list.
/// - `&str` - User-entered search query.
///
/// # Returns
///
/// - `Vec<usize>` - Matching command indices in their original order.
#[must_use]
pub(crate) fn docs_command_result_indices(items: &[String], query: &str) -> Vec<usize> {
    let needle: String = query.trim().to_lowercase();
    if needle.is_empty() {
        return (0_usize..items.len()).collect();
    }
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item): (usize, &String)| {
            item.to_lowercase().contains(&needle).then_some(index)
        })
        .collect()
}

/// Renders the unlocked documentation article layout with sticky right-hand tree TOC (`>= 1180px`), collapsible inline tree TOC (`< 1180px`), and full-width expansion when no right TOC is present.
///
/// # Arguments
///
/// - `&DocPage` - Unlocked documentation page to render.
/// - `&DocsViewerState` - Shared reactive viewer state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted article layout node.
fn mount_unlocked_doc_article(
    page: &DocPage,
    state: &DocsViewerState,
    tokens: ThemeTokens,
) -> NodeId {
    let mut breadcrumb_entries: Vec<(String, String)> =
        vec![(state.get_site().get_title().clone(), state.home_route())];
    for (seg_label, seg_route) in state.breadcrumb_trail_for_route(page.get_route()) {
        if breadcrumb_entries
            .last()
            .is_none_or(|(prev_lbl, _): &(String, String)| {
                !prev_lbl.eq_ignore_ascii_case(seg_label.as_str())
            })
        {
            breadcrumb_entries.push((seg_label, seg_route));
        }
    }
    let breadcrumb_segments: Vec<String> = breadcrumb_entries
        .iter()
        .map(|(lbl, _): &(String, String)| lbl.clone())
        .collect();
    let breadcrumb_routes: Vec<String> = breadcrumb_entries
        .iter()
        .map(|(_, r): &(String, String)| r.clone())
        .collect();
    let init_crumb_idx: usize = breadcrumb_segments.len().saturating_sub(1);
    let breadcrumb_active_sig: Signal<usize> = Signal::new(init_crumb_idx);
    let breadcrumb_node: NodeId = EuvBreadcrumb::new(breadcrumb_segments, tokens)
        .active(breadcrumb_active_sig)
        .mount();
    let crumb_state: DocsViewerState = state.clone();
    let (crumb_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let idx: usize = breadcrumb_active_sig.get();
            if idx != init_crumb_idx
                && let Some(target_route) = breadcrumb_routes.get(idx)
                && !target_route.is_empty()
            {
                let _: bool = breadcrumb_active_sig.set_if_changed(init_crumb_idx);
                let _: bool = crumb_state
                    .get_active_route()
                    .set_if_changed(target_route.clone());
                EuvFullscreenContext::request_shell_chrome_reveal();
                Context::notify_frame_needed();
            }
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(breadcrumb_node, crumb_scope);
        },
        (),
    );
    let meta_node: NodeId = mount_docs_meta_bar(page, tokens);
    let show_subtitle: bool = {
        let sum: &str = page.get_summary().trim();
        !sum.is_empty() && !sum.eq_ignore_ascii_case(page.get_title().trim())
    };
    let subtitle_str: String = if show_subtitle {
        page.get_summary().clone()
    } else {
        String::new()
    };
    let asset_base: String = state.asset_base();
    let body_node: NodeId = mount_docs_markdown_body(page, Some(state), &asset_base, true, tokens);
    let section_index_node: Option<NodeId> = mount_section_index_child_grid(page, state, tokens);
    let (prev_opt, next_opt): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route(page.get_route());
    let has_pager: bool = prev_opt.is_some() || next_opt.is_some();
    let pager_route: Signal<String> = state.get_active_route();
    let pager_node: NodeId = EuvDocPager::new(prev_opt, next_opt, pager_route, tokens)
        .prev_label(state.get_site().resolved_prev_label())
        .next_label(state.get_site().resolved_next_label())
        .stack_breakpoint(DOCS_PAGER_STACK_BREAKPOINT)
        .mount();
    let footer_node: NodeId = mount_docs_footer_with_recorder(
        state.get_site(),
        tokens,
        Some(state.get_last_opened_url()),
    );
    let has_toc: bool = !page.get_toc().is_empty();
    let ctx: Context = Context::current();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_vp: Size = vp_sig.get_untracked();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_wide: bool = docs_show_right_toc(init_vp.get_width());
    let init_prose_capped: bool = docs_prose_max_width(init_vp.get_width()).is_some();
    let init_prose_align: AlignSelf = if init_prose_capped {
        AlignSelf::Center
    } else {
        AlignSelf::Auto
    };
    let column_twelfth_style: Style = style! {
        Flex::Grow(FlexFactor::Number(if has_toc { 1.0 } else { 0.0 }))
        Flex::Shrink(FlexFactor::Number(if has_toc { 1.0 } else { 0.0 }))
        Width::Min(Length::Number(0.0))
        Width::Size(if has_toc && init_wide { Length::Auto } else { Length::Percent(100.0) })
        if init_prose_capped { Width::Max(Length::Number(DOCS_ARTICLE_PROSE_MAX_WIDTH)) } else { Width::Max(Length::Auto) }
        Flex::AlignSelf(init_prose_align)
        Space::Gap(Length::Number(SPACE_MD))
    };
    let doc_main_col: NodeId = view! {
        column {
            style: column_twelfth_style
            { breadcrumb_node }
            { meta_node }
            EuvHeader {
                title: page.get_title().clone()
                subtitle: subtitle_str
                tokens: tokens
            }
            { body_node }
            if let Some(sec_grid) = section_index_node {
                { sec_grid }
            }
            if has_pager {
                EuvDivider {
                    tokens: tokens
                }
            }
            { pager_node }
            { footer_node }
        }
    };
    if !has_toc {
        let full_no_toc_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignSelf(init_prose_align)
            Flex::AlignItems(AlignItems::Center)
            if init_prose_capped { Width::Max(Length::Number(DOCS_ARTICLE_PROSE_MAX_WIDTH)) } else { Width::Max(Length::Auto) }
        };
        let full_no_toc: NodeId = view! {
            column {
                style: full_no_toc_style
                { doc_main_col }
            }
        };
        let scene_no_toc: SceneHandle = ctx.get_scene().clone();
        let (no_toc_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let prose_capped: bool = docs_prose_max_width(vp_sig.get().get_width()).is_some();
                let next_max_width: Length = if prose_capped {
                    Length::Number(DOCS_ARTICLE_PROSE_MAX_WIDTH)
                } else {
                    Length::Auto
                };
                let next_align_self: AlignSelf = if prose_capped {
                    AlignSelf::Center
                } else {
                    AlignSelf::Auto
                };
                scene_no_toc.with_write(
                    |tree: &mut SceneTree| {
                        let mut targets: Vec<NodeId> = vec![full_no_toc, doc_main_col];
                        let mut cur_parent: Option<NodeId> =
                            tree.get_node(full_no_toc).and_then(SceneNode::parent_id);
                        for _ in 0..4_usize {
                            let Some(pid) = cur_parent else {
                                break;
                            };
                            let Some(pnode) = tree.get_node(pid) else {
                                break;
                            };
                            if matches!(pnode.get_kind(), NodeKind::ScrollView) {
                                break;
                            }
                            targets.push(pid);
                            cur_parent = pnode.parent_id();
                        }
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        for node_id in targets {
                            if let Some(node) = tree.get_node_mut(node_id) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_max_width(next_max_width)
                                    .set_align_self(next_align_self);
                                tree.mark_dirty(node_id, dirty_l | DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(full_no_toc, no_toc_scope);
            },
            (),
        );
        return full_no_toc;
    }
    let toc_slug_sig: Signal<String> = state.get_active_toc_slug();
    let scroll_tick_sig: Signal<u64> = state.get_scroll_tick();
    let active_route_sig: Signal<String> = state.get_active_route();
    let pending_anchor_sig: Signal<Option<String>> = state.get_pending_anchor_scroll();
    let pending_restore_sig: Signal<Option<(f32, Option<String>)>> =
        state.get_pending_scroll_restore();
    let toc_click_lock: Rc<RefCell<Option<(String, String, f32)>>> =
        Rc::clone(state.get_toc_click_lock());
    let hooked_for_toc: Rc<RefCell<Vec<NodeId>>> = Rc::clone(state.get_hooked_page_scrolls());
    let last_persisted_for_toc: Rc<RefCell<(String, f32, String)>> =
        Rc::clone(state.get_last_persisted_scroll());
    let heading_nodes_cache: Rc<RefCell<Vec<(String, NodeId)>>> = Rc::new(RefCell::new(Vec::new()));
    let toc_title: &str = state.get_site().resolved_toc_label();
    let toc_items_owned: Vec<DocTocItem> = page.get_toc().to_vec();
    let page_route_owned: String = page.get_route().clone();
    let cur_slug: String = toc_slug_sig.get_untracked();
    let cur_matches_page: bool = !cur_slug.is_empty()
        && toc_items_owned
            .iter()
            .any(|it: &DocTocItem| it.get_slug() == &cur_slug);
    if !cur_matches_page && let Some(first_it) = toc_items_owned.first() {
        let _: bool = toc_slug_sig.set_if_changed(first_it.get_slug().clone());
    }
    let toc_row_nodes: Rc<RefCell<HashMap<String, NodeId>>> = Rc::new(RefCell::new(HashMap::new()));
    let scene_jump: SceneHandle = ctx.get_scene().clone();
    let toc_items_click: Vec<DocTocItem> = toc_items_owned.clone();
    let route_for_click: String = page_route_owned.clone();
    let click_lock_pick: Rc<RefCell<Option<(String, String, f32)>>> = Rc::clone(&toc_click_lock);
    let headings_for_click: Rc<RefCell<Vec<(String, NodeId)>>> = Rc::clone(&heading_nodes_cache);
    let persist_for_click: Rc<RefCell<(String, f32, String)>> = Rc::clone(&last_persisted_for_toc);
    let inline_toc_host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inline_host_for_pick: Rc<Cell<NodeId>> = Rc::clone(&inline_toc_host_cell);
    let scene_jump_inline: SceneHandle = ctx.get_scene().clone();
    let toc_items_inline: Vec<DocTocItem> = toc_items_owned.clone();
    let route_for_inline: String = page_route_owned.clone();
    let click_lock_inline: Rc<RefCell<Option<(String, String, f32)>>> = Rc::clone(&toc_click_lock);
    let headings_for_inline: Rc<RefCell<Vec<(String, NodeId)>>> = Rc::clone(&heading_nodes_cache);
    let persist_for_inline: Rc<RefCell<(String, f32, String)>> = Rc::clone(&last_persisted_for_toc);
    let on_toc_pick: DocTocPickCallback = Rc::new(move |slug: &str, _title_txt: &str| {
        let mut applied_y_opt: Option<f32> = None;
        scene_jump.with_write(
            |tree: &mut SceneTree| {
                if let Some(scroll_id) = find_enclosing_scroll_view(tree, body_node) {
                    applied_y_opt = scroll_doc_to_toc_slug_cached(
                        tree,
                        body_node,
                        scroll_id,
                        &toc_items_click,
                        &headings_for_click,
                        slug,
                        0.0,
                    );
                }
            },
            (),
        );
        let applied_y: f32 = applied_y_opt.unwrap_or(0.0);
        if let Ok(mut lock_guard) = click_lock_pick.try_borrow_mut() {
            *lock_guard = Some((route_for_click.clone(), slug.to_string(), applied_y));
        }
        let _: bool = toc_slug_sig.set_if_changed(slug.to_string());
        sync_docs_browser_hash(&route_for_click, Some(slug));
        if let Ok(mut pguard) = persist_for_click.try_borrow_mut() {
            *pguard = (route_for_click.clone(), applied_y, slug.to_string());
        }
        persist_docs_scroll_state(&route_for_click, applied_y, slug);
        let _: bool = {
            if let Some(mut updated_value) = scroll_tick_sig.try_get_untracked() {
                updated_value = updated_value.wrapping_add(1);
                scroll_tick_sig.set(updated_value)
            } else {
                false
            }
        };
        Context::notify_frame_needed();
    });
    let on_inline_toc_pick: DocTocPickCallback = Rc::new(move |slug: &str, _title_txt: &str| {
        let mut applied_y_opt: Option<f32> = None;
        scene_jump_inline.with_write(
            |tree: &mut SceneTree| {
                let mut collapse_shift_y: f32 = 0.0;
                let host_id: NodeId = inline_host_for_pick.get();
                if host_id != NodeId::default()
                    && let Some(card_id) = tree.first_child(host_id)
                {
                    let card_children: Vec<NodeId> = tree.children_vec(card_id);
                    if card_children.len() >= 3
                        && let Some(hdr_node) = tree.get_node(card_children[0])
                        && let Some(body_col) = tree.get_node(card_children[2])
                    {
                        let hdr_b: Rect = hdr_node.get_layout_box().get_bounds();
                        let body_b: Rect = body_col.get_layout_box().get_bounds();
                        if body_b.get_height() > 0.5 {
                            collapse_shift_y = (body_b.get_y() + body_b.get_height()
                                - (hdr_b.get_y() + hdr_b.get_height()))
                            .max(0.0);
                        }
                    }
                }
                if let Some(scroll_id) = find_enclosing_scroll_view(tree, body_node) {
                    applied_y_opt = scroll_doc_to_toc_slug_cached(
                        tree,
                        body_node,
                        scroll_id,
                        &toc_items_inline,
                        &headings_for_inline,
                        slug,
                        collapse_shift_y,
                    );
                }
            },
            (),
        );
        let applied_y: f32 = applied_y_opt.unwrap_or(0.0);
        if let Ok(mut lock_guard) = click_lock_inline.try_borrow_mut() {
            *lock_guard = Some((route_for_inline.clone(), slug.to_string(), applied_y));
        }
        let _: bool = toc_slug_sig.set_if_changed(slug.to_string());
        sync_docs_browser_hash(&route_for_inline, Some(slug));
        if let Ok(mut pguard) = persist_for_inline.try_borrow_mut() {
            *pguard = (route_for_inline.clone(), applied_y, slug.to_string());
        }
        persist_docs_scroll_state(&route_for_inline, applied_y, slug);
        let _: bool = {
            if let Some(mut updated_value) = scroll_tick_sig.try_get_untracked() {
                updated_value = updated_value.wrapping_add(1);
                scroll_tick_sig.set(updated_value)
            } else {
                false
            }
        };
        Context::notify_frame_needed();
    });
    let right_toc_widget: NodeId = mount_docs_tree_toc(
        page.get_toc(),
        toc_title,
        toc_slug_sig,
        on_toc_pick,
        Some(&toc_row_nodes),
        tokens,
        false,
    );
    let inline_toc_widget: NodeId = mount_docs_tree_toc(
        page.get_toc(),
        toc_title,
        toc_slug_sig,
        on_inline_toc_pick,
        None,
        tokens,
        true,
    );
    let init_toc_max_h: f32 = (init_vp.get_height()
        - (SHELL_DESKTOP_HEADER_HEIGHT + 1.0)
        - init_safe.get_top().max(0.0)
        - init_safe.get_bottom().max(0.0)
        - DOCS_STICKY_TOC_TOP_GAP
        - SPACE_LG)
        .max(0.0);
    let mut wide_row_node: NodeId = NodeId::default();
    let mut inline_toc_host: NodeId = NodeId::default();
    let mut right_toc_host: NodeId = NodeId::default();
    let mut right_toc_scroll: NodeId = NodeId::default();
    let column_ninth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_MD))
    };
    let column_tenth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::Display(if init_wide { Display::None } else { Display::Flex })
    };
    let row_eighth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        if init_wide { Width::Max(Length::Number(DOCS_WIDE_CONTENT_MAX_WIDTH)) } else { Width::Max(Length::Auto) }
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Start)
        Space::Gap(Length::Number(SPACE_2XL))
    };
    let column_eleventh_style: Style = style! {
        Width::Size(Length::Number(DOCS_RIGHT_TOC_WIDTH))
        Height::Max(Length::Number(init_toc_max_h))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Layout::Display(if init_wide { Display::Flex } else { Display::None })
    };
    let scroll_secondary_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Min(Length::Number(0.0))
        Height::Max(Length::Number(init_toc_max_h))
        Flex::Shrink(FlexFactor::One)
        Space::Padding(Edges::new(0.0, DOCS_SCROLLBAR_GUTTER_PX, 0.0, 0.0))
        Layout::Overflow(Overflow::Scroll)
    };
    let right_toc_a11y_label: String = toc_title.to_string();
    let layout_root: NodeId = view! {
        column {
            style: column_ninth_style
            column {
                node_ref: inline_toc_host
                style: column_tenth_style
                { inline_toc_widget }
            }
            row {
                node_ref: wide_row_node
                style: row_eighth_style
                { doc_main_col }
                column {
                    node_ref: right_toc_host
                    style: column_eleventh_style
                    role: A11yRole::Navigation
                    a11y_label: right_toc_a11y_label
                    scroll {
                        node_ref: right_toc_scroll
                        style: scroll_secondary_style
                        { right_toc_widget }
                    }
                }
            }
        }
    };
    inline_toc_host_cell.set(inline_toc_host);
    let scene_toc: SceneHandle = ctx.get_scene().clone();
    let scene_sticky: SceneHandle = ctx.get_scene().clone();
    let route_for_entry: String = page_route_owned.clone();
    let toc_items_for_entry: Vec<DocTocItem> = toc_items_owned.clone();
    let row_nodes_for_spy: Rc<RefCell<HashMap<String, NodeId>>> = Rc::clone(&toc_row_nodes);
    let (toc_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let box_size: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let is_wide: bool = docs_show_right_toc(box_size.get_width());
            let prose_capped: bool = docs_prose_max_width(box_size.get_width()).is_some();
            let max_h: f32 = (box_size.get_height()
                - (SHELL_DESKTOP_HEADER_HEIGHT + 1.0)
                - safe.get_top().max(0.0)
                - safe.get_bottom().max(0.0)
                - DOCS_STICKY_TOC_TOP_GAP
                - SPACE_LG)
                .max(0.0);
            scene_toc.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_mask: u16 = dirty_l | DIRTY_PAINT;
                    if let Some(item_count) = tree.get_node_mut(right_toc_host) {
                        item_count
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if is_wide {
                                Display::Flex
                            } else {
                                Display::None
                            })
                            .set_max_height(Length::Number(max_h));
                        if !is_wide {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                        }
                        tree.mark_dirty(right_toc_host, dirty_mask);
                    }
                    if let Some(node_entry) = tree.get_node_mut(right_toc_scroll) {
                        node_entry
                            .get_mut_style()
                            .get_mut_layout()
                            .set_max_height(Length::Number(max_h));
                        tree.mark_dirty(right_toc_scroll, dirty_mask);
                    }
                    if let Some(main_col_node) = tree.get_node_mut(doc_main_col) {
                        main_col_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_width(if is_wide {
                                Length::Auto
                            } else {
                                Length::Percent(100.0)
                            })
                            .set_max_width(if prose_capped {
                                Length::Number(DOCS_ARTICLE_PROSE_MAX_WIDTH)
                            } else {
                                Length::Auto
                            });
                        tree.mark_dirty(doc_main_col, dirty_mask);
                    }
                    let wide_max_w: Length = if is_wide {
                        Length::Number(DOCS_WIDE_CONTENT_MAX_WIDTH)
                    } else {
                        Length::Auto
                    };
                    if let Some(wide_node) = tree.get_node_mut(wide_row_node) {
                        let _: &mut LayoutStyle = wide_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_max_width(wide_max_w);
                    }
                    if let Some(normal_vec) = tree.get_node_mut(inline_toc_host) {
                        normal_vec
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if is_wide {
                                Display::None
                            } else {
                                Display::Flex
                            });
                        tree.mark_dirty(inline_toc_host, dirty_mask);
                    }
                    tree.mark_dirty(wide_row_node, dirty_mask);
                },
                (),
            );
        });
        Effect::new(move || {
            let cur_r: String = active_route_sig.get();
            if cur_r != route_for_entry {
                return;
            }
            let cur_s: String = toc_slug_sig.get_untracked();
            let valid: bool = !cur_s.is_empty()
                && toc_items_for_entry
                    .iter()
                    .any(|it: &DocTocItem| it.get_slug() == &cur_s);
            if !valid && let Some(first_it) = toc_items_for_entry.first() {
                let _: bool = toc_slug_sig.set_if_changed(first_it.get_slug().clone());
            }
        });
        let click_lock_spy: Rc<RefCell<Option<(String, String, f32)>>> = Rc::clone(&toc_click_lock);
        let headings_for_spy: Rc<RefCell<Vec<(String, NodeId)>>> = Rc::clone(&heading_nodes_cache);
        let persist_for_spy: Rc<RefCell<(String, f32, String)>> =
            Rc::clone(&last_persisted_for_toc);
        let last_scrolled_toc_slug: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        Effect::new(move || {
            let _: u64 = scroll_tick_sig.get();
            let _: Size = vp_sig.get();
            let safe_now: SafeAreaInsets = safe_sig.get();
            let cur_r: String = active_route_sig.get();
            let pending_anchor: Option<String> = pending_anchor_sig.get();
            let pending_restore: Option<(f32, Option<String>)> = pending_restore_sig.get();
            if cur_r != page_route_owned {
                return;
            }
            let mut next_slug: Option<String> = None;
            let mut consumed_anchor: bool = false;
            let mut consumed_restore: bool = false;
            let mut persist_snap: Option<(f32, String)> = None;
            scene_sticky.with_write(
                |tree: &mut SceneTree| {
                    let Some(scroll_id) = find_enclosing_scroll_view(tree, layout_root) else {
                        return;
                    };
                    ensure_page_scroll_hooked(tree, scroll_id, &hooked_for_toc, scroll_tick_sig);
                    let Some(scroll_rect) = tree.node_screen_bounds(scroll_id) else {
                        return;
                    };
                    if scroll_rect.get_height() < 2.0 {
                        return;
                    }
                    if let Some(anchor_slug) = pending_anchor.as_deref()
                        && let Some(matched) = toc_items_owned
                            .iter()
                            .find(|it: &&DocTocItem| it.get_slug() == anchor_slug)
                    {
                        if let Some(applied_y) = scroll_doc_to_toc_slug_cached(
                            tree,
                            body_node,
                            scroll_id,
                            &toc_items_owned,
                            &headings_for_spy,
                            matched.get_slug().as_str(),
                            0.0,
                        ) {
                            let matched_slug: String = matched.get_slug().clone();
                            if let Ok(mut guard) = click_lock_spy.try_borrow_mut() {
                                *guard = Some((
                                    page_route_owned.clone(),
                                    matched_slug.clone(),
                                    applied_y,
                                ));
                            }
                            persist_snap = Some((applied_y, matched_slug.clone()));
                            next_slug = Some(matched_slug);
                            consumed_anchor = true;
                        }
                    } else if let Some((saved_y, saved_slug_opt)) = pending_restore.as_ref() {
                        let (cur_x, content_h): (f32, f32) = tree
                            .get_node(scroll_id)
                            .map(|scene_node: &SceneNode| {
                                (
                                    scene_node.get_layout_box().get_scroll_offset().get_x(),
                                    scene_node.get_layout_box().get_content_size().get_height(),
                                )
                            })
                            .unwrap_or((0.0, 0.0));
                        let max_scroll: f32 = (content_h - scroll_rect.get_height()).max(0.0);
                        let clamped_y: f32 = SafeSync::clamp_f32(*saved_y, 0.0, max_scroll);
                        tree.set_scroll_offset(scroll_id, Point::new(cur_x, clamped_y));
                        tree.mark_dirty(scroll_id, DIRTY_PAINT);
                        let valid_saved: Option<String> =
                            saved_slug_opt.clone().filter(|text_value: &String| {
                                toc_items_owned
                                    .iter()
                                    .any(|it: &DocTocItem| it.get_slug() == text_value)
                            });
                        let resolved: Option<String> = valid_saved.or_else(|| {
                            compute_active_toc_slug_cached(
                                tree,
                                body_node,
                                scroll_id,
                                &toc_items_owned,
                                &headings_for_spy,
                            )
                        });
                        if let Some(ref slug_str) = resolved {
                            if let Ok(mut guard) = click_lock_spy.try_borrow_mut() {
                                *guard =
                                    Some((page_route_owned.clone(), slug_str.clone(), clamped_y));
                            }
                            persist_snap = Some((clamped_y, slug_str.clone()));
                        }
                        next_slug = resolved;
                        consumed_restore = true;
                    }
                    let is_wide: bool =
                        tree.get_node(right_toc_host)
                            .is_some_and(|target_node: &SceneNode| {
                                target_node.style_ref().get_layout().get_display() != Display::None
                            });
                    if is_wide {
                        let safe_top: f32 = safe_now.get_top().max(0.0);
                        let safe_bottom: f32 = safe_now.get_bottom().max(0.0);
                        let navbar_bottom: f32 = scroll_rect
                            .get_y()
                            .max(SHELL_DESKTOP_HEADER_HEIGHT + 1.0 + safe_top);
                        let pin_screen_y: f32 = navbar_bottom + DOCS_STICKY_TOC_TOP_GAP;
                        let wide_top: Option<f32> = tree
                            .node_screen_bounds(wide_row_node)
                            .map(|wr: Rect| wr.get_y());
                        let avail_h: f32 = compute_right_toc_avail_height(
                            scroll_rect.get_y() + scroll_rect.get_height(),
                            pin_screen_y,
                            wide_top,
                            safe_bottom,
                        );
                        if let Some(sn) = tree.get_node_mut(right_toc_scroll) {
                            let cur_max: Length = sn.style_ref().get_layout().get_max_height();
                            let needs_max_update: bool = match cur_max {
                                Length::Number(px) => (px - avail_h).abs() > 1.0,
                                _ => true,
                            };
                            if needs_max_update {
                                sn.get_mut_style()
                                    .get_mut_layout()
                                    .set_max_height(Length::Number(avail_h));
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(right_toc_scroll, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(host_node) = tree.get_node_mut(right_toc_host) {
                            let cur_host_max: Length =
                                host_node.style_ref().get_layout().get_max_height();
                            let needs_host_update: bool = match cur_host_max {
                                Length::Number(px) => (px - avail_h).abs() > 1.0,
                                _ => true,
                            };
                            if needs_host_update {
                                host_node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_max_height(Length::Number(avail_h));
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(right_toc_host, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(wide_rect) = tree.node_screen_bounds(wide_row_node) {
                            let toc_h: f32 = tree
                                .get_node(right_toc_host)
                                .map(|total_len: &SceneNode| {
                                    total_len.get_layout_box().get_bounds().get_height()
                                })
                                .unwrap_or(0.0)
                                .min(avail_h);
                            let max_sticky: f32 = (wide_rect.get_height() - toc_h).max(0.0);
                            let sticky_y: f32 = SafeSync::clamp_f32(
                                pin_screen_y - wide_rect.get_y(),
                                0.0,
                                max_sticky,
                            );
                            if let Some(item_count_primary) = tree.get_node_mut(right_toc_host) {
                                let cur_ty: f32 = item_count_primary
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_y();
                                if (cur_ty - sticky_y).abs() > 0.25 {
                                    item_count_primary
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_transform(Transform2D::new(
                                            0.0, sticky_y, 1.0, 1.0, 0.0,
                                        ));
                                    tree.mark_dirty(right_toc_host, DIRTY_COMPOSITE);
                                }
                            }
                        }
                    }
                    if next_slug.is_none() {
                        let cur_scroll_y: f32 = tree
                            .get_node(scroll_id)
                            .map(|scene_node_primary: &SceneNode| {
                                scene_node_primary
                                    .get_layout_box()
                                    .get_scroll_offset()
                                    .get_y()
                                    .max(0.0)
                            })
                            .unwrap_or(0.0);
                        let locked_match: Option<String> = click_lock_spy
                            .try_borrow_mut()
                            .ok()
                            .and_then(|mut guard: RefMut<'_, Option<(String, String, f32)>>| {
                                let keep: Option<String> = guard.as_ref().and_then(
                                    |(lr, lslug, ly): &(String, String, f32)| {
                                        if lr == &page_route_owned
                                            && (cur_scroll_y - *ly).abs() <= 2.5
                                        {
                                            Some(lslug.clone())
                                        } else {
                                            None
                                        }
                                    },
                                );
                                if keep.is_none() {
                                    *guard = None;
                                }
                                keep
                            });
                        if let Some(locked_slug) = locked_match {
                            next_slug = Some(locked_slug);
                        } else {
                            let computed: Option<String> = compute_active_toc_slug_cached(
                                tree,
                                body_node,
                                scroll_id,
                                &toc_items_owned,
                                &headings_for_spy,
                            );
                            if let Some(ref slug_str) = computed {
                                persist_snap = Some((cur_scroll_y, slug_str.clone()));
                            }
                            next_slug = computed;
                        }
                    }
                    let target_slug: String = next_slug
                        .clone()
                        .unwrap_or_else(|| toc_slug_sig.get_untracked());
                    if is_wide
                        && !target_slug.is_empty()
                        && let Ok(mut last_slug) = last_scrolled_toc_slug.try_borrow_mut()
                        && last_slug.as_str() != target_slug.as_str()
                        && let Ok(map) = row_nodes_for_spy.try_borrow()
                        && let Some(&toc_row_id) = map.get(&target_slug)
                    {
                        *last_slug = target_slug.clone();
                        let _: bool =
                            scroll_node_into_scroll_view(tree, right_toc_scroll, toc_row_id, 20.0);
                    }
                },
                (),
            );
            if consumed_anchor {
                let _: bool = pending_anchor_sig.set_if_changed(None);
            }
            if consumed_restore {
                let _: bool = pending_restore_sig.set_if_changed(None);
            }
            if let Some(slug) = next_slug {
                let _: bool = toc_slug_sig.set_if_changed(slug);
            }
            if let Some((sy, sslug)) = persist_snap {
                let should_persist: bool = persist_for_spy
                    .try_borrow_mut()
                    .ok()
                    .map(|mut prev: RefMut<'_, (String, f32, String)>| {
                        let changed: bool = prev.0 != page_route_owned
                            || prev.2 != sslug
                            || (prev.1 - sy).abs() >= DOCS_SCROLL_PERSIST_MIN_DELTA;
                        if changed {
                            *prev = (page_route_owned.clone(), sy, sslug.clone());
                        }
                        changed
                    })
                    .unwrap_or(true);
                if should_persist {
                    persist_docs_scroll_state(&page_route_owned, sy, &sslug);
                }
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(layout_root, toc_scope);
        },
        (),
    );
    layout_root
}

/// Renders structured `DocBlock` nodes when a `DocPage` has no raw Markdown body text.
///
/// # Arguments
///
/// - `&DocPage` - Documentation page holding pre-parsed blocks.
/// - `&str` - Relative site-root asset base prefix (`"./"` or `"../"`).
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fallback block column handle.
fn mount_fallback_doc_blocks(page: &DocPage, asset_base: &str, tokens: ThemeTokens) -> NodeId {
    let column_eighth_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    view! {
        column {
            style: column_eighth_style
            for block in page.get_blocks().iter() {
                match block {
                    DocBlock::Heading { level, text, .. } => {
                        EuvMarkdownHeading {
                            level: *level
                            text: text.clone()
                            tokens: tokens
                        }
                    }
                    DocBlock::Paragraph(text) => {
                        EuvMarkdownParagraph {
                            inlines: EuvMarkdown::parse_inlines(text)
                            tokens: tokens
                            asset_base: asset_base
                        }
                    }
                    DocBlock::ListItem(text) => EuvMarkdownList {
                        ordered: false
                        items: vec![EuvMarkdownListItem::new(text.clone(), 0, None)]
                        tokens: tokens
                    },
                    DocBlock::BlockQuote(text) => EuvMarkdownQuote {
                        kind: EuvMarkdownAlertKind::Quote
                        lines: vec![text.clone()]
                        tokens: tokens
                    },
                    DocBlock::Table { headers, rows } => EuvMarkdownTable {
                        headers: headers.clone()
                        alignments: vec![EuvMarkdownAlign::Left; headers.len()]
                        rows: rows.clone()
                        tokens: tokens
                    },
                    DocBlock::Image { alt, src } => {
                        EuvMarkdownImage {
                            alt: alt.clone()
                            url: src.clone()
                            tokens: tokens
                            asset_base: asset_base
                        }
                    }
                    DocBlock::HorizontalRule => EuvMarkdownDivider {
                        tokens: tokens
                    },
                    DocBlock::Code { language, code } => {
                        EuvCodeBlock {
                            code: code.clone()
                            tokens: tokens
                            language: language.clone()
                            line_numbers: true
                            selectable: true
                        }
                    }
                }
            }
        }
    }
}

/// Renders a single standalone `DocPage` (meta bar, header, interactive TOC, and full `EuvMarkdown`) as native `euv-ui` nodes.
///
/// # Arguments
///
/// - `&DocPage` - Documentation page to mount.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page container node.
pub(crate) fn mount_doc_page(page: &DocPage, tokens: ThemeTokens) -> NodeId {
    let meta_node: NodeId = mount_docs_meta_bar(page, tokens);
    let toc_items: Vec<EuvDocTocItem> = page
        .get_toc()
        .iter()
        .map(|it: &DocTocItem| {
            EuvDocTocItem::new(
                it.get_level(),
                it.get_slug().clone(),
                it.get_title().clone(),
            )
        })
        .collect();
    let toc_sig: Signal<String> = Signal::new(
        toc_items
            .first()
            .map(|it: &EuvDocTocItem| it.get_slug().clone())
            .unwrap_or_default(),
    );
    let toc_node_opt: Option<NodeId> = if toc_items.is_empty() {
        None
    } else {
        Some(EuvDocToc::new(toc_items, toc_sig, tokens).mount())
    };
    let body_node: NodeId = mount_docs_markdown_body(page, None, "./", true, tokens);
    let column_seventh_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    view! {
        column {
            style: column_seventh_style
            { meta_node }
            EuvHeader {
                title: page.get_title().clone()
                subtitle: page.get_summary().clone()
                tokens: tokens
            }
            if let Some(toc_node) = toc_node_opt {
                { toc_node }
            }
            { body_node }
        }
    }
}

/// Counts readable document entries nested inside a `DocCatalogNode` subtree without heap allocation.
///
/// # Arguments
///
/// - `&DocCatalogNode` - Catalog node to inspect.
///
/// # Returns
///
/// - `usize` - Number of readable document routes inside `node`.
#[must_use]
fn count_catalog_readable_pages(node: &DocCatalogNode) -> usize {
    let own: usize = usize::from(node.get_has_own_content() && node.try_get_route().is_some());
    let children_sum: usize = node
        .get_children()
        .iter()
        .map(count_catalog_readable_pages)
        .sum();
    own + children_sum
}

/// Mounts one clickable directory entry row inside the dedicated full-directory page.
///
/// # Arguments
///
/// - `&str` - Display title for the row.
/// - `Option<String>` - Target canonical route navigated to on click.
/// - `usize` - Visual nesting depth inside the project card.
/// - `bool` - Whether this row labels a nested sub-directory header.
/// - `Option<String>` - Optional trimmed password secret gating this row's target page.
/// - `&DocsViewerState` - Shared documentation viewer state for active route and unlock checks.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive directory entry row handle.
fn mount_docs_directory_link_row(
    label: &str,
    target_route: Option<String>,
    depth: usize,
    is_dir_header: bool,
    locked_secret: Option<String>,
    state: &DocsViewerState,
    tokens: ThemeTokens,
) -> NodeId {
    let active_route: Signal<String> = state.get_active_route();
    let hovered_sig: Signal<bool> = Signal::new(false);
    let capped_depth: usize = depth.min(DOCS_DIR_MAX_INDENT_DEPTH);
    let indent_px: f32 = SPACE_SM + (capped_depth as f32) * 10.0;
    let clickable: bool = target_route.is_some();
    let row_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        docs_interactive_row_style(
            live_tok,
            None,
            clickable,
            hovered_sig.get(),
            32.0,
            Edges::new(4.0, SPACE_SM, 4.0, indent_px),
        )
    };
    let text_style = move || -> Style {
        let live_palette: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let fg: Color = if is_dir_header {
            live_palette.get_foreground()
        } else {
            live_palette.get_muted_foreground()
        };
        let font_sz: f32 = if is_dir_header {
            DOCS_FONT_MD
        } else {
            DOCS_FONT_SM
        };
        docs_tree_label_style(font_sz, is_dir_header, fg, 1.25, false)
    };
    let on_enter = move |_: &Event| {
        if clickable {
            let _: bool = hovered_sig.set_if_changed(true);
        }
    };
    let on_leave = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
    };
    let on_click = move |_: &Event| {
        if let Some(route_val) = target_route.as_ref() {
            let _: bool = active_route.set_if_changed(route_val.clone());
            EuvFullscreenContext::request_shell_chrome_reveal();
        }
    };
    let state_for_lock: DocsViewerState = state.clone();
    let lock_dot: Option<NodeId> = locked_secret.map(|sec: String| {
        let dot_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            let show: bool = !state_for_lock.is_password_unlocked(&sec);
            style! {
                Layout::Display(if show { Display::Flex } else { Display::None })
                Width::Size(Length::Number(6.0))
                Height::Size(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(lp.get_warning())
            }
        };
        view! {
            view {
                bind_style: dot_style
            }
        }
    });
    let label_owned: String = label.to_string();
    let label_a11y: String = label_owned.clone();
    view! {
        row {
            bind_style: row_style
            role: if clickable { A11yRole::Link } else { A11yRole::Group }
            a11y_label: label_a11y
            focusable: clickable
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_click: on_click
            text {
                bind_style: text_style
                { label_owned }
            }
            if let Some(dot) = lock_dot {
                { dot }
            }
        }
    }
}

/// Collects recursive full-directory entry rows and their lowercased search keys once for zero-rebuild instant live filtering.
///
/// # Arguments
///
/// - `&DocCatalogNode` - Catalog child entry.
/// - `usize` - Current indentation depth.
/// - `&DocsViewerState` - Shared documentation viewer state for password lock detection and active route updates.
/// - `ThemeTokens` - Active design tokens.
/// - `&mut Vec<DirectoryRowFilterEntry>` - Destination list of `(row_node_id, lowercased_haystack, is_non_page_dir_header)` tuples.
fn collect_docs_directory_rows_indexed(
    node: &DocCatalogNode,
    depth: usize,
    state: &DocsViewerState,
    tokens: ThemeTokens,
    out_rows: &mut Vec<DirectoryRowFilterEntry>,
) {
    let target_route: Option<String> =
        if !node.get_is_dir() || (node.get_has_own_content() && !node.get_index_disabled()) {
            node.try_get_route()
                .clone()
                .or_else(|| node.try_get_first_child_route().clone())
        } else {
            node.try_get_first_child_route()
                .clone()
                .or_else(|| node.try_get_route().clone())
        };
    let locked_secret: Option<String> = target_route
        .as_deref()
        .and_then(|r: &str| state.find_page_fast(r))
        .and_then(|p: &DocPage| p.try_get_password().as_deref())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string);
    let row_id: NodeId = mount_docs_directory_link_row(
        node.get_title(),
        target_route.clone(),
        depth,
        node.get_is_dir(),
        locked_secret,
        state,
        tokens,
    );
    let is_non_page_dir_header: bool =
        node.get_is_dir() && (!node.get_has_own_content() || node.get_index_disabled());
    let hay: String = format!(
        "{} {} {}",
        node.get_title().to_ascii_lowercase(),
        node.get_key().to_ascii_lowercase(),
        target_route.as_deref().unwrap_or("").to_ascii_lowercase()
    );
    out_rows.push((row_id, hay, is_non_page_dir_header));
    for child in node.get_children().iter() {
        collect_docs_directory_rows_indexed(child, depth + 1, state, tokens, out_rows);
    }
}

/// Builds the shared non-interactive card surface `Style` used by directory project and standalone-page cards.
///
/// # Arguments
///
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `Style` - Card container style with compact directory padding and spacing.
#[must_use]
fn docs_directory_card_style(tokens: ThemeTokens) -> Style {
    let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
    let mut st: Style = docs_interactive_card_style(tok, false, false, None);
    let _: &mut LayoutStyle = st
        .get_mut_layout()
        .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
        .set_row_gap(SPACE_XS)
        .set_column_gap(SPACE_XS);
    st
}

/// Mounts a repackable balanced 1/2/2 column directory grid whose visible cells can be packed densely across rows without checkerboard holes during live filtering.
///
/// # Arguments
///
/// - `Vec<NodeId>` - Mounted child directory link row handles.
/// - `usize` - Initial column cap for the active viewport breakpoint.
///
/// # Returns
///
/// - `DirectoryRepackGridHandle` - Tuple `(grid_root, cell_nodes, row_nodes, hidden_bucket)`.
fn docs_directory_repack_grid(children: Vec<NodeId>, init_cap: usize) -> DirectoryRepackGridHandle {
    let mut ctx: Context = Context::current();
    let child_count: usize = children.len();
    let cell_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::AlignItems(AlignItems::Stretch)
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for &child_id in children.iter() {
                if let Some(child_node) = tree.get_node_mut(child_id) {
                    let lay: &mut LayoutStyle = child_node.get_mut_style().get_mut_layout();
                    let _: &mut LayoutStyle = lay
                        .set_min_width(Length::Number(0.0))
                        .set_align_self(AlignSelf::Stretch);
                    if matches!(lay.get_height(), Length::Auto) {
                        let _: &mut LayoutStyle = lay.set_flex_grow(1.0);
                    }
                    tree.mark_dirty(child_id, DIRTY_LAYOUT | DIRTY_PAINT);
                }
            }
        },
        (),
    );
    let cell_nodes: Vec<NodeId> = children
        .into_iter()
        .map(|child_id: NodeId| {
            view! {
                column {
                    style: cell_style
                    { child_id }
                }
            }
        })
        .collect();
    let init_rows: Vec<usize> = DocSite::balanced_row_sizes(child_count, init_cap.max(1));
    let max_rows: usize = child_count;
    let mut row_nodes: Vec<NodeId> = Vec::with_capacity(max_rows);
    let mut remaining: &[NodeId] = &cell_nodes;
    for row_idx in 0..max_rows {
        let take_count: usize = init_rows.get(row_idx).copied().unwrap_or(0);
        let (row_items, rest): (&[NodeId], &[NodeId]) =
            remaining.split_at(take_count.min(remaining.len()));
        remaining = rest;
        let visible_row: bool = !row_items.is_empty();
        let row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Display(if visible_row { Display::Flex } else { Display::None })
        };
        let row_id: NodeId = view! {
            row {
                style: row_style
            }
        };
        ctx.append_many(row_id, row_items);
        row_nodes.push(row_id);
    }
    let hidden_style: Style = style! {
        Layout::Display(Display::None)
    };
    let hidden_bucket: NodeId = view! {
        column {
            style: hidden_style
        }
    };
    let grid_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_XS))
    };
    let root: NodeId = view! {
        column {
            style: grid_style
            role: A11yRole::Group
            a11y_label: DOCS_BALANCED_GRID_A11Y.to_string()
        }
    };
    ctx.append_many(root, &row_nodes);
    ctx.append_many(root, &[hidden_bucket]);
    (root, cell_nodes, row_nodes, hidden_bucket)
}

/// Repacks only visible directory cell nodes across balanced rows and parks hidden cells inside `hidden_bucket` to eliminate checkerboard holes and empty row gaps.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `&DirectoryRepackGridHandle` - Repackable balanced grid node handles.
/// - `&[bool]` - Per-cell visibility mask aligned with `cell_nodes`.
/// - `usize` - Maximum columns for the current viewport breakpoint (`1` on Compact, `2` on Medium/Expanded).
/// - `u16` - Dirty flags applied to mutated nodes.
///
/// # Returns
///
/// - `bool` - `true` when any cell, row, or container layout changed.
fn repack_docs_directory_grid(
    tree: &mut SceneTree,
    grid: &DirectoryRepackGridHandle,
    visible_mask: &[bool],
    col_cap: usize,
    dirty_mask: u16,
) -> bool {
    let (grid_root, cell_nodes, row_nodes, hidden_bucket): &(
        NodeId,
        Vec<NodeId>,
        Vec<NodeId>,
        NodeId,
    ) = grid;
    let mut visible_cells: Vec<NodeId> = Vec::with_capacity(cell_nodes.len());
    let mut changed: bool = false;
    for (idx, &cell_id) in cell_nodes.iter().enumerate() {
        let is_vis: bool = visible_mask.get(idx).copied().unwrap_or(false);
        changed |= docs_set_node_display(tree, cell_id, is_vis, dirty_mask);
        if is_vis {
            visible_cells.push(cell_id);
        } else {
            let cur_parent: Option<NodeId> = tree.get_node(cell_id).and_then(SceneNode::parent_id);
            if cur_parent != Some(*hidden_bucket) {
                tree.append_child(*hidden_bucket, cell_id);
                changed = true;
            }
        }
    }
    let next_rows: Vec<usize> = DocSite::balanced_row_sizes(visible_cells.len(), col_cap.max(1));
    let mut slice: &[NodeId] = &visible_cells;
    for (row_idx, &row_id) in row_nodes.iter().enumerate() {
        let take_count: usize = next_rows.get(row_idx).copied().unwrap_or(0);
        let (cells, rest): (&[NodeId], &[NodeId]) = slice.split_at(take_count.min(slice.len()));
        slice = rest;
        let active_row: bool = !cells.is_empty();
        changed |= docs_set_node_display(tree, row_id, active_row, dirty_mask);
        let cur_children: Vec<NodeId> = tree.children_vec(row_id);
        if cur_children.as_slice() != cells {
            for &cell_id in cells {
                tree.append_child(row_id, cell_id);
            }
            tree.mark_dirty(row_id, dirty_mask);
            changed = true;
        }
    }
    if changed {
        tree.mark_dirty(*grid_root, dirty_mask);
    }
    changed
}

/// Mounts a 28px pill-shaped quick-filter chip button bound to `selected_proj_sig` (an empty `chip_key` represents `All`).
///
/// # Arguments
///
/// - `String` - Visible chip label.
/// - `String` - Accessibility label attached to the chip button.
/// - `String` - Lowercased project key toggled on click, or empty string to clear the filter.
/// - `Signal<String>` - Active selected project filter signal.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted filter pill button node handle.
fn docs_directory_filter_chip(
    label: String,
    a11y_label: String,
    chip_key: String,
    selected_proj_sig: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let hov_sig: Signal<bool> = Signal::new(false);
    let key_click: String = chip_key.clone();
    let key_style: String = chip_key.clone();
    let on_click = move |_: &Event| {
        let cur: String = selected_proj_sig.get_untracked();
        let next: String = if key_click.is_empty() || cur == key_click {
            String::new()
        } else {
            key_click.clone()
        };
        let _: bool = selected_proj_sig.set_if_changed(next);
    };
    let on_enter = move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(true);
    };
    let on_leave = move |_: &Event| {
        let _: bool = hov_sig.set_if_changed(false);
    };
    let chip_style = move || -> Style {
        let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let lg: ThemeGeometry = tok.get_geometry();
        let active: bool = selected_proj_sig.get() == key_style;
        let role: InteractionRole = if active {
            InteractionRole::SolidPrimary
        } else {
            InteractionRole::OutlineSurface
        };
        let surf: SurfaceColors = lp.interaction_colors(role, active, hov_sig.get(), false);
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(DOCS_DIR_PILL_HEIGHT))
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(lg.get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let txt_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let role: SurfaceRole = if selected_proj_sig.get() == chip_key {
            SurfaceRole::Primary
        } else {
            SurfaceRole::Card
        };
        style! {
            Text::Size(Length::Number(DOCS_FONT_XS))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.surface(role).get_fg())
        }
    };
    view! {
        row {
            bind_style: chip_style
            role: A11yRole::Button
            a11y_label: a11y_label
            focusable: true
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_click: on_click
            text {
                bind_style: txt_style
                { label }
            }
        }
    }
}

/// Mounts a compact reactive count pill displaying `"{count} {suffix}"` with the given `SurfaceRole`.
///
/// # Arguments
///
/// - `SurfaceRole` - Semantic surface role coloring the pill background and text.
/// - `Signal<usize>` - Reactive count value signal.
/// - `&'static str` - Localized unit suffix rendered after the count.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted count pill node handle.
fn docs_directory_count_pill(
    role: SurfaceRole,
    count_sig: Signal<usize>,
    suffix: &'static str,
    tokens: ThemeTokens,
) -> NodeId {
    let pill_style = move || -> Style {
        let surf: SurfaceColors = UiThemeState::use_live_tokens(tokens)
            .get_palette()
            .surface(role);
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::FitContent)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(2.0, SPACE_SM))
            Paint::Background(surf.get_bg())
            Paint::Radius(Length::Number(RADIUS_PILL))
        }
    };
    let txt_style = move || -> Style {
        let surf: SurfaceColors = UiThemeState::use_live_tokens(tokens)
            .get_palette()
            .surface(role);
        style! {
            Text::Size(Length::Number(DOCS_FONT_XS))
            Text::Weight(FontWeight::Medium)
            Text::Color(surf.get_fg())
        }
    };
    view! {
        row {
            bind_style: pill_style
            text {
                bind_style: txt_style
                { move || format!("{} {suffix}", count_sig.get()) }
            }
        }
    }
}

/// Updates a scene node's `Display` between `Flex` and `None` when changed, marking it dirty with `dirty_mask`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Target node handle.
/// - `bool` - `true` for `Display::Flex`, `false` for `Display::None`.
/// - `u16` - Dirty flags applied when the display value changes.
///
/// # Returns
///
/// - `bool` - `true` when the node's display value was mutated.
fn docs_set_node_display(
    tree: &mut SceneTree,
    node_id: NodeId,
    visible: bool,
    dirty_mask: u16,
) -> bool {
    let target: Display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if let Some(node) = tree.get_node_mut(node_id)
        && node.style_ref().get_layout().get_display() != target
    {
        let _: &mut LayoutStyle = node.get_mut_style().get_mut_layout().set_display(target);
        tree.mark_dirty(node_id, dirty_mask);
        return true;
    }
    false
}

/// Mounts the dedicated sidebar-free full documentation directory page (`/directory`) listing every project and nested document with zero-rebuild instant live filtering.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared reactive documentation viewer state.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted centered full-directory page container handle.
fn mount_docs_full_directory_page(state: &DocsViewerState, tokens: ThemeTokens) -> NodeId {
    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let [projects_lbl, pages_lbl, standalone_lbl, empty_lbl]: [&'static str; 4] =
        state.directory_meta_labels();
    let [all_lbl, clear_lbl, expand_all_lbl, collapse_all_lbl]: [&'static str; 4] =
        state.directory_action_labels();
    let title_str: String = state.directory_page_title().to_string();
    let subtitle_str: String = state.directory_page_subtitle().to_string();
    let search_placeholder: String = state.directory_search_placeholder().to_string();
    let home_path: String = state.home_route();
    let project_count: usize = state
        .get_catalog_tree()
        .iter()
        .filter(|node: &&DocCatalogNode| node.get_is_dir())
        .count();
    let total_pages: usize = state.get_ordered_routes_cache().len();
    let default_expanded: bool = project_count <= DOCS_DIR_AUTO_EXPAND_MAX_PROJECTS
        && total_pages <= DOCS_DIR_AUTO_EXPAND_MAX_PAGES;
    let filter_sig: Signal<String> = Signal::new(String::new());
    let selected_proj_sig: Signal<String> = Signal::new(String::new());
    let all_expanded_sig: Signal<bool> = Signal::new(default_expanded);
    let visible_projects_sig: Signal<usize> = Signal::new(project_count);
    let visible_pages_sig: Signal<usize> = Signal::new(total_pages);
    let active_route: Signal<String> = state.get_active_route();
    let dir_bp_sig: Signal<Breakpoint> = EuvHooks::use_breakpoint();
    let init_dir_cols: usize = match dir_bp_sig.get_untracked() {
        Breakpoint::Compact => 1,
        Breakpoint::Medium | Breakpoint::Expanded => 2,
    };
    let mut cards: Vec<NodeId> = Vec::new();
    let mut card_filters: Vec<DirectoryCardFilterEntry> = Vec::new();
    let mut standalone_rows: Vec<DirectoryRowFilterEntry> = Vec::new();
    let mut quick_chips: Vec<(String, String, usize)> = Vec::new();
    let mut chevron_canvases: Vec<NodeId> = Vec::new();
    let mut expand_signals: Vec<Signal<bool>> = Vec::new();
    for top_node in state.get_catalog_tree().iter() {
        if top_node.try_get_route().as_deref() == Some(home_path.as_str()) && !top_node.get_is_dir()
        {
            continue;
        }
        if !top_node.get_is_dir() {
            collect_docs_directory_rows_indexed(top_node, 0, state, live_tok, &mut standalone_rows);
            continue;
        }
        let mut indexed_rows: Vec<DirectoryRowFilterEntry> = Vec::new();
        for child in top_node.get_children().iter() {
            collect_docs_directory_rows_indexed(child, 0, state, live_tok, &mut indexed_rows);
        }
        let child_row_ids: Vec<NodeId> = indexed_rows
            .iter()
            .map(|(nid, _, _): &DirectoryRowFilterEntry| *nid)
            .collect();
        let has_child_rows: bool = !child_row_ids.is_empty();
        let has_own_page: bool = top_node.get_has_own_content() && !top_node.get_index_disabled();
        let project_target: Option<String> = if has_own_page {
            top_node
                .try_get_route()
                .clone()
                .or_else(|| top_node.try_get_first_child_route().clone())
        } else {
            top_node
                .try_get_first_child_route()
                .clone()
                .or_else(|| top_node.try_get_route().clone())
        };
        let proj_pages: usize = count_catalog_readable_pages(top_node);
        let proj_title: String = top_node.get_title().clone();
        let proj_key: String = top_node.get_key().to_ascii_lowercase();
        quick_chips.push((proj_key.clone(), proj_title.clone(), proj_pages));
        let proj_page_opt: Option<&DocPage> = top_node
            .try_get_route()
            .as_deref()
            .and_then(|r: &str| state.find_page_fast(r));
        let proj_secret: Option<String> = proj_page_opt
            .and_then(|p: &DocPage| p.try_get_password().as_deref())
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string);
        let proj_summary: String = proj_page_opt
            .map(|p: &DocPage| p.get_summary().trim().to_string())
            .filter(|s: &String| !s.is_empty() && !s.eq_ignore_ascii_case(&proj_title))
            .unwrap_or_default();
        let proj_hay_summary: &str = if proj_secret.is_some() {
            ""
        } else {
            proj_summary.as_str()
        };
        let proj_hay: String = format!(
            "{} {} {} {}",
            proj_title.to_ascii_lowercase(),
            proj_key,
            proj_hay_summary.to_ascii_lowercase(),
            project_target.as_deref().unwrap_or("").to_ascii_lowercase()
        );
        let proj_a11y: String = proj_title.clone();
        let toggle_a11y: String = format!("{DOCS_DIR_TOGGLE_PREFIX}{proj_title}");
        let proj_hov: Signal<bool> = Signal::new(false);
        let toggle_hov: Signal<bool> = Signal::new(false);
        let expanded_sig: Signal<bool> = Signal::new(default_expanded);
        expand_signals.push(expanded_sig);
        let has_proj_target: bool = project_target.is_some();
        let on_proj_enter = move |_: &Event| {
            if has_proj_target {
                let _: bool = proj_hov.set_if_changed(true);
            }
        };
        let on_proj_leave = move |_: &Event| {
            let _: bool = proj_hov.set_if_changed(false);
        };
        let on_proj_click = move |_: &Event| {
            if let Some(target) = project_target.as_ref() {
                let _: bool = active_route.set_if_changed(target.clone());
                EuvFullscreenContext::request_shell_chrome_reveal();
            }
        };
        let on_toggle_enter = move |_: &Event| {
            let _: bool = toggle_hov.set_if_changed(true);
        };
        let on_toggle_leave = move |_: &Event| {
            let _: bool = toggle_hov.set_if_changed(false);
        };
        let on_toggle_click = move |_: &Event| {
            let next: bool = !expanded_sig.get_untracked();
            let _: bool = expanded_sig.set_if_changed(next);
        };
        let card_shell_style = move || -> Style { docs_directory_card_style(tokens) };
        let head_bar_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let toggle_btn_style = move || -> Style {
            let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            let lg: ThemeGeometry = tok.get_geometry();
            let bg: Color = lp
                .interaction_colors(
                    InteractionRole::GhostSurface,
                    false,
                    toggle_hov.get(),
                    false,
                )
                .get_bg();
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(DOCS_DIR_PILL_HEIGHT))
                Height::Size(Length::Number(DOCS_DIR_PILL_HEIGHT))
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(bg)
                Paint::Radius(Length::Number(lg.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
                Interact::StopEvent(Toggle::On)
            }
        };
        let chev_canvas_style: Style = style! {
            Width::Size(Length::Number(DOCS_ICON_SM))
            Height::Size(Length::Number(DOCS_ICON_SM))
        };
        let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
            let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
            let is_open: bool = expanded_sig.get_untracked()
                || !filter_sig.get_untracked().trim().is_empty()
                || !selected_proj_sig.get_untracked().is_empty();
            EuvIcon::draw_disclosure_chevron(
                is_open,
                bounds,
                display_list,
                lp.get_muted_foreground(),
            );
        };
        let proj_head_style = move || -> Style {
            let live_tokens: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let mut st: Style = docs_interactive_row_style(
                live_tokens,
                None,
                has_proj_target,
                proj_hov.get(),
                36.0,
                Edges::symmetric(6.0, SPACE_SM),
            );
            let _: &mut LayoutStyle = st
                .get_mut_layout()
                .set_width(Length::Auto)
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_min_width(Length::Number(0.0))
                .set_justify_content(JustifyContent::SpaceBetween)
                .set_row_gap(SPACE_SM)
                .set_column_gap(SPACE_SM);
            st
        };
        let title_col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(2.0))
        };
        let proj_title_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(DOCS_FONT_LG))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.surface(SurfaceRole::Card).get_fg())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            }
        };
        let state_for_proj_sum_style: DocsViewerState = state.clone();
        let secret_for_proj_sum_style: Option<String> = proj_secret.clone();
        let proj_sum_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            let visible: bool = secret_for_proj_sum_style
                .as_deref()
                .is_none_or(|sec: &str| state_for_proj_sum_style.is_password_unlocked(sec));
            style! {
                Layout::Display(if visible { Display::Flex } else { Display::None })
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(DOCS_FONT_XS))
                Text::Color(lp.get_muted_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            }
        };
        let state_for_proj_lock: DocsViewerState = state.clone();
        let proj_lock_dot: Option<NodeId> = proj_secret.clone().map(|sec: String| {
            let dot_style = move || -> Style {
                let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
                let show: bool = !state_for_proj_lock.is_password_unlocked(&sec);
                style! {
                    Layout::Display(if show { Display::Flex } else { Display::None })
                    Width::Size(Length::Number(6.0))
                    Height::Size(Length::Number(6.0))
                    Flex::Shrink(FlexFactor::None)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(lp.get_warning())
                }
            };
            view! {
                view {
                    bind_style: dot_style
                }
            }
        });
        let proj_body_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
            Layout::Display(if default_expanded {
                Display::Flex
                } else {
                    Display::None
            })
        };
        let proj_badge_label: String = format!("{proj_pages} {pages_lbl}");
        let mut chev_node: NodeId = NodeId::default();
        let mut body_node: NodeId = NodeId::default();
        let body_grid_handle: Option<DirectoryRepackGridHandle> =
            has_child_rows.then(|| docs_directory_repack_grid(child_row_ids, init_dir_cols));
        let body_grid_root: Option<NodeId> = body_grid_handle
            .as_ref()
            .map(|(root_id, _, _, _): &DirectoryRepackGridHandle| *root_id);
        let state_for_proj_sum_txt: DocsViewerState = state.clone();
        let secret_for_proj_sum_txt: Option<String> = proj_secret;
        let has_proj_summary: bool = !proj_summary.is_empty();
        let card_node: NodeId = view! {
            column {
                bind_style: card_shell_style
                row {
                    style: head_bar_style
                    if has_child_rows {
                        row {
                            bind_style: toggle_btn_style
                            role: A11yRole::Button
                            a11y_label: toggle_a11y
                            focusable: true
                            on_pointer_enter: on_toggle_enter
                            on_pointer_leave: on_toggle_leave
                            on_click: on_toggle_click
                            canvas {
                                node_ref: chev_node
                                style: chev_canvas_style
                                painter: paint_chev
                            }
                        }
                    }
                    row {
                        bind_style: proj_head_style
                        role: if has_proj_target { A11yRole::Link } else { A11yRole::Group }
                        a11y_label: proj_a11y
                        focusable: has_proj_target
                        on_pointer_enter: on_proj_enter
                        on_pointer_leave: on_proj_leave
                        on_click: on_proj_click
                        column {
                            style: title_col_style
                            text {
                                bind_style: proj_title_style
                                { proj_title }
                            }
                            if has_proj_summary {
                                text {
                                    bind_style: proj_sum_style
                                    { move || {
                                        if secret_for_proj_sum_txt
                                        .as_deref()
                                        .is_none_or(|sec: &str| {
                                            state_for_proj_sum_txt.is_password_unlocked(sec)
                                        })
                                        {
                                            proj_summary.clone()
                                        } else {
                                            String::new()
                                        }
                                    } }
                                }
                            }
                        }
                        if let Some(dot) = proj_lock_dot {
                            { dot }
                        }
                        EuvBadge {
                            label: proj_badge_label
                            tone: EuvTone::Neutral
                            tokens: live_tok
                        }
                    }
                }
                if let Some(grid_body) = body_grid_root {
                    column {
                        node_ref: body_node
                        style: proj_body_style
                        { grid_body }
                    }
                }
            }
        };
        if has_child_rows {
            chevron_canvases.push(chev_node);
        }
        cards.push(card_node);
        card_filters.push((
            card_node,
            proj_key,
            proj_hay,
            has_child_rows.then_some(body_node),
            body_grid_handle,
            expanded_sig,
            indexed_rows,
            has_own_page,
        ));
    }
    if !standalone_rows.is_empty() {
        let standalone_ids: Vec<NodeId> = standalone_rows
            .iter()
            .map(|(nid, _, _): &DirectoryRowFilterEntry| *nid)
            .collect();
        let standalone_expanded: Signal<bool> = Signal::new(true);
        let standalone_card_style = move || -> Style { docs_directory_card_style(tokens) };
        let standalone_title_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(DOCS_FONT_LG))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(lp.surface(SurfaceRole::Card).get_fg())
            }
        };
        let standalone_grid_handle: DirectoryRepackGridHandle =
            docs_directory_repack_grid(standalone_ids, init_dir_cols);
        let standalone_grid: NodeId = standalone_grid_handle.0;
        let mut standalone_body: NodeId = NodeId::default();
        let standalone_body_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(SPACE_XS, 0.0, 0.0, 0.0))
        };
        let standalone_card: NodeId = view! {
            column {
                bind_style: standalone_card_style
                text {
                    bind_style: standalone_title_style
                    { standalone_lbl.to_string() }
                }
                column {
                    node_ref: standalone_body
                    style: standalone_body_style
                    { standalone_grid }
                }
            }
        };
        cards.push(standalone_card);
        card_filters.push((
            standalone_card,
            String::new(),
            standalone_lbl.to_ascii_lowercase(),
            Some(standalone_body),
            Some(standalone_grid_handle),
            standalone_expanded,
            standalone_rows,
            false,
        ));
    }
    let has_initial_cards: bool = !cards.is_empty();
    let list_stack_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let mut list_stack_node: NodeId = NodeId::default();
    let list_node: NodeId = view! {
        column {
            node_ref: list_stack_node
            style: list_stack_style
            ..cards
        }
    };
    let mut chip_nodes: Vec<NodeId> = Vec::new();
    if quick_chips.len() >= 4 {
        let mut ranked_chips: Vec<(String, String, usize)> = quick_chips;
        ranked_chips.sort_by(|a: &(String, String, usize), b: &(String, String, usize)| {
            b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1))
        });
        ranked_chips.truncate(DOCS_DIR_QUICK_FILTER_MAX_CHIPS);
        chip_nodes.push(docs_directory_filter_chip(
            all_lbl.to_string(),
            all_lbl.to_string(),
            String::new(),
            selected_proj_sig,
            tokens,
        ));
        for (chip_key, chip_title, _) in ranked_chips.into_iter() {
            let chip_a11y: String = format!("{DOCS_DIR_FILTER_PREFIX}{chip_title}");
            chip_nodes.push(docs_directory_filter_chip(
                chip_title,
                chip_a11y,
                chip_key,
                selected_proj_sig,
                tokens,
            ));
        }
    }
    let has_chips: bool = !chip_nodes.is_empty();
    let empty_wrap_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Layout::Display(if has_initial_cards { Display::None } else { Display::Flex })
    };
    let mut empty_wrap: NodeId = NodeId::default();
    let footer_node: NodeId = mount_docs_footer_with_recorder(
        state.get_site(),
        live_tok,
        Some(state.get_last_opened_url()),
    );
    let outer_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
    };
    let inner_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(DOCS_HOME_MAX_WIDTH))
        Space::Gap(Length::Number(SPACE_LG))
    };
    let header_card_style = move || -> Style {
        let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        docs_interactive_card_style(tok, false, false, None)
    };
    let header_title_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(26.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(lp.surface(SurfaceRole::Card).get_fg())
        }
    };
    let header_sub_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(DOCS_FONT_BASE))
            Text::Color(lp.get_muted_foreground())
        }
    };
    let badges_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Width::Size(Length::Percent(100.0))
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let pills_group_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let on_clear_click = move |_: &Event| {
        let _: bool = filter_sig.set_if_changed(String::new());
        let _: bool = selected_proj_sig.set_if_changed(String::new());
    };
    let clear_btn: NodeId = EuvButton::new(clear_lbl.to_string(), live_tok)
        .ghost()
        .small()
        .on_click(on_clear_click)
        .mount();
    let filter_input: NodeId = EuvInput::new(filter_sig, search_placeholder, live_tok)
        .trailing(clear_btn)
        .mount();
    let expand_sigs_btn: Vec<Signal<bool>> = expand_signals;
    let on_toggle_all_click = move |_: &Event| {
        let next_open: bool = !all_expanded_sig.get_untracked();
        let _: bool = all_expanded_sig.set_if_changed(next_open);
        for sig in expand_sigs_btn.iter() {
            let _: bool = sig.set_if_changed(next_open);
        }
    };
    let toggle_all_hov: Signal<bool> = Signal::new(false);
    let on_toggle_all_enter = move |_: &Event| {
        let _: bool = toggle_all_hov.set_if_changed(true);
    };
    let on_toggle_all_leave = move |_: &Event| {
        let _: bool = toggle_all_hov.set_if_changed(false);
    };
    let toggle_all_style = move || -> Style {
        let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let lg: ThemeGeometry = tok.get_geometry();
        let surf: SurfaceColors = lp.interaction_colors(
            InteractionRole::OutlineSurface,
            false,
            toggle_all_hov.get(),
            false,
        );
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(DOCS_DIR_PILL_HEIGHT))
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(lg.get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let toggle_all_txt_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        style! {
            Text::Size(Length::Number(DOCS_FONT_XS))
            Text::Weight(FontWeight::Medium)
            Text::Color(lp.surface(SurfaceRole::Card).get_fg())
        }
    };
    let chips_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let cards_host_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let proj_pill: Option<NodeId> = (project_count > 0).then(|| {
        docs_directory_count_pill(
            SurfaceRole::Primary,
            visible_projects_sig,
            projects_lbl,
            tokens,
        )
    });
    let page_pill: NodeId =
        docs_directory_count_pill(SurfaceRole::Secondary, visible_pages_sig, pages_lbl, tokens);
    let mut toggle_all_btn: NodeId = NodeId::default();
    let init_toggle_all_a11y: String = if default_expanded {
        collapse_all_lbl.to_string()
    } else {
        expand_all_lbl.to_string()
    };
    let root: NodeId = view! {
        column {
            style: outer_style
            column {
                style: inner_style
                column {
                    bind_style: header_card_style
                    text {
                        bind_style: header_title_style
                        { title_str }
                    }
                    text {
                        bind_style: header_sub_style
                        { subtitle_str }
                    }
                    row {
                        style: badges_row_style
                        row {
                            style: pills_group_style
                            if let Some(pill) = proj_pill {
                                { pill }
                            }
                            { page_pill }
                        }
                        if project_count > 0 {
                            row {
                                node_ref: toggle_all_btn
                                bind_style: toggle_all_style
                                role: A11yRole::Button
                                a11y_label: init_toggle_all_a11y
                                focusable: true
                                on_pointer_enter: on_toggle_all_enter
                                on_pointer_leave: on_toggle_all_leave
                                on_click: on_toggle_all_click
                                text {
                                    bind_style: toggle_all_txt_style
                                    { move || if all_expanded_sig.get() { collapse_all_lbl.to_string() } else { expand_all_lbl.to_string() } }
                                }
                            }
                        }
                    }
                    { filter_input }
                    if has_chips {
                        row {
                            style: chips_row_style
                            ..chip_nodes
                        }
                    }
                }
                column {
                    style: cards_host_style
                    { list_node }
                    column {
                        node_ref: empty_wrap
                        style: empty_wrap_style
                        EuvEmpty {
                            title: empty_lbl.to_string()
                            description: String::new()
                            tokens: live_tok
                        }
                    }
                }
                { footer_node }
            }
        }
    };
    let ctx: Context = Context::current();
    let scene_filter: SceneHandle = ctx.get_scene().clone();
    let (filter_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let query_lower: String = filter_sig.get().trim().to_ascii_lowercase();
            let selected_proj: String = selected_proj_sig.get();
            let all_expanded_now: bool = all_expanded_sig.get();
            let cur_col_cap: usize = match dir_bp_sig.get() {
                Breakpoint::Compact => 1,
                Breakpoint::Medium | Breakpoint::Expanded => 2,
            };
            let filtering_active: bool = !query_lower.is_empty() || !selected_proj.is_empty();
            let mut card_open_flags: Vec<bool> = Vec::with_capacity(card_filters.len());
            for (_, _, _, _, _, exp_sig, _, _) in card_filters.iter() {
                card_open_flags.push(exp_sig.get());
            }
            let mut visible_cards: usize = 0;
            let mut visible_rows_total: usize = 0;
            scene_filter.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                    let mut changed_any: bool = false;
                    if toggle_all_btn != NodeId::default()
                        && let Some(btn_node) = tree.get_node_mut(toggle_all_btn)
                    {
                        let desired_lbl: &str = if all_expanded_now {
                            collapse_all_lbl
                        } else {
                            expand_all_lbl
                        };
                        if let Some(a11y) = btn_node.get_mut_a11y().as_mut()
                            && a11y.get_label().as_str() != desired_lbl
                        {
                            let _: &mut A11yProps = a11y.set_label(desired_lbl.to_string());
                        }
                    }
                    for (
                        idx,
                        (card_id, proj_key, card_hay, body_opt, grid_opt, _, rows, has_own_page),
                    ) in card_filters.iter().enumerate()
                    {
                        let chip_match: bool =
                            selected_proj.is_empty() || proj_key == &selected_proj;
                        let card_head_match: bool = chip_match
                            && (query_lower.is_empty() || card_hay.contains(&query_lower));
                        let mut any_row_visible: bool = card_head_match;
                        let mut card_vis_pages: usize = 0;
                        let mut row_vis_mask: Vec<bool> = Vec::with_capacity(rows.len());
                        for (row_id, row_hay, is_non_page_dir_hdr) in rows.iter() {
                            let row_vis: bool =
                                chip_match && (card_head_match || row_hay.contains(&query_lower));
                            row_vis_mask.push(row_vis);
                            if row_vis {
                                any_row_visible = true;
                                if !*is_non_page_dir_hdr {
                                    card_vis_pages += 1;
                                }
                            }
                            changed_any |= docs_set_node_display(tree, *row_id, row_vis, dirty_all);
                        }
                        if let Some(grid_handle) = grid_opt.as_ref() {
                            changed_any |= repack_docs_directory_grid(
                                tree,
                                grid_handle,
                                &row_vis_mask,
                                cur_col_cap,
                                dirty_all,
                            );
                        }
                        if any_row_visible {
                            visible_cards += 1;
                            let card_page_count: usize = if card_vis_pages > 0 {
                                card_vis_pages
                            } else if *has_own_page {
                                1
                            } else {
                                0
                            };
                            visible_rows_total += card_page_count;
                        }
                        changed_any |=
                            docs_set_node_display(tree, *card_id, any_row_visible, dirty_all);
                        if let Some(body_id) = *body_opt {
                            let body_open: bool =
                                any_row_visible && (filtering_active || card_open_flags[idx]);
                            changed_any |=
                                docs_set_node_display(tree, body_id, body_open, dirty_all);
                        }
                    }
                    changed_any |=
                        docs_set_node_display(tree, empty_wrap, visible_cards == 0, dirty_all);
                    if docs_set_node_display(tree, clear_btn, filtering_active, dirty_all) {
                        if let Some(slot_id) =
                            tree.get_node(clear_btn).and_then(SceneNode::parent_id)
                        {
                            tree.mark_dirty(slot_id, dirty_all);
                        }
                        tree.mark_dirty(filter_input, dirty_all);
                    }
                    for &chev_id in chevron_canvases.iter() {
                        tree.mark_dirty(chev_id, DIRTY_PAINT);
                    }
                    if changed_any {
                        tree.mark_dirty(list_stack_node, dirty_all);
                    }
                },
                (),
            );
            let _: bool = visible_projects_sig.set_if_changed(if filtering_active {
                visible_cards
            } else {
                project_count
            });
            let _: bool = visible_pages_sig.set_if_changed(if filtering_active {
                visible_rows_total
            } else {
                total_pages
            });
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root, filter_scope);
        },
        (),
    );
    root
}

/// Registers every page in `state.site` plus the dedicated full-directory route lazily onto `state.router` with `PageRetention::Freeze`.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared reactive viewer state.
fn ensure_docs_routes_registered(state: &DocsViewerState) {
    if state.get_router_ready().replace(true) {
        return;
    }
    let mut router: EuvRouter = state.get_router().clone();
    let dir_state: DocsViewerState = state.clone();
    let dir_title: String = state.directory_page_title().to_string();
    router = router.route_with_retention(
        DOCS_DIRECTORY_ROUTE,
        &dir_title,
        PageRetention::Freeze,
        move |_: &EuvRouteMatch| {
            let tok: ThemeTokens =
                ReactiveRuntime::untracked(|| dir_state.get_theme().get_tokens().get());
            let inner_state: DocsViewerState = dir_state.clone();
            mount_docs_route_boundary(
                DOCS_DIRECTORY_ROUTE,
                dir_state.get_active_route(),
                tok,
                move || {
                    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tok);
                    mount_docs_full_directory_page(&inner_state, live_tok)
                },
            )
        },
    );
    for page in state.get_site().get_pages().iter() {
        let route_pattern: String = page.get_route().clone();
        let route_path: String = route_pattern.clone();
        let route_title: String = page.get_title().clone();
        let node_style: DocsViewerState = state.clone();
        router = router.route_with_retention(
            &route_pattern,
            &route_title,
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                let tok: ThemeTokens =
                    ReactiveRuntime::untracked(|| node_style.get_theme().get_tokens().get());
                let inner_state: DocsViewerState = node_style.clone();
                let inner_path: String = route_path.clone();
                mount_docs_route_boundary(
                    &route_path,
                    node_style.get_active_route(),
                    tok,
                    move || {
                        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tok);
                        match inner_state.get_site().find_by_route(&inner_path) {
                            Some(point_val) => {
                                mount_doc_page_with_context(point_val, &inner_state, live_tok)
                            }
                            None => mount_docs_empty_page(live_tok),
                        }
                    },
                )
            },
        );
    }
    let _: EuvRouter = router;
}

/// Computes the viewport-clamped `(left, top, width, max_height)` anchor frame for a topbar dropdown portal.
///
/// # Arguments
///
/// - `&SceneHandle` - Active scene graph handle.
/// - `&[NodeId]` - Candidate desktop and mobile trigger node handles.
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active OS safe-area insets.
/// - `f32` - Preferred menu width in logical pixels.
/// - `f32` - Preferred menu max height in logical pixels.
///
/// # Returns
///
/// - `(f32, f32, f32, f32)` - Clamped `(left, top, width, max_height)` rectangle strictly inside viewport safe bounds.
fn docs_dropdown_anchor_rect(
    scene: &SceneHandle,
    triggers: &[NodeId],
    box_size: Size,
    safe: SafeAreaInsets,
    desired_w: f32,
    desired_h: f32,
) -> (f32, f32, f32, f32) {
    let vp_w: f32 = SafeSync::clamp_f32(box_size.get_width(), 0.0, f32::MAX);
    let vp_h: f32 = SafeSync::clamp_f32(box_size.get_height(), 0.0, f32::MAX);
    let margin: f32 = DOCS_DROPDOWN_EDGE_MARGIN;
    let safe_l: f32 = safe.get_left().max(0.0);
    let safe_r: f32 = safe.get_right().max(0.0);
    let safe_t: f32 = safe.get_top().max(0.0);
    let safe_b: f32 = safe.get_bottom().max(0.0);
    let max_avail_w: f32 = (vp_w - safe_l - safe_r - margin * 2.0).max(0.0);
    let menu_w: f32 = desired_w.min(max_avail_w);
    let anchor_opt: Option<Rect> = scene.with_read(
        |tree: &SceneTree| {
            for &tid in triggers.iter() {
                if tree.is_node_visible(tid)
                    && let Some(red_val) = tree.node_screen_bounds(tid)
                    && red_val.get_width() > 4.0
                    && red_val.get_height() > 4.0
                {
                    return Some(red_val);
                }
            }
            None
        },
        None,
    );
    let (raw_left, raw_top): (f32, f32) = match anchor_opt {
        Some(radius_val) => (
            radius_val.get_x() + radius_val.get_width() - menu_w,
            radius_val.get_y() + radius_val.get_height() + 6.0,
        ),
        None => (
            vp_w - safe_r - menu_w - margin,
            SHELL_DESKTOP_HEADER_HEIGHT + safe_t + 6.0,
        ),
    };
    let min_left: f32 = safe_l + margin;
    let max_left: f32 = (vp_w - safe_r - menu_w - margin).max(min_left);
    let left: f32 = SafeSync::clamp_f32(raw_left, min_left, max_left);
    let min_top: f32 = safe_t + margin;
    let top_clamped: f32 = raw_top.max(min_top);
    let avail_below: f32 = (vp_h - safe_b - top_clamped - margin).max(0.0);
    let max_h: f32 = desired_h.min(avail_below).max(0.0);
    let max_top: f32 = (vp_h - safe_b - max_h - margin).max(min_top);
    let top: f32 = top_clamped.min(max_top);
    (left, top, menu_w, max_h)
}

/// Recursively mounts one node in the pure filesystem-mirrored documentation catalog tree with lazy child mounting and exact directory click semantics.
///
/// # Arguments
///
/// - `&DocCatalogNode` - Catalog directory or document node.
/// - `usize` - Zero-based directory nesting depth.
/// - `bool` - Whether small-site default top-level expansion is enabled.
/// - `&DocsViewerState` - Shared documentation viewer state for active route, drawer control, and password unlock checks.
/// - `&Rc<RefCell<HashMap<String, NodeId>>>` - Registry recording `(route -> row_node_id)` for scrolling the active item into view.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted catalog tree branch handle.
fn mount_docs_catalog_branch(
    node: &DocCatalogNode,
    depth: usize,
    expand_top_default: bool,
    state: &DocsViewerState,
    row_registry: &Rc<RefCell<HashMap<String, NodeId>>>,
    tokens: ThemeTokens,
) -> NodeId {
    let active_route: Signal<String> = state.get_active_route();
    let is_dir: bool = node.get_is_dir();
    let has_children: bool = !node.get_children().is_empty();
    let init_route: String = active_route.get_untracked();
    let contains_init: bool = node.contains_route(&init_route);
    let init_expanded: bool = if !is_dir || !has_children {
        false
    } else if contains_init {
        true
    } else if let Some(pref) = node.get_expanded_pref() {
        pref
    } else if !node.get_collapsible() {
        true
    } else {
        expand_top_default && depth == 0
    };
    let expanded_sig: Signal<bool> = Signal::new(init_expanded);
    let hovered_sig: Signal<bool> = Signal::new(false);
    let direct_route: Option<String> = node.try_get_route().clone();
    let first_child: Option<String> = node.try_get_first_child_route().clone();
    let has_own_content: bool = node.get_has_own_content();
    let index_disabled: bool = node.get_index_disabled();
    let collapsible: bool = node.get_collapsible();
    let locked: bool = node.get_locked();
    let title_owned: String = node.get_title().clone();
    let node_for_ancestor: DocCatalogNode = node.clone();
    let route_for_style: Option<String> = direct_route.clone();
    let row_style = move || -> Style {
        let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let cur: String = active_route.get();
        let is_active: bool = route_for_style.as_deref() == Some(cur.as_str());
        let active_bg: Option<Color> = is_active.then(|| lp.surface(SurfaceRole::Primary).get_bg());
        docs_interactive_row_style(
            tok,
            active_bg,
            true,
            hovered_sig.get(),
            32.0,
            Edges::symmetric(4.0, SPACE_SM),
        )
    };
    let route_for_txt: Option<String> = direct_route.clone();
    let txt_style = move || -> Style {
        let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let cur: String = active_route.get();
        let is_active: bool = route_for_txt.as_deref() == Some(cur.as_str());
        let fg: Color = if is_active {
            lp.surface(SurfaceRole::Primary).get_fg()
        } else if is_dir {
            lp.get_foreground()
        } else {
            lp.get_muted_foreground()
        };
        let font_sz: f32 = if is_dir && depth == 0 {
            DOCS_FONT_MD
        } else {
            DOCS_FONT_SM
        };
        docs_tree_label_style(font_sz, is_active, fg, 1.25, false)
    };
    let route_for_click: Option<String> = direct_route.clone();
    let first_for_click: Option<String> = first_child.clone();
    let catalog_drawer_open: Signal<bool> = state.get_catalog_drawer_open();
    let on_row_click = move |_: &Event| {
        if !is_dir {
            if let Some(target) = route_for_click.as_ref() {
                let _: bool = active_route.set_if_changed(target.clone());
            }
            let _: bool = catalog_drawer_open.set_if_changed(false);
            return;
        }
        if index_disabled {
            let was_open: bool = expanded_sig.get_untracked();
            if collapsible {
                let _: bool = expanded_sig.set_if_changed(!was_open);
            }
            if !was_open
                && has_own_content
                && let Some(target) = route_for_click.as_ref()
            {
                let _: bool = active_route.set_if_changed(target.clone());
                let _: bool = catalog_drawer_open.set_if_changed(false);
            }
            return;
        }
        if !has_own_content {
            if has_children {
                let _: bool = expanded_sig.set_if_changed(true);
            }
            if let Some(target) = first_for_click.as_ref() {
                let _: bool = active_route.set_if_changed(target.clone());
                let _: bool = catalog_drawer_open.set_if_changed(false);
            }
            return;
        }
        if has_children {
            let cur_route: String = active_route.get_untracked();
            let already_active: bool = route_for_click.as_deref() == Some(cur_route.as_str());
            if already_active && collapsible {
                let _: bool = expanded_sig.set(!expanded_sig.get_untracked());
            } else {
                let _: bool = expanded_sig.set_if_changed(true);
            }
        }
        if let Some(target) = route_for_click.as_ref() {
            let _: bool = active_route.set_if_changed(target.clone());
            if !has_children {
                let _: bool = catalog_drawer_open.set_if_changed(false);
            }
        }
    };
    let on_chev_click = move |_: &Event| {
        if collapsible {
            let _: bool = expanded_sig.set(!expanded_sig.get_untracked());
        }
    };
    let route_for_chev: Option<String> = direct_route.clone();
    let chev_color = move |lp: ThemePalette| -> Color {
        let cur: String = active_route.get_untracked();
        if route_for_chev.as_deref() == Some(cur.as_str()) {
            lp.surface(SurfaceRole::Primary).get_fg()
        } else {
            lp.get_muted_foreground()
        }
    };
    let node_secret: Option<String> = direct_route
        .as_deref()
        .and_then(|r: &str| state.find_page_fast(r))
        .or_else(|| {
            first_child
                .as_deref()
                .and_then(|r: &str| state.find_page_fast(r))
        })
        .and_then(|p: &DocPage| p.try_get_password().as_deref())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string);
    let state_for_lock: DocsViewerState = state.clone();
    let lock_dot: Option<NodeId> = locked.then(|| {
        let lock_dot_style = move || -> Style {
            let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
            let show_lock: bool = node_secret
                .as_deref()
                .is_none_or(|sec: &str| !state_for_lock.is_password_unlocked(sec));
            style! {
                Layout::Display(if show_lock { Display::Flex } else { Display::None })
                Width::Size(Length::Number(6.0))
                Height::Size(Length::Number(6.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(lp.get_warning())
            }
        };
        view! {
            view {
                bind_style: lock_dot_style
            }
        }
    });
    let show_children: bool = is_dir && has_children;
    let state_for_children: DocsViewerState = state.clone();
    let children_node: Option<NodeId> = show_children.then(|| {
        let children_data: Vec<DocCatalogNode> = node.get_children().clone();
        let reg_for_children: Rc<RefCell<HashMap<String, NodeId>>> = Rc::clone(row_registry);
        let build_children_lazy = move || -> Vec<NodeId> {
            if !expanded_sig.get() {
                return Vec::new();
            }
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
            children_data
                .iter()
                .map(|child: &DocCatalogNode| {
                    mount_docs_catalog_branch(
                        child,
                        depth + 1,
                        expand_top_default,
                        &state_for_children,
                        &reg_for_children,
                        live_tok,
                    )
                })
                .collect()
        };
        let list_style: Style = docs_tree_children_col_style(2.0);
        view! {
            column {
                style: list_style
                bind_children: build_children_lazy
            }
        }
    });
    let (branch_node, row_node): (NodeId, NodeId) = mount_docs_tree_branch(
        DocsTreeBranchSpec {
            title: title_owned,
            role: if is_dir {
                A11yRole::Button
            } else {
                A11yRole::Link
            },
            hovered_sig,
            expanded_sig,
            chevron_before_label: true,
            chevron_box_px: 20.0,
            branch_gap_px: 2.0,
            indent_left_px: 10.0,
            leading_node: None,
            trailing_node: lock_dot,
            children_node,
            chevron_dirty_route: Some(active_route),
            tokens,
        },
        row_style,
        txt_style,
        on_row_click,
        on_chev_click,
        chev_color,
    );
    if let Some(route_key) = node.try_get_route().as_deref()
        && let Ok(mut map) = row_registry.try_borrow_mut()
    {
        let _: Option<NodeId> = map.insert(route_key.to_string(), row_node);
    }
    if show_children {
        let (ancestor_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let cur: String = active_route.get();
                if node_for_ancestor.contains_route(&cur) {
                    let _: bool = expanded_sig.set_if_changed(true);
                }
            })
        });
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(branch_node, ancestor_scope);
            },
            (),
        );
    }
    branch_node
}

/// Mounts the reactive project-scoped documentation left sidebar tree (empty on home/directory routes, scoped strictly to the active project directory inside projects).
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive project-scoped directory catalog tree container.
fn mount_docs_catalog_tree(state: &DocsViewerState, tokens: ThemeTokens) -> NodeId {
    let active_route: Signal<String> = state.get_active_route();
    let state_scope: DocsViewerState = state.clone();
    let scope_key_memo: Memo<(bool, Option<String>)> = Memo::new(move || {
        let cur: String = active_route.get();
        (
            state_scope.is_sidebar_hidden_route(&cur),
            state_scope.active_project_key(&cur),
        )
    });
    let state_children: DocsViewerState = state.clone();
    let total_pages: usize = state.get_site().get_pages().len();
    let multi_project_site: bool = state
        .get_catalog_tree()
        .iter()
        .filter(|node: &&DocCatalogNode| node.get_is_dir())
        .count()
        > 1;
    let build_scoped_tree = move || -> Vec<NodeId> {
        let (hidden, _project_key): (bool, Option<String>) = scope_key_memo.get();
        let row_registry: &Rc<RefCell<HashMap<String, NodeId>>> =
            state_children.get_catalog_row_nodes();
        if let Ok(mut map) = row_registry.try_borrow_mut() {
            map.clear();
        }
        if hidden {
            return Vec::new();
        }
        let cur_route: String = active_route.get_untracked();
        let scoped_nodes: Vec<DocCatalogNode> =
            state_children.project_scoped_catalog_nodes(&cur_route);
        let expand_top_default: bool = scoped_nodes.len() == 1 || total_pages <= 24;
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let mut out_nodes: Vec<NodeId> = Vec::with_capacity(scoped_nodes.len() + 1);
        if multi_project_site && scoped_nodes.len() == 1 && scoped_nodes[0].get_is_dir() {
            let dir_back_hov: Signal<bool> = Signal::new(false);
            let dir_label: String = format!("← {}", state_children.directory_page_title());
            let dir_a11y: String = dir_label.clone();
            let dir_back_style = move || -> Style {
                let lt: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let lp: ThemePalette = lt.get_palette();
                let lg: ThemeGeometry = lt.get_geometry();
                let bg: Color = lp
                    .interaction_colors(
                        InteractionRole::GhostSurface,
                        false,
                        dir_back_hov.get(),
                        false,
                    )
                    .get_bg();
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Percent(100.0))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(5.0, SPACE_SM))
                    Space::Margin(Edges::new(0.0, 0.0, SPACE_XS, 0.0))
                    Paint::Radius(Length::Number(lg.get_radius_sm()))
                    Paint::Background(bg)
                    Paint::Border(Border::new(1.0, lp.get_border()))
                    Interact::Cursor(CursorIcon::Pointer)
                }
            };
            let dir_back_text_style = move || -> Style {
                let lp: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
                style! {
                    Text::Size(Length::Number(DOCS_FONT_XS))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(lp.get_muted_foreground())
                    Layout::Overflow(Overflow::Hidden)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
            };
            let on_dir_enter = move |_: &Event| {
                let _: bool = dir_back_hov.set_if_changed(true);
            };
            let on_dir_leave = move |_: &Event| {
                let _: bool = dir_back_hov.set_if_changed(false);
            };
            let drawer_for_dir: Signal<bool> = state_children.get_catalog_drawer_open();
            let on_dir_click = move |_: &Event| {
                let _: bool = active_route.set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
                let _: bool = drawer_for_dir.set_if_changed(false);
                EuvFullscreenContext::request_shell_chrome_reveal();
            };
            out_nodes.push(view! {
                row {
                    bind_style: dir_back_style
                    role: A11yRole::Link
                    a11y_label: dir_a11y
                    focusable: true
                    on_pointer_enter: on_dir_enter
                    on_pointer_leave: on_dir_leave
                    on_click: on_dir_click
                    text {
                        bind_style: dir_back_text_style
                        { dir_label }
                    }
                }
            });
        }
        for entry in scoped_nodes.iter() {
            out_nodes.push(mount_docs_catalog_branch(
                entry,
                0,
                expand_top_default,
                &state_children,
                row_registry,
                live_tok,
            ));
        }
        out_nodes
    };
    let column_quaternary_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(2.0))
    };
    let root: NodeId = view! {
        column {
            style: column_quaternary_style
            role: A11yRole::Navigation
            bind_children: build_scoped_tree
        }
    };
    state.get_sidebar_root().set(root);
    root
}

/// Binds pointer enter/leave handlers on a dropdown option row to update `hovered_idx`.
///
/// # Arguments
///
/// - `&mut Context` - Active ambient UI context.
/// - `NodeId` - Mounted option row node handle.
/// - `usize` - Zero-based option index inside the dropdown list.
/// - `Signal<Option<usize>>` - Shared reactive hovered option index signal.
fn docs_bind_hover_index(
    ctx: &mut Context,
    row_id: NodeId,
    idx: usize,
    hovered_idx: Signal<Option<usize>>,
) {
    ctx.on_pointer_enter(row_id, move |_: &Event| {
        let _: bool = hovered_idx.set_if_changed(Some(idx));
    });
    ctx.on_pointer_leave(row_id, move |_: &Event| {
        if hovered_idx.get_untracked() == Some(idx) {
            let _: bool = hovered_idx.set_if_changed(None);
        }
    });
}

/// Mounts a single shared topbar dropdown `MenuItem` row with optional leading swatch dot and trailing check canvas.
///
/// # Arguments
///
/// - `String` - Visible item label and accessibility name.
/// - `bool` - Whether the option is initially selected.
/// - `Option<Color>` - Optional initial swatch dot color rendered before the label.
/// - `ThemeTokens` - Live resolved initial theme tokens.
/// - `ClickFn` - Click handler invoked when the option row is selected.
/// - `CheckFn` - Canvas painter rendering the trailing active checkmark.
///
/// # Returns
///
/// - `(NodeId, Option<NodeId>, NodeId, NodeId)` - Tuple `(row_id, optional_swatch_id, text_id, check_canvas_id)`.
fn docs_mount_dropdown_item_row<ClickFn, CheckFn>(
    label: String,
    is_selected: bool,
    init_swatch: Option<Color>,
    tokens: ThemeTokens,
    on_click: ClickFn,
    paint_check: CheckFn,
) -> (NodeId, Option<NodeId>, NodeId, NodeId)
where
    ClickFn: Fn(&Event) + 'static,
    CheckFn: Fn(Rect, &mut DisplayList) + 'static,
{
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let card_s: SurfaceColors = palette.surface(SurfaceRole::Card);
    let item_r: f32 = ThemeTokens::concentric_radius(geometry.get_radius_lg(), CONTROL_INSET);
    let (init_bg, init_fg): (Color, Color) = if is_selected {
        let ps: SurfaceColors = palette.surface(SurfaceRole::Primary);
        (ps.get_bg(), ps.get_fg())
    } else {
        (COLOR_TRANSPARENT, card_s.get_fg())
    };
    let swatch_node: Option<NodeId> = init_swatch.map(|swatch_col: Color| {
        let swatch_style: Style = style! {
            Width::Size(Length::Number(DOCS_ICON_SM))
            Height::Size(Length::Number(DOCS_ICON_SM))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(swatch_col)
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
        };
        view! {
            view {
                style: swatch_style
            }
        }
    });
    let mut txt_id: NodeId = NodeId::default();
    let mut chk_id: NodeId = NodeId::default();
    let row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(DOCS_DROPDOWN_ITEM_HEIGHT))
        Space::Padding(Edges::symmetric(0.0, SPACE_SM))
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Paint::Background(init_bg)
        Paint::Radius(Length::Number(item_r))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
        Interact::StopEvent(Toggle::On)
    };
    let text_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(DOCS_FONT_MD))
        Text::Weight(if is_selected { FontWeight::SemiBold } else { FontWeight::Normal })
        Text::Color(init_fg)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let check_style: Style = style! {
        Width::Size(Length::Number(DOCS_ICON_MD))
        Height::Size(Length::Number(DOCS_ICON_MD))
        Flex::Shrink(FlexFactor::None)
    };
    let row_id: NodeId = view! {
        row {
            style: row_style
            role: A11yRole::MenuItem
            a11y_label: label.clone()
            on_click: on_click
            if let Some(dot) = swatch_node {
                { dot }
            }
            text {
                node_ref: txt_id
                style: text_style
                { label }
            }
            canvas {
                node_ref: chk_id
                style: check_style
                painter: paint_check
            }
        }
    };
    (row_id, swatch_node, txt_id, chk_id)
}

/// Mounts the shared fixed-backdrop, viewport-clamped, Escape/click-outside-dismissible dropdown portal shell.
///
/// # Arguments
///
/// - `&mut Context` - Active ambient UI context.
/// - `DocsDropdownPortalSpec` - Geometry, overlay, signal, header, and item configuration.
///
/// # Returns
///
/// - `(NodeId, NodeId, NodeId, Scope)` - Tuple `(portal_node, card_node, scroll_node, lifecycle_scope)`.
fn docs_mount_dropdown_portal_shell(
    ctx: &mut Context,
    spec: DocsDropdownPortalSpec,
) -> (NodeId, NodeId, NodeId, Scope) {
    let DocsDropdownPortalSpec {
        overlay_name,
        a11y_label,
        open_sig,
        hovered_idx,
        triggers,
        menu_width,
        desired_max_h,
        header_node,
        item_nodes,
        tokens,
    } = spec;
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let geometry: ThemeGeometry = init_tok.get_geometry();
    let card_s: SurfaceColors = init_tok.get_palette().surface(SurfaceRole::Card);
    let has_header: bool = header_node.is_some();
    let mut card: NodeId = NodeId::default();
    let mut scroll_list: NodeId = NodeId::default();
    let portal_style: Style = style! {
        Layout::Display(Display::None)
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(DOCS_DROPDOWN_Z_INDEX))
    };
    let card_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(SHELL_DESKTOP_HEADER_HEIGHT + 6.0), None, None, Some(8.0)))
        Width::Size(Length::Number(menu_width))
        Space::Padding(Edges::all(CONTROL_INSET))
        Space::Gap(Length::Number(CONTROL_INSET))
        Paint::Background(card_s.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
        Paint::Radius(Length::Number(geometry.get_radius_lg()))
        Paint::Shadow(geometry.get_shadow_lg())
        Layout::Overflow(Overflow::Hidden)
        Interact::StopEvent(Toggle::On)
    };
    let scroll_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(desired_max_h))
        Space::Padding(Edges::new(0.0, DOCS_SCROLLBAR_GUTTER_PX, 0.0, 0.0))
        Space::Gap(Length::Number(CONTROL_INSET))
        Layout::Overflow(Overflow::Scroll)
    };
    let portal: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: card
                style: card_style
                role: A11yRole::Menu
                a11y_label: a11y_label.to_string()
                if let Some(hdr) = header_node {
                    { hdr }
                }
                scroll {
                    node_ref: scroll_list
                    style: scroll_style
                    ..item_nodes
                }
            }
        }
    };
    ctx.on_click(portal, move |ui_event: &Event| {
        if ui_event.get_target() == portal {
            let _: bool = open_sig.set_if_changed(false);
        }
    });
    for key_target in [portal, card].into_iter() {
        ctx.on_key(key_target, move |interaction_event: &Event| {
            let is_esc: bool = matches!(
                interaction_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            );
            if is_esc && open_sig.get_untracked() {
                let _: bool = open_sig.set_if_changed(false);
            }
        });
    }
    let sc_pos: SceneHandle = ctx.get_scene().clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open_sig, overlay_name, DOCS_DROPDOWN_Z_INDEX);
        Effect::new(move || {
            let is_open: bool = open_sig.get();
            let box_size: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let (left, top, width, max_h): (f32, f32, f32, f32) = docs_dropdown_anchor_rect(
                &sc_pos,
                &triggers,
                box_size,
                safe,
                menu_width,
                desired_max_h,
            );
            if !is_open {
                let _: bool = hovered_idx.set_if_changed(None);
            }
            let header_offset: f32 = if has_header {
                UiThemeState::live_tokens_untracked(tokens)
                    .get_geometry()
                    .get_control_md()
                    + CONTROL_INSET
            } else {
                0.0
            };
            let inner_max_h: f32 = (max_h - CONTROL_INSET * 2.0 - header_offset).max(0.0);
            sc_pos.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                    if let Some(scroll_node) = tree.get_node_mut(scroll_list) {
                        let _: &mut LayoutStyle = scroll_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_max_height(Length::Number(inner_max_h));
                        tree.mark_dirty(scroll_list, dirty_all);
                    }
                    if let Some(card_node) = tree.get_node_mut(card) {
                        let _: &mut LayoutStyle = card_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_left(Some(left))
                            .set_top(Some(top))
                            .set_width(Length::Number(width))
                            .set_max_height(Length::Number(max_h));
                        tree.mark_dirty(card, dirty_all);
                    }
                    if !is_open {
                        tree.clear_subtree_hover(portal);
                    }
                    if let Some(portal_node) = tree.get_node_mut(portal) {
                        let computed_style: &mut Style = portal_node.get_mut_style();
                        let _: &mut LayoutStyle =
                            computed_style.get_mut_layout().set_display(if is_open {
                                Display::Flex
                            } else {
                                Display::None
                            });
                        let _: &mut PaintStyle =
                            computed_style
                                .get_mut_paint()
                                .set_pointer_events(if is_open {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                });
                        tree.mark_dirty(portal, dirty_all);
                    }
                },
                (),
            );
        })
    });
    (portal, card, scroll_list, scope)
}

/// Repaints a dropdown card container's background, border, and shadow from live theme tokens.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Floating dropdown card container handle.
/// - `ThemeTokens` - Live resolved theme tokens.
fn docs_paint_dropdown_card(tree: &mut SceneTree, card: NodeId, tokens: ThemeTokens) {
    let cs: SurfaceColors = tokens.get_palette().surface(SurfaceRole::Card);
    let lg: ThemeGeometry = tokens.get_geometry();
    if let Some(card_node) = tree.get_node_mut(card) {
        let _: &mut PaintStyle = card_node
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(cs.get_bg()))
            .set_border(Border::new(lg.get_border_width(), cs.get_border()))
            .set_shadow(Some(lg.get_shadow_lg()));
        tree.mark_dirty(card, DIRTY_PAINT);
    }
}

/// Repaints a dropdown option row's background, text color, optional font weight, and optional checkmark canvas.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Option row container handle.
/// - `NodeId` - Option label text handle.
/// - `Option<NodeId>` - Optional trailing checkmark canvas handle to mark dirty.
/// - `SurfaceColors` - Resolved `OptionItem` interaction colors.
/// - `Option<FontWeight>` - Optional updated label font weight.
fn docs_paint_dropdown_row(
    tree: &mut SceneTree,
    row_id: NodeId,
    txt_id: NodeId,
    chk_id: Option<NodeId>,
    surface: SurfaceColors,
    weight: Option<FontWeight>,
) {
    if let Some(row_node) = tree.get_node_mut(row_id) {
        let _: &mut PaintStyle = row_node
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(surface.get_bg()));
        tree.mark_dirty(row_id, DIRTY_PAINT);
    }
    if let Some(txt_node) = tree.get_node_mut(txt_id) {
        let txt_style: &mut TextStyle = txt_node.get_mut_style().get_mut_text();
        let _: &mut TextStyle = txt_style.set_color(surface.get_fg());
        if let Some(font_weight) = weight {
            let _: &mut TextStyle = txt_style.set_weight(font_weight);
        }
        tree.mark_dirty(txt_id, DIRTY_PAINT);
    }
    if let Some(check_node) = chk_id {
        tree.mark_dirty(check_node, DIRTY_PAINT);
    }
}

/// Mounts the viewport-clamped floating Locale Dropdown portal anchored beneath the topbar Globe icon button.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `ThemeTokens` - Base design tokens.
/// - `Vec<NodeId>` - Desktop and Mobile Globe trigger node handles.
///
/// # Returns
///
/// - `NodeId` - Mounted floating locale dropdown portal handle.
fn mount_docs_locale_dropdown_portal(
    state: &DocsViewerState,
    tokens: ThemeTokens,
    triggers: Vec<NodeId>,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let open_sig: Signal<bool> = state.get_locale_menu_open();
    let last_href_sig: Signal<String> = state.get_last_locale_href();
    let active_route_sig: Signal<String> = state.get_active_route();
    let active_toc_sig: Signal<String> = state.get_active_toc_slug();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let active_prefix: String = state.get_site().get_locale_prefix().clone();
    let locales: Vec<DocLocaleConfig> = state.get_site().get_locales().clone();
    let hovered_idx: Signal<Option<usize>> = Signal::new(None);
    let mut item_rows: Vec<(NodeId, NodeId, NodeId, bool)> = Vec::with_capacity(locales.len());
    let mut item_nodes: Vec<NodeId> = Vec::with_capacity(locales.len());
    for (idx, loc) in locales.iter().enumerate() {
        let is_cur: bool = loc.get_prefix().as_str() == active_prefix.as_str();
        let display_lbl: String = if !loc.get_label().trim().is_empty() {
            loc.get_label().trim().to_string()
        } else {
            loc.get_dir().to_ascii_uppercase()
        };
        let active_prefix_pick: String = active_prefix.clone();
        let target_prefix_pick: String = loc.get_prefix().clone();
        #[cfg(target_arch = "wasm32")]
        let site_for_pick: Rc<DocSite> = Rc::clone(state.get_site());
        let on_pick_locale = move |_: &Event| {
            let cur_route: String = active_route_sig.get_untracked();
            let cur_anchor: String = active_toc_sig.get_untracked();
            #[cfg(target_arch = "wasm32")]
            let base_dir: String = window()
                .and_then(|win: Window| win.location().pathname().ok())
                .map(|pn: String| resolve_site_root_for_site(&site_for_pick, pn.as_str()))
                .unwrap_or_else(|| asset_base_for_locale_prefix(active_prefix_pick.as_str()));
            #[cfg(not(target_arch = "wasm32"))]
            let base_dir: String = asset_base_for_locale_prefix(active_prefix_pick.as_str());
            let target_href: String = build_locale_switch_url(
                base_dir.as_str(),
                target_prefix_pick.as_str(),
                cur_route.as_str(),
                (!cur_anchor.is_empty()).then_some(cur_anchor.as_str()),
            );
            let _: bool = last_href_sig.set_if_changed(target_href.clone());
            let _: bool = open_sig.set_if_changed(false);
            #[cfg(target_arch = "wasm32")]
            if !is_cur {
                open_browser_url(&target_href, false);
            }
        };
        let paint_check = move |bounds: Rect, display_list: &mut DisplayList| {
            if is_cur {
                let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
                let fg: Color = lp.surface(SurfaceRole::Primary).get_fg();
                EuvIcon::draw(EuvIconName::Check, bounds, display_list, fg);
            }
        };
        let (row_id, _, txt_id, chk_id): (NodeId, Option<NodeId>, NodeId, NodeId) =
            docs_mount_dropdown_item_row(
                display_lbl,
                is_cur,
                None,
                init_tok,
                on_pick_locale,
                paint_check,
            );
        docs_bind_hover_index(&mut ctx, row_id, idx, hovered_idx);
        item_rows.push((row_id, txt_id, chk_id, is_cur));
        item_nodes.push(row_id);
    }
    let est_h: f32 =
        (locales.len() as f32) * (DOCS_DROPDOWN_ITEM_HEIGHT + CONTROL_INSET) + CONTROL_INSET * 2.0;
    let (portal, card, locale_scroll, shell_scope): (NodeId, NodeId, NodeId, Scope) =
        docs_mount_dropdown_portal_shell(
            &mut ctx,
            DocsDropdownPortalSpec {
                overlay_name: DOCS_LOCALE_OVERLAY_NAME,
                a11y_label: BTN_LOCALE_A11Y,
                open_sig,
                hovered_idx,
                triggers,
                menu_width: DOCS_LOCALE_MENU_WIDTH,
                desired_max_h: est_h.min(DOCS_DROPDOWN_MAX_HEIGHT),
                header_node: None,
                item_nodes,
                tokens,
            },
        );
    let sc_paint: SceneHandle = ctx.get_scene().clone();
    let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(item_rows.len() * 3 + 3);
    owned_nodes.extend([portal, card, locale_scroll]);
    for &(rid, tid, cid, _) in item_rows.iter() {
        owned_nodes.extend([rid, tid, cid]);
    }
    let (paint_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let hov: Option<usize> = hovered_idx.get();
            let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            sc_paint.with_write(
                |tree: &mut SceneTree| {
                    docs_paint_dropdown_card(tree, card, tok);
                    for (idx, &(rid, tid, cid, is_cur)) in item_rows.iter().enumerate() {
                        let opt_surface: SurfaceColors = lp.interaction_colors(
                            InteractionRole::OptionItem,
                            is_cur,
                            hov == Some(idx),
                            false,
                        );
                        docs_paint_dropdown_row(tree, rid, tid, Some(cid), opt_surface, None);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(portal, shell_scope);
            tree.attach_scope(portal, paint_scope);
        },
        (),
    );
    portal
}

/// Mounts the viewport-clamped scrollable floating 17-Scheme Theme Color Dropdown portal anchored beneath the topbar Palette icon button.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `ThemeTokens` - Base design tokens.
/// - `Vec<NodeId>` - Desktop and Mobile Palette trigger node handles.
///
/// # Returns
///
/// - `NodeId` - Mounted floating 17-scheme dropdown portal handle.
fn mount_docs_scheme_dropdown_portal(
    state: &DocsViewerState,
    tokens: ThemeTokens,
    triggers: Vec<NodeId>,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let open_sig: Signal<bool> = state.get_scheme_menu_open();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let pref_sig: Signal<ThemeModePreference> = state.get_theme().get_mode_preference();
    let sys_dark_sig: Signal<bool> = ctx.get_system_prefers_dark();
    let mode_prefs: [ThemeModePreference; 3] = ThemeModePreference::all();
    let init_pref_idx: usize = match pref_sig.get_untracked() {
        ThemeModePreference::System => 0,
        ThemeModePreference::Light => 1,
        ThemeModePreference::Dark => 2,
    };
    let mode_idx_sig: Signal<usize> = Signal::new(init_pref_idx);
    let mode_labels: Vec<String> = mode_prefs
        .into_iter()
        .map(|pref: ThemeModePreference| pref.display_label().to_string())
        .collect();
    let mode_picker: NodeId = EuvSegmented::new(mode_labels, mode_idx_sig, tokens).mount();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let all_schemes: [DesignScheme; 17] = DesignScheme::all();
    let init_scheme: DesignScheme = scheme_sig.get_untracked();
    let init_mode: ThemeMode = mode_sig.get_untracked();
    let hovered_idx: Signal<Option<usize>> = Signal::new(None);
    let mut item_handles: Vec<(DesignScheme, NodeId, NodeId, NodeId, NodeId)> =
        Vec::with_capacity(all_schemes.len());
    let mut item_nodes: Vec<NodeId> = Vec::with_capacity(all_schemes.len());
    for (idx, scheme) in all_schemes.into_iter().enumerate() {
        let init_swatch: Color = ThemeTokens::resolve(scheme, init_mode)
            .get_palette()
            .get_primary();
        let lbl_str: &'static str = docs_scheme_display_label(scheme);
        let on_pick_scheme = move |_: &Event| {
            let _: bool = scheme_sig.set_if_changed(scheme);
            let _: bool = open_sig.set_if_changed(false);
        };
        let paint_check = move |bounds: Rect, display_list: &mut DisplayList| {
            if scheme_sig.get_untracked() == scheme {
                let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
                let fg: Color = lp.surface(SurfaceRole::Primary).get_fg();
                EuvIcon::draw(EuvIconName::Check, bounds, display_list, fg);
            }
        };
        let (row_id, dot_opt, txt_id, chk_id): (NodeId, Option<NodeId>, NodeId, NodeId) =
            docs_mount_dropdown_item_row(
                lbl_str.to_string(),
                scheme == init_scheme,
                Some(init_swatch),
                init_tok,
                on_pick_scheme,
                paint_check,
            );
        docs_bind_hover_index(&mut ctx, row_id, idx, hovered_idx);
        item_handles.push((scheme, row_id, dot_opt.unwrap_or_default(), txt_id, chk_id));
        item_nodes.push(row_id);
    }
    let (portal, card, scroll_list, shell_scope): (NodeId, NodeId, NodeId, Scope) =
        docs_mount_dropdown_portal_shell(
            &mut ctx,
            DocsDropdownPortalSpec {
                overlay_name: DOCS_SCHEME_OVERLAY_NAME,
                a11y_label: BTN_SCHEME_A11Y,
                open_sig,
                hovered_idx,
                triggers,
                menu_width: DOCS_SCHEME_MENU_WIDTH,
                desired_max_h: DOCS_DROPDOWN_MAX_HEIGHT,
                header_node: Some(mode_picker),
                item_nodes,
                tokens,
            },
        );
    let sc_paint: SceneHandle = ctx.get_scene().clone();
    let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(item_handles.len() * 4 + 3);
    owned_nodes.extend([portal, card, scroll_list]);
    for &(_, rid, did, tid, cid) in item_handles.iter() {
        owned_nodes.extend([rid, did, tid, cid]);
    }
    let theme_for_mode_picker: UiThemeState = state.get_theme().clone();
    let (paint_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let idx: usize = mode_idx_sig.get();
            let chosen: ThemeModePreference = ThemeModePreference::all()
                .get(idx)
                .copied()
                .unwrap_or(ThemeModePreference::System);
            if pref_sig.get_untracked() != chosen {
                theme_for_mode_picker.set_mode_preference(chosen, sys_dark_sig.get_untracked());
            }
        });
        let _: Effect = Effect::new(move || {
            let cur_idx: usize = match pref_sig.get() {
                ThemeModePreference::System => 0,
                ThemeModePreference::Light => 1,
                ThemeModePreference::Dark => 2,
            };
            let _: bool = mode_idx_sig.set_if_changed(cur_idx);
        });
        let prev_paint_state: Cell<Option<(DesignScheme, ThemeMode, Option<usize>)>> =
            Cell::new(None);
        Effect::new(move || {
            let cur_scheme: DesignScheme = scheme_sig.get();
            let cur_mode: ThemeMode = mode_sig.get();
            let hov: Option<usize> = hovered_idx.get();
            let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            let lg: ThemeGeometry = tok.get_geometry();
            let ps: SurfaceColors = lp.surface(SurfaceRole::Primary);
            let prev: Option<(DesignScheme, ThemeMode, Option<usize>)> =
                prev_paint_state.replace(Some((cur_scheme, cur_mode, hov)));
            let hover_only_change: bool = prev.is_some_and(
                |(pscheme, pmode, phov): (DesignScheme, ThemeMode, Option<usize>)| {
                    pscheme == cur_scheme && pmode == cur_mode && phov != hov
                },
            );
            sc_paint.with_write(
                |tree: &mut SceneTree| {
                    if hover_only_change {
                        let prev_hov: Option<usize> = prev.and_then(
                            |(_, _, phov): (DesignScheme, ThemeMode, Option<usize>)| phov,
                        );
                        for idx_opt in [prev_hov, hov].into_iter() {
                            if let Some(idx) = idx_opt
                                && let Some(&(sc_item, rid, _, tid, _)) = item_handles.get(idx)
                            {
                                let opt_surface: SurfaceColors = lp.interaction_colors(
                                    InteractionRole::OptionItem,
                                    sc_item == cur_scheme,
                                    hov == Some(idx),
                                    false,
                                );
                                docs_paint_dropdown_row(tree, rid, tid, None, opt_surface, None);
                            }
                        }
                        return;
                    }
                    docs_paint_dropdown_card(tree, card, tok);
                    for (idx, &(sc_item, rid, did, tid, cid)) in item_handles.iter().enumerate() {
                        let is_sel: bool = sc_item == cur_scheme;
                        let opt_surface: SurfaceColors = lp.interaction_colors(
                            InteractionRole::OptionItem,
                            is_sel,
                            hov == Some(idx),
                            false,
                        );
                        let sw_col: Color = ThemeTokens::resolve(sc_item, cur_mode)
                            .get_palette()
                            .get_primary();
                        let sw_border: Color = if is_sel {
                            ps.get_fg().with_alpha(160)
                        } else {
                            lp.get_border()
                        };
                        if let Some(dot_node) = tree.get_node_mut(did) {
                            let _: &mut PaintStyle = dot_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(sw_col))
                                .set_border(Border::new(lg.get_border_width(), sw_border));
                            tree.mark_dirty(did, DIRTY_PAINT);
                        }
                        let weight: FontWeight = if is_sel {
                            FontWeight::SemiBold
                        } else {
                            FontWeight::Normal
                        };
                        docs_paint_dropdown_row(
                            tree,
                            rid,
                            tid,
                            Some(cid),
                            opt_surface,
                            Some(weight),
                        );
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(portal, shell_scope);
            tree.attach_scope(portal, paint_scope);
        },
        (),
    );
    portal
}

/// Resolves the live reactive `Style` for a square docs topbar icon button with hover-invariant border and icon contrast.
///
/// # Arguments
///
/// - `ThemeTokens` - Fallback base theme tokens.
/// - `Signal<bool>` - Reactive pointer hover state signal.
/// - `Signal<bool>` - Reactive pointer press state signal.
/// - `bool` - Whether hover mutates the resting button background fill.
///
/// # Returns
///
/// - `Style` - Resolved button style with resting background recess and hover/press surface tint.
fn resolve_docs_topbar_icon_btn_style(
    tokens: ThemeTokens,
    hov_sig: Signal<bool>,
    press_sig: Signal<bool>,
    allow_hover_bg: bool,
) -> Style {
    let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
    let live_p: ThemePalette = live_tok.get_palette();
    let live_g: ThemeGeometry = live_tok.get_geometry();
    let is_hov: bool = allow_hover_bg && hov_sig.get();
    let is_press: bool = press_sig.get();
    let surface: SurfaceColors =
        live_p.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, is_press);
    style! {
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
        Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
        Flex::Shrink(FlexFactor::None)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(surface.get_bg())
        Paint::Border(Border::new(live_g.get_border_width(), surface.get_border()))
        Paint::Radius(Length::Number(live_g.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
    }
}

/// Rebinds command result click handlers after reactive list rebuilds.
///
/// # Arguments
///
/// - `&Context` - Viewer context used to register click handlers.
/// - `NodeId` - Mounted command list root.
/// - `&[String]` - Full command item labels in activation order.
/// - `&str` - Active command query.
/// - `Signal<Option<usize>>` - Highlighted command index signal.
/// - `Signal<Option<usize>>` - Pending activation request signal.
///
/// # Returns
///
/// - `()` - Returns after all visible result rows have activation handlers.
fn bind_docs_command_result_clicks(
    ctx: &Context,
    list: NodeId,
    items: &[String],
    query: &str,
    selected: Signal<Option<usize>>,
    activate: Signal<Option<usize>>,
) {
    let indices: Vec<usize> = docs_command_result_indices(items, query);
    if indices.is_empty() {
        return;
    }
    let rows: Vec<NodeId> = ctx.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = tree.children_vec(list);
            let mut scroll: Option<NodeId> = None;
            while let Some(node_id) = stack.pop() {
                if tree
                    .get_node(node_id)
                    .is_some_and(|node: &SceneNode| matches!(node.get_kind(), NodeKind::ScrollView))
                {
                    scroll = Some(node_id);
                    break;
                }
                stack.extend(tree.children_vec(node_id));
            }
            scroll
                .map(|scroll_id: NodeId| {
                    tree.children_vec(scroll_id)
                        .into_iter()
                        .filter(|child_id: &NodeId| {
                            tree.get_node(*child_id).is_some_and(|node: &SceneNode| {
                                !matches!(node.get_kind(), NodeKind::Text(_))
                            })
                        })
                        .collect::<Vec<NodeId>>()
                })
                .unwrap_or_default()
        },
        Vec::new(),
    );
    let mut bound_rows: Vec<NodeId> = Vec::with_capacity(rows.len());
    for (row_position, row_id) in rows.into_iter().enumerate() {
        let index: usize = match indices.get(row_position).copied() {
            Some(value) => value,
            None => break,
        };
        let mut click_ctx: Context = ctx.clone();
        click_ctx.on_click(row_id, move |_: &Event| {
            let _: bool = selected.set_if_changed(Some(index));
            let _: bool = activate.set_if_changed(Some(index));
        });
        bound_rows.push(row_id);
    }
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            for row_id in bound_rows.iter().copied() {
                if let Some(node) = tree.get_node_mut(row_id) {
                    node.get_mut_interaction().set_focusable(false);
                }
            }
        },
        (),
    );
}

/// Handles `Cmd/Ctrl+K`, optional `/` open shortcut, and keyboard navigation (`ArrowDown`/`ArrowUp`/`Tab`/`Shift+Tab`/`Home`/`End`/`Enter`/`Escape`) for the Quick Search command palette.
///
/// # Arguments
///
/// - `&Event` - Incoming keyboard event.
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `Signal<Option<usize>>` - Highlighted command result index signal.
/// - `Signal<Option<usize>>` - Activated command result index signal.
/// - `&Rc<RefCell<Vec<String>>>` - Shared mounted command palette entry label table.
/// - `bool` - Whether unmodified `/` may open Quick Search when closed (`true` on viewer root, `false` on the search input itself).
fn handle_docs_command_palette_key(
    ui_event: &Event,
    state: &DocsViewerState,
    cmd_sel: Signal<Option<usize>>,
    cmd_activate: Signal<Option<usize>>,
    cmd_items: &Rc<RefCell<Vec<String>>>,
    allow_slash_open: bool,
) {
    let EventKind::KeyDown(key, mods) = ui_event.get_kind() else {
        return;
    };
    let cmd_open: Signal<bool> = state.get_cmd_open();
    let cmd_query: Signal<String> = state.get_search_query();
    let locale_open: Signal<bool> = state.get_locale_menu_open();
    let scheme_open: Signal<bool> = state.get_scheme_menu_open();
    if let KeyCode::Character(ch) = key
        && (mods.get_meta() || mods.get_ctrl())
        && (*ch == 'k' || *ch == 'K')
    {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_query.set_if_changed(String::new());
        let _: bool = cmd_sel.set_if_changed(None);
        let _: bool = cmd_open.set_if_changed(true);
        return;
    }
    if allow_slash_open
        && !cmd_open.get_untracked()
        && matches!(key, KeyCode::Character('/'))
        && !mods.get_meta()
        && !mods.get_ctrl()
        && !mods.get_alt()
    {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_query.set_if_changed(String::new());
        let _: bool = cmd_sel.set_if_changed(None);
        let _: bool = cmd_open.set_if_changed(true);
        return;
    }
    if !cmd_open.get_untracked() {
        return;
    }
    match key {
        KeyCode::Escape | KeyCode::Back => {
            let _: bool = cmd_query.set_if_changed(String::new());
            let _: bool = cmd_sel.set_if_changed(None);
            let _: bool = cmd_open.set_if_changed(false);
        }
        KeyCode::ArrowDown | KeyCode::ArrowUp | KeyCode::Tab | KeyCode::Home | KeyCode::End => {
            let nav_key: KeyCode = if matches!(key, KeyCode::Tab) && mods.get_shift() {
                KeyCode::ArrowUp
            } else {
                *key
            };
            let query: String = cmd_query.get_untracked();
            let next_sel: Option<usize> =
                cmd_items
                    .try_borrow()
                    .ok()
                    .and_then(|items_ref: Ref<'_, Vec<String>>| {
                        let indices: Vec<usize> =
                            docs_command_result_indices(items_ref.as_slice(), &query);
                        docs_command_next_selection(
                            indices.as_slice(),
                            cmd_sel.get_untracked(),
                            nav_key,
                        )
                    });
            if next_sel.is_some() {
                let _: bool = cmd_sel.set_if_changed(next_sel);
            }
        }
        KeyCode::Enter => {
            let query: String = cmd_query.get_untracked();
            let target: Option<usize> =
                cmd_items
                    .try_borrow()
                    .ok()
                    .and_then(|items_ref: Ref<'_, Vec<String>>| {
                        let indices: Vec<usize> =
                            docs_command_result_indices(items_ref.as_slice(), &query);
                        docs_command_resolve_enter(indices.as_slice(), cmd_sel.get_untracked())
                    });
            if let Some(index) = target {
                let _: bool = cmd_sel.set_if_changed(Some(index));
                let _: bool = cmd_activate.set_if_changed(Some(index));
            }
        }
        _ => {}
    }
}

/// Mounts the full showcase-parity reactive documentation shell (`EuvAppShell`, `EuvRouter` `PageRetention::Freeze`, pure recursive filesystem catalog tree sidebar, topbar live Search + Locale Globe dropdown + 17-Scheme Palette dropdown + Light/Dark toggle, sticky right tree TOC, and mobile 2-item `EuvBottomNav`).
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared reactive documentation viewer state.
///
/// # Returns
///
/// - `NodeId` - Mounted documentation application root handle.
pub(crate) fn mount_docs_viewer_with_state(state: &DocsViewerState) -> NodeId {
    let mut rctx: Context = Context::current();
    let (prefs_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let (_, fx): (UiPersistedPrefs, Effect) = state
            .get_theme()
            .enable_persistence(&rctx, DOCS_THEME_PREFS_STORAGE_KEY);
        fx
    });
    UiThemeState::provide(state.get_theme().clone());
    ensure_docs_routes_registered(state);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let active_route: Signal<String> = state.get_active_route();
    let cmd_open: Signal<bool> = state.get_cmd_open();
    let cmd_query: Signal<String> = state.get_search_query();
    let locale_open: Signal<bool> = state.get_locale_menu_open();
    let scheme_open: Signal<bool> = state.get_scheme_menu_open();
    let cmd_sel: Signal<Option<usize>> = Signal::new(None);
    let cmd_activate: Signal<Option<usize>> = Signal::new(None);
    let cmd_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    let cmd_host: NodeId = view! {
        column {
            style: cmd_host_style
        }
    };
    let cmd_routes_slot: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let cmd_items_slot: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let cmd_action_indices: Rc<Cell<(usize, usize)>> = Rc::new(Cell::new((usize::MAX, usize::MAX)));
    let cmd_mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cmd_input_id: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let cmd_modal_cell: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let cmd_modal_blur: Rc<Cell<Option<NodeId>>> = Rc::clone(&cmd_modal_cell);
    let cmd_routes_pick: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_routes_slot);
    let cmd_items_mount: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_slot);
    let cmd_items_click: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_slot);
    let cmd_items_input_key: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_slot);
    let cmd_items_key: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_slot);
    let cmd_actions_pick: Rc<Cell<(usize, usize)>> = Rc::clone(&cmd_action_indices);
    let cmd_state: DocsViewerState = state.clone();
    let cmd_state_mount: DocsViewerState = state.clone();
    let cmd_state_input_key: DocsViewerState = state.clone();
    let cmd_state_root_key: DocsViewerState = state.clone();
    let cmd_ctx: Context = rctx.clone();
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(cmd_host, prefs_scope);
        },
        (),
    );
    let (cmd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let is_open: bool = cmd_open.get();
            if !is_open {
                let inp_opt: Option<NodeId> = cmd_input_id.get();
                let modal_opt: Option<NodeId> = cmd_modal_blur.get();
                if inp_opt.is_some() || modal_opt.is_some() {
                    let blur_callbacks: Vec<(EventHandler, Event)> =
                        cmd_ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                let should_blur: bool =
                                    tree.get_focus().focused_node().is_some_and(|fid: NodeId| {
                                        if Some(fid) == inp_opt {
                                            return true;
                                        }
                                        let Some(mid) = modal_opt else {
                                            return false;
                                        };
                                        let mut walk: Option<NodeId> = Some(fid);
                                        while let Some(nid) = walk {
                                            if nid == mid {
                                                return true;
                                            }
                                            walk =
                                                tree.get_node(nid).and_then(SceneNode::parent_id);
                                        }
                                        false
                                    });
                                if should_blur {
                                    tree.update_focus(None)
                                } else {
                                    Vec::new()
                                }
                            },
                            Vec::new(),
                        );
                    for (handler, event) in blur_callbacks {
                        if let Ok(mut callback) = handler.try_borrow_mut() {
                            callback(&event);
                        }
                    }
                }
                return;
            }
            if !cmd_mounted.replace(true) {
                let all_pages: &[DocPage] = cmd_state_mount.get_site().get_pages().as_slice();
                let (items, routes, toggle_idx, scheme_idx): (
                    Vec<String>,
                    Vec<String>,
                    usize,
                    usize,
                ) = build_docs_command_entries(all_pages);
                if let Ok(mut guard) = cmd_routes_slot.try_borrow_mut() {
                    *guard = routes;
                }
                if let Ok(mut guard) = cmd_items_mount.try_borrow_mut() {
                    *guard = items.clone();
                }
                cmd_action_indices.set((toggle_idx, scheme_idx));
                let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
                let cmd_list: NodeId = Context::with(cmd_ctx.clone(), || {
                    view! {
                        EuvCommand {
                            items: items
                            selected: cmd_sel
                            tokens: live_tok
                            query: cmd_query
                            placeholder: CMD_PLACEHOLDER
                            frameless: true
                        }
                    }
                });
                let found_input: Option<NodeId> = cmd_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_child(cmd_host, cmd_list);
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(cmd_host, dirty_l | DIRTY_PAINT);
                        let mut stack: Vec<NodeId> = tree.children_vec(cmd_list);
                        while let Some(node_id) = stack.pop() {
                            if tree.get_node(node_id).is_some_and(|node: &SceneNode| {
                                matches!(node.get_kind(), NodeKind::Input(_))
                            }) {
                                return Some(node_id);
                            }
                            stack.extend(tree.children_vec(node_id));
                        }
                        None
                    },
                    None,
                );
                let click_ctx: Context = cmd_ctx.clone();
                let click_items_ref: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_click);
                let (click_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let open: bool = cmd_open.get();
                        let query: String = cmd_query.get();
                        let _: Option<usize> = cmd_sel.get();
                        if !open {
                            return;
                        }
                        if let Ok(items_ref) = click_items_ref.try_borrow() {
                            bind_docs_command_result_clicks(
                                &click_ctx,
                                cmd_list,
                                items_ref.as_slice(),
                                &query,
                                cmd_sel,
                                cmd_activate,
                            );
                        }
                    })
                });
                cmd_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(cmd_list, click_scope);
                    },
                    (),
                );
                cmd_input_id.set(found_input);
                if let Some(inp_id) = found_input {
                    let mut input_key_ctx: Context = cmd_ctx.clone();
                    let input_items_ref: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_input_key);
                    let input_state_ref: DocsViewerState = cmd_state_input_key.clone();
                    input_key_ctx.on_key(inp_id, move |ui_event: &Event| {
                        handle_docs_command_palette_key(
                            ui_event,
                            &input_state_ref,
                            cmd_sel,
                            cmd_activate,
                            &input_items_ref,
                            false,
                        );
                    });
                }
            }
            if let Some(inp_id) = cmd_input_id.get() {
                let focus_callbacks: Vec<(EventHandler, Event)> = cmd_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| tree.update_focus(Some(inp_id)),
                    Vec::new(),
                );
                for (handler, event) in focus_callbacks {
                    if let Ok(mut callback) = handler.try_borrow_mut() {
                        callback(&event);
                    }
                }
            }
        });
        Effect::new(move || {
            if let Some(idx) = cmd_activate.get() {
                let (toggle_idx, scheme_idx): (usize, usize) = cmd_actions_pick.get();
                let route_opt: Option<String> = cmd_routes_pick
                    .try_borrow()
                    .ok()
                    .and_then(|routes: Ref<'_, Vec<String>>| routes.get(idx).cloned());
                if let Some(target) = route_opt {
                    let _: bool = active_route.set_if_changed(target);
                } else if idx == toggle_idx {
                    cmd_state.toggle_theme_mode();
                } else if idx == scheme_idx {
                    cmd_state.next_scheme();
                }
                let _: bool = cmd_activate.set_if_changed(None);
                let _: bool = cmd_sel.set_if_changed(None);
                let _: bool = cmd_open.set_if_changed(false);
            }
        })
    });
    let cmd_items_dialog_key: Rc<RefCell<Vec<String>>> = Rc::clone(&cmd_items_slot);
    let cmd_state_dialog_key: DocsViewerState = state.clone();
    let cmd_modal: NodeId = view! {
        EuvModal {
            open: cmd_open
            title: CMD_MODAL_TITLE.to_string()
            body: cmd_host
            tokens: tokens
        }
    };
    cmd_modal_cell.set(Some(cmd_modal));
    let cmd_dialog_id: Option<NodeId> = rctx.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_vec(cmd_modal)
                .into_iter()
                .find(|cid: &NodeId| {
                    tree.get_node(*cid).is_some_and(|node: &SceneNode| {
                        node.a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Dialog)
                    })
                })
        },
        None,
    );
    if let Some(dialog_id) = cmd_dialog_id {
        let mut dialog_key_ctx: Context = rctx.clone();
        dialog_key_ctx.on_key(dialog_id, move |ui_event: &Event| {
            handle_docs_command_palette_key(
                ui_event,
                &cmd_state_dialog_key,
                cmd_sel,
                cmd_activate,
                &cmd_items_dialog_key,
                false,
            );
        });
    }
    let theme_memo: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let prev_modal_tok: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(tokens));
    let modal_theme_ctx: Context = rctx.clone();
    let (modal_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_tok: ThemeTokens = theme_memo.get();
            let old_tok: ThemeTokens = prev_modal_tok.replace(next_tok);
            if old_tok == next_tok {
                return;
            }
            modal_theme_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::remap_subtree_in_place(tree, cmd_modal, old_tok, next_tok);
                },
                (),
            );
        })
    });
    let modal_viewport: Signal<Size> = rctx.get_viewport_size();
    let modal_safe: Signal<SafeAreaInsets> = rctx.get_safe_area();
    let modal_layout_ctx: Context = rctx.clone();
    let (modal_layout_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let viewport: Size = modal_viewport.get();
            let safe: SafeAreaInsets = modal_safe.get();
            let _: bool = cmd_open.get();
            modal_layout_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    apply_docs_search_modal_metrics(tree, cmd_modal, viewport, safe);
                },
                (),
            );
        })
    });
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(cmd_modal, cmd_scope);
            tree.attach_scope(cmd_modal, modal_theme_scope);
            tree.attach_scope(cmd_modal, modal_layout_scope);
        },
        (),
    );
    let router: EuvRouter = state.get_router().clone();
    let cur_route: String = active_route.get_untracked();
    if router.get_current_path().get_untracked() != cur_route {
        router.replace(&cur_route);
    }
    let breadcrumb_sig: Signal<String> = Signal::new(state.breadcrumb_for_route(&cur_route));
    let breadcrumb_trail_sig: Signal<Vec<(String, String)>> =
        Signal::new(state.breadcrumb_trail_for_route(&cur_route));
    let init_sidebar_visible: bool = state.has_scoped_sidebar(&cur_route);
    let sidebar_visible_sig: Signal<bool> = Signal::new(init_sidebar_visible);
    let vp_for_pad: Signal<Size> = rctx.get_viewport_size();
    let init_vp_w: f32 = vp_for_pad.get_untracked().get_width();
    let init_pad: f32 = docs_page_padding(init_vp_w);
    let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(init_pad));
    let swipe_routes: Vec<String> = state.swipe_routes_with_section_barriers();
    let state_sync: DocsViewerState = state.clone();
    let router_sync_in: EuvRouter = router.clone();
    let router_path_sig: Signal<String> = router.get_current_path();
    let prev_active_route: Rc<RefCell<String>> = Rc::new(RefCell::new(cur_route));
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let state_zero_guard: DocsViewerState = state.clone();
        let _: Effect = Effect::new(move || {
            let live_w: f32 = vp_for_pad.get().get_width();
            if live_w <= 0.0 {
                let _: bool = sidebar_visible_sig.set_if_changed(false);
            } else {
                let route: String = active_route.get_untracked();
                let visible: bool = state_zero_guard.has_scoped_sidebar(&route);
                let _: bool = sidebar_visible_sig.set_if_changed(visible);
            }
        });
        let _: Effect = Effect::new(move || {
            let target: String = active_route.get();
            let route_changed: bool = prev_active_route
                .try_borrow_mut()
                .ok()
                .map(|mut prev: RefMut<'_, String>| {
                    if *prev != target {
                        *prev = target.clone();
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            if route_changed {
                let _: bool = state_sync.get_pending_scroll_restore().set_if_changed(None);
                if let Ok(mut lock_guard) = state_sync.get_toc_click_lock().try_borrow_mut()
                    && lock_guard
                        .as_ref()
                        .is_some_and(|(lr, _, _): &(String, String, f32)| lr != &target)
                {
                    *lock_guard = None;
                }
            }
            let _: bool = breadcrumb_sig.set_if_changed(state_sync.breadcrumb_for_route(&target));
            let _: bool =
                breadcrumb_trail_sig.set_if_changed(state_sync.breadcrumb_trail_for_route(&target));
            let next_sidebar_visible: bool = state_sync.has_scoped_sidebar(&target)
                && vp_for_pad.get_untracked().get_width() > 0.0;
            let _: bool = sidebar_visible_sig.set_if_changed(next_sidebar_visible);
            if router_sync_in.get_current_path().get_untracked() != target {
                router_sync_in.push(&target);
            }
        });
        Effect::new(move || {
            let rp: String = router_path_sig.get();
            if active_route.get_untracked() != rp {
                let _: bool = active_route.set_if_changed(rp);
            }
        })
    });
    let state_fallback: DocsViewerState = state.clone();
    let outlet_node: NodeId = {
        let mut outlet_val: EuvRouterOutlet = router.outlet(move |matched: &EuvRouteMatch| {
            let tok: ThemeTokens =
                ReactiveRuntime::untracked(|| state_fallback.get_theme().get_tokens().get());
            let matched_path: String = matched.get_path().to_string();
            let inner_state: DocsViewerState = state_fallback.clone();
            mount_docs_route_boundary(
                matched.get_path(),
                state_fallback.get_active_route(),
                tok,
                move || {
                    let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tok);
                    if matched_path == DOCS_DIRECTORY_ROUTE {
                        return mount_docs_full_directory_page(&inner_state, live_tok);
                    }
                    match inner_state
                        .find_page_fast(&matched_path)
                        .or_else(|| inner_state.get_site().get_pages().first())
                    {
                        Some(point_val) => {
                            mount_doc_page_with_context(point_val, &inner_state, live_tok)
                        }
                        None => mount_docs_empty_page(live_tok),
                    }
                },
            )
        });
        let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(state.get_theme().clone()));
        let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad_sig));
        let _: &mut EuvRouterOutlet = outlet_val.set_route_order(swipe_routes.clone());
        outlet_val
    }
    .mount();
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(outlet_node, sync_scope);
        },
        (),
    );
    let sidebar_state: DocsViewerState = state.clone();
    let sidebar_node: NodeId = EuvErrorBoundary::new(DOCS_BOUNDARY_SIDEBAR.to_string(), tokens)
        .content(move || {
            let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
            mount_docs_catalog_tree(&sidebar_state, live_tok)
        })
        .mount();
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let has_multi_locales: bool = state.get_site().get_locales().len() > 1;
    let dir_pill_lbl: &'static str = state.directory_button_label();
    let search_pill_lbl: &'static str = state.search_button_label();
    let dir_desk_hov: Signal<bool> = Signal::new(false);
    let dir_desk_press: Signal<bool> = Signal::new(false);
    let dir_mob_hov: Signal<bool> = Signal::new(false);
    let dir_mob_press: Signal<bool> = Signal::new(false);
    let search_pill_hov: Signal<bool> = Signal::new(false);
    let search_pill_press: Signal<bool> = Signal::new(false);
    let locale_desk_hov: Signal<bool> = Signal::new(false);
    let locale_desk_press: Signal<bool> = Signal::new(false);
    let scheme_desk_hov: Signal<bool> = Signal::new(false);
    let scheme_desk_press: Signal<bool> = Signal::new(false);
    let mode_desk_hov: Signal<bool> = Signal::new(false);
    let mode_desk_press: Signal<bool> = Signal::new(false);
    let search_mob_hov: Signal<bool> = Signal::new(false);
    let search_mob_press: Signal<bool> = Signal::new(false);
    let locale_mob_hov: Signal<bool> = Signal::new(false);
    let locale_mob_press: Signal<bool> = Signal::new(false);
    let scheme_mob_hov: Signal<bool> = Signal::new(false);
    let scheme_mob_press: Signal<bool> = Signal::new(false);
    let mode_mob_hov: Signal<bool> = Signal::new(false);
    let mode_mob_press: Signal<bool> = Signal::new(false);
    let vp_for_mobile_actions: Signal<Size> = rctx.get_viewport_size();
    let locale_btn_style_desk = move || -> Style {
        resolve_docs_topbar_icon_btn_style(tokens, locale_desk_hov, locale_desk_press, false)
    };
    let scheme_btn_style_desk = move || -> Style {
        resolve_docs_topbar_icon_btn_style(tokens, scheme_desk_hov, scheme_desk_press, false)
    };
    let mode_btn_style_desk = move || -> Style {
        resolve_docs_topbar_icon_btn_style(tokens, mode_desk_hov, mode_desk_press, false)
    };
    let search_btn_style_mob = move || -> Style {
        let mut style: Style =
            resolve_docs_topbar_icon_btn_style(tokens, search_mob_hov, search_mob_press, true);
        let width: f32 = vp_for_mobile_actions.get().get_width();
        let visible: bool = width.is_finite() && width > 0.0;
        let compact: bool = width.is_finite() && width >= DOCS_COMPACT_SEARCH_BREAKPOINT;
        style
            .get_mut_layout()
            .set_display(if visible {
                Display::Flex
            } else {
                Display::None
            })
            .set_width(if compact {
                Length::Number(116.0)
            } else {
                Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT)
            })
            .set_padding(Edges::symmetric(0.0, if compact { SPACE_SM } else { 0.0 }))
            .set_row_gap(SPACE_XS)
            .set_column_gap(SPACE_XS);
        style
    };
    let search_mob_lbl_style = move || -> Style {
        let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let surface: SurfaceColors =
            live_p.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
        let compact: bool =
            vp_for_mobile_actions.get().get_width() >= DOCS_COMPACT_SEARCH_BREAKPOINT;
        style! {
            Layout::Display(if compact { Display::Flex } else { Display::None })
            Text::Size(Length::Number(DOCS_FONT_SM))
            Text::Color(surface.get_fg())
        }
    };
    let locale_btn_style_mob = move || -> Style {
        let mut style: Style =
            resolve_docs_topbar_icon_btn_style(tokens, locale_mob_hov, locale_mob_press, true);
        let visible: bool =
            vp_for_mobile_actions.get().get_width() >= DOCS_MOBILE_ACTION_FULL_WIDTH;
        style.get_mut_layout().set_display(if visible {
            Display::Flex
        } else {
            Display::None
        });
        style
    };
    let scheme_btn_style_mob = move || -> Style {
        let mut style: Style =
            resolve_docs_topbar_icon_btn_style(tokens, scheme_mob_hov, scheme_mob_press, true);
        let visible: bool =
            vp_for_mobile_actions.get().get_width() >= DOCS_MOBILE_ACTION_FULL_WIDTH;
        style.get_mut_layout().set_display(if visible {
            Display::Flex
        } else {
            Display::None
        });
        style
    };
    let mode_btn_style_mob = move || -> Style {
        let mut style: Style =
            resolve_docs_topbar_icon_btn_style(tokens, mode_mob_hov, mode_mob_press, true);
        let visible: bool =
            vp_for_mobile_actions.get().get_width() >= DOCS_MOBILE_ACTION_COMPACT_WIDTH;
        style.get_mut_layout().set_display(if visible {
            Display::Flex
        } else {
            Display::None
        });
        style
    };
    let catalog_for_dir_mob_style: Signal<bool> = state.get_catalog_drawer_open();
    let dir_btn_style_mob = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live_tok.get_palette();
        let live_geo: ThemeGeometry = live_tok.get_geometry();
        let is_active: bool =
            catalog_for_dir_mob_style.get() || active_route.get() == DOCS_DIRECTORY_ROUTE;
        let surface: SurfaceColors = live_palette.interaction_colors(
            InteractionRole::OutlineSurface,
            is_active,
            dir_mob_hov.get(),
            dir_mob_press.get(),
        );
        let visible: bool =
            vp_for_mobile_actions.get().get_width() >= DOCS_MOBILE_ACTION_FULL_WIDTH;
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
            Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Layout::Display(if visible { Display::Flex } else { Display::None })
            Paint::Background(surface.get_bg())
            Paint::Border(Border::new(live_geo.get_border_width(), surface.get_border()))
            Paint::Radius(Length::Number(live_geo.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let dir_pill_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live_tok.get_palette();
        let live_geo: ThemeGeometry = live_tok.get_geometry();
        let is_active: bool = active_route.get() == DOCS_DIRECTORY_ROUTE;
        let surface: SurfaceColors = live_palette.interaction_colors(
            InteractionRole::OutlineSurface,
            is_active,
            false,
            dir_desk_press.get(),
        );
        style! {
            Flex::Direction(FlexDirection::Row)
            Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(surface.get_bg())
            Paint::Border(Border::new(live_geo.get_border_width(), surface.get_border()))
            Paint::Radius(Length::Number(live_geo.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let dir_lbl_style = move || -> Style {
        let live_palette: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let is_active: bool = active_route.get() == DOCS_DIRECTORY_ROUTE;
        let surface: SurfaceColors = live_palette.interaction_colors(
            InteractionRole::OutlineSurface,
            is_active,
            false,
            false,
        );
        style! {
            Text::Size(Length::Number(DOCS_FONT_SM))
            Text::Weight(FontWeight::Medium)
            Text::Color(surface.get_fg())
        }
    };
    let vp_for_search_pill: Signal<Size> = rctx.get_viewport_size();
    let search_pill_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        let is_press: bool = search_pill_press.get();
        let pill_min_w: f32 = if vp_for_search_pill.get().get_width() < 1024.0 {
            108.0
        } else {
            144.0
        };
        let surface: SurfaceColors =
            live_p.interaction_colors(InteractionRole::OutlineSurface, false, false, is_press);
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Min(Length::Number(pill_min_w))
            Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(surface.get_bg())
            Paint::Border(Border::new(live_g.get_border_width(), surface.get_border()))
            Paint::Radius(Length::Number(live_g.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let search_lbl_style = move || -> Style {
        let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let surface: SurfaceColors =
            live_p.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
        style! {
            Text::Size(Length::Number(DOCS_FONT_SM))
            Text::Color(surface.get_fg())
        }
    };
    let kbd_badge_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        style! {
            Space::Padding(Edges::symmetric(1.0, 5.0))
            Paint::Background(live_p.get_muted())
            Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
            Paint::Radius(Length::Number(live_g.get_radius_sm()))
            Text::Size(Length::Number(11.0))
            Text::Color(live_p.get_muted_foreground())
        }
    };
    let paint_dir_desk = move |bounds: Rect, display_list: &mut DisplayList| {
        let live_palette: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let is_active: bool = active_route.get_untracked() == DOCS_DIRECTORY_ROUTE;
        let fg: Color = live_palette
            .interaction_colors(InteractionRole::OutlineSurface, is_active, false, false)
            .get_fg();
        draw_docs_directory_icon(bounds, display_list, fg);
    };
    let paint_dir_mob = move |bounds: Rect, display_list: &mut DisplayList| {
        let live_palette: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let is_active: bool = catalog_for_dir_mob_style.get_untracked()
            || active_route.get_untracked() == DOCS_DIRECTORY_ROUTE;
        let fg: Color = live_palette
            .interaction_colors(InteractionRole::OutlineSurface, is_active, false, false)
            .get_fg();
        draw_docs_directory_icon(bounds, display_list, fg);
    };
    let paint_search_desk = move |bounds: Rect, display_list: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let fg: Color = live_p
            .interaction_colors(InteractionRole::OutlineSurface, false, false, false)
            .get_fg();
        EuvIcon::draw(EuvIconName::Search, bounds, display_list, fg);
    };
    let paint_search_mob = move |bounds: Rect, draw_commands: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        EuvIcon::draw(
            EuvIconName::Search,
            bounds,
            draw_commands,
            live_p.get_foreground(),
        );
    };
    let paint_globe_desk = move |bounds: Rect, command_list: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_docs_globe_icon(bounds, command_list, live_p.get_foreground());
    };
    let paint_globe_mob = move |bounds: Rect, display_list_primary: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_docs_globe_icon(bounds, display_list_primary, live_p.get_foreground());
    };
    let paint_scheme_desk = move |bounds: Rect, display_list_secondary: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        EuvIcon::draw(
            EuvIconName::Palette,
            bounds,
            display_list_secondary,
            live_p.get_foreground(),
        );
    };
    let paint_scheme_mob = move |bounds: Rect, display_list_next: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        EuvIcon::draw(
            EuvIconName::Palette,
            bounds,
            display_list_next,
            live_p.get_foreground(),
        );
    };
    let paint_mode_desk = move |bounds: Rect, display_list_alt: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let icon: EuvIconName = match theme_mode_sig.get_untracked() {
            ThemeMode::Dark => EuvIconName::Sun,
            ThemeMode::Light => EuvIconName::Moon,
        };
        EuvIcon::draw(icon, bounds, display_list_alt, live_p.get_foreground());
    };
    let paint_mode_mob = move |bounds: Rect, display_list_inner: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        let icon: EuvIconName = match theme_mode_sig.get_untracked() {
            ThemeMode::Dark => EuvIconName::Sun,
            ThemeMode::Light => EuvIconName::Moon,
        };
        EuvIcon::draw(icon, bounds, display_list_inner, live_p.get_foreground());
    };
    let st_mode_desk: DocsViewerState = state.clone();
    let st_mode_mob: DocsViewerState = state.clone();
    let catalog_for_dir_desk: Signal<bool> = state.get_catalog_drawer_open();
    let catalog_for_dir_mob: Signal<bool> = state.get_catalog_drawer_open();
    let on_open_dir_desk = move |_: &Event| {
        let _: bool = catalog_for_dir_desk.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_open.set_if_changed(false);
        let _: bool = active_route.set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
        EuvFullscreenContext::request_shell_chrome_reveal();
    };
    let state_dir_mob: DocsViewerState = state.clone();
    let on_open_dir_mob = move |_: &Event| {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_open.set_if_changed(false);
        let cur_now: String = active_route.get_untracked();
        if state_dir_mob.has_scoped_sidebar(&cur_now) {
            let next_open: bool = !catalog_for_dir_mob.get_untracked();
            let _: bool = catalog_for_dir_mob.set_if_changed(next_open);
        } else {
            let _: bool = catalog_for_dir_mob.set_if_changed(false);
            let _: bool = active_route.set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
            EuvFullscreenContext::request_shell_chrome_reveal();
        }
    };
    let on_dir_desk_enter = move |_: &Event| {
        let _: bool = dir_desk_hov.set_if_changed(true);
    };
    let on_dir_desk_leave = move |_: &Event| {
        let _: bool = dir_desk_hov.set_if_changed(false);
        let _: bool = dir_desk_press.set_if_changed(false);
    };
    let on_dir_desk_down = move |_: &Event| {
        let _: bool = dir_desk_press.set_if_changed(true);
    };
    let on_dir_desk_up = move |_: &Event| {
        let _: bool = dir_desk_press.set_if_changed(false);
    };
    let on_dir_mob_enter = move |_: &Event| {
        let _: bool = dir_mob_hov.set_if_changed(true);
    };
    let on_dir_mob_leave = move |_: &Event| {
        let _: bool = dir_mob_hov.set_if_changed(false);
        let _: bool = dir_mob_press.set_if_changed(false);
    };
    let on_dir_mob_down = move |_: &Event| {
        let _: bool = dir_mob_press.set_if_changed(true);
    };
    let on_dir_mob_up = move |_: &Event| {
        let _: bool = dir_mob_press.set_if_changed(false);
    };
    let on_open_cmd_desk = move |_: &Event| {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_query.set_if_changed(String::new());
        let _: bool = cmd_sel.set_if_changed(None);
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_open_cmd_mob = move |_: &Event| {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_query.set_if_changed(String::new());
        let _: bool = cmd_sel.set_if_changed(None);
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_toggle_locale_desk = move |_: &Event| {
        let next: bool = !locale_open.get_untracked();
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(next);
    };
    let on_toggle_locale_mob = move |_: &Event| {
        let next: bool = !locale_open.get_untracked();
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(next);
    };
    let on_toggle_scheme_desk = move |_: &Event| {
        let next: bool = !scheme_open.get_untracked();
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(next);
    };
    let on_toggle_scheme_mob = move |_: &Event| {
        let next: bool = !scheme_open.get_untracked();
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(next);
    };
    let on_toggle_mode_desk = move |_: &Event| {
        st_mode_desk.toggle_theme_mode();
    };
    let on_toggle_mode_mob = move |_: &Event| {
        st_mode_mob.toggle_theme_mode();
    };
    let mut locale_btn_desk: NodeId = NodeId::default();
    let mut locale_btn_mob: NodeId = NodeId::default();
    let mut scheme_btn_desk: NodeId = NodeId::default();
    let mut scheme_btn_mob: NodeId = NodeId::default();
    let row_tertiary_style: Style = style! {
        Space::Gap(Length::Number(SPACE_XS))
        Flex::AlignItems(AlignItems::Center)
    };
    let row_quaternary_style: Style = style! {
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let canvas_secondary_style: Style = style! {
        Width::Size(Length::Number(DOCS_ICON_LG))
        Height::Size(Length::Number(DOCS_ICON_LG))
        Flex::Shrink(FlexFactor::None)
    };
    let canvas_tertiary_style: Style = style! {
        Width::Size(Length::Number(DOCS_TOPBAR_ICON_SIZE))
        Height::Size(Length::Number(DOCS_TOPBAR_ICON_SIZE))
    };
    let on_search_pill_enter = move |_: &Event| {
        let _: bool = search_pill_hov.set_if_changed(true);
    };
    let on_search_pill_leave = move |_: &Event| {
        let _: bool = search_pill_hov.set_if_changed(false);
        let _: bool = search_pill_press.set_if_changed(false);
    };
    let on_search_pill_down = move |_: &Event| {
        let _: bool = search_pill_press.set_if_changed(true);
    };
    let on_search_pill_up = move |_: &Event| {
        let _: bool = search_pill_press.set_if_changed(false);
    };
    let on_locale_desk_enter = move |_: &Event| {
        let _: bool = locale_desk_hov.set_if_changed(true);
    };
    let on_locale_desk_leave = move |_: &Event| {
        let _: bool = locale_desk_hov.set_if_changed(false);
        let _: bool = locale_desk_press.set_if_changed(false);
    };
    let on_locale_desk_down = move |_: &Event| {
        let _: bool = locale_desk_press.set_if_changed(true);
    };
    let on_locale_desk_up = move |_: &Event| {
        let _: bool = locale_desk_press.set_if_changed(false);
    };
    let on_scheme_desk_enter = move |_: &Event| {
        let _: bool = scheme_desk_hov.set_if_changed(true);
    };
    let on_scheme_desk_leave = move |_: &Event| {
        let _: bool = scheme_desk_hov.set_if_changed(false);
        let _: bool = scheme_desk_press.set_if_changed(false);
    };
    let on_scheme_desk_down = move |_: &Event| {
        let _: bool = scheme_desk_press.set_if_changed(true);
    };
    let on_scheme_desk_up = move |_: &Event| {
        let _: bool = scheme_desk_press.set_if_changed(false);
    };
    let on_mode_desk_enter = move |_: &Event| {
        let _: bool = mode_desk_hov.set_if_changed(true);
    };
    let on_mode_desk_leave = move |_: &Event| {
        let _: bool = mode_desk_hov.set_if_changed(false);
        let _: bool = mode_desk_press.set_if_changed(false);
    };
    let on_mode_desk_down = move |_: &Event| {
        let _: bool = mode_desk_press.set_if_changed(true);
    };
    let on_mode_desk_up = move |_: &Event| {
        let _: bool = mode_desk_press.set_if_changed(false);
    };
    let on_search_mob_enter = move |_: &Event| {
        let _: bool = search_mob_hov.set_if_changed(true);
    };
    let on_search_mob_leave = move |_: &Event| {
        let _: bool = search_mob_hov.set_if_changed(false);
        let _: bool = search_mob_press.set_if_changed(false);
    };
    let on_search_mob_down = move |_: &Event| {
        let _: bool = search_mob_press.set_if_changed(true);
    };
    let on_search_mob_up = move |_: &Event| {
        let _: bool = search_mob_press.set_if_changed(false);
    };
    let on_locale_mob_enter = move |_: &Event| {
        let _: bool = locale_mob_hov.set_if_changed(true);
    };
    let on_locale_mob_leave = move |_: &Event| {
        let _: bool = locale_mob_hov.set_if_changed(false);
        let _: bool = locale_mob_press.set_if_changed(false);
    };
    let on_locale_mob_down = move |_: &Event| {
        let _: bool = locale_mob_press.set_if_changed(true);
    };
    let on_locale_mob_up = move |_: &Event| {
        let _: bool = locale_mob_press.set_if_changed(false);
    };
    let on_scheme_mob_enter = move |_: &Event| {
        let _: bool = scheme_mob_hov.set_if_changed(true);
    };
    let on_scheme_mob_leave = move |_: &Event| {
        let _: bool = scheme_mob_hov.set_if_changed(false);
        let _: bool = scheme_mob_press.set_if_changed(false);
    };
    let on_scheme_mob_down = move |_: &Event| {
        let _: bool = scheme_mob_press.set_if_changed(true);
    };
    let on_scheme_mob_up = move |_: &Event| {
        let _: bool = scheme_mob_press.set_if_changed(false);
    };
    let on_mode_mob_enter = move |_: &Event| {
        let _: bool = mode_mob_hov.set_if_changed(true);
    };
    let on_mode_mob_leave = move |_: &Event| {
        let _: bool = mode_mob_hov.set_if_changed(false);
        let _: bool = mode_mob_press.set_if_changed(false);
    };
    let on_mode_mob_down = move |_: &Event| {
        let _: bool = mode_mob_press.set_if_changed(true);
    };
    let on_mode_mob_up = move |_: &Event| {
        let _: bool = mode_mob_press.set_if_changed(false);
    };
    let navbar_row_opt: Option<NodeId> = (!state.get_site().get_navbar().is_empty()).then(|| {
        let vp_for_nav: Signal<Size> = rctx.get_viewport_size();
        let mut nav_links: Vec<NodeId> = Vec::with_capacity(state.get_site().get_navbar().len());
        for nav_item in state.get_site().get_navbar().iter() {
            let label_str: String = nav_item.get_text().trim().to_string();
            let link_str: String = nav_item.get_link().trim().to_string();
            if label_str.is_empty() || link_str.is_empty() {
                continue;
            }
            let nav_hov: Signal<bool> = Signal::new(false);
            let on_nav_enter = move |_: &Event| {
                let _: bool = nav_hov.set_if_changed(true);
            };
            let on_nav_leave = move |_: &Event| {
                let _: bool = nav_hov.set_if_changed(false);
            };
            let nav_state: DocsViewerState = state.clone();
            let click_link: String = link_str.clone();
            let on_nav_click = move |_: &Event| {
                let _: bool = locale_open.set_if_changed(false);
                let _: bool = scheme_open.set_if_changed(false);
                navigate_doc_href_in_state(&click_link, &nav_state);
            };
            let link_for_active: String = link_str.clone();
            let nav_btn_style = move || -> Style {
                let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let is_active: bool = active_route.get() == link_for_active;
                let surface: SurfaceColors = live_p.interaction_colors(
                    InteractionRole::GhostSurface,
                    is_active,
                    nav_hov.get(),
                    false,
                );
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
                    Flex::Shrink(FlexFactor::None)
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Flex::AlignItems(AlignItems::Center)
                    Paint::Background(surface.get_bg())
                    Paint::Radius(Length::Number(live_g.get_radius_md()))
                    Interact::Cursor(CursorIcon::Pointer)
                }
            };
            let link_for_txt: String = link_str;
            let nav_txt_style = move || -> Style {
                let live_p: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
                let is_active: bool = active_route.get() == link_for_txt;
                let surface: SurfaceColors = live_p.interaction_colors(
                    InteractionRole::GhostSurface,
                    is_active,
                    nav_hov.get(),
                    false,
                );
                style! {
                    Text::Size(Length::Number(DOCS_FONT_SM))
                    Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Medium })
                    Text::Color(surface.get_fg())
                }
            };
            let a11y_lbl: String = label_str.clone();
            nav_links.push(view! {
                row {
                    bind_style: nav_btn_style
                    role: A11yRole::Link
                    a11y_label: a11y_lbl
                    focusable: true
                    on_pointer_enter: on_nav_enter
                    on_pointer_leave: on_nav_leave
                    on_click: on_nav_click
                    text {
                        bind_style: nav_txt_style
                        { label_str }
                    }
                }
            });
        }
        let nav_row_style = move || -> Style {
            let show_nav: bool = vp_for_nav.get().get_width() >= DOCS_NAVBAR_MIN_WIDTH;
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::Shrink(FlexFactor::None)
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Display(if show_nav { Display::Flex } else { Display::None })
            }
        };
        view! {
            row {
                bind_style: nav_row_style
                ..nav_links
            }
        }
    });
    let top_actions: NodeId = view! {
        row {
            style: row_tertiary_style
            if let Some(nav_row) = navbar_row_opt {
                { nav_row }
            }
            row {
                bind_style: dir_pill_style
                role: A11yRole::Button
                a11y_label: BTN_DIRECTORY_A11Y.to_string()
                on_pointer_enter: on_dir_desk_enter
                on_pointer_leave: on_dir_desk_leave
                on_pointer_down: on_dir_desk_down
                on_pointer_up: on_dir_desk_up
                on_click: on_open_dir_desk
                canvas {
                    style: canvas_secondary_style
                    painter: paint_dir_desk
                }
                text {
                    bind_style: dir_lbl_style
                    { dir_pill_lbl }
                }
            }
            row {
                bind_style: search_pill_style
                role: A11yRole::Button
                a11y_label: BTN_SEARCH_A11Y.to_string()
                on_pointer_enter: on_search_pill_enter
                on_pointer_leave: on_search_pill_leave
                on_pointer_down: on_search_pill_down
                on_pointer_up: on_search_pill_up
                on_click: on_open_cmd_desk
                row {
                    style: row_quaternary_style
                    canvas {
                        style: canvas_secondary_style
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_search_desk
                    }
                    text {
                        bind_style: search_lbl_style
                        { search_pill_lbl }
                    }
                }
                text {
                    bind_style: kbd_badge_style
                    { DOCS_SEARCH_SHORTCUT_HINT }
                }
            }
            if has_multi_locales {
                row {
                    node_ref: locale_btn_desk
                    bind_style: locale_btn_style_desk
                    role: A11yRole::Button
                    a11y_label: BTN_LOCALE_A11Y.to_string()
                    on_pointer_enter: on_locale_desk_enter
                    on_pointer_leave: on_locale_desk_leave
                    on_pointer_down: on_locale_desk_down
                    on_pointer_up: on_locale_desk_up
                    on_click: on_toggle_locale_desk
                    canvas {
                        style: canvas_tertiary_style
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_globe_desk
                    }
                }
            }
            row {
                node_ref: scheme_btn_desk
                bind_style: scheme_btn_style_desk
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_pointer_enter: on_scheme_desk_enter
                on_pointer_leave: on_scheme_desk_leave
                on_pointer_down: on_scheme_desk_down
                on_pointer_up: on_scheme_desk_up
                on_click: on_toggle_scheme_desk
                canvas {
                    style: canvas_tertiary_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_scheme_desk
                }
            }
            row {
                bind_style: mode_btn_style_desk
                role: A11yRole::Button
                a11y_label: BTN_MODE_A11Y.to_string()
                on_pointer_enter: on_mode_desk_enter
                on_pointer_leave: on_mode_desk_leave
                on_pointer_down: on_mode_desk_down
                on_pointer_up: on_mode_desk_up
                on_click: on_toggle_mode_desk
                canvas {
                    style: canvas_tertiary_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_mode_desk
                }
            }
        }
    };
    let row_secondary_style: Style = style! {
        Space::Gap(Length::Number(SPACE_XS))
        Flex::AlignItems(AlignItems::Center)
    };
    let canvas_style: Style = style! {
        Width::Size(Length::Number(DOCS_TOPBAR_ICON_SIZE))
        Height::Size(Length::Number(DOCS_TOPBAR_ICON_SIZE))
    };
    let mut dir_mob_canvas: NodeId = NodeId::default();
    let mobile_actions: NodeId = view! {
        row {
            style: row_secondary_style
            row {
                bind_style: dir_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_DIRECTORY_A11Y.to_string()
                on_pointer_enter: on_dir_mob_enter
                on_pointer_leave: on_dir_mob_leave
                on_pointer_down: on_dir_mob_down
                on_pointer_up: on_dir_mob_up
                on_click: on_open_dir_mob
                canvas {
                    node_ref: dir_mob_canvas
                    style: canvas_style
                    painter: paint_dir_mob
                }
            }
            row {
                bind_style: search_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_SEARCH_A11Y.to_string()
                on_pointer_enter: on_search_mob_enter
                on_pointer_leave: on_search_mob_leave
                on_pointer_down: on_search_mob_down
                on_pointer_up: on_search_mob_up
                on_click: on_open_cmd_mob
                canvas {
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_search_mob
                }
                text {
                    bind_style: search_mob_lbl_style
                    { search_pill_lbl }
                }
            }
            if has_multi_locales {
                row {
                    node_ref: locale_btn_mob
                    bind_style: locale_btn_style_mob
                    role: A11yRole::Button
                    a11y_label: BTN_LOCALE_A11Y.to_string()
                    on_pointer_enter: on_locale_mob_enter
                    on_pointer_leave: on_locale_mob_leave
                    on_pointer_down: on_locale_mob_down
                    on_pointer_up: on_locale_mob_up
                    on_click: on_toggle_locale_mob
                    canvas {
                        style: canvas_style
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_globe_mob
                    }
                }
            }
            row {
                node_ref: scheme_btn_mob
                bind_style: scheme_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_pointer_enter: on_scheme_mob_enter
                on_pointer_leave: on_scheme_mob_leave
                on_pointer_down: on_scheme_mob_down
                on_pointer_up: on_scheme_mob_up
                on_click: on_toggle_scheme_mob
                canvas {
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_scheme_mob
                }
            }
            row {
                bind_style: mode_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_MODE_A11Y.to_string()
                on_pointer_enter: on_mode_mob_enter
                on_pointer_leave: on_mode_mob_leave
                on_pointer_down: on_mode_mob_down
                on_pointer_up: on_mode_mob_up
                on_click: on_toggle_mode_mob
                canvas {
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_mode_mob
                }
            }
        }
    };
    let home_for_brand: String = state.home_route();
    let catalog_open: Signal<bool> = state.get_catalog_drawer_open();
    let vp_for_drawer: Signal<Size> = rctx.get_viewport_size();
    let host: PlatformKind = rctx.get_platform();
    let touch_host: bool = host.is_mobile_or_tablet()
        || matches!(
            host,
            PlatformKind::Web
                | PlatformKind::MiniApp
                | PlatformKind::QuickApp
                | PlatformKind::Wearable
        );
    let init_mobile_auto_hide: bool = touch_host
        && (host != PlatformKind::Web
            || vp_for_drawer.get_untracked().get_width() < DESKTOP_LAYOUT_BREAKPOINT);
    let auto_hide_chrome_sig: Signal<bool> = Signal::new(init_mobile_auto_hide);
    let dir_mob_scene: SceneHandle = rctx.get_scene().clone();
    let (bnav_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let _: String = active_route.get();
            let _: bool = catalog_open.set_if_changed(false);
        });
        let _: Effect = Effect::new(move || {
            let _: bool = catalog_open.get();
            let _: String = active_route.get();
            let _: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            dir_mob_scene.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(dir_mob_canvas, DIRTY_PAINT);
                },
                (),
            );
        });
        Effect::new(move || {
            let box_size: Size = vp_for_drawer.get();
            let is_desktop: bool = box_size.get_width() >= DESKTOP_LAYOUT_BREAKPOINT;
            let _: bool = auto_hide_chrome_sig.set_if_changed(
                touch_host
                    && (host != PlatformKind::Web
                        || box_size.get_width() < DESKTOP_LAYOUT_BREAKPOINT),
            );
            if is_desktop {
                let _: bool = catalog_open.set_if_changed(false);
            }
        })
    });
    let brand_scene: SceneHandle = rctx.get_scene().clone();
    let on_brand_home = move |_: &Event| {
        let _: bool = catalog_open.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = active_route.set_if_changed(home_for_brand.clone());
        EuvFullscreenContext::request_shell_chrome_reveal();
        brand_scene.with_write(
            |tree: &mut SceneTree| {
                reset_active_scroll_in_subtree(tree, outlet_node);
            },
            (),
        );
    };
    let crumb_scene: SceneHandle = rctx.get_scene().clone();
    let on_topbar_crumb_click = move |target_route: &str| {
        if target_route.is_empty() {
            return;
        }
        let _: bool = active_route.set_if_changed(target_route.to_string());
        EuvFullscreenContext::request_shell_chrome_reveal();
        crumb_scene.with_write(
            |tree: &mut SceneTree| {
                reset_active_scroll_in_subtree(tree, outlet_node);
            },
            (),
        );
        Context::notify_frame_needed();
    };
    let shell: EuvAppShell = EuvAppShell::new(
        state.get_site().get_title().clone(),
        sidebar_node,
        outlet_node,
        tokens,
    )
    .route(active_route)
    .sidebar_visible(sidebar_visible_sig)
    .drawer_open(catalog_open)
    .show_mobile_menu_button(false)
    .brand_logo(EuvBrandLogo::image())
    .auto_hide_chrome_on_scroll(init_mobile_auto_hide)
    .auto_hide_chrome_signal(auto_hide_chrome_sig)
    .on_brand_click(on_brand_home)
    .top_bar_actions(top_actions)
    .mobile_header_actions(mobile_actions)
    .breadcrumb(breadcrumb_sig)
    .breadcrumb_trail(breadcrumb_trail_sig)
    .on_breadcrumb_click(on_topbar_crumb_click)
    .swipe_routes(swipe_routes)
    .theme(state.get_theme().clone())
    .page_padding(page_pad_sig);
    state.get_outlet_root().set(outlet_node);
    let scroll_tick_sig: Signal<u64> = state.get_scroll_tick();
    let shell_node: NodeId = shell.mount();
    let hooked_page_scrolls: Rc<RefCell<Vec<NodeId>>> = Rc::clone(state.get_hooked_page_scrolls());
    let hook_scene: SceneHandle = rctx.get_scene().clone();
    let sync_state: DocsViewerState = state.clone();
    let sync_scene: SceneHandle = rctx.get_scene().clone();
    hook_outlet_page_scrolls(
        &hook_scene,
        outlet_node,
        &hooked_page_scrolls,
        scroll_tick_sig,
    );
    let pending_restore_watch: Signal<Option<(f32, Option<String>)>> =
        state.get_pending_scroll_restore();
    let (scroll_hook_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: String = active_route.get();
            let _: String = router_path_sig.get();
            let _: bool = catalog_open.get();
            let _: Option<(f32, Option<String>)> = pending_restore_watch.get();
            hook_outlet_page_scrolls(
                &hook_scene,
                outlet_node,
                &hooked_page_scrolls,
                scroll_tick_sig,
            );
            sync_state.get_pending_post_layout_sync().set(true);
            sync_docs_post_layout_positions(&sync_state, &sync_scene);
            Context::notify_frame_needed();
        })
    });
    let locale_portal_opt: Option<NodeId> = if has_multi_locales {
        Some(mount_docs_locale_dropdown_portal(
            state,
            tokens,
            vec![locale_btn_desk, locale_btn_mob],
        ))
    } else {
        None
    };
    let scheme_portal: NodeId =
        mount_docs_scheme_dropdown_portal(state, tokens, vec![scheme_btn_desk, scheme_btn_mob]);
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(shell_node, bnav_scope);
            tree.attach_scope(shell_node, scroll_hook_scope);
        },
        (),
    );
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    };
    let viewer_root: NodeId = view! {
        column {
            style: column_style
            { shell_node }
            { cmd_modal }
            if let Some(lp) = locale_portal_opt {
                { lp }
            }
            { scheme_portal }
        }
    };
    rctx.on_key(viewer_root, move |ui_event: &Event| {
        handle_docs_command_palette_key(
            ui_event,
            &cmd_state_root_key,
            cmd_sel,
            cmd_activate,
            &cmd_items_key,
            true,
        );
    });
    viewer_root
}

/// Mounts the cross-platform reactive showcase-parity documentation viewer for `site` using `euv-ui`.
///
/// # Arguments
///
/// - `&DocSite` - Parsed documentation site.
/// - `Signal<String>` - Active route path signal.
/// - `Signal<String>` - Search query input signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive documentation shell node.
pub(crate) fn mount_docs_viewer(
    site: &DocSite,
    active_route: Signal<String>,
    search_query: Signal<String>,
    tokens: ThemeTokens,
) -> NodeId {
    let state: DocsViewerState =
        DocsViewerState::new(site.clone(), active_route, search_query, tokens);
    mount_docs_viewer_with_state(&state)
}

/// Launches the documentation viewer app and steps one headless or native frame.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `bool` - When `true`, renders headlessly via `HeadlessPlatform`.
///
/// # Returns
///
/// - `Result<FrameStats, PlatformError>` - Frame render telemetry.
pub(crate) fn render_docs_smoke(
    site: &DocSite,
    headless: bool,
) -> Result<FrameStats, PlatformError> {
    DocsViewerState::render_app(site, headless, false)
}

/// Resolves the default `RenderConfig` for the documentation viewer (`Software` for deterministic headless captures; hardware-first direct GPU `Adaptive` with WebGL2/WebGPU fallback for live native & Web targets).
///
/// # Arguments
///
/// - `bool` - When `true`, returns the deterministic CPU software reference configuration.
///
/// # Returns
///
/// - `RenderConfig` - Selected documentation viewer rendering configuration.
#[must_use]
pub(crate) fn docs_default_render_config(headless: bool) -> RenderConfig {
    if headless {
        RenderConfig::software()
    } else {
        let mut config_spec: RenderConfig = RenderConfig::adaptive();
        config_spec.set_max_fps(0);
        config_spec
    }
}

/// Drains a queued post-layout synchronization pass on `state` immediately after a frame finishes laying out.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `&SceneHandle` - Laid-out scene graph handle.
pub(crate) fn drain_docs_post_layout_sync(state: &DocsViewerState, scene: &SceneHandle) {
    if state.get_pending_post_layout_sync().replace(false) {
        state.sync_post_layout_positions(scene);
    }
}

/// Launches the documentation viewer app in either single-frame or interactive event-loop mode.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `bool` - When `true`, renders headlessly via `HeadlessPlatform`.
/// - `bool` - When `true` and not headless, runs the interactive frame loop until window close.
///
/// # Returns
///
/// - `Result<FrameStats, PlatformError>` - Final rendered frame telemetry.
pub(crate) fn render_docs_app(
    site: &DocSite,
    headless: bool,
    interactive: bool,
) -> Result<FrameStats, PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(DOCS_WINDOW_TITLE.to_string())
        .set_size(DOCS_WINDOW_WIDTH, DOCS_WINDOW_HEIGHT)
        .set_render(DocsViewerState::default_render_config(headless))
        .set_icon(Some(EuvBrandLogo::image()));
    let mut app_cfg: AppConfig = AppConfig::default();
    let app_mode: AppMode = if headless {
        AppMode::Headless
    } else {
        AppMode::Windowed
    };
    let _: &mut AppConfig = app_cfg.set_window(window_cfg).set_mode(app_mode);
    let mut app: App = App::new(app_cfg)?;
    let initial_route: String = site
        .get_pages()
        .first()
        .map(|point_val: &DocPage| point_val.get_route().clone())
        .unwrap_or_else(|| "/".to_string());
    let active_route: Signal<String> = Signal::new(initial_route);
    let search_query: Signal<String> = Signal::new(String::new());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let state: DocsViewerState =
        DocsViewerState::new(site.clone(), active_route, search_query, tokens);
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    if interactive && !headless {
        let _: FrameStats = app.step_frame()?;
        drain_docs_post_layout_sync(&state, app.get_scene());
        let post_state: DocsViewerState = state.clone();
        app.run_frames_with_post_frame(None, move |scene: &SceneHandle| {
            drain_docs_post_layout_sync(&post_state, scene);
        })
    } else {
        let first_stats: FrameStats = app.step_frame()?;
        state.get_pending_post_layout_sync().set(false);
        state.sync_post_layout_positions(app.get_scene());
        let second_stats: FrameStats = app.step_frame()?;
        if second_stats.get_draw_commands() > 0 {
            Ok(second_stats)
        } else {
            Ok(first_stats)
        }
    }
}

/// Matches a normalized segment tail against `/directory` or any readable page route in `site`.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `&[String]` - Normalized path segments.
///
/// # Returns
///
/// - `Option<String>` - Matching canonical route when found.
fn match_docs_segment_tail(site: &DocSite, tail: &[String]) -> Option<String> {
    let cand: String = if tail.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", tail.join("/"))
    };
    if cand == DOCS_DIRECTORY_ROUTE {
        return Some(DOCS_DIRECTORY_ROUTE.to_string());
    }
    site.resolve_readable_route(&cand)
}

/// Checks whether a URL path segment identifies a built-in, active, or configured locale prefix for `site`.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `&str` - Candidate path segment.
///
/// # Returns
///
/// - `bool` - `true` when `seg` matches a known locale identifier.
fn is_docs_known_locale_segment(site: &DocSite, seg: &str) -> bool {
    let active_locale: &str = site.get_locale_prefix().trim_matches('/');
    let matches_builtin: bool = DOCS_KNOWN_LOCALE_SEGMENTS
        .iter()
        .any(|loc: &&str| loc.eq_ignore_ascii_case(seg));
    let matches_active: bool = !active_locale.is_empty() && active_locale.eq_ignore_ascii_case(seg);
    let matches_configured: bool = site.get_locales().iter().any(|loc: &DocLocaleConfig| {
        let dir_match: bool = loc.get_dir().eq_ignore_ascii_case(seg);
        let pref_match: bool = loc.get_prefix().trim_matches('/').eq_ignore_ascii_case(seg);
        dir_match || pref_match
    });
    [matches_builtin, matches_active, matches_configured]
        .into_iter()
        .any(|matched: bool| matched)
}

/// Resolves a candidate path or locale/subpath-prefixed path against `site` pages, decoding percent-encoded UTF-8 and normalizing duplicate slashes and `.html` suffixes.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `&str` - Raw path fragment or URL pathname candidate.
/// - `bool` - Whether arbitrary leading deployment subpath segments may be peeled when matching `raw_path`.
///
/// # Returns
///
/// - `Option<String>` - Matching canonical page route when found.
fn resolve_docs_candidate_path_mode(
    site: &DocSite,
    raw_path: &str,
    allow_subpath_prefix: bool,
) -> Option<String> {
    let decoded_raw: String = DocSite::decode_percent_utf8(raw_path);
    let without_query: &str = decoded_raw.split(['?', '#']).next().unwrap_or("").trim();
    let mut segments: Vec<&str> = without_query
        .split('/')
        .filter(|seg: &&str| !seg.is_empty())
        .collect();
    if segments
        .last()
        .is_some_and(|last: &&str| last.eq_ignore_ascii_case(DOCS_SUFFIX_INDEX_HTML))
    {
        let _: Option<&str> = segments.pop();
    }
    let normalized_segments: Vec<String> = segments
        .into_iter()
        .map(|seg: &str| {
            seg.strip_suffix(DOCS_SUFFIX_HTML)
                .unwrap_or(seg)
                .to_string()
        })
        .filter(|seg: &String| !seg.is_empty())
        .collect();
    if let Some(found) = match_docs_segment_tail(site, &normalized_segments) {
        return Some(found);
    }
    if allow_subpath_prefix {
        for idx in (0..normalized_segments.len()).rev() {
            if is_docs_known_locale_segment(site, normalized_segments[idx].as_str()) {
                let tail: &[String] = normalized_segments.get(idx + 1..).unwrap_or(&[]);
                if let Some(found) = match_docs_segment_tail(site, tail) {
                    return Some(found);
                }
            }
        }
        for split_idx in 1..normalized_segments.len() {
            if let Some(found) = match_docs_segment_tail(site, &normalized_segments[split_idx..]) {
                return Some(found);
            }
        }
    } else if let Some(first_seg) = normalized_segments.first()
        && is_docs_known_locale_segment(site, first_seg.as_str())
    {
        let rest: &[String] = normalized_segments.get(1..).unwrap_or(&[]);
        if let Some(found) = match_docs_segment_tail(site, rest) {
            return Some(found);
        }
    }
    None
}

/// Normalizes browser `location.hash` and `location.pathname` into a valid `DocSite` route and optional heading anchor slug.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `&str` - Raw `window.location.hash` value.
/// - `&str` - Raw `window.location.pathname` value.
///
/// # Returns
///
/// - `(String, Option<String>)` - Resolved canonical route path and optional heading anchor slug.
#[must_use]
pub(crate) fn normalize_docs_history_target(
    site: &DocSite,
    raw_hash: &str,
    raw_pathname: &str,
) -> (String, Option<String>) {
    let default_route: String = site
        .find_by_route("/")
        .or_else(|| site.get_pages().first())
        .map(|point_val: &DocPage| point_val.get_route().clone())
        .unwrap_or_else(|| "/".to_string());
    let path_fallback: String = resolve_docs_candidate_path_mode(site, raw_pathname, true)
        .unwrap_or_else(|| default_route.clone());
    let trimmed_hash: &str = raw_hash.trim().trim_start_matches('#').trim();
    if trimmed_hash.is_empty() {
        return (path_fallback, None);
    }
    if trimmed_hash.starts_with('/') {
        let (route_part, anchor_raw): (&str, Option<&str>) = match trimmed_hash.split_once('#') {
            Some((red_val, alpha_val)) => (red_val, Some(alpha_val)),
            None => (trimmed_hash, None),
        };
        let anchor: Option<String> = anchor_raw
            .map(str::trim)
            .filter(|first_val: &&str| !first_val.is_empty())
            .map(DocSite::decode_percent_utf8)
            .filter(|decoded: &String| !decoded.is_empty());
        if route_part.trim_matches('/').is_empty() {
            return (path_fallback, anchor);
        }
        if let Some(found) = resolve_docs_candidate_path_mode(site, route_part, false) {
            return (found, anchor);
        }
        return (default_route, None);
    }
    let (head_part, anchor_raw): (&str, Option<&str>) = match trimmed_hash.split_once('#') {
        Some((height_val, area_val)) => (height_val, Some(area_val)),
        None => (trimmed_hash, None),
    };
    let tail_anchor: Option<String> = anchor_raw
        .map(str::trim)
        .filter(|alpha_val_primary: &&str| !alpha_val_primary.is_empty())
        .map(DocSite::decode_percent_utf8)
        .filter(|decoded: &String| !decoded.is_empty());
    if head_part.contains('/') {
        if let Some(found) = resolve_docs_candidate_path_mode(site, head_part, false) {
            return (found, tail_anchor);
        }
        return (default_route, None);
    }
    let decoded_anchor: String = DocSite::decode_percent_utf8(head_part);
    (
        path_fallback,
        (!decoded_anchor.is_empty()).then_some(decoded_anchor),
    )
}

/// Applies an incoming browser history location (`popstate` / `hashchange`) to `app` and `state`, dismissing overlays and exiting fullscreen first.
///
/// # Arguments
///
/// - `&mut App` - Running documentation viewer application instance.
/// - `&DocsViewerState` - Shared reactive documentation viewer state.
/// - `&str` - Raw `window.location.hash` value.
/// - `&str` - Raw `window.location.pathname` value.
///
/// # Returns
///
/// - `String` - Normalized canonical documentation route applied to `state`.
pub(crate) fn apply_docs_history_navigation(
    app: &mut App,
    state: &DocsViewerState,
    raw_hash: &str,
    raw_pathname: &str,
) -> String {
    let (target_route, anchor): (String, Option<String>) =
        normalize_docs_history_target(state.get_site(), raw_hash, raw_pathname);
    let _: usize = EuvOverlayStack::dismiss_all();
    let _: bool = state.get_cmd_open().set_if_changed(false);
    if app.is_immersive_fullscreen()
        || EuvFullscreenContext::is_active()
        || EuvOverlayStack::has_fullscreen()
    {
        let _: usize = EuvFullscreenContext::sync_external_exit();
        app.set_immersive_fullscreen(false);
    }
    let _: bool = state
        .get_active_route()
        .set_if_changed(target_route.clone());
    let resolved_slug: String = anchor.clone().unwrap_or_else(|| {
        state
            .get_site()
            .find_by_route(&target_route)
            .and_then(|point_val: &DocPage| point_val.get_toc().first())
            .map(|it: &DocTocItem| it.get_slug().clone())
            .unwrap_or_default()
    });
    if let Ok(mut guard) = state.get_toc_click_lock().try_borrow_mut() {
        *guard = None;
    }
    let _: bool = state.get_active_toc_slug().set_if_changed(resolved_slug);
    let _: bool = state.get_pending_anchor_scroll().set_if_changed(anchor);
    let _: bool = state.get_pending_scroll_restore().set_if_changed(None);
    state.get_pending_post_layout_sync().set(true);
    EuvFullscreenContext::request_shell_chrome_reveal();
    target_route
}

/// Returns whether a browser hash change navigates to a different documentation route.
///
/// # Arguments
///
/// - `&str` - Current `window.location.hash` value.
/// - `&str` - Destination canonical documentation route path.
///
/// # Returns
///
/// - `bool` - `true` only when both routes are non-empty and differ after trailing-slash normalization.
#[must_use]
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn docs_history_should_push_state(current_hash: &str, next_route: &str) -> bool {
    let current_route: &str = current_hash
        .trim()
        .trim_start_matches('#')
        .split('#')
        .next()
        .unwrap_or_default();
    let current_trimmed: &str = current_route.trim().trim_end_matches('/');
    let next_trimmed: &str = next_route.trim().trim_end_matches('/');
    let current_normalized: &str = if current_trimmed.is_empty() {
        "/"
    } else {
        current_trimmed
    };
    let next_normalized: &str = if next_trimmed.is_empty() {
        "/"
    } else {
        next_trimmed
    };
    !current_route.trim().is_empty() && current_normalized != next_normalized
}

/// Synchronizes browser URL hash (`#<route>` or `#<route>#<anchor>`) without triggering reload loops.
///
/// # Arguments
///
/// - `&str` - Active canonical documentation route path.
/// - `Option<&str>` - Optional active TOC heading anchor slug.
pub(crate) fn sync_docs_browser_hash(route: &str, anchor: Option<&str>) {
    #[cfg(target_arch = "wasm32")]
    sync_docs_browser_hash_with_mode(route, anchor, true);
    #[cfg(not(target_arch = "wasm32"))]
    let _: (&str, Option<&str>) = (route, anchor);
}

/// Canonicalizes the initial browser URL without creating a redundant history entry.
///
/// # Arguments
///
/// - `&str` - Initial canonical documentation route path.
/// - `Option<&str>` - Optional initial TOC heading anchor slug.
#[cfg(target_arch = "wasm32")]
pub(crate) fn canonicalize_docs_browser_hash(route: &str, anchor: Option<&str>) {
    sync_docs_browser_hash_with_mode(route, anchor, false);
}

/// Writes the active route hash with push or replace history semantics.
///
/// # Arguments
///
/// - `&str` - Active canonical documentation route path.
/// - `Option<&str>` - Optional active TOC heading anchor slug.
/// - `bool` - Whether a different route may push a new history entry.
#[cfg(target_arch = "wasm32")]
fn sync_docs_browser_hash_with_mode(route: &str, anchor: Option<&str>, allow_push: bool) {
    if WEB_DOCS_SYNCING_FROM_HISTORY.with(Cell::get) {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let norm_route: String = if route.is_empty() || route == "/" {
        "/".to_string()
    } else if route.starts_with('/') {
        route.to_string()
    } else {
        format!("/{route}")
    };
    let clean_anchor: Option<&str> = anchor
        .map(|text_value: &str| text_value.trim().trim_start_matches('#').trim())
        .filter(|alpha_val: &&str| !alpha_val.is_empty());
    let target_hash: String = match clean_anchor {
        Some(slug) => format!("#{norm_route}#{slug}"),
        None => format!("#{norm_route}"),
    };
    let current_hash: String = win.location().hash().unwrap_or_default();
    if current_hash == target_hash {
        return;
    }
    let push_state: bool = allow_push && docs_history_should_push_state(&current_hash, route);
    let updated: bool = win
        .history()
        .ok()
        .and_then(|hist: History| {
            if push_state {
                hist.push_state_with_url(&JsValue::NULL, "", Some(&target_hash))
                    .ok()
            } else {
                hist.replace_state_with_url(&JsValue::NULL, "", Some(&target_hash))
                    .ok()
            }
        })
        .is_some();
    if !updated {
        let prev: bool = WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.replace(true));
        let _: Result<(), JsValue> = win.location().set_hash(&target_hash);
        WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.set(prev));
    }
}

/// Persists `(route, scroll_y, active_slug)` into browser `sessionStorage` (`DOCS_SCROLL_STORAGE_KEY`) so refreshing preserves reading position.
///
/// # Arguments
///
/// - `&str` - Active canonical route path.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `&str` - Active TOC heading anchor slug.
pub(crate) fn persist_docs_scroll_state(route: &str, scroll_y: f32, active_slug: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(win) = window()
            && let Ok(Some(storage)) = win.session_storage()
        {
            let payload: String = format_docs_scroll_snapshot(route, scroll_y, active_slug);
            let _: Result<(), JsValue> = storage.set_item(DOCS_SCROLL_STORAGE_KEY, &payload);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _: (&str, f32, &str) = (route, scroll_y, active_slug);
}

/// Loads a previously persisted `(scroll_y, slug)` snapshot for `expected_route` from browser `sessionStorage`.
///
/// # Arguments
///
/// - `&str` - Canonical documentation route being restored.
///
/// # Returns
///
/// - `Option<(f32, Option<String>)>` - Saved scroll position and optional TOC slug when available.
#[cfg(target_arch = "wasm32")]
pub(crate) fn load_persisted_docs_scroll_state(
    expected_route: &str,
) -> Option<(f32, Option<String>)> {
    let win: Window = window()?;
    let storage: Storage = win.session_storage().ok()??;
    let raw: String = storage.get_item(DOCS_SCROLL_STORAGE_KEY).ok()??;
    parse_docs_scroll_snapshot(&raw, expected_route)
}

/// Loads persisted unlocked documentation password secrets from browser `localStorage` (`"euv_docs_unlocked_v1"`).
///
/// # Returns
///
/// - `Vec<String>` - Previously unlocked password secrets, or an empty vector when unavailable.
pub(crate) fn load_persisted_unlocked_passwords() -> Vec<String> {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(win) = window()
            && let Ok(Some(storage)) = win.local_storage()
            && let Ok(Some(raw)) = storage.get_item(DOCS_UNLOCKED_STORAGE_KEY)
            && let Ok(parsed) = serde_json::from_str::<Vec<String>>(&raw)
        {
            return parsed;
        }
    }
    Vec::new()
}

/// Persists unlocked documentation password secrets into browser `localStorage` (`"euv_docs_unlocked_v1"`).
///
/// # Arguments
///
/// - `&[String]` - Active list of unlocked password secrets.
pub(crate) fn persist_unlocked_passwords(list: &[String]) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(win) = window()
            && let Ok(Some(storage)) = win.local_storage()
            && let Ok(encoded) = serde_json::to_string(list)
        {
            let _: Result<(), JsValue> = storage.set_item(DOCS_UNLOCKED_STORAGE_KEY, &encoded);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _: usize = list.len();
}

/// Borrows the initialized WebAssembly documentation runtime mutably without panicking on re-entrancy.
///
/// # Arguments
///
/// - `BodyFn` - Callback receiving `(&mut App, &DocsViewerState)` when the runtime is initialized and unborrowed.
///
/// # Returns
///
/// - `Option<RetVal>` - Callback result, or `None` when uninitialized or already borrowed.
#[cfg(target_arch = "wasm32")]
fn with_web_docs_runtime<RetVal, BodyFn>(body: BodyFn) -> Option<RetVal>
where
    BodyFn: FnOnce(&mut App, &DocsViewerState) -> RetVal,
{
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = slot.try_borrow_mut().ok()?;
        let pair: &mut (App, DocsViewerState) = borrow.as_mut()?;
        Some(body(&mut pair.0, &pair.1))
    })
}

/// Borrows the initialized WebAssembly documentation runtime immutably without panicking on re-entrancy.
///
/// # Arguments
///
/// - `BodyFn` - Callback receiving `(&App, &DocsViewerState)` when the runtime is initialized and readable.
///
/// # Returns
///
/// - `Option<RetVal>` - Callback result, or `None` when uninitialized or mutably borrowed.
#[cfg(target_arch = "wasm32")]
fn with_web_docs_runtime_ref<RetVal, BodyFn>(body: BodyFn) -> Option<RetVal>
where
    BodyFn: FnOnce(&App, &DocsViewerState) -> RetVal,
{
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let borrow: Ref<'_, Option<(App, DocsViewerState)>> = slot.try_borrow().ok()?;
        let pair: &(App, DocsViewerState) = borrow.as_ref()?;
        Some(body(&pair.0, &pair.1))
    })
}

/// Applies history navigation, steps layout, synchronizes post-layout positions, and renders the updated frame.
///
/// # Arguments
///
/// - `&mut App` - Active WebAssembly documentation viewer application.
/// - `&DocsViewerState` - Shared reactive viewer state.
/// - `&str` - Raw route or browser hash target.
/// - `&str` - Current browser `location.pathname`.
///
/// # Returns
///
/// - `u64` - Rendered frame hash, or `0` on error.
#[cfg(target_arch = "wasm32")]
fn web_docs_sync_history_and_step(
    app: &mut App,
    state: &DocsViewerState,
    raw_target: &str,
    raw_pathname: &str,
) -> u64 {
    let _: String = apply_docs_history_navigation(app, state, raw_target, raw_pathname);
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    state.get_pending_post_layout_sync().set(false);
    state.sync_post_layout_positions(app.get_scene());
    app.step_frame()
        .map(|stats: FrameStats| stats.get_frame_hash())
        .unwrap_or(0)
}

/// Synchronizes the running WebAssembly documentation viewer from browser `popstate` or `hashchange` and immediately repaints.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(target_arch = "wasm32")]
fn web_docs_sync_from_browser_history(win: &Window) {
    let raw_hash: String = win.location().hash().unwrap_or_default();
    let raw_pathname: String = win.location().pathname().unwrap_or_default();
    let prev_guard: bool =
        WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.replace(true));
    let _: Option<u64> = with_web_docs_runtime(|app: &mut App, state: &DocsViewerState| {
        web_docs_sync_history_and_step(app, state, &raw_hash, &raw_pathname)
    });
    WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.set(prev_guard));
}

/// Records or removes an active browser pointer ID so `blur`/`touchcancel` can cancel every active contact cleanly.
///
/// # Arguments
///
/// - `u8` - Event kind (`1` down, `2` up, `3` cancel).
/// - `u32` - Browser `PointerEvent.pointerId`.
#[cfg(target_arch = "wasm32")]
fn web_docs_track_pointer(kind: u8, pointer_id: u32) {
    WEB_DOCS_ACTIVE_POINTERS.with(|slot: &RefCell<Vec<u32>>| {
        if let Ok(mut list) = slot.try_borrow_mut() {
            if kind == 1 {
                if !list.contains(&pointer_id) {
                    list.push(pointer_id);
                }
            } else if kind == 2 || kind == 3 {
                list.retain(|id: &u32| *id != pointer_id);
            }
        }
    });
}

/// Returns whether the active scene inside `app` currently holds focus on a `NodeKind::Input` node.
///
/// # Arguments
///
/// - `&App` - Running documentation viewer application instance.
///
/// # Returns
///
/// - `bool` - `true` when an editable `NodeKind::Input` currently holds focus.
#[cfg(target_arch = "wasm32")]
fn web_docs_has_focused_input_in_app(app: &App) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_focus()
                .focused_node()
                .and_then(|nid: NodeId| tree.get_node(nid))
                .is_some_and(|node: &SceneNode| matches!(node.get_kind(), NodeKind::Input(_)))
        },
        false,
    )
}

/// Maps a DOM `MouseEvent.button` index into a `PointerButton`.
///
/// # Arguments
///
/// - `u8` - DOM button index (`0` primary, `1` auxiliary, `2` secondary).
///
/// # Returns
///
/// - `PointerButton` - Normalized pointer button enum variant.
#[cfg(target_arch = "wasm32")]
fn web_docs_map_pointer_button(button: u8) -> PointerButton {
    match button {
        2 => PointerButton::Secondary,
        1 => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    }
}

/// Returns `true` when the browser document currently has a standard or WebKit fullscreen element active.
///
/// # Arguments
///
/// - `&Document` - Active browser `Document`.
///
/// # Returns
///
/// - `bool` - `true` while browser fullscreen mode is active.
#[cfg(target_arch = "wasm32")]
fn web_docs_doc_is_fullscreen(doc: &Document) -> bool {
    if doc.fullscreen_element().is_some() {
        return true;
    }
    Reflect::get(
        doc.as_ref(),
        &JsValue::from_str(WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT),
    )
    .ok()
    .map(|item_val: JsValue| !item_val.is_null() && !item_val.is_undefined())
    .unwrap_or(false)
}

/// Buffers a browser DOM event into the non-reentrant FIFO queue and wakes rAF so callbacks firing while `WEB_DOCS_RUNTIME` is borrowed are never dropped and never call `step_frame` off-rAF.
///
/// # Arguments
///
/// - `WebDocsDeferredEvent` - Event to enqueue.
#[cfg(target_arch = "wasm32")]
fn web_docs_push_deferred_event(event: WebDocsDeferredEvent) {
    WEB_DOCS_DEFERRED_EVENTS.with(|queue: &RefCell<VecDeque<WebDocsDeferredEvent>>| {
        if let Ok(mut q) = queue.try_borrow_mut() {
            if q.len() >= WEB_DOCS_DEFERRED_EVENT_CAP {
                let _: Option<WebDocsDeferredEvent> = q.pop_front();
            }
            q.push_back(event);
        }
    });
    WEB_DOCS_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    web_docs_wake_raf();
}

/// Maps a DOM `KeyboardEvent.key` string into a normalized `KeyCode`.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` value.
///
/// # Returns
///
/// - `KeyCode` - Normalized key code.
#[cfg(target_arch = "wasm32")]
fn web_docs_map_key_code(key: &str) -> KeyCode {
    match key {
        WEB_KEY_ENTER => KeyCode::Enter,
        WEB_KEY_BACKSPACE => KeyCode::Backspace,
        WEB_KEY_DELETE => KeyCode::Delete,
        WEB_KEY_ESCAPE => KeyCode::Escape,
        WEB_KEY_TAB => KeyCode::Tab,
        WEB_KEY_SPACE => KeyCode::Space,
        WEB_KEY_ARROW_LEFT => KeyCode::ArrowLeft,
        WEB_KEY_ARROW_RIGHT => KeyCode::ArrowRight,
        WEB_KEY_ARROW_UP => KeyCode::ArrowUp,
        WEB_KEY_ARROW_DOWN => KeyCode::ArrowDown,
        WEB_KEY_PAGE_UP => KeyCode::PageUp,
        WEB_KEY_PAGE_DOWN => KeyCode::PageDown,
        WEB_KEY_HOME => KeyCode::Home,
        WEB_KEY_END => KeyCode::End,
        other => other
            .chars()
            .next()
            .map(KeyCode::Character)
            .unwrap_or(KeyCode::Unknown),
    }
}

/// Wraps a DOM event callback closure into a `wasm_bindgen::closure::Closure` stored inside `WEB_DOCS_LISTENERS`.
///
/// # Arguments
///
/// - `CallbackFn` - Closure invoked when the browser dispatches the registered event.
///
/// # Returns
///
/// - `Closure<dyn FnMut(JsValue)>` - Owned JS-callable closure handle.
#[cfg(target_arch = "wasm32")]
fn web_docs_wrap_listener<CallbackFn>(callback: CallbackFn) -> Closure<dyn FnMut(JsValue)>
where
    CallbackFn: FnMut(JsValue) + 'static,
{
    Closure::wrap(Box::new(callback) as Box<dyn FnMut(JsValue)>)
}

/// Attaches browser `popstate`, `hashchange`, `pageshow`, `blur`, `touchcancel`, `fullscreenchange`, and color-scheme listeners once for the docs viewer, retaining owned handles in `WEB_DOCS_LISTENERS` instead of leaking via `Closure::forget`.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(target_arch = "wasm32")]
fn web_docs_attach_browser_listeners(win: &Window) {
    let already_attached: bool =
        WEB_DOCS_LISTENERS_ATTACHED.with(|flag: &Cell<bool>| flag.replace(true));
    if already_attached {
        return;
    }
    WEB_DOCS_LISTENERS.with(|slot: &RefCell<Vec<WebDocsListener>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.clear();
        }
    });
    let mut listeners: Vec<WebDocsListener> = Vec::with_capacity(4);
    let win_hist: Window = win.clone();
    let hist_events: &'static [&'static str] = &[
        WEB_EVENT_POP_STATE,
        WEB_EVENT_HASH_CHANGE,
        WEB_EVENT_PAGE_SHOW,
    ];
    let on_history: Closure<dyn FnMut(JsValue)> =
        web_docs_wrap_listener(move |ui_event: JsValue| {
            let ev_type: String = Reflect::get(&ui_event, &JsValue::from_str(WEB_PROP_TYPE))
                .ok()
                .and_then(|val: JsValue| val.as_string())
                .unwrap_or_default();
            if ev_type == WEB_EVENT_PAGE_SHOW {
                let persisted: bool =
                    Reflect::get(&ui_event, &JsValue::from_str(WEB_PROP_PERSISTED))
                        .ok()
                        .and_then(|val: JsValue| val.as_bool())
                        .unwrap_or(false);
                if !persisted {
                    return;
                }
            }
            web_docs_sync_from_browser_history(&win_hist);
        });
    listeners.push(
        WebDocsListener::Window {
            target: win.clone(),
            events: hist_events,
            closure: on_history,
        }
        .attach(),
    );
    let cancel_events: &'static [&'static str] = &[WEB_EVENT_BLUR, WEB_EVENT_TOUCH_CANCEL];
    let on_cancel: Closure<dyn FnMut(JsValue)> = web_docs_wrap_listener(move |_: JsValue| {
        let active_ids: Vec<u32> = WEB_DOCS_ACTIVE_POINTERS.with(|slot: &RefCell<Vec<u32>>| {
            slot.try_borrow_mut()
                .map(|mut list: RefMut<'_, Vec<u32>>| take(&mut *list))
                .unwrap_or_default()
        });
        if active_ids.is_empty() {
            web_docs_push_deferred_event(WebDocsDeferredEvent::Pointer {
                kind: 3,
                pointer_id: 0,
                is_touch: false,
                pos_x: 0.0,
                pos_y: 0.0,
                pressure: 0.0,
                button: 0,
            });
        } else {
            for pointer_id in active_ids {
                web_docs_push_deferred_event(WebDocsDeferredEvent::Pointer {
                    kind: 3,
                    pointer_id,
                    is_touch: false,
                    pos_x: 0.0,
                    pos_y: 0.0,
                    pressure: 0.0,
                    button: 0,
                });
            }
        }
    });
    listeners.push(
        WebDocsListener::Window {
            target: win.clone(),
            events: cancel_events,
            closure: on_cancel,
        }
        .attach(),
    );
    if let Some(doc) = win.document() {
        let doc_fs: Document = doc.clone();
        let fs_events: &'static [&'static str] = &[
            WEB_EVENT_FULLSCREEN_CHANGE,
            WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE,
        ];
        let on_fs: Closure<dyn FnMut(JsValue)> = web_docs_wrap_listener(move |_: JsValue| {
            if !web_docs_doc_is_fullscreen(&doc_fs) {
                web_docs_push_deferred_event(WebDocsDeferredEvent::FullscreenExited);
            }
        });
        listeners.push(
            WebDocsListener::Document {
                target: doc,
                events: fs_events,
                closure: on_fs,
            }
            .attach(),
        );
    }
    if let Ok(Some(mql)) = win.match_media(WEB_MEDIA_PREFERS_DARK) {
        let mql_cb: MediaQueryList = mql.clone();
        let theme_events: &'static [&'static str] = &[WEB_EVENT_CHANGE];
        let on_theme: Closure<dyn FnMut(JsValue)> = web_docs_wrap_listener(move |_: JsValue| {
            let next_theme: ThemeMode = if mql_cb.matches() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            web_docs_push_deferred_event(WebDocsDeferredEvent::ThemeChanged(next_theme));
        });
        listeners.push(
            WebDocsListener::MediaQuery {
                target: mql,
                events: theme_events,
                closure: on_theme,
            }
            .attach(),
        );
    }
    WEB_DOCS_LISTENERS.with(|slot: &RefCell<Vec<WebDocsListener>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = listeners;
        }
    });
}

/// Boots the persistent WebAssembly showcase-parity documentation viewer from a serialized `DocSite` JSON bundle.
///
/// # Arguments
///
/// - `&str` - Compact UTF-8 JSON payload produced for the active locale bundle.
///
/// # Returns
///
/// - `u64` - Deterministic initial frame hash, or `0` on startup failure.
#[cfg(target_arch = "wasm32")]
pub(crate) fn boot_wasm_docs_bundle(bundle_json: &str) -> u64 {
    let site: DocSite = serde_json::from_str::<DocSite>(bundle_json).unwrap_or_else(|_| {
        DocSite::new(
            DOCS_SITE_TITLE.to_string(),
            DOCS_SITE_TAGLINE.to_string(),
            Vec::new(),
        )
    });
    boot_wasm_docs_site(site)
}

/// Boots the persistent WebAssembly showcase-parity documentation viewer from a split plaintext shell and `EUVZ`-compressed bodies.
///
/// # Arguments
///
/// - `&str` - Compact plaintext `DocSite` shell JSON carrying metadata and TOC headings.
/// - `&[u8]` - `EUVZ`-compressed page body payload bytes.
///
/// # Returns
///
/// - `u64` - Deterministic initial frame hash, or `0` on startup failure.
#[cfg(target_arch = "wasm32")]
pub(crate) fn boot_wasm_docs_compressed_bundle(shell_json: &str, compressed_bodies: &[u8]) -> u64 {
    let site: DocSite = unpack_site_bundle(shell_json, compressed_bodies).unwrap_or_else(|_| {
        DocSite::new(
            DOCS_SITE_TITLE.to_string(),
            DOCS_SITE_TAGLINE.to_string(),
            Vec::new(),
        )
    });
    boot_wasm_docs_site(site)
}

/// Mounts the hydrated `DocSite` into the persistent WebAssembly viewer runtime and renders the initial frame.
///
/// # Arguments
///
/// - `DocSite` - Hydrated documentation site for the active locale.
///
/// # Returns
///
/// - `u64` - Deterministic initial frame hash, or `0` on startup failure.
#[cfg(target_arch = "wasm32")]
fn boot_wasm_docs_site(site: DocSite) -> u64 {
    console_error_panic_hook::set_once();
    ReactiveRuntime::reset();
    Context::register_frame_wakeup(web_docs_wake_raf);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(format!("{} · {EUV_DOCS_RELEASE_MARKER}", site.get_title()))
        .set_size(DOCS_WINDOW_WIDTH, DOCS_WINDOW_HEIGHT)
        .set_render(DocsViewerState::default_render_config(false));
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(window_cfg);
    let mut app: App = match App::new(app_cfg) {
        Ok(alpha_val) => alpha_val,
        Err(_) => return 0,
    };
    let (initial_route, initial_anchor): (String, Option<String>) = if let Some(win) = window() {
        let raw_hash: String = win.location().hash().unwrap_or_default();
        let raw_pathname: String = win.location().pathname().unwrap_or_default();
        normalize_docs_history_target(&site, &raw_hash, &raw_pathname)
    } else {
        let fallback: String = site
            .get_pages()
            .first()
            .map(|point_val: &DocPage| point_val.get_route().clone())
            .unwrap_or_else(|| "/".to_string());
        (fallback, None)
    };
    let active_route: Signal<String> = Signal::new(initial_route.clone());
    let search_query: Signal<String> = Signal::new(String::new());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(site, active_route, search_query, tokens);
    if window().is_some() {
        canonicalize_docs_browser_hash(&initial_route, initial_anchor.as_deref());
    }
    let _: bool = state
        .get_theme()
        .get_mode_preference()
        .set_if_changed(ThemeModePreference::System);
    if let Some(anchor) = initial_anchor {
        let _: bool = state.get_active_toc_slug().set_if_changed(anchor.clone());
        let _: bool = state
            .get_pending_anchor_scroll()
            .set_if_changed(Some(anchor));
    } else if let Some((saved_y, saved_slug)) =
        load_persisted_docs_scroll_state(initial_route.as_str())
    {
        if let Some(ref slug) = saved_slug {
            let _: bool = state.get_active_toc_slug().set_if_changed(slug.clone());
        }
        let _: bool = state
            .get_pending_scroll_restore()
            .set_if_changed(Some((saved_y, saved_slug)));
    }
    let has_home: bool = state
        .get_site()
        .get_pages()
        .iter()
        .any(|palette_val: &DocPage| palette_val.get_is_home());
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let route_watch: Signal<String> = state.get_active_route();
    let pending_anchor_watch: Signal<Option<String>> = state.get_pending_anchor_scroll();
    let site_watch: Rc<DocSite> = state.get_site().clone();
    let (hash_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let text_value: String = route_watch.get();
            if WEB_DOCS_SYNCING_FROM_HISTORY.with(Cell::get) {
                return;
            }
            if let Some(win) = window() {
                let raw_hash: String = win.location().hash().unwrap_or_default();
                let raw_pathname: String = win.location().pathname().unwrap_or_default();
                let (cur_route, _): (String, Option<String>) =
                    normalize_docs_history_target(&site_watch, &raw_hash, &raw_pathname);
                if cur_route != text_value {
                    let pending_anchor: Option<String> = pending_anchor_watch.get_untracked();
                    sync_docs_browser_hash(&text_value, pending_anchor.as_deref());
                }
            }
        })
    });
    let root_id: NodeId = app
        .get_scene()
        .with_read(SceneTree::get_root, NodeId::default());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_id, hash_scope);
        },
        (),
    );
    SystemCapabilities::register_native_action_bridge(web_docs_native_action_bridge);
    let first_hash: u64 = app
        .step_frame()
        .map(|stats: FrameStats| stats.get_frame_hash())
        .unwrap_or(0);
    state.get_pending_post_layout_sync().set(false);
    state.sync_post_layout_positions(app.get_scene());
    let hash: u64 = app
        .step_frame()
        .map(|stats: FrameStats| stats.get_frame_hash())
        .unwrap_or(first_hash);
    WEB_DOCS_LAST_ACTIVE_PRESENT_MS.with(|ts_cell: &Cell<f64>| ts_cell.set(web_docs_now_ms()));
    let fetch_state: DocsViewerState = state.clone();
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut() {
            *borrow = Some((app, state));
        }
    });
    if let Some(win) = window() {
        web_docs_attach_browser_listeners(&win);
    }
    if has_home {
        trigger_wasm_catalog_fetch(&fetch_state, false);
    }
    hash
}

/// Switches the active route in the running WebAssembly documentation viewer and renders immediately.
///
/// # Arguments
///
/// - `&str` - Canonical route path.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_render_route(route: &str) -> u64 {
    let raw_pathname: String = window()
        .and_then(|win: Window| win.location().pathname().ok())
        .unwrap_or_default();
    with_web_docs_runtime(|app: &mut App, state: &DocsViewerState| {
        web_docs_sync_history_and_step(app, state, route, &raw_pathname)
    })
    .unwrap_or(0)
}

/// Forwards `NATIVE_ACTION_IME` updates from `euv` to the browser docs bundle IME proxy and caches the latest caret rectangle CSV.
///
/// # Arguments
///
/// - `&str` - Action category identifier.
/// - `&str` - Action subcommand (`"show"` or `"hide"`).
/// - `&str` - Logical `"x,y,w,h"` caret rectangle CSV when showing.
///
/// # Returns
///
/// - `bool` - `true` when the native action was handled by the docs IME bridge.
#[cfg(target_arch = "wasm32")]
fn web_docs_native_action_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
    if kind != NATIVE_ACTION_IME || (arg1 != WEB_IME_ACTION_SHOW && arg1 != WEB_IME_ACTION_HIDE) {
        return false;
    }
    let next_rect: String = if arg1 == WEB_IME_ACTION_SHOW {
        arg2.to_string()
    } else {
        String::new()
    };
    WEB_DOCS_IME_RECT.with(|slot: &RefCell<String>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = next_rect;
        }
    });
    if let Some(win) = window()
        && let Ok(cb_val) = Reflect::get(&win, &JsValue::from_str(WEB_PROP_DOCS_IME))
        && let Ok(cb_fn) = cb_val.dyn_into::<Function>()
    {
        drop(cb_fn.call2(&win, &JsValue::from_str(arg1), &JsValue::from_str(arg2)));
    }
    true
}

/// Marks the WebAssembly documentation viewer dirty and wakes the demand-driven browser `requestAnimationFrame` driver when parked.
#[cfg(target_arch = "wasm32")]
fn web_docs_wake_raf() {
    WEB_DOCS_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    if let Some(win) = window()
        && let Ok(wake_val) = Reflect::get(&win, &JsValue::from_str(WEB_PROP_DOCS_WAKE))
        && let Ok(wake_fn) = wake_val.dyn_into::<Function>()
    {
        drop(wake_fn.call0(&win));
    }
}

/// Dispatches an immediate DOM event into `WEB_DOCS_RUNTIME` when unborrowed, or buffers a lazily constructed deferred event otherwise.
///
/// # Arguments
///
/// - `DispatchFn` - Callback invoked with `(&mut App, &DocsViewerState)` when the runtime is available.
/// - `DeferFn` - Lazy constructor producing a deferred event when the runtime is uninitialized or borrowed.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
fn web_docs_dispatch_or_defer<DispatchFn, DeferFn>(dispatch: DispatchFn, defer: DeferFn) -> u64
where
    DispatchFn: FnOnce(&mut App, &DocsViewerState),
    DeferFn: FnOnce() -> WebDocsDeferredEvent,
{
    if let Some(hash) = with_web_docs_runtime(|app: &mut App, state: &DocsViewerState| {
        dispatch(app, state);
        app.get_renderer().get_last_stats().get_frame_hash()
    }) {
        web_docs_wake_raf();
        hash
    } else {
        web_docs_push_deferred_event(defer());
        web_docs_last_frame_hash()
    }
}

/// Steps one WebAssembly docs viewer frame and records the latest active present timestamp when draw commands ran.
///
/// # Arguments
///
/// - `&mut App` - Active WebAssembly documentation viewer application.
/// - `f32` - Sanitized non-negative frame delta in seconds.
///
/// # Returns
///
/// - `u64` - Rendered frame hash, or `0` on error.
#[cfg(target_arch = "wasm32")]
fn web_docs_step_and_record_frame(app: &mut App, safe_dt: f32) -> u64 {
    match app.step_game_frame(safe_dt) {
        Ok(stats) => {
            if stats.get_draw_commands() > 0 && !app.is_idle() {
                WEB_DOCS_LAST_ACTIVE_PRESENT_MS
                    .with(|ts_cell: &Cell<f64>| ts_cell.set(web_docs_now_ms()));
            }
            stats.get_frame_hash()
        }
        Err(_) => 0,
    }
}

/// Returns the most recently rendered frame hash from the running WebAssembly documentation viewer without stepping a synchronous frame.
///
/// # Returns
///
/// - `u64` - Last rendered frame hash, or `0` when uninitialized.
#[cfg(target_arch = "wasm32")]
fn web_docs_last_frame_hash() -> u64 {
    with_web_docs_runtime_ref(|app: &App, _: &DocsViewerState| {
        app.get_renderer().get_last_stats().get_frame_hash()
    })
    .unwrap_or(0)
}

/// Flushes coalesced resize, pointer-move, and scroll slots into `app` once at the start of an animation frame or before a discrete event.
///
/// # Arguments
///
/// - `&mut App` - Active WebAssembly documentation viewer application.
/// - `&DocsViewerState` - Shared reactive viewer state.
///
/// # Returns
///
/// - `bool` - `true` when at least one pending resize, move, or scroll input was applied.
#[cfg(target_arch = "wasm32")]
fn web_docs_flush_pending_inputs(app: &mut App, state: &DocsViewerState) -> bool {
    let mut applied: bool = false;
    let mut deferred_batch: Vec<WebDocsDeferredEvent> = Vec::new();
    WEB_DOCS_DEFERRED_EVENTS.with(|queue: &RefCell<VecDeque<WebDocsDeferredEvent>>| {
        if let Ok(mut q) = queue.try_borrow_mut() {
            deferred_batch.extend(q.drain(..));
        }
    });
    if !deferred_batch.is_empty() {
        let wid: WindowId = app.get_window_state().get_id();
        for item in deferred_batch.into_iter() {
            match item {
                WebDocsDeferredEvent::Pointer {
                    kind,
                    pointer_id,
                    is_touch,
                    pos_x,
                    pos_y,
                    pressure,
                    button,
                } => {
                    web_docs_track_pointer(kind, pointer_id);
                    let pid: u64 = u64::from(pointer_id);
                    let device: PointerDevice = if is_touch {
                        PointerDevice::Touch
                    } else {
                        PointerDevice::Mouse
                    };
                    let ptr_btn: PointerButton = web_docs_map_pointer_button(button);
                    let mods: Modifiers = app.get_input_state().get_modifiers();
                    let ptr: PointerEvent = PointerEvent::new(
                        pid,
                        device,
                        Point::new(pos_x, pos_y),
                        ptr_btn,
                        pressure.clamp(0.0, 1.0),
                        mods,
                    );
                    match kind {
                        1 => app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr)),
                        2 => app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr)),
                        3 => app.dispatch_window_event(WindowEvent::PointerCancel(wid, pid)),
                        _ => app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr)),
                    }
                }
                WebDocsDeferredEvent::KeyDown {
                    key,
                    ctrl,
                    shift,
                    alt,
                    meta,
                } => {
                    let had_focused_input: bool = web_docs_has_focused_input_in_app(app);
                    let code: KeyCode = web_docs_map_key_code(&key);
                    let mods: Modifiers = Modifiers::new(shift, ctrl, alt, meta);
                    app.dispatch_window_event(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(code, mods, false),
                    ));
                    if had_focused_input && !ctrl && !alt && !meta && key.chars().count() == 1 {
                        app.dispatch_window_event(WindowEvent::TextInput(wid, key));
                    }
                }
                WebDocsDeferredEvent::TextInput(text) => {
                    app.dispatch_window_event(WindowEvent::TextInput(wid, text));
                }
                WebDocsDeferredEvent::ImePreedit(text) => {
                    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Preedit(text, None)));
                }
                WebDocsDeferredEvent::FullscreenExited => {
                    if app.is_immersive_fullscreen()
                        || EuvFullscreenContext::is_active()
                        || EuvOverlayStack::has_fullscreen()
                    {
                        let _: usize = EuvFullscreenContext::sync_external_exit();
                        app.set_immersive_fullscreen(false);
                        let measured: SafeAreaInsets = WebPlatform::query_safe_area_insets();
                        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, measured));
                    }
                }
                WebDocsDeferredEvent::ThemeChanged(next_theme) => {
                    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, next_theme));
                }
            }
            applied = true;
        }
    }
    let pending_resize: Option<(u32, u32, f32)> =
        WEB_DOCS_PENDING_RESIZE.with(|cell: &Cell<Option<(u32, u32, f32)>>| cell.take());
    if let Some((phys_w, phys_h, dpr)) = pending_resize {
        let scale: f32 = ViewportMetrics::clamp_scale(dpr);
        let pw: u32 = phys_w.max(64);
        let ph: u32 = phys_h.max(64);
        if let Some(win) = window()
            && let Some(doc) = win.document()
            && let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS)
            && let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>()
        {
            if canvas.width() != pw {
                canvas.set_width(pw);
            }
            if canvas.height() != ph {
                canvas.set_height(ph);
            }
        }
        app.set_exact_physical_viewport(pw, ph, scale);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.get_root();
                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                tree.mark_dirty(root, dirty_l | DIRTY_PAINT);
            },
            (),
        );
        let measured_safe: SafeAreaInsets = WebPlatform::query_safe_area_insets();
        let effective_safe: SafeAreaInsets = if app.is_immersive_fullscreen() {
            SafeAreaInsets::default()
        } else {
            measured_safe
        };
        let current_safe: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
        if current_safe != effective_safe {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, effective_safe));
        }
        state.get_pending_post_layout_sync().set(true);
        applied = true;
    }
    let pending_move: Option<(u32, bool, f32, f32, f32)> =
        WEB_DOCS_PENDING_MOVE.with(|cell: &Cell<Option<WebDocsPendingMove>>| cell.take());
    if let Some((pointer_id, is_touch, pos_x, pos_y, pressure)) = pending_move {
        let wid: WindowId = app.get_window_state().get_id();
        let mods: Modifiers = app.get_input_state().get_modifiers();
        let device: PointerDevice = if is_touch {
            PointerDevice::Touch
        } else {
            PointerDevice::Mouse
        };
        let ptr: PointerEvent = PointerEvent::new(
            u64::from(pointer_id),
            device,
            Point::new(pos_x, pos_y),
            PointerButton::Primary,
            pressure.clamp(0.0, 1.0),
            mods,
        );
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
        applied = true;
    }
    let pending_scroll: Option<(f32, f32, f32, f32)> =
        WEB_DOCS_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.take());
    if let Some((pos_x, pos_y, dx, dy)) = pending_scroll {
        let wid: WindowId = app.get_window_state().get_id();
        if pos_x.is_finite() && pos_y.is_finite() {
            let mods: Modifiers = app.get_input_state().get_modifiers();
            let ptr: PointerEvent = PointerEvent::new(
                1,
                PointerDevice::Mouse,
                Point::new(pos_x, pos_y),
                PointerButton::Primary,
                0.0,
                mods,
            );
            app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
        }
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        applied = true;
    }
    applied
}

/// Coalesces a browser pointer move event into the single rAF-drained pending slot for the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_pointer_move(pos_x: f32, pos_y: f32) -> u64 {
    WEB_DOCS_PENDING_MOVE.with(|cell: &Cell<Option<WebDocsPendingMove>>| {
        cell.set(Some((1, false, pos_x, pos_y, 0.0)));
    });
    web_docs_wake_raf();
    web_docs_last_frame_hash()
}

/// Dispatches a browser pointer press event into the running WebAssembly documentation viewer and schedules the next animation frame.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_pointer_down(pos_x: f32, pos_y: f32) -> u64 {
    web_docs_track_pointer(1, 1);
    web_docs_dispatch_or_defer(
        |app: &mut App, state: &DocsViewerState| {
            let _: bool = web_docs_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(pos_x, pos_y),
            ));
        },
        || WebDocsDeferredEvent::Pointer {
            kind: 1,
            pointer_id: 1,
            is_touch: false,
            pos_x,
            pos_y,
            pressure: 1.0,
            button: 0,
        },
    )
}

/// Dispatches a browser pointer release event into the running WebAssembly documentation viewer and schedules the next animation frame.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_pointer_up(pos_x: f32, pos_y: f32) -> u64 {
    web_docs_track_pointer(2, 1);
    web_docs_dispatch_or_defer(
        |app: &mut App, state: &DocsViewerState| {
            let _: bool = web_docs_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(pos_x, pos_y),
            ));
        },
        || WebDocsDeferredEvent::Pointer {
            kind: 2,
            pointer_id: 1,
            is_touch: false,
            pos_x,
            pos_y,
            pressure: 0.0,
            button: 0,
        },
    )
}

/// Dispatches or coalesces a browser pointer event (`0=move`, `1=down`, `2=up`, `3=cancel`) with full touch/mouse device metadata into the running WebAssembly documentation viewer without synchronous off-rAF rendering.
///
/// # Arguments
///
/// - `u8` - Event kind (`0` move, `1` down, `2` up, `3` cancel).
/// - `u32` - Browser DOM `PointerEvent.pointerId`.
/// - `bool` - Whether the source pointer is a touch contact (`PointerDevice::Touch`).
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
/// - `f32` - Normalized contact pressure (`0.0..=1.0`).
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_pointer_event(
    kind: u8,
    pointer_id: u32,
    is_touch: bool,
    pos_x: f32,
    pos_y: f32,
    pressure: f32,
) -> u64 {
    wasm_docs_pointer_event_button(kind, pointer_id, is_touch, pos_x, pos_y, pressure, 0)
}

/// Dispatches a full pointer lifecycle event with explicit DOM mouse button index into the running WebAssembly documentation viewer (`button == 2` maps to `PointerButton::Secondary`).
///
/// # Arguments
///
/// - `u8` - Event kind (`0` move, `1` down, `2` up, `3` cancel).
/// - `u32` - Browser `PointerEvent.pointerId`.
/// - `bool` - `true` for touch pointers, `false` for mouse/pen.
/// - `f32` - Logical X coordinate relative to the canvas.
/// - `f32` - Logical Y coordinate relative to the canvas.
/// - `f32` - Normalized pointer pressure in `[0.0, 1.0]`.
/// - `u8` - DOM `MouseEvent.button` (`0` primary, `1` auxiliary, `2` secondary).
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_pointer_event_button(
    kind: u8,
    pointer_id: u32,
    is_touch: bool,
    pos_x: f32,
    pos_y: f32,
    pressure: f32,
    button: u8,
) -> u64 {
    if kind == 0 {
        WEB_DOCS_PENDING_MOVE.with(|cell: &Cell<Option<WebDocsPendingMove>>| {
            cell.set(Some((pointer_id, is_touch, pos_x, pos_y, pressure)));
        });
        web_docs_wake_raf();
        return web_docs_last_frame_hash();
    }
    web_docs_track_pointer(kind, pointer_id);
    web_docs_dispatch_or_defer(
        |app: &mut App, state: &DocsViewerState| {
            let _: bool = web_docs_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            let pid: u64 = u64::from(pointer_id);
            let device: PointerDevice = if is_touch {
                PointerDevice::Touch
            } else {
                PointerDevice::Mouse
            };
            let ptr_btn: PointerButton = web_docs_map_pointer_button(button);
            let mods: Modifiers = app.get_input_state().get_modifiers();
            let ptr: PointerEvent = PointerEvent::new(
                pid,
                device,
                Point::new(pos_x, pos_y),
                ptr_btn,
                pressure.clamp(0.0, 1.0),
                mods,
            );
            match kind {
                1 => app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr)),
                2 => app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr)),
                3 => app.dispatch_window_event(WindowEvent::PointerCancel(wid, pid)),
                _ => app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr)),
            }
        },
        || WebDocsDeferredEvent::Pointer {
            kind,
            pointer_id,
            is_touch,
            pos_x,
            pos_y,
            pressure,
            button,
        },
    )
}

/// Normalizes a browser wheel delta axis so fine precision trackpad increments remain 1:1 while large discrete mouse-wheel detents glide smoothly without jumping.
///
/// # Arguments
///
/// - `f32` - Raw browser wheel delta in CSS pixels.
///
/// # Returns
///
/// - `f32` - Calibrated scroll delta in logical pixels.
#[cfg(target_arch = "wasm32")]
fn web_docs_normalize_wheel_axis(delta: f32) -> f32 {
    if !delta.is_finite() || delta == 0.0 {
        return 0.0;
    }
    let abs_val: f32 = delta.abs();
    if abs_val < 24.0 {
        return delta;
    }
    let scaled: f32 = (24.0 + (abs_val - 24.0) * 0.42).min(96.0);
    scaled.copysign(delta)
}

/// Coalesces a browser wheel scroll delta into the rAF-drained scroll accumulator for the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `f32` - Horizontal scroll delta.
/// - `f32` - Vertical scroll delta.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_scroll(dx: f32, dy: f32) -> u64 {
    let norm_dx: f32 = web_docs_normalize_wheel_axis(dx);
    let norm_dy: f32 = web_docs_normalize_wheel_axis(dy);
    WEB_DOCS_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| {
        let next: (f32, f32, f32, f32) = match cell.get() {
            Some((prev_x, prev_y, prev_dx, prev_dy)) => {
                (prev_x, prev_y, prev_dx + norm_dx, prev_dy + norm_dy)
            }
            None => (f32::NAN, f32::NAN, norm_dx, norm_dy),
        };
        cell.set(Some(next));
    });
    web_docs_wake_raf();
    web_docs_last_frame_hash()
}

/// Coalesces a browser wheel scroll delta anchored at logical pointer `(pos_x, pos_y)` into the single rAF-drained pending slot without synchronous off-rAF rendering.
///
/// # Arguments
///
/// - `f32` - Logical pointer X coordinate inside the canvas.
/// - `f32` - Logical pointer Y coordinate inside the canvas.
/// - `f32` - Horizontal scroll delta in CSS pixels.
/// - `f32` - Vertical scroll delta in CSS pixels.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_scroll_at(pos_x: f32, pos_y: f32, dx: f32, dy: f32) -> u64 {
    let norm_dx: f32 = web_docs_normalize_wheel_axis(dx);
    let norm_dy: f32 = web_docs_normalize_wheel_axis(dy);
    WEB_DOCS_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| {
        let next: (f32, f32, f32, f32) = match cell.get() {
            Some((_, _, prev_dx, prev_dy)) => (pos_x, pos_y, prev_dx + norm_dx, prev_dy + norm_dy),
            None => (pos_x, pos_y, norm_dx, norm_dy),
        };
        cell.set(Some(next));
    });
    web_docs_wake_raf();
    web_docs_last_frame_hash()
}

/// Re-queries real browser CSS `env(safe-area-inset-*)` values and dispatches `WindowEvent::SafeAreaChanged` only when insets actually change.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_sync_safe_area() -> u64 {
    let measured: SafeAreaInsets = WebPlatform::query_safe_area_insets();
    let (changed, hash): (bool, u64) =
        with_web_docs_runtime(|app: &mut App, _: &DocsViewerState| {
            let effective: SafeAreaInsets = if app.is_immersive_fullscreen() {
                SafeAreaInsets::default()
            } else {
                measured
            };
            let current: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
            let last_hash: u64 = app.get_renderer().get_last_stats().get_frame_hash();
            if current == effective {
                return (false, last_hash);
            }
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, effective));
            (true, last_hash)
        })
        .unwrap_or((false, 0));
    if changed {
        web_docs_wake_raf();
    }
    hash
}

/// Dispatches a browser keyboard event with full modifier flags into the running WebAssembly documentation viewer and schedules the next animation frame.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `bool` - Whether Control is pressed.
/// - `bool` - Whether Shift is pressed.
/// - `bool` - Whether Alt / Option is pressed.
/// - `bool` - Whether Meta / Command is pressed.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_key_down_mods(
    key: &str,
    ctrl: bool,
    shift: bool,
    alt: bool,
    meta: bool,
) -> u64 {
    web_docs_dispatch_or_defer(
        |app: &mut App, state: &DocsViewerState| {
            let _: bool = web_docs_flush_pending_inputs(app, state);
            let had_focused_input: bool = web_docs_has_focused_input_in_app(app);
            let wid: WindowId = app.get_window_state().get_id();
            let code: KeyCode = web_docs_map_key_code(key);
            let mods: Modifiers = Modifiers::new(shift, ctrl, alt, meta);
            app.dispatch_window_event(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, false)));
            if had_focused_input && !ctrl && !alt && !meta && key.chars().count() == 1 {
                app.dispatch_window_event(WindowEvent::TextInput(wid, key.to_string()));
            }
        },
        || WebDocsDeferredEvent::KeyDown {
            key: key.to_string(),
            ctrl,
            shift,
            alt,
            meta,
        },
    )
}

/// Copies and returns the currently selected text from the running WebAssembly documentation viewer (`""` when nothing is selected).
///
/// # Returns
///
/// - `String` - Selected UTF-8 text copied to the clipboard, or empty string.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_copy_selected() -> String {
    with_web_docs_runtime_ref(|app: &App, _: &DocsViewerState| {
        let selected: String = app.get_scene().get_selected_text().unwrap_or_default();
        if !selected.is_empty() {
            SystemCapabilities::cache_clipboard_text(selected.as_str());
        }
        selected
    })
    .unwrap_or_default()
}

/// Cuts and returns the currently selected text from the focused editable input in the running WebAssembly documentation viewer (`""` when nothing is cut).
///
/// # Returns
///
/// - `String` - Cut UTF-8 text removed from the active input, or empty string.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_cut_selected() -> String {
    let cut_str: String = with_web_docs_runtime(|app: &mut App, _: &DocsViewerState| {
        app.take_cut_selection().unwrap_or_default()
    })
    .unwrap_or_default();
    if !cut_str.is_empty() {
        web_docs_wake_raf();
    }
    cut_str
}

/// Dispatches UTF-8 text input (including composed IME/CJK text) into the running WebAssembly documentation viewer and schedules the next animation frame.
///
/// # Arguments
///
/// - `&str` - Composed or typed UTF-8 text string.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_text_input(text: &str) -> u64 {
    if text.is_empty() {
        return 0;
    }
    web_docs_dispatch_or_defer(
        |app: &mut App, state: &DocsViewerState| {
            let _: bool = web_docs_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
        },
        || WebDocsDeferredEvent::TextInput(text.to_string()),
    )
}

/// Dispatches active IME pre-edit composition text into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `&str` - Current pre-edit UTF-8 composition string (`""` clears pre-edit).
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_ime_preedit(text: &str) -> u64 {
    web_docs_dispatch_or_defer(
        |app: &mut App, state: &DocsViewerState| {
            let _: bool = web_docs_flush_pending_inputs(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::Ime(
                wid,
                ImeEvent::Preedit(text.to_string(), None),
            ));
        },
        || WebDocsDeferredEvent::ImePreedit(text.to_string()),
    )
}

/// Returns the latest cached `"x,y,w,h"` logical IME caret rectangle CSV reported by `euv`.
///
/// # Returns
///
/// - `String` - Latest logical caret rectangle CSV, or `""` when unset.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn wasm_docs_ime_rect() -> String {
    WEB_DOCS_IME_RECT.with(|slot: &RefCell<String>| {
        slot.try_borrow()
            .map(|guard: Ref<'_, String>| guard.clone())
            .unwrap_or_default()
    })
}

/// Returns `true` when the running WebAssembly documentation viewer currently has a focused `NodeKind::Input` text field.
///
/// # Returns
///
/// - `bool` - Whether an interactive text input (for example Search modal or Password gate) currently holds focus.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn wasm_docs_has_focused_input() -> bool {
    with_web_docs_runtime_ref(|app: &App, _: &DocsViewerState| {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|id: NodeId| tree.get_node(id))
                    .is_some_and(|scene_node: &SceneNode| {
                        matches!(scene_node.get_kind(), NodeKind::Input(_))
                    })
            },
            false,
        )
    })
    .unwrap_or(false)
}

/// Dispatches a browser keyboard event into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_key_down(key: &str) -> u64 {
    wasm_docs_key_down_mods(key, false, false, false, false)
}

/// Returns the current monotonic browser timestamp in milliseconds from `window.performance.now()`.
///
/// # Returns
///
/// - `f64` - Monotonic browser time in milliseconds, or `0.0` when unavailable.
#[cfg(target_arch = "wasm32")]
fn web_docs_now_ms() -> f64 {
    window()
        .and_then(|win: Window| win.performance())
        .map(|perf: Performance| perf.now())
        .unwrap_or(0.0)
}

/// Returns whether the WebAssembly documentation viewer has pending coalesced input, resize, dirty scene state, or active animations requiring another `requestAnimationFrame` tick.
///
/// # Returns
///
/// - `bool` - `true` when another rAF tick is required; `false` when the host may park at 0 rAF/s.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn wasm_docs_needs_frame() -> bool {
    let pending_flag: bool = WEB_DOCS_NEEDS_FRAME.with(Cell::get)
        || WEB_DOCS_PENDING_MOVE
            .with(|cell: &Cell<Option<WebDocsPendingMove>>| cell.get().is_some())
        || WEB_DOCS_PENDING_SCROLL
            .with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.get().is_some())
        || WEB_DOCS_PENDING_RESIZE
            .with(|cell: &Cell<Option<(u32, u32, f32)>>| cell.get().is_some())
        || Context::is_frame_needed();
    if pending_flag {
        return true;
    }
    with_web_docs_runtime_ref(|app: &App, state: &DocsViewerState| {
        state.get_pending_post_layout_sync().get() || app.has_pending_work()
    })
    .unwrap_or(false)
}

/// Returns the remaining delay in milliseconds before the static WebAssembly documentation viewer should settle into `Idle`, or `-1` when active or already `Idle`.
///
/// # Returns
///
/// - `i32` - Remaining delay in milliseconds (`0` when ready immediately), or `-1` when no idle settle timer is needed.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn wasm_docs_idle_settle_delay_ms() -> i32 {
    if wasm_docs_needs_frame() {
        return -1;
    }
    let core_delay: Option<u64> =
        with_web_docs_runtime_ref(|app: &App, _: &DocsViewerState| app.idle_settle_delay_ms())
            .flatten();
    let Some(delay_ms) = core_delay else {
        return -1;
    };
    let now_ms: f64 = web_docs_now_ms();
    let last_ms: f64 = WEB_DOCS_LAST_ACTIVE_PRESENT_MS.with(Cell::get);
    if now_ms.is_finite() && now_ms > 0.0 && last_ms > 0.0 && now_ms >= last_ms {
        let elapsed_ms: f64 = now_ms - last_ms;
        let remaining_ms: u64 = (WEB_DOCS_IDLE_SETTLE_MS - elapsed_ms).max(0.0).ceil() as u64;
        remaining_ms.min(delay_ms).min(i32::MAX as u64) as i32
    } else {
        delay_ms.min(i32::MAX as u64) as i32
    }
}

/// Transitions the WebAssembly documentation viewer into `Idle` telemetry when settled and schedules one final `Idle` badge frame if needed.
///
/// # Returns
///
/// - `bool` - `true` when one final `Idle` badge frame must be rendered.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_transition_to_idle_if_settled() -> bool {
    let needs_paint: bool = with_web_docs_runtime(|app: &mut App, _: &DocsViewerState| {
        app.transition_to_idle_if_settled()
    })
    .unwrap_or(false);
    if needs_paint {
        WEB_DOCS_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    }
    needs_paint
}

/// Drains coalesced input/resize state and advances at most one frame per browser `requestAnimationFrame` callback.
///
/// # Arguments
///
/// - `f32` - Elapsed seconds since the previous animation frame.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_tick(dt_secs: f32) -> u64 {
    let safe_dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
        dt_secs
    } else {
        0.0
    };
    with_web_docs_runtime(|app: &mut App, state: &DocsViewerState| {
        let had_inputs: bool = web_docs_flush_pending_inputs(app, state);
        let dirty_flag: bool = WEB_DOCS_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.replace(false));
        let needs_post_sync: bool = state.get_pending_post_layout_sync().replace(false);
        let frame_requested: bool = Context::take_frame_needed();
        let active_step: bool = needs_post_sync
            || had_inputs
            || dirty_flag
            || frame_requested
            || app.has_pending_work();
        if active_step && safe_dt > 0.0 && f64::from(safe_dt) <= WEB_DOCS_RAF_MAX_MEASURE_DT_SECS {
            let next_secs: f64 = WEB_DOCS_RAF_ACCUM_SECS.with(Cell::get) + f64::from(safe_dt);
            let next_frames: u32 = WEB_DOCS_RAF_ACCUM_FRAMES.with(Cell::get).saturating_add(1);
            if next_secs >= WEB_DOCS_RAF_SAMPLE_WINDOW_SECS
                && next_frames >= WEB_DOCS_RAF_MIN_SAMPLE_FRAMES
            {
                let measured_hz: f32 = (f64::from(next_frames) / next_secs) as f32;
                WEB_DOCS_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(0.0));
                WEB_DOCS_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(0));
                app.report_host_refresh_rate(measured_hz);
            } else {
                WEB_DOCS_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(next_secs));
                WEB_DOCS_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(next_frames));
            }
        } else if !active_step {
            WEB_DOCS_RAF_ACCUM_SECS.with(|s_cell: &Cell<f64>| s_cell.set(0.0));
            WEB_DOCS_RAF_ACCUM_FRAMES.with(|f_cell: &Cell<u32>| f_cell.set(0));
        }
        let should_step: bool = needs_post_sync || active_step;
        if should_step || dt_secs <= 0.0 {
            let hash: u64 = web_docs_step_and_record_frame(app, safe_dt);
            if needs_post_sync {
                let rev_before: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
                state.sync_post_layout_positions(app.get_scene());
                let rev_after: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
                if rev_after != rev_before || Context::is_frame_needed() {
                    WEB_DOCS_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
                }
            }
            return hash;
        }
        app.get_renderer().get_last_stats().get_frame_hash()
    })
    .unwrap_or(0)
}

/// Coalesces a logical CSS viewport resize into exact physical pixels for the next animation frame.
///
/// # Arguments
///
/// - `u32` - Logical viewport width in CSS pixels.
/// - `u32` - Logical viewport height in CSS pixels.
/// - `f32` - Active browser `window.devicePixelRatio`.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_resize(width: u32, height: u32, dpr: f32) -> u64 {
    let width_val: u32 = width.max(64);
    let height_val: u32 = height.max(64);
    let scale: f32 = ViewportMetrics::clamp_scale(dpr);
    let metrics: ViewportMetrics =
        ViewportMetrics::from_logical(f64::from(width_val), f64::from(height_val), scale);
    wasm_docs_resize_physical(
        metrics.get_physical_width(),
        metrics.get_physical_height(),
        scale,
    )
}

/// Coalesces an exact physical surface resize `(phys_w, phys_h)` at `dpr` to be applied once inside the next animation frame without synchronous double-stepping.
///
/// # Arguments
///
/// - `u32` - Exact physical surface width in device pixels.
/// - `u32` - Exact physical surface height in device pixels.
/// - `f32` - Active browser `window.devicePixelRatio`.
///
/// # Returns
///
/// - `u64` - Latest rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub(crate) fn wasm_docs_resize_physical(phys_w: u32, phys_h: u32, dpr: f32) -> u64 {
    let scale: f32 = ViewportMetrics::clamp_scale(dpr);
    let pw: u32 = phys_w.max(64);
    let ph: u32 = phys_h.max(64);
    WEB_DOCS_PENDING_RESIZE.with(|cell: &Cell<Option<(u32, u32, f32)>>| {
        cell.set(Some((pw, ph, scale)));
    });
    web_docs_wake_raf();
    web_docs_last_frame_hash()
}
